//! The trait of a connection kind and the door it sends through.
//!
//! Pattern: Template (every method has a fail-closed default answering `Unsupported`, so a kind implements only what it serves) +
//! Port and Adapter (`EgressDoor` is the port; the module that owns the accounts implements it). The words at the command door are
//! `connection.check`, `connection.capabilities` and `connection.call`, one to one with the methods. A kind gets a DOOR that the
//! module minted for ONE verified caller and ONE account: the door reads the endpoint and the lease from the stored record at call
//! time, so a caller can never pair a lease with an address, and a kind called for account A can never send for account B.

use super::{AccountId, AccountStatus, NameProblem, Refusal, RefusalCode};

/// The most bytes a request or an answer body may hold. A longer body is refused, never cut.
pub const MAX_BODY: usize = 4 * 1024 * 1024;

/// One thing a kind can do (`message.send`, `feed.read`): a checked word of lowercase ASCII, digits, `-` and `.`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Ability(String);

impl Ability {
    /// The ability `text`.
    ///
    /// # Errors
    /// The text is empty, longer than 64 bytes or holds a character outside the rule.
    pub fn parse(text: &str) -> Result<Self, NameProblem> {
        if text.is_empty() || text.len() > 64 {
            return Err(NameProblem::Length);
        }
        let plain = text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'.')
            && text.starts_with(|c: char| c.is_ascii_lowercase());
        if plain {
            Ok(Self(text.to_owned()))
        } else {
            Err(NameProblem::Character)
        }
    }

    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Pattern: Value Object - the abilities a kind serves. The default serves none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Capabilities(Vec<Ability>);

impl Capabilities {
    /// The set of `served`.
    #[must_use]
    pub fn new(served: Vec<Ability>) -> Self {
        Self(served)
    }

    /// Whether `ability` is served.
    #[must_use]
    pub fn serves(&self, ability: &Ability) -> bool {
        self.0.contains(ability)
    }

    /// The abilities.
    #[must_use]
    pub fn served(&self) -> &[Ability] {
        &self.0
    }
}

/// Pattern: Value Object - what a kind asks the door to send: an ability and a bounded body.
#[derive(Clone, PartialEq, Eq)]
pub struct Request {
    ability: Ability,
    body: Vec<u8>,
}

impl Request {
    /// The request.
    ///
    /// # Errors
    /// `TooLarge`: the body is longer than [`MAX_BODY`].
    pub fn new(ability: Ability, body: Vec<u8>) -> Result<Self, Refusal> {
        if body.len() > MAX_BODY {
            return Err(Refusal::new(RefusalCode::TooLarge));
        }
        Ok(Self { ability, body })
    }

    /// The ability.
    #[must_use]
    pub fn ability(&self) -> &Ability {
        &self.ability
    }

    /// The body.
    #[must_use]
    pub fn body(&self) -> &[u8] {
        &self.body
    }
}

/// Pattern: Value Object - the bounded answer of a service.
#[derive(Clone, PartialEq, Eq)]
pub struct Answer(Vec<u8>);

impl Answer {
    /// The answer with `body`.
    ///
    /// # Errors
    /// `TooLarge`: the body is longer than [`MAX_BODY`].
    pub fn new(body: Vec<u8>) -> Result<Self, Refusal> {
        if body.len() > MAX_BODY {
            return Err(Refusal::new(RefusalCode::TooLarge));
        }
        Ok(Self(body))
    }

    /// The body.
    #[must_use]
    pub fn body(&self) -> &[u8] {
        &self.0
    }
}

impl std::fmt::Debug for Request {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            to,
            "Request({}, {} bytes)",
            self.ability.as_str(),
            self.body.len()
        )
    }
}

impl std::fmt::Debug for Answer {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(to, "Answer({} bytes)", self.0.len())
    }
}

/// Pattern: Port - the ONE door every outbound request goes through. The module that owns the accounts mints it for ONE verified
/// caller and ONE account and implements it: it reads the stored record of that account, judges the caller's right on every send,
/// pins the host, resolves once and judges the RESOLVED address, opens the lease for that send only, bounds the reply in bytes and
/// time, and answers with a closed refusal code. `send` names no account, so a kind cannot send for another one. A kind has no
/// other way out.
pub trait EgressDoor {
    /// The one account this door is minted for.
    fn account(&self) -> &AccountId;

    /// Sends `request` for [`EgressDoor::account`] and answers with the bounded reply.
    ///
    /// # Errors
    /// A closed refusal code; never text of the service.
    fn send(&self, request: &Request) -> Result<Answer, Refusal>;
}

/// Pattern: Template - one kind of outside service. Every method answers `Unsupported` unless the kind overrides it (fail closed).
pub trait Connection {
    /// A cheap look at the account of `door`, reading no data of the service. Like a call, it never gets an address or a
    /// credential.
    ///
    /// # Errors
    /// `Unsupported` (the default), or a closed refusal code.
    fn check(&self, _door: &dyn EgressDoor) -> Result<AccountStatus, Refusal> {
        Err(Refusal::new(RefusalCode::Unsupported))
    }

    /// What this kind serves. The default serves nothing.
    fn capabilities(&self) -> Capabilities {
        Capabilities::default()
    }

    /// One call for the account of `door`. The kind never gets an address or a credential.
    ///
    /// # Errors
    /// `Unsupported` (the default), or a closed refusal code.
    fn call(&self, _door: &dyn EgressDoor, _request: &Request) -> Result<Answer, Refusal> {
        Err(Refusal::new(RefusalCode::Unsupported))
    }
}
