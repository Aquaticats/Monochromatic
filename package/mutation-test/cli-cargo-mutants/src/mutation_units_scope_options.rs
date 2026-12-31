//! What:
//!  Pure scope command-line parsers and coverage comparison for mutant listings.
//! Why:
//!  Scoped mutation tasks take `--shard` and `--re` out of their arguments,
//!  and coverage compares every scope's listing with the unscoped listing by name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { coverageSummary, takeMutantRegex, takeShard } from './scope-tools.ts';
//! ```

/// Import the ordered JSON tree used for evidence output.
use crate::campaign_record_json::{
    JsObject,
    JsValue,
};
/// Import the one-pass character-set check.
use crate::mutation_arguments_character_sets::uses_only;
/// Import the decimal digit set used by shard validation.
use crate::mutation_arguments_constants::DECIMAL_DIGITS;
/// Import the shared tooling error returned by option rejections.
use crate::mutation_arguments_error::CargoMutantsToolingError;
/// Import the shared `undefined` and JSON quoting text helpers.
use crate::mutation_arguments_json_text::optional_text;
/// Import the quoting of a string as `JSON.stringify` does it.
use monochromatic_javascript_text::javascript_json_string;
/// Import serialization for fixture comparisons.
use serde::Serialize;
/// Import the hash set used for name membership.
use std::collections::HashSet;

/// What:
///  Separator of the two numbers in a `--shard k/n` value.
/// Why:
///  The parser splits on this single character and requires exactly two parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shardSeparator = '/';
/// ```
const SHARD_SEPARATOR: char = '/';

/// What:
///  Characters a scope option's name may use after its leading `--`.
/// Why:
///  The name becomes an evidence file name inside the evidence directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const evidenceNameCharacters = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-';
/// ```
pub(crate) const EVIDENCE_NAME_CHARACTERS: &str =
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-";

/// What:
///  `ScopeListing` is one scope's option name and the cargo-mutants options selecting its mutants.
///  `String` and `Vec<String>` own both because the coverage check runs several awaited listings.
/// Why:
///  Callers pass one typed scope instead of a two-element untyped tuple.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScopeListing = readonly [string, readonly string[]];
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopeListing {
    /// Long scope option name such as `--core`.
    pub option: String,
    /// Cargo-mutants selection options for that scope.
    pub select: Vec<String>,
}

/// What:
///  `TakenOption` is the result of removing one option and its value from a command line.
///  `Option<String>` holds a missing value separately from an empty value,
///  and `Vec<String>` owns the remaining arguments.
/// Why:
///  `--shard` and `--re` share the same removal and duplicate rejection rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { value?: string; present: boolean; rest: string[] }
/// ```
struct TakenOption {
    /// Value after the option,
    /// if one stood there.
    value: Option<String>,
    /// Whether the option appeared at all.
    present: bool,
    /// Arguments without the option and its value.
    rest: Vec<String>,
}

/// What:
///  Remove one option and the word after it,
///  rejecting a second occurrence.
/// Why:
///  Leaving a second value in the rest would forward it as an unrelated argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// takeOption(options, flag)
/// ```
fn take_option(
    options: &[String],
    flag: &str,
) -> Result<TakenOption, CargoMutantsToolingError> {
    // What: Find the first position where the option stands.
    // Why: Only the first occurrence's value is removed.
    let found: Option<usize> = options.iter().position(|item| return item == flag);
    // What: Match the absence of the option.
    // Why: Callers leave the argument list untouched when it is absent.
    let position: usize = match found {
        Some(index) => index,
        None => {
            return Ok(TakenOption {
                value: None,
                present: false,
                rest: options.to_vec(),
            });
        }
    };
    // What: Search after the option's value for another occurrence.
    // Why: Even an occurrence with no value is a repeated flag.
    let mut scan_index: usize = position + 2;
    while scan_index < options.len() {
        if options[scan_index] == flag {
            return Err(CargoMutantsToolingError::new(format!(
                "{flag} is given more than once; pass it once."
            )));
        }
        scan_index += 1;
    }
    // What: Read the word after the option as its optional value.
    // Why: A trailing option has no value and is represented as None.
    let value: Option<String> = options.get(position + 1).cloned();
    // What: Copy the other arguments except the option and its value.
    // Why: The caller parses only the arguments that remain.
    let mut rest: Vec<String> = Vec::<String>::new();
    for (index, item) in options.iter().enumerate() {
        if index != position && index != position + 1 {
            rest.push(item.clone());
        }
    }
    return Ok(TakenOption {
        value,
        present: true,
        rest,
    });
}

/// What:
///  `ShardSelection` is the parsed `--shard` value and the remaining arguments.
///  `Option<String>` keeps absence distinct from an empty value,
///  and `Vec<String>` owns the rest of the command line.
/// Why:
///  Callers forward the remaining arguments and use the shard number unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { shard?: string; rest: string[] }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ShardSelection {
    /// The original `k/n` text when the option was present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shard: Option<String>,
    /// Arguments without the option and its value.
    pub rest: Vec<String>,
}

