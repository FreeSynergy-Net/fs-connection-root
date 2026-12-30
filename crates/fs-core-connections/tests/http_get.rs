//! Rows of the GET port: the ceiling per call, the closed outcome (a move is an answer with its checked location), a strict entity
//! tag, a closed reason that prints its code only, the options (a closed kind of answer), and the buffered helper over the one port.

use async_trait::async_trait;
use fs_core_connections::{
    ASSET_BODY_MAX, AcceptKind, ByteCeiling, ByteCeilingProblem, GET_BODY_MAX, GetOptions, HttpGet,
    Outcome, Response, ServiceEndpoint, Sink, Stop, Streamed, Unreachable, UnreachableReason,
    check_entity_tag, get_buffered,
};

#[test]
fn a_ceiling_is_one_byte_to_sixty_four_mebibytes() {
    assert_eq!(ByteCeiling::new(0), Err(ByteCeilingProblem::Zero));
    assert_eq!(
        ByteCeiling::new(ASSET_BODY_MAX + 1),
        Err(ByteCeilingProblem::OverMax)
    );
    assert_eq!(ByteCeiling::new(1).unwrap().bytes(), 1);
    assert_eq!(
        ByteCeiling::new(ASSET_BODY_MAX).unwrap().bytes(),
        ASSET_BODY_MAX
    );
    assert_eq!(ByteCeiling::buffered().bytes(), GET_BODY_MAX);
}

#[test]
fn the_options_ask_for_json_by_default_and_the_accept_kind_is_closed() {
    let ceiling = ByteCeiling::new(4096).unwrap();
    let plain = GetOptions::new(ceiling);
    assert_eq!(
        (plain.ceiling(), plain.accept(), plain.expected_len()),
        (ceiling, AcceptKind::Json, None)
    );
    assert_eq!(AcceptKind::default(), AcceptKind::Json);
    let asset = plain
        .with_accept(AcceptKind::OctetStream)
        .with_expected_len(100);
    assert_eq!(
        (asset.accept(), asset.expected_len()),
        (AcceptKind::OctetStream, Some(100))
    );
}

#[test]
fn the_outcome_follows_the_status_and_a_move_carries_its_location() {
    let body = Streamed::body(200, 2).unwrap().with_remaining(4999);
    assert_eq!(
        (body.status(), body.outcome(), body.length()),
        (200, &Outcome::Body, 2)
    );
    assert_eq!(body.remaining(), Some(4999));
    let fresh = Streamed::not_modified().with_etag("W/\"abc\"").unwrap();
    assert_eq!(
        (fresh.status(), fresh.outcome(), fresh.length()),
        (304, &Outcome::NotModified, 0)
    );
    let location = ServiceEndpoint::parse("https://objects.example.org/a?b=1").unwrap();
    let moved = Streamed::moved(302, location.clone()).unwrap();
    assert_eq!(moved.outcome(), &Outcome::Moved { location });
    for status in [0, 99, 600, 304, 301, 302, 303, 307, 308] {
        assert_eq!(
            Streamed::body(status, 0).unwrap_err().reason(),
            UnreachableReason::BadHeader,
            "{status}"
        );
    }
    let elsewhere = ServiceEndpoint::parse("https://example.org").unwrap();
    assert!(Streamed::moved(200, elsewhere.clone()).is_err());
    assert!(Streamed::moved(304, elsewhere).is_err());
}

#[test]
fn a_buffered_answer_holds_its_counted_body_and_prints_its_length_only() {
    let head = Streamed::body(200, 11).unwrap();
    let answer = Response::new(head.clone(), b"secret-body".to_vec()).unwrap();
    assert_eq!((answer.status(), answer.body()), (200, &b"secret-body"[..]));
    assert!(!format!("{answer:?}").contains("secret"));
    assert_eq!(
        Response::new(head, b"short".to_vec()).unwrap_err().reason(),
        UnreachableReason::WrongLength
    );
    let over = usize::try_from(GET_BODY_MAX).unwrap() + 1;
    let big = Streamed::body(200, GET_BODY_MAX + 1).unwrap();
    assert_eq!(
        Response::new(big, vec![0; over]).unwrap_err().reason(),
        UnreachableReason::TooLarge
    );
}

#[test]
fn an_entity_tag_is_read_strictly() {
    for good in ["\"\"", "\"abc\"", "W/\"abc\"", "\"a!b#~\""] {
        assert!(check_entity_tag(good).is_ok(), "{good}");
    }
    let long = format!("\"{}\"", "a".repeat(511));
    for bad in [
        "",
        "abc",
        "\"abc",
        "w/\"abc\"",
        "\"a\"b\"",
        "\"a b\"",
        "\"a\r\nb\"",
        "\"ä\"",
        long.as_str(),
    ] {
        assert_eq!(
            check_entity_tag(bad).unwrap_err().reason(),
            UnreachableReason::BadHeader,
            "{bad:?}"
        );
    }
}

