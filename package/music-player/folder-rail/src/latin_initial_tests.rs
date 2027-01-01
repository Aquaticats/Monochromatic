//! Tests of the accented Latin initial folding rule.

/// Import everything from the parent module.
/// What:
///     `use super::*;` brings `folded_latin_initial` into the test scope.
/// Why:
///     the tests call the rule directly for the characters Android's old range covered and the ones beyond it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { foldedLatinInitial } from "./latin_initial";
/// ```
use super::*;

/// What:
///     `#[test]` marks the next function as a test case.
/// Why:
///     a plain letter and an accented one share their base,
///     while a character with no accented decomposition has none.
#[test]
fn folded_latin_initial_folds_accents_and_keeps_distinct_letters() {
    let cases: [(char, Option<char>); 16] = [
        ('A', Some('A')),
        ('z', Some('z')),
        ('É', Some('E')),
        ('é', Some('e')),
        ('Ö', Some('O')),
        ('Ǎ', Some('A')),
        ('İ', Some('I')),
        ('Ế', Some('E')),
        ('ệ', Some('e')),
        ('Ø', None),
        ('Æ', None),
        ('Œ', None),
        ('ß', None),
        ('Ǽ', None),
        ('K', None),
        ('Å', Some('A')),
    ];
    for (first, expected) in cases {
        assert_eq!(
            folded_latin_initial(first),
            expected,
            "folded Latin initial of U+{:04X}",
            u32::from(first)
        );
    }
}
