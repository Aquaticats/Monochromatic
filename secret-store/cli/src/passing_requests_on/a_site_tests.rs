//! What:
//! Reading the name of a site.
//! Why:
//! Two ways of writing the same site have to be the same,
//! and two sites never.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('a site', () => {});
//! ```

/// What:
/// A name with a port as it is written in an address.
/// Why:
/// The tests write it in different ways.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new URL(address).host`.
/// ```
use hyper::http::uri::Authority;

/// What:
/// The type under test.
/// Why:
/// Every test reads one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Site } from './a_site.ts';
/// ```
use super::Site;

/// What:
/// Reads a site.
/// Why:
/// It keeps the tests short.
fn read(written: &str) -> Site {
    return Site::from_authority(&Authority::try_from(written).expect("is a name"));
}

/// Capital letters and the usual port make no difference,
/// and every other port does.
#[test]
fn one_site_in_several_ways() {
    assert_eq!(read("API.GitHub.com"), read("api.github.com:443"));
    assert_ne!(read("api.github.com:8443"), read("api.github.com"));
    assert_ne!(read("api.github.com."), read("api.github.com"));
}

/// For an address the usual port is left out,
/// and the brackets around a number stay.
/// For a connection they go.
#[test]
fn a_site_is_written_again() {
    for (written, authority, name) in [
        ("a.example:443", "a.example", "a.example"),
        ("a.example:1", "a.example:1", "a.example"),
        ("[::1]:1", "[::1]:1", "::1"),
    ] {
        assert_eq!(read(written).as_authority(), authority);
        assert_eq!(read(written).name_without_brackets(), name);
    }
}