#[test]
fn a_reason_is_closed_and_prints_its_stable_code_only() {
    let cases = [
        (UnreachableReason::Network, "network"),
        (UnreachableReason::Timeout, "timeout"),
        (UnreachableReason::Deadline, "deadline"),
        (UnreachableReason::TooSlow, "too-slow"),
        (UnreachableReason::TooLarge, "too-large"),
        (UnreachableReason::WrongLength, "wrong-length"),
        (UnreachableReason::Stopped, "stopped"),
        (UnreachableReason::BadHeader, "bad-header"),
        (UnreachableReason::LeaseRefused, "lease-refused"),
        (UnreachableReason::RefusedAddress, "refused-address"),
        (UnreachableReason::BadUrl, "bad-url"),
    ];
    for (reason, text) in cases {
        let unreachable = Unreachable::new(reason);
        assert_eq!(unreachable.reason(), reason);
        assert_eq!(unreachable.to_string(), text);
        assert_eq!(Unreachable::from(reason), unreachable);
    }
}

/// A fake host serving `{}` in two chunks, or `304` for any entity tag.
struct Fake;

#[async_trait]
impl HttpGet for Fake {
    async fn get_into(
        &self,
        path: &str,
        options: GetOptions,
        if_none_match: Option<&str>,
        sink: &mut Sink<'_>,
    ) -> Result<Streamed, Unreachable> {
        if path != "/ok" {
            return Err(Unreachable::new(UnreachableReason::BadUrl));
        }
        if if_none_match.is_some() {
            return Ok(Streamed::not_modified());
        }
        // the buffered helper asks for JSON with the 1 MiB ceiling and no expected length
        assert_eq!(options, GetOptions::new(ByteCeiling::buffered()));
        for chunk in [&b"{"[..], &b"}"[..]] {
            sink(chunk).map_err(|Stop::Refused| Unreachable::new(UnreachableReason::Stopped))?;
        }
        Streamed::body(200, 2)
    }
}

#[test]
fn the_buffered_helper_is_the_one_port_with_a_collecting_sink() {
    let port: Box<dyn HttpGet> = Box::new(Fake);
    let fresh = futures::executor::block_on(get_buffered(port.as_ref(), "/ok", None)).unwrap();
    assert_eq!((fresh.status(), fresh.body()), (200, &b"{}"[..]));
    let kept =
        futures::executor::block_on(get_buffered(port.as_ref(), "/ok", Some("\"t\""))).unwrap();
    assert_eq!(
        (kept.outcome(), kept.body()),
        (&Outcome::NotModified, &b""[..])
    );
    let refused = futures::executor::block_on(get_buffered(port.as_ref(), "ok", None)).unwrap_err();
    assert_eq!(refused.reason(), UnreachableReason::BadUrl);
    let mut stopping = |_: &[u8]| Err(Stop::Refused);
    let stopped = futures::executor::block_on(port.get_into(
        "/ok",
        GetOptions::new(ByteCeiling::buffered()),
        None,
        &mut stopping,
    ))
    .unwrap_err();
    assert_eq!(stopped.reason(), UnreachableReason::Stopped);
}

/// A port that ignores the ceiling and pushes a body one byte over it, in the chunks it likes.
struct Greedy;

#[async_trait]
impl HttpGet for Greedy {
    async fn get_into(
        &self,
        _path: &str,
        _options: GetOptions,
        _if_none_match: Option<&str>,
        sink: &mut Sink<'_>,
    ) -> Result<Streamed, Unreachable> {
        let half = usize::try_from(GET_BODY_MAX).unwrap() / 2;
        let chunk = vec![0_u8; half];
        sink(&chunk).map_err(|Stop::Refused| Unreachable::new(UnreachableReason::Stopped))?;
        sink(&chunk).map_err(|Stop::Refused| Unreachable::new(UnreachableReason::Stopped))?;
        // exactly the ceiling is held; one more byte is refused by the sink of the helper itself
        sink(&[0]).map_err(|Stop::Refused| Unreachable::new(UnreachableReason::Stopped))?;
        Streamed::body(200, GET_BODY_MAX + 1)
    }
}

#[test]
fn the_collecting_sink_has_its_own_bound() {
    let port: Box<dyn HttpGet> = Box::new(Greedy);
    let refused =
        futures::executor::block_on(get_buffered(port.as_ref(), "/big", None)).unwrap_err();
    assert_eq!(refused.reason(), UnreachableReason::Stopped);
}
