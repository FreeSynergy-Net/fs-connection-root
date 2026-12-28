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

struct Door {
    seen: RefCell<Vec<String>>,
}

impl EgressDoor for Door {
    fn send(&self, account: &AccountId, _request: &Request) -> Result<Answer, Refusal> {
        self.seen.borrow_mut().push(account.as_str().to_owned());
        Answer::new(b"ok".to_vec())
    }
}

struct Mute;
impl Connection for Mute {}

struct Echo;
impl Connection for Echo {
    fn call(
        &self,
        door: &dyn EgressDoor,
        account: &AccountId,
        request: &Request,
    ) -> Result<Answer, Refusal> {
        door.send(account, request)
    }
}

#[test]
fn a_kind_without_overrides_serves_nothing_and_answers_unsupported() {
    let door = Door {
        seen: RefCell::new(Vec::new()),
    };
    let account = AccountId::parse("account-1").unwrap();
    let request = Request::new(Ability::parse("message.send").unwrap(), Vec::new()).unwrap();
    assert_eq!(Mute.capabilities(), Capabilities::default());
    assert!(!Mute.capabilities().serves(request.ability()));
    assert_eq!(
        Mute.check(&door, &account).unwrap_err().code(),
        RefusalCode::Unsupported
    );
    assert_eq!(
        Mute.call(&door, &account, &request).unwrap_err().code(),
        RefusalCode::Unsupported
    );
    assert!(door.seen.borrow().is_empty());
}

#[test]
fn a_call_reaches_the_door_by_the_account_id_only() {
    let door = Door {
        seen: RefCell::new(Vec::new()),
    };
    let account = AccountId::parse("account-1").unwrap();
    let request = Request::new(Ability::parse("feed.read").unwrap(), b"x".to_vec()).unwrap();
    assert_eq!(Echo.call(&door, &account, &request).unwrap().body(), b"ok");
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
