//! What:
//! Which patterns for sites could also fit a stranger's site.
//! Why:
//! A pattern that slips through here can send a real secret to anyone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('sites that anyone could own', () => {});
//! ```

/// What:
/// The function under test.
/// Why:
/// Each test asks it about several patterns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { strangersCouldMatch } from './sites_that_anyone_could_own.ts';
/// ```
use super::strangers_could_match;

/// What:
/// Reads a pattern and asks the function about it.
/// Why:
/// The tests can then list plain texts.
fn is_risky(pattern: &str) -> bool {
    return strangers_could_match(&regex_syntax::parse(pattern).expect("this is a regex"));
}

/// Names without a wildcard are the choice of the person,
/// also several of them,
/// a name without a dot and an address made of numbers.
#[test]
fn written_out_names_are_fine() {
    for pattern in [
        "api[.]github[.]com",
        "api\\.github\\.com",
        "(?:api|uploads)[.]github[.]com",
        "localhost",
        "127[.]0[.]0[.]1",
        "nas[1-3][.]lan",
    ] {
        assert!(!is_risky(pattern), "{pattern}");
    }
}

/// A wildcard is fine in front of a whole registered name.
#[test]
fn a_wildcard_before_a_registered_name_is_fine() {
    for pattern in [
        "[^.]+[.]github[.]com",
        "[a-z0-9-]+[.]s3[.]example[.]co[.]uk",
        "(?:[^.]+[.])?example[.]com",
        "[^.]+[.]someone[.]github[.]io",
    ] {
        assert!(!is_risky(pattern), "{pattern}");
    }
}

/// A wildcard that touches the registered name is refused.
/// That includes endings such as `github.io`,
/// under which anyone can have a site,
/// and an open end.
#[test]
fn a_wildcard_that_a_stranger_could_fill_is_refused() {
    for pattern in [
        "[^.]+",
        "[^.]+[.]com",
        "[^.]+[.]co[.]uk",
        "[^.]+[.]github[.]io",
        "[a-z]*hub[.]com",
        "(?:[^.]+[.])?com",
        "github[.][a-z]+",
        "api[.]github[.]com[^/]*",
        "api[.]github[.]com|[^.]+[.]net",
    ] {
        assert!(is_risky(pattern), "{pattern}");
    }
}
