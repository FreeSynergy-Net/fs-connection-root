//! The checked names of the contract.
//!
//! Pattern: Value Object - parsed once at the edge (parse, don't validate), then an object. A name is 1 to [`NAME_MAX`] bytes of
//! lowercase ASCII letters, digits and `-`, and starts with a letter or a digit.

use std::fmt;

/// The longest name in bytes.
pub const NAME_MAX: usize = 64;

/// Why a text is no name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum NameProblem {
    /// Empty or longer than [`NAME_MAX`] bytes.
    Length,
    /// A character other than a lowercase ASCII letter, a digit or `-`, or a `-` first.
    Character,
}

fn check(text: &str) -> Result<(), NameProblem> {
    if text.is_empty() || text.len() > NAME_MAX {
        return Err(NameProblem::Length);
    }
    let plain = text
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !text.starts_with('-');
    if plain {
        Ok(())
    } else {
        Err(NameProblem::Character)
    }
}

macro_rules! plain_name {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, PartialEq, Eq, Hash)]
        pub struct $name(String);

        impl $name {
            /// The name `text`.
            ///
            /// # Errors
            /// The text is empty, too long or holds a character outside the rule.
            pub fn parse(text: &str) -> Result<Self, NameProblem> {
                check(text).map(|()| Self(text.to_owned()))
            }

            /// The text.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }
    };
}

plain_name! {
    /// Pattern: Value Object - the kind of a service (`mail`, `matrix`, `telegram`).
    ServiceKind
}
plain_name! {
    /// Pattern: Value Object - how an account is used (`bot`, `user`, `setup`, `public`); what a way means is data of the kind.
    WayName
}
plain_name! {
    /// Pattern: Value Object - the id of one account of ours at an outside service. The door finds the stored record by it.
    AccountId
}
plain_name! {
    /// Pattern: Value Object - a REFERENCE to a vault entry, never the secret. It never leaves the module that holds the account
    /// (not in a feed, an export or a tool answer) and is never printed: its `Debug` hides it.
    LeaseRef
}

impl fmt::Debug for ServiceKind {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "ServiceKind({})", self.0)
    }
}
impl fmt::Debug for WayName {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "WayName({})", self.0)
    }
}
impl fmt::Debug for AccountId {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "AccountId({})", self.0)
    }
}
impl fmt::Debug for LeaseRef {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("LeaseRef(hidden)")
    }
}
