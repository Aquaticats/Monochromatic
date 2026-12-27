//! What:
//! Takes the site and port of a CONNECT request apart strictly.
//! Why:
//! The request to the service is written anew from these parts,
//! never from what the program sent.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type SiteAtTheDoor = { host: string; port: number; bracketed: boolean };
//! ```

/// What:
/// The longest site name that the door accepts,
/// in bytes.
/// Why:
/// The standard for names allows 253 characters,
/// and a longer name is refused before it reaches a resolver or the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONGEST_SITE_NAME = 253;
/// ```
const LONGEST_SITE_NAME: usize = 253;

/// What:
/// A checked site and port from a CONNECT request.
/// Why:
/// Its parts are kept apart,
/// so the request to the service is written from them and never from what the program sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SiteAtTheDoor = { host: string; port: number; bracketed: boolean };
/// ```
#[derive(Debug, Eq, PartialEq)]
pub struct SiteAtTheDoor {
    /// The checked name or bracketed address.
    host: String,
    /// The checked port number.
    port: u16,
    /// Whether the host is an address in brackets.
    bracketed: bool,
}

/// What:
/// Writes the site and port anew for a request.
/// Why:
/// Nothing the program sent goes into the service request except these checked parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function authorityOf(site: SiteAtTheDoor): string;
/// ```
impl SiteAtTheDoor {
    /// What:
    /// The site and port in the form of an authority.
    /// Why:
    /// The service,
    /// the host header and the container helper all use it.
    pub fn authority(&self) -> String {
        if self.bracketed {
            return format!("[{}]:{}", self.host, self.port);
        }
        return format!("{}:{}", self.host, self.port);
    }

    /// What:
    /// The checked name or address without brackets.
    /// Why:
    /// Name lookup takes an address without brackets.
    pub fn host(&self) -> &str {
        return &self.host;
    }

    /// What:
    /// The checked port number.
    /// Why:
    /// A connection needs the port beside the name or address.
    pub fn port(&self) -> u16 {
        return self.port;
    }
}

/// What:
/// Takes the site apart strictly and writes it anew.
/// Why:
/// Only letters,
/// digits,
/// dots,
/// hyphens and underscores in a name,
/// or an address in brackets,
/// then one colon and a decimal port are accepted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseSite(target: string): SiteAtTheDoor;
/// ```
pub(super) fn parse_site(target: &str) -> Result<SiteAtTheDoor, String> {
    if let Some(rest) = target.strip_prefix('[') {
        let Some(end) = rest.find(']') else {
            return Err(format!("the CONNECT request does not close the address in {target}"));
        };
        let address: &str = &rest[..end];
        let after: &str = &rest[end + 1..];
        if address.is_empty()
            || address.len() > LONGEST_SITE_NAME
            || !address
                .bytes()
                .all(|one| return one.is_ascii_hexdigit() || one == b':' || one == b'.')
            || !address.contains(':')
        {
            return Err(format!(
                "the CONNECT request names no valid bracketed address: {target}"
            ));
        }
        let Some(port_text) = after.strip_prefix(':') else {
            return Err(format!(
                "the CONNECT request does not name a port for {target}"
            ));
        };
        let port: u16 = parse_port(port_text, target)?;
        return Ok(SiteAtTheDoor {
            host: address.to_owned(),
            port,
            bracketed: true,
        });
    }
    let mut parts = target.split(':');
    let Some(host) = parts.next() else {
        return Err(format!("the CONNECT request names no site: {target}"));
    };
    let Some(port_text) = parts.next() else {
        return Err(format!(
            "the CONNECT request does not name a port for {target}"
        ));
    };
    if parts.next().is_some() {
        return Err(format!(
            "the CONNECT request has more than one colon: {target}"
        ));
    }
    if host.is_empty()
        || host.len() > LONGEST_SITE_NAME
        || !host.bytes().all(|one| {
            return one.is_ascii_alphanumeric()
                || one == b'.'
                || one == b'-'
                || one == b'_';
        })
    {
        return Err(format!(
            "the CONNECT request names no valid site: {target}"
        ));
    }
    let port: u16 = parse_port(port_text, target)?;
    return Ok(SiteAtTheDoor {
        host: host.to_owned(),
        port,
        bracketed: false,
    });
}

/// What:
/// Reads a decimal port between 1 and 65535.
/// Why:
/// A port with another character or outside that range is no port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parsePort(text: string, target: string): number;
/// ```
fn parse_port(
    text: &str,
    target: &str,
) -> Result<u16, String> {
    if text.is_empty() || !text.bytes().all(|one| return one.is_ascii_digit()) {
        return Err(format!(
            "the CONNECT request does not name a decimal port for {target}"
        ));
    }
    let Ok(port) = text.parse::<u16>() else {
        return Err(format!(
            "the CONNECT request names a port outside 1 to 65535 for {target}"
        ));
    };
    if port == 0 {
        return Err(format!(
            "the CONNECT request names a port outside 1 to 65535 for {target}"
        ));
    }
    return Ok(port);
}
