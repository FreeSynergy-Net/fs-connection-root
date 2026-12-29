//! Rows of the contract: one parser for addresses (refused forms), a lease that hides itself, defaults that answer `Unsupported`,
//! a call that names an account and never an address or a lease, bounded bodies.

use std::cell::RefCell;

use fs_connection_contract::{
    Ability, AccountId, AccountStatus, Answer, Capabilities, Connection, EgressDoor,
    EndpointProblem, LeaseRef, MAX_BODY, NAME_MAX, Refusal, RefusalCode, Request, ServiceEndpoint,
    ServiceKind,
};

#[test]
fn an_address_is_read_by_one_parser_and_these_forms_are_refused() {
    let ok = ServiceEndpoint::parse("https://Matrix.Example.org:8448/_matrix?x=a@b").unwrap();
    assert_eq!(
        (ok.host(), ok.port(), ok.path()),
        ("matrix.example.org", 8448, "/_matrix?x=a@b")
    );
    assert_eq!(
        ServiceEndpoint::parse("https://example.org")
            .unwrap()
            .port(),
        443
    );
    let cases = [
        ("", EndpointProblem::Length),
        ("http://example.org", EndpointProblem::Scheme),
        ("ftp://example.org", EndpointProblem::Scheme),
        ("https://user:pw@example.org", EndpointProblem::Credentials),
        ("https://user@example.org", EndpointProblem::Credentials),
        (
            "https://example.org%40evil.test",
            EndpointProblem::Credentials,
        ),
        ("https://example.org%3A80", EndpointProblem::Credentials),
        (
            "https://example.org\\@evil.test",
            EndpointProblem::Character,
        ),
        ("https://exa mple.org", EndpointProblem::Character),
        ("https://example.org/\u{7}", EndpointProblem::Character),
        ("https://exämple.org", EndpointProblem::Character),
        ("https://", EndpointProblem::Host),
        ("https:///path", EndpointProblem::Host),
        ("https://a..b", EndpointProblem::Host),
        ("https://-a.org", EndpointProblem::Host),
        ("https://127.0.0.1", EndpointProblem::Host),
        ("https://2130706433", EndpointProblem::Host),
        ("https://0x7f000001", EndpointProblem::Host),
        ("https://0x7f.example.org", EndpointProblem::Host),
        ("https://localhost", EndpointProblem::Host),
        ("https://example.org/a#frag", EndpointProblem::Fragment),
        ("https://example.org#frag", EndpointProblem::Fragment),
        ("https://example.org/a?x=1#frag", EndpointProblem::Fragment),
        ("https://[::1]", EndpointProblem::Host),
        ("https://example.org:0", EndpointProblem::Port),
        ("https://example.org:99999", EndpointProblem::Port),
        ("https://example.org:", EndpointProblem::Port),
    ];
    for (text, problem) in cases {
        assert_eq!(ServiceEndpoint::parse(text), Err(problem), "{text}");
    }
}

#[test]
fn a_lease_reference_never_shows_itself() {
    let lease = LeaseRef::parse("vault-entry-7").unwrap();
    assert!(!format!("{lease:?}").contains("vault-entry-7"));
    assert!(LeaseRef::parse("Bad Name").is_err());
    assert!(ServiceKind::parse(&"a".repeat(NAME_MAX + 1)).is_err());
}

/// A door minted for ONE account: `send` names none, so whatever a kind does, the stored record of this account is the only one read.
struct Door {
    account: AccountId,
    seen: RefCell<Vec<String>>,
}

impl Door {
    fn for_account(text: &str) -> Self {
        Self {
            account: AccountId::parse(text).unwrap(),
            seen: RefCell::new(Vec::new()),
        }
    }
}

impl EgressDoor for Door {
    fn account(&self) -> &AccountId {
        &self.account
    }

    fn send(&self, _request: &Request) -> Result<Answer, Refusal> {
        self.seen
            .borrow_mut()
            .push(self.account.as_str().to_owned());
        Answer::new(b"ok".to_vec())
    }
}

struct Mute;
impl Connection for Mute {}

struct Echo;
impl Connection for Echo {
    fn call(&self, door: &dyn EgressDoor, request: &Request) -> Result<Answer, Refusal> {
        door.send(request)
    }
}

#[test]
fn a_kind_without_overrides_serves_nothing_and_answers_unsupported() {
    let door = Door::for_account("account-1");
    let request = Request::new(Ability::parse("message.send").unwrap(), Vec::new()).unwrap();
    assert_eq!(Mute.capabilities(), Capabilities::default());
    assert!(!Mute.capabilities().serves(request.ability()));
    assert_eq!(
        Mute.check(&door).unwrap_err().code(),
        RefusalCode::Unsupported
    );
    assert_eq!(
        Mute.call(&door, &request).unwrap_err().code(),
        RefusalCode::Unsupported
    );
    assert!(door.seen.borrow().is_empty());
}

#[test]
fn a_call_goes_through_the_door_of_its_one_account() {
    let door = Door::for_account("account-1");
    let request = Request::new(Ability::parse("feed.read").unwrap(), b"x".to_vec()).unwrap();
    assert_eq!(Echo.call(&door, &request).unwrap().body(), b"ok");
    assert_eq!(*door.seen.borrow(), ["account-1"]);
}

#[test]
fn a_body_over_the_bound_is_refused_not_cut() {
    let ability = Ability::parse("feed.read").unwrap();
    assert!(Request::new(ability.clone(), vec![0; MAX_BODY]).is_ok());
    let over = Request::new(ability, vec![0; MAX_BODY + 1]).unwrap_err();
    assert_eq!(over.code(), RefusalCode::TooLarge);
    assert_eq!(
        Answer::new(vec![0; MAX_BODY + 1]).unwrap_err().code(),
        RefusalCode::TooLarge
    );
}

#[test]
fn only_a_ready_account_may_be_called_and_a_refusal_prints_its_code_only() {
    assert!(AccountStatus::Ready.ready());
    for status in [
        AccountStatus::Unlinked,
        AccountStatus::Paused,
        AccountStatus::Revoked,
        AccountStatus::Broken,
        AccountStatus::Penalised { until: 1 },
    ] {
        assert!(!status.ready());
    }
    assert_eq!(Refusal::new(RefusalCode::NotReady).to_string(), "not-ready");
}

#[test]
fn a_request_and_an_answer_print_their_length_never_their_body() {
    let request = Request::new(
        Ability::parse("feed.read").unwrap(),
        b"secret-token".to_vec(),
    )
    .unwrap();
    assert!(!format!("{request:?}").contains("secret"));
    assert!(format!("{request:?}").contains("12 bytes"));
    let answer = Answer::new(b"secret-token".to_vec()).unwrap();
    assert!(!format!("{answer:?}").contains("secret"));
}
