//! What:
//!  The thresholds and grammar hooks the name policy reads,
//!  one constant each,
//!  and every name here is the name the oxlint rule `no-low-information-symbol-description` gives it.
//! Why:
//!  The owner's answer of 2026-12-04 says the policy follows the lint rule's thresholds
//!  (three words,
//!  three distinct words,
//!  a namespace tail of three words),
//!  each stated beside the rule it comes from.
//!  A number written in two places drifts from the rule it follows.
//! Gotcha:
//!  These are copies of another package's constants:
//!  `package/oxlint-plugin/no-restricted-syntax/src/rule/no-low-information-symbol-description/constants.ts`
//!  holds the original,
//!  and `name_description_agreement_tests.rs` fails on a number here that the rule no longer uses,
//!  because it feeds both classifiers the same names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const MIN_WORD_COUNT = 3;
//! export const MIN_NAMESPACED_TAIL_WORD_COUNT = 3;
//! ```

/// What:
///  `pub(crate) const MIN_WORD_COUNT: usize = 3` is the fewest words a name may hold.
///  `usize` is the count type every list length in Rust uses;
///  the siblings a reader might expect are `u32` and `u64` and `i64`.
///  The rule's own constant of this name holds the same number.
/// Why:
///  `usize` is what `Vec::len()` answers,
///  so the comparison needs no conversion,
///  and a count is never negative.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MIN_WORD_COUNT = 3;
/// ```
pub(crate) const MIN_WORD_COUNT: usize = 3;

/// What:
///  `pub(crate) const MIN_DISTINCT_WORD_COUNT: usize = 3` is the fewest different words a name may hold.
/// Why:
///  A name padded with the same word twice says no more than one word does,
///  which is the rule's own reason for its constant of this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MIN_DISTINCT_WORD_COUNT = 3;
/// ```
pub(crate) const MIN_DISTINCT_WORD_COUNT: usize = 3;

/// What:
///  `pub(crate) const MIN_NAMESPACED_TAIL_WORD_COUNT: usize = 3` is the fewest words a name may hold
///  after its namespace prefix (`feat/` in `feat/parse-the-config-file`).
/// Why:
///  A namespace such as `feat/` says what kind of work the name is about and nothing about the work,
///  so the rule of this constant's name refuses a tail too short to say it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MIN_NAMESPACED_TAIL_WORD_COUNT = 3;
/// ```
pub(crate) const MIN_NAMESPACED_TAIL_WORD_COUNT: usize = 3;

/// What:
///  `pub(crate) const SHORT_PHRASE_WORD_COUNT: usize = 3` is the word count at which one more check applies:
///  a three-word name must carry a specificity marker or end in a verb.
/// Why:
///  Three words are enough to read as a sentence ("land/nws issues" does not),
///  so the rule asks the phrase to end like an event (`-ed`,
///  `-ing`) or to hold a number,
///  dot,
///  underscore,
///  uppercase letter or consonant-dense token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHORT_PHRASE_WORD_COUNT = 3;
/// ```
pub(crate) const SHORT_PHRASE_WORD_COUNT: usize = 3;

/// What:
///  `pub(crate) const MIN_NO_VOWEL_WORD_LENGTH: usize = 4` is the length at which a word with no vowel
///  counts as a technical token such as `jsonl` or `mkdirp`.
/// Why:
///  Such a word is a specificity marker:
///  it is a name a reader cannot confuse with prose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MIN_NO_VOWEL_WORD_LENGTH = 4;
/// ```
pub(crate) const MIN_NO_VOWEL_WORD_LENGTH: usize = 4;

/// What:
///  `pub(crate) const NEGATION_PREFIX_NO: &str = "no"` is the word `no`,
///  which a non-namespaced name may not open with unless it carries a specificity marker.
///  `&str` is borrowed text here baked into the program;
///  its sibling `String` would be an owned copy that no caller needs.
/// Why:
///  `no refs` names an absence and nothing about what is absent,
///  which is the rule's own message for this branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEGATION_PREFIX_NO = 'no';
/// ```
pub(crate) const NEGATION_PREFIX_NO: &str = "no";

/// What:
///  `pub(crate) const NEGATION_PREFIX_NOT: &str = "not"` is the word `not`,
///  gated exactly as `no` is.
/// Why:
///  `not found` names a state and nothing about what was not found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEGATION_PREFIX_NOT = 'not';
/// ```
pub(crate) const NEGATION_PREFIX_NOT: &str = "not";

/// What:
///  `pub(crate) const PAST_TENSE_SUFFIX: &str = "ed"` is the ending that lets a three-word name read as an
///  event such as `token expired`.
/// Why:
///  An event is a fact about what happened,
///  which is the most a three-word name can carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PAST_TENSE_SUFFIX = 'ed';
/// ```
pub(crate) const PAST_TENSE_SUFFIX: &str = "ed";

/// What:
///  `pub(crate) const CONTINUOUS_SUFFIX: &str = "ing"` is the ending that lets a three-word name read as an
///  event still happening,
///  such as `request pending`.
/// Why:
///  It is the second event ending the rule accepts,
///  beside `ed`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONTINUOUS_SUFFIX = 'ing';
/// ```
pub(crate) const CONTINUOUS_SUFFIX: &str = "ing";

/// What:
///  `pub(crate) const SPECIFICITY_MARKER_DOT: char = '.'` is a character that makes a name specific:
///  a file name (`log.jsonl`) or a version (`0.1.14`).
///  `char` is one Unicode scalar value;
///  the sibling a reader might expect is `u8`,
///  which holds one byte and no character above U+00FF.
/// Why:
///  The branch test reads the name's characters,
///  not its bytes,
///  so one type reaches every character a name may hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPECIFICITY_MARKER_DOT = '.';
/// ```
pub(crate) const SPECIFICITY_MARKER_DOT: char = '.';

/// What:
///  `pub(crate) const SPECIFICITY_MARKER_UNDERSCORE: char = '_'` is the second such character,
///  as in `NO_REFS`.
/// Why:
///  An underscore separates words of an identifier,
///  which no prose sentence holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPECIFICITY_MARKER_UNDERSCORE = '_';
/// ```
pub(crate) const SPECIFICITY_MARKER_UNDERSCORE: char = '_';

/// What:
///  `pub(crate) const NAMESPACE_DELIMITERS: &[&str] = &["/", ":"]` are the characters that make the text
///  before them a namespace prefix,
///  tried in this order.
///  `&[&str]` is a borrowed,
///  read-only list of borrowed text;
///  the sibling `Vec<String>` would own copies nothing needs.
/// Why:
///  A branch name separates its kind from its subject with `/` (`feat/ccc-push`),
///  and other tools use `:` (`penpot:skip`),
///  so the slash is read first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAMESPACE_DELIMITERS = ['/', ':'] as const;
/// ```
pub(crate) const NAMESPACE_DELIMITERS: &[&str] = &["/", ":"];

/// What:
///  `pub(crate) const VOWEL_CHARACTERS: &[char] = &['a', 'e', 'i', 'o', 'u']` are the letters whose absence
///  makes a long word a consonant-dense token.
/// Why:
///  `y` is left out because it is a vowel in `rhythm` and a consonant in `yes`,
///  and the rule of this constant's name leaves it out for the same reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VOWEL_CHARACTERS = ['a', 'e', 'i', 'o', 'u'] as const;
/// ```
pub(crate) const VOWEL_CHARACTERS: &[char] = &['a', 'e', 'i', 'o', 'u'];
