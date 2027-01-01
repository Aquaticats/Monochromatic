//! What:
//! Finds patterns for sites that would also fit a stranger's site.
//! Why:
//! `[a-z]+[.]github[.]io` looks narrow,
//! but anyone can have a site under `github.io`,
//! and the secret would go there too.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // npm: tldts, and a parser for regexes such as regexpp
//! ```

/// What:
/// Import the parser behind the `regex` library.
/// `Hir` is a pattern taken apart into its meaning,
/// `Extractor` finds the fixed texts in it,
/// `ExtractKind` says whether to look at the start or the end,
/// and `Seq` is the list it finds.
/// Why:
/// The question is what every matching name has to end with,
/// and guessing that from the text of a pattern would miss cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RegExpParser } from '@eslint-community/regexpp';
/// ```
use regex_syntax::hir::{
    Hir,
    literal::{
        ExtractKind,
        Extractor,
        Seq,
    },
};

/// What:
/// Whether a pattern would also fit a site that belongs to someone else.
/// Why:
/// A pattern without a wildcard is always fine,
/// since the person wrote down each name.
/// With a wildcard,
/// the part behind it has to hold a whole name that somebody registered,
/// such as `example.com`.
/// If it is unclear what the names end with,
/// the answer is yes,
/// because that is the safe one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function strangersCouldMatch(pattern: Hir): boolean
/// ```
pub fn strangers_could_match(pattern: &Hir) -> bool {
    // What:
    // `extract` lists every text that a match can end with.
    // An entry is exact when it is the whole match,
    // and not exact when something else can stand before it.
    // Why:
    // For `[a-z]+[.]example[.]com` it finds `.example.com`, not exact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const endings: { text: string; exact: boolean }[] | undefined = extractEndings(pattern);
    // ```
    let endings: Seq = Extractor::new().kind(ExtractKind::Suffix).extract(pattern);
    let Some(literals) = endings.literals() else {
        return true;
    };
    for literal in literals {
        if literal.is_exact() {
            continue;
        }
        // Names of sites are plain text,
        // so an ending that is none cannot be judged.
        let Ok(ending) = std::str::from_utf8(literal.as_bytes()) else {
            return true;
        };
        if !holds_a_registered_name(ending) {
            return true;
        }
    }
    return false;
}

/// What:
/// Whether a fixed ending includes a whole registered name.
/// Only what stands behind the first dot counts.
/// Why:
/// In `hub.com` the wildcard can still change `hub` into `evilhub`.
/// In `.github.com` it cannot touch `github`.
/// `psl` holds the public list of endings under which anyone can register,
/// such as `com`,
/// `co.uk` and `github.io`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdsARegisteredName = (ending: string) => getDomain(ending.split('.').slice(1).join('.')) !== null;
/// ```
fn holds_a_registered_name(ending: &str) -> bool {
    let Some((_, behind_the_dot)) = ending.split_once('.') else {
        return false;
    };
    return psl::domain_str(&behind_the_dot.to_ascii_lowercase()).is_some();
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // sites_that_anyone_could_own.unit.test.ts
/// ```
#[cfg(test)]
#[path = "sites_that_anyone_could_own_tests.rs"]
mod tests;