/// What:
///  Take `--shard <k>/<n>` out of a command line.
/// Why:
///  A shard value must use two decimal numbers with k from zero to n minus one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const taken = takeOption({ options, flag: '--shard' });
/// if (!taken.present) return { rest: taken.rest };
/// // reject unless value is k/n with 0 <= k < n
/// ```
pub fn take_shard(options: &[String]) -> Result<ShardSelection, CargoMutantsToolingError> {
    // What: Remove the option and its optional value.
    // Why: Absence leaves the arguments alone.
    let taken = take_option(options, "--shard")?;
    // What: Keep the argument list unchanged when the option is absent.
    // Why: The function returns only a rest list in that case.
    if !taken.present {
        return Ok(ShardSelection {
            shard: None,
            rest: taken.rest,
        });
    }
    // What: Render an absent value as the text `undefined`.
    // Why: The captured rejection message names an absent value that way.
    let shown: &str = optional_text(taken.value.as_deref());
    // What: Use empty text for parsing when the value is absent.
    // Why: An absent value fails the two-part grammar and reports `undefined`.
    let raw: &str = taken.value.as_deref().unwrap_or_default();
    // What: Split the value on the shard separator.
    // Why: Only exactly two non-empty decimal parts form a valid shard.
    let parts: Vec<&str> = raw.split(SHARD_SEPARATOR).collect();
    // What: Check the two-part shape and decimal-only digits.
    // Why: A dash, blank or extra separator is rejected before number parsing.
    let well_formed: bool = parts.len() == 2
        && parts
            .iter()
            .all(|part| return uses_only(part, DECIMAL_DIGITS));
    // What: Compare the two numbers when the shape was valid.
    // Why: k must be strictly smaller than n.
    let ordered: bool = if well_formed {
        match (parts[0].parse::<f64>(), parts[1].parse::<f64>()) {
            (Ok(left), Ok(right)) => left < right,
            _ => false,
        }
    } else {
        false
    };
    // What: Reject a malformed or out-of-range shard naming the value.
    // Why: The captured message quotes the original value or `undefined`.
    if !well_formed || !ordered {
        return Err(CargoMutantsToolingError::new(format!(
            "--shard needs k/n with k from 0 to n - 1, not {shown}."
        )));
    }
    // What: Return the original shard text and remaining arguments.
    // Why: Leading zeros stay in the forwarded value as TypeScript kept them.
    return Ok(ShardSelection {
        shard: Some(String::from(raw)),
        rest: taken.rest,
    });
}

/// What:
///  `MutantRegexSelection` is the parsed `--re` pattern and remaining arguments.
///  `Option<String>` keeps absence distinct from an empty pattern.
/// Why:
///  Callers pass the pattern to the campaign and keep parsing the remaining arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { examine?: string; rest: string[] }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MutantRegexSelection {
    /// Mutant-name regular expression when the option was present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub examine: Option<String>,
    /// Arguments without the option and its value.
    pub rest: Vec<String>,
}

/// What:
///  Take `--re <regex>` out of a command line.
/// Why:
///  An empty or missing pattern cannot select any mutant and must fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const taken = takeOption({ options, flag: '--re' });
/// if (!taken.present) return { rest: taken.rest };
/// if (taken.value === undefined || taken.value.length === 0) throw new CargoMutantsToolingError('--re needs a mutant-name regex.');
/// return { examine: taken.value, rest: taken.rest };
/// ```
pub fn take_mutant_regex(
    options: &[String]
) -> Result<MutantRegexSelection, CargoMutantsToolingError> {
    // What: Remove the pattern option and its optional value.
    // Why: Duplicate detection and rest copying match the shard parser.
    let taken = take_option(options, "--re")?;
    // What: Keep the arguments unchanged when the option is absent.
    // Why: No pattern is acceptable and simply leaves the rest intact.
    if !taken.present {
        return Ok(MutantRegexSelection {
            examine: None,
            rest: taken.rest,
        });
    }
    // What: Read the pattern text when present.
    // Why: Both an absent value and an empty value are refused.
    let pattern: &str = match taken.value.as_deref() {
        Some(text) if !text.is_empty() => text,
        _ => {
            return Err(CargoMutantsToolingError::new(
                "--re needs a mutant-name regex.",
            ));
        }
    };
    // What: Return the owned pattern and remaining arguments.
    // Why: The caller forwards the exact pattern text.
    return Ok(MutantRegexSelection {
        examine: Some(String::from(pattern)),
        rest: taken.rest,
    });
}

/// What:
///  `CoverageSummary` counts an unscoped listing beside every scope listing
///  and names the differences.
///  `per_scope` keeps an ordered list of option and count pairs because the evidence JSON preserves scope order,
///  while `Vec<String>` keeps name order in `outside` and `unknown`.
/// Why:
///  Any missing,
///  extra or repeated unscoped mutant means the scopes do not hold exactly the product's mutants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CoverageSummary = {
///   unscoped: number; unscopedDistinct: number; union: number;
///   perScope: Record<string, number>; outside: string[]; unknown: string[];
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverageSummary {
    /// Number of lines in the unscoped listing,
    /// including repeats.
    pub unscoped: usize,
    /// Number of distinct names in the unscoped listing.
    pub unscoped_distinct: usize,
    /// Number of distinct names some scope lists.
    pub union: usize,
    /// Count per scope option,
    /// in first option order.
    pub per_scope: Vec<(String, usize)>,
    /// Unscoped names no scope lists,
    /// in unscoped order and with repeats.
    pub outside: Vec<String>,
    /// Names some scope lists that the unscoped listing lacks,
    /// in first scope order.
    pub unknown: Vec<String>,
}

