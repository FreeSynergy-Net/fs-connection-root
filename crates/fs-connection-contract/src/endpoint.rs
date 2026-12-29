//! The address of an outside service.
//!
//! Pattern: Value Object - ONE parser, run once at the edge; what it accepts is the whole rule. The text is plain ASCII, the scheme is
//! `https`, the host is a name of lowercase ASCII labels (stored as written, so an international name must come as its ASCII form),
//! the port is optional. There is NO userinfo, no IP literal and no escape of `@` or `:` anywhere. The resolved address is judged by
//! the egress door, not here; this value only says what may be asked to be resolved.

use std::fmt;

/// The longest address in bytes.
pub const ENDPOINT_MAX: usize = 2048;

const HOST_MAX: usize = 253;
const LABEL_MAX: usize = 63;

/// Why a text is no endpoint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum EndpointProblem {
    /// Empty or longer than [`ENDPOINT_MAX`] bytes.
    Length,
    /// A control character, whitespace, a backslash or a byte outside ASCII.
    Character,
    /// A scheme other than `https`.
    Scheme,
    /// Userinfo (`@` before the path) or a percent-escaped `@` or `:`.
    Credentials,
    /// An empty host, an empty or too long label, a character outside `a-z 0-9 -`, an IP literal, a host of one label or a
    /// label that starts with `0x`.
    Host,
    /// A port that is not a number from 1 to 65535.
    Port,
    /// A fragment (`#...`): it is never sent, so an address of an account has none.
    Fragment,
}

/// Pattern: Value Object - a checked address of a service, without credentials.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct ServiceEndpoint {
    host: String,
    port: u16,
    path: String,
}

impl ServiceEndpoint {
    /// The endpoint `text`.
    ///
    /// # Errors
    /// The first rule the text breaks.
    pub fn parse(text: &str) -> Result<Self, EndpointProblem> {
        if text.is_empty() || text.len() > ENDPOINT_MAX {
            return Err(EndpointProblem::Length);
        }
        if text
            .bytes()
            .any(|b| !b.is_ascii() || b.is_ascii_control() || b == b' ' || b == b'\\')
        {
            return Err(EndpointProblem::Character);
        }
        if text.contains('#') {
            return Err(EndpointProblem::Fragment);
        }
        let lower = text.to_ascii_lowercase();
        if lower.contains("%40") || lower.contains("%3a") {
            return Err(EndpointProblem::Credentials);
        }
        let rest = lower
            .strip_prefix("https://")
            .ok_or(EndpointProblem::Scheme)?;
        let end = rest.find(['/', '?']).unwrap_or(rest.len());
        let (authority, tail) = rest.split_at(end);
        if authority.contains('@') {
            return Err(EndpointProblem::Credentials);
        }
        let (host, port_text) = match authority.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (authority, None),
        };
        check_host(host)?;
        let port = port_text.map_or(Ok(443), port_of)?;
        let path = text[text.len() - tail.len()..].to_owned();
        Ok(Self {
            host: host.to_owned(),
            port,
            path,
        })
    }

    /// The host, lowercase ASCII.
    #[must_use]
    pub fn host(&self) -> &str {
        &self.host
    }

    /// The port.
    #[must_use]
    pub fn port(&self) -> u16 {
        self.port
    }

    /// The path and the query as written (empty when none); a fragment is refused at parse.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }
}

fn port_of(text: &str) -> Result<u16, EndpointProblem> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(EndpointProblem::Port);
    }
    match text.parse::<u16>() {
        Ok(port) if port != 0 => Ok(port),
        _ => Err(EndpointProblem::Port),
    }
}

fn check_host(host: &str) -> Result<(), EndpointProblem> {
    if host.is_empty() || host.len() > HOST_MAX {
        return Err(EndpointProblem::Host);
    }
    let labels_ok = host.split('.').all(|label| {
        (1..=LABEL_MAX).contains(&label.len())
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    });
    // an all-numeric last label is an address in disguise (`1.2.3.4`, `0x7f.1`): refused, the door judges names only
    let numeric_tail = host
        .rsplit('.')
        .next()
        .is_some_and(|last| last.bytes().all(|b| b.is_ascii_digit()));
    // defence in depth (the door's judgement of the RESOLVED address is the real floor): a host of one label (`0x7f000001`,
    // `localhost`) or with a label that starts with `0x` is read as an address by some resolvers, so it is refused here
    let disguised = !host.contains('.') || host.split('.').any(|label| label.starts_with("0x"));
    if labels_ok && !numeric_tail && !disguised {
        Ok(())
    } else {
        Err(EndpointProblem::Host)
    }
}

impl fmt::Debug for ServiceEndpoint {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "ServiceEndpoint({}:{})", self.host, self.port)
    }
}
