//! Rows of the GET port: a bounded answer that prints its length only, a strict entity tag, a closed reason that prints its code
//! only, and a kind that holds the port as `dyn HttpGet`.

use async_trait::async_trait;
use fs_core_connections::{
    GET_BODY_MAX, HttpGet, Response, Unreachable, UnreachableReason, check_entity_tag,
};

#[test]
fn an_answer_holds_what_was_read_and_prints_its_length_only() {
    let answer = Response::new(200, b"secret-body".to_vec())
        .unwrap()
        .with_etag("W/\"abc\"")
        .unwrap()
        .with_remaining(4999)
        .with_reset(1_767_000_000)
        .with_retry_after(60);
    assert_eq!(answer.status(), 200);
    assert_eq!(answer.etag(), Some("W/\"abc\""));
    assert_eq!(answer.remaining(), Some(4999));
    assert_eq!(answer.reset(), Some(1_767_000_000));
    assert_eq!(answer.retry_after(), Some(60));
    assert_eq!(answer.body(), b"secret-body");
    let shown = format!("{answer:?}");
    assert!(!shown.contains("secret"));
    assert!(shown.contains("11 bytes"));
    assert_eq!(answer.into_body(), b"secret-body");
}

#[test]
fn a_redirect_is_an_answer_and_a_status_outside_the_range_is_refused() {
    assert_eq!(Response::new(302, Vec::new()).unwrap().status(), 302);
    assert_eq!(Response::new(304, Vec::new()).unwrap().etag(), None);
    for status in [0, 99, 600, 999] {
        assert_eq!(
            Response::new(status, Vec::new()).unwrap_err().reason(),
            UnreachableReason::BadHeader,
            "{status}"
        );
    }
}

#[test]
fn a_body_over_the_bound_is_refused_not_cut() {
    assert!(Response::new(200, vec![0; GET_BODY_MAX]).is_ok());
    assert_eq!(
        Response::new(200, vec![0; GET_BODY_MAX + 1])
            .unwrap_err()
            .reason(),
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
        "abc\"",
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
    assert!(
        Response::new(200, Vec::new())
            .unwrap()
            .with_etag("bare")
            .is_err()
    );
}

#[test]
fn a_reason_is_closed_and_prints_its_stable_code_only() {
    let cases = [
        (UnreachableReason::Network, "network"),
        (UnreachableReason::Timeout, "timeout"),
        (UnreachableReason::TooLarge, "too-large"),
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

/// A fake host: what a kind sees of the one implementation.
struct Fake;

#[async_trait]
impl HttpGet for Fake {
    async fn get(&self, path: &str, if_none_match: Option<&str>) -> Result<Response, Unreachable> {
        match (path, if_none_match) {
            ("/ok", None) => Response::new(200, b"{}".to_vec()),
            ("/ok", Some(_)) => Response::new(304, Vec::new()),
            _ => Err(Unreachable::new(UnreachableReason::BadUrl)),
        }
    }
}

#[test]
fn a_kind_holds_the_port_as_a_trait_object() {
    let port: Box<dyn HttpGet> = Box::new(Fake);
    let fresh = futures::executor::block_on(port.get("/ok", None)).unwrap();
    assert_eq!(fresh.status(), 200);
    let kept = futures::executor::block_on(port.get("/ok", Some("\"t\""))).unwrap();
    assert_eq!(kept.status(), 304);
    let refused = futures::executor::block_on(port.get("ok", None)).unwrap_err();
    assert_eq!(refused.reason(), UnreachableReason::BadUrl);
}