/// What:
///  Compare the union of scope listings with the unscoped listing name by name.
/// Why:
///  A name outside every scope is never tried,
///  and a name only a scope lists would be tried without an unscoped count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// coverageSummary({ all, listings })
/// ```
pub fn coverage_summary(
    all: &[String],
    listings: &[(String, Vec<String>)],
) -> CoverageSummary {
    // What: Remember every unscoped name in a membership set.
    // Why: unknown names are those a scope lists that this set lacks.
    let mut unscoped_set: HashSet<String> = HashSet::<String>::new();
    for name in all {
        unscoped_set.insert(name.clone());
    }
    // What: Build the union in first-seen order beside its membership set.
    // Why: Set order in TypeScript preserves first insertion for the unknown list.
    let mut union_names: Vec<String> = Vec::<String>::new();
    let mut union_set: HashSet<String> = HashSet::<String>::new();
    for (_, listed) in listings {
        for name in listed {
            if union_set.insert(name.clone()) {
                union_names.push(name.clone());
            }
        }
    }
    // What: Count each scope option,
    //  replacing an earlier value in its first position when an option repeats.
    // Why: Object.fromEntries keeps the first key position and the last value.
    let mut per_scope: Vec<(String, usize)> = Vec::<(String, usize)>::new();
    for (option, listed) in listings {
        let mut found_index: Option<usize> = None;
        for (index, (existing, _)) in per_scope.iter().enumerate() {
            if existing == option {
                found_index = Some(index);
            }
        }
        match found_index {
            Some(index) => {
                per_scope[index].1 = listed.len();
            }
            None => {
                per_scope.push((option.clone(), listed.len()));
            }
        }
    }
    // What: Collect unscoped names absent from every scope in unscoped order.
    // Why: Repeated outside names stay because the TypeScript filter kept them.
    let mut outside: Vec<String> = Vec::<String>::new();
    for name in all {
        if !union_set.contains(name) {
            outside.push(name.clone());
        }
    }
    // What: Collect scope-only names in union order.
    // Why: The unknown list follows the first-seen scope order.
    let mut unknown: Vec<String> = Vec::<String>::new();
    for name in &union_names {
        if !unscoped_set.contains(name) {
            unknown.push(name.clone());
        }
    }
    // What: Return the typed summary record.
    // Why: The coverage check writes and prints this exact record.
    return CoverageSummary {
        unscoped: all.len(),
        unscoped_distinct: unscoped_set.len(),
        union: union_names.len(),
        per_scope,
        outside,
        unknown,
    };
}

/// What:
///  Convert a coverage summary into the ordered JSON value used for evidence output.
/// Why:
///  The summary JSON must keep the exact member names and scope order TypeScript printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { unscoped, unscopedDistinct, union, perScope, outside, unknown }
/// ```
pub fn coverage_summary_js_value(summary: &CoverageSummary) -> JsValue {
    // What: Build the top-level ordered object.
    // Why: Evidence bytes keep the TypeScript member order.
    let mut object: JsObject = JsObject::new();
    // What: Insert the three counts as whole JSON numbers.
    // Why: They print without a decimal point.
    object.set(
        String::from("unscoped"),
        JsValue::number_from_integer(summary.unscoped as i64),
    );
    object.set(
        String::from("unscopedDistinct"),
        JsValue::number_from_integer(summary.unscoped_distinct as i64),
    );
    object.set(
        String::from("union"),
        JsValue::number_from_integer(summary.union as i64),
    );
    // What: Build the per-scope count object in first-option order.
    // Why: The evidence JSON nested object preserves scope order.
    let mut per_scope_object: JsObject = JsObject::new();
    for (option, count) in &summary.per_scope {
        per_scope_object.set(option.clone(), JsValue::number_from_integer(*count as i64));
    }
    object.set(String::from("perScope"), JsValue::object(per_scope_object));
    // What: Insert the outside and unknown name lists.
    // Why: Both arrays keep their captured order.
    object.set(
        String::from("outside"),
        JsValue::strings(summary.outside.as_slice()),
    );
    object.set(
        String::from("unknown"),
        JsValue::strings(summary.unknown.as_slice()),
    );
    // What: Wrap the object as a JSON value.
    // Why: The evidence writer takes one JsValue.
    return JsValue::object(object);
}

/// What:
///  Quote one rejected scope option the way the error message does.
/// Why:
///  The scope-name rejection prints `JSON.stringify(option)` around the value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(option)
/// ```
pub fn quoted_scope_option(option: &str) -> String {
    // What: Reuse the shared JavaScript string literal renderer.
    // Why: Quotes and control characters match the captured message.
    return javascript_json_string(option);
}
