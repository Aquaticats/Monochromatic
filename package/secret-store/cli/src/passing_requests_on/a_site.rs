//! What:
//! The site that a connection was opened for.
//! Why:
//! It is compared with what every request on that connection names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Site = { name: string; port: number };
//! ```

/// What:
/// A name with a port as it is written in an address.
/// Why:
/// Programs write it in different ways.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new URL(address).host`.
/// ```
use hyper::http::uri::Authority;

/// What:
/// The port of secure connections when none is written.
/// Why:
/// It is the number that the standard for `https` sets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const USUAL_PORT = 443;
/// ```
pub const USUAL_PORT: u16 = 443;

/// What:
/// The site that a connection was opened for.
/// Why:
/// The program named it before it could send anything else,
/// and its certificate was made for this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Site = { name: string; port: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Site {
    /// Its name in small letters.
    pub name: String,
    /// Its port.
    pub port: u16,
}

/// What:
/// Reading and writing the name of a site.
/// Why:
/// Programs write it in different ways.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const Site = { fromAuthority, asAuthority };
/// ```
impl Site {
    /// What:
    /// Reads what a program wrote,
    /// such as `api.github.com:443` or `API.github.com`.
    /// Why:
    /// All ways of writing it have to be compared as one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function fromAuthority(written: Authority): Site
    /// ```
    pub fn from_authority(written: &Authority) -> Site {
        return Site {
            name: written.host().to_ascii_lowercase(),
            port: written.port_u16().unwrap_or(USUAL_PORT),
        };
    }

    /// What:
    /// Writes it for the address of a request.
    /// Why:
    /// The usual port is left out,
    /// as browsers do,
    /// because some sites refuse the longer form.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// asAuthority(): string
    /// ```
    pub fn as_authority(&self) -> String {
        if self.port == USUAL_PORT {
            return self.name.clone();
        }
        return format!("{}:{}", self.name, self.port);
    }

    /// What:
    /// The name without the brackets that some numbers have in an address,
    /// as in `[::1]`.
    /// Why:
    /// Certificates and connections are made with the number alone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nameWithoutBrackets() { return this.name.replace(/^\\[|\\]$/g, ''); }
    /// ```
    pub fn name_without_brackets(&self) -> &str {
        return self.name.trim_matches(['[', ']']);
    }
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a_site.unit.test.ts
/// ```
#[cfg(test)]
#[path = "a_site_tests.rs"]
mod tests;
