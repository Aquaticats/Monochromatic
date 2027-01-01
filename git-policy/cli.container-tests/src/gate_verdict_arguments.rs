//! Command-line splitting and whole-number reading for the gate verdict command.
//!
//! Options come before the positionals and are long form,
//! each takes exactly one value,
//! and an option a command does not know is refused instead of becoming a positional.

/// Import `BTreeMap` for ordered option values and repeat counts.
///
/// What:
///     `BTreeMap` is Rust's ordered map keyed by strings;
///     its `HashMap` sibling iterates in no stable order.
/// Why:
///     repeated flags are reported in the order the command lists its options,
///     and tests compare option values without relying on hash order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const values = new Map<string, string>();
/// ```
use std::collections::BTreeMap;

/// Import the refusal type the command reports for a bad command line.
///
/// What:
///     `NativeGateError` is this crate's refusal error.
/// Why:
///     every parse failure is a refusal a person can act on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;

/// One command line split into named values and positionals.
///
/// What:
///     `GateOptions` holds option values by flag and the remaining positional arguments.
///     Its siblings would be a tuple (would hide which map is which) or a borrowed struct (would need lifetimes).
/// Why:
///     the verdict command reads named options and two positionals from one parsed shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateOptions = { values: Map<string, string>; positionals: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateOptions {
    /// Option values by their flag,
    /// in insertion order.
    pub values: BTreeMap<String, String>,
    /// Arguments that are not option values.
    pub positionals: Vec<String>,
}

/// Local part of an option flag before any attached `=` value.
///
/// What:
///     `flag_of` takes one argument string and returns its flag-shaped prefix.
/// Why:
///     a repeat can be spelled `--marker a --marker=b` and still be one flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const separator = argument.indexOf('=');
/// return separator === -1 ? argument : argument.slice(0, separator);
/// ```
fn flag_of(argument: &str) -> &str {
    match argument.split_once('=') {
        Some((flag, _value)) => {
            return flag;
        }
        None => {
            return argument;
        }
    }
}

/// Every known flag the command line gives more than once.
///
/// What:
///     counts flags before `--` and returns the repeated ones in the order the caller listed its known options.
///     Its sibling a set would lose that order.
/// Why:
///     which of two values names the gate would otherwise be nobody's decision,
///     so the repetition is refused before the parse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repeatedFlags(argv, knownOptions) {
///   const flags = argv.slice(0, argv.indexOf('--') === -1 ? argv.length : argv.indexOf('--'))
///     .map((a) => a.split('=')[0]).filter((f) => knownOptions.includes(f));
///   return knownOptions.filter((f) => flags.filter((g) => g === f).length > 1);
/// }
/// ```
pub fn repeated_flags(
    argv: &[String],
    known_options: &[&str],
) -> Vec<String> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut after_separator: bool = false;
    for argument in argv {
        if after_separator {
            continue;
        }
        if argument == "--" {
            after_separator = true;
            continue;
        }
        let flag: &str = flag_of(argument);
        if !known_options.contains(&flag) {
            continue;
        }
        let count: usize = counts.get(flag).copied().unwrap_or(0) + 1;
        counts.insert(flag.to_string(), count);
    }
    let mut repeated: Vec<String> = Vec::new();
    for flag in known_options {
        let count: usize = counts.get(*flag).copied().unwrap_or(0);
        if count > 1 {
            repeated.push((*flag).to_string());
        }
    }
    return repeated;
}

/// Text that names the options a command accepts in a parse refusal.
///
/// What:
///     `every_option_text` joins the known option names or says "no options".
/// Why:
///     a person fixes a typo without opening a document when the refusal lists what the command does take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const every = knownOptions.length === 0 ? 'no options' : knownOptions.join(', ');
/// ```
fn every_option_text(known_options: &[&str]) -> String {
    if known_options.is_empty() {
        return String::from("no options");
    }
    return known_options.join(", ");
}

/// Build the refusal text for a Node-style `parseArgs` failure.
///
/// What:
///     prefixes the caught detail and appends the command's accepted options.
/// Why:
///     both unknown options and missing values share this suffix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${detail} This command takes ${every}, and everything after -- is a positional argument.`
/// ```
fn parse_options_refusal(
    detail: &str,
    known_options: &[&str],
) -> NativeGateError {
    return NativeGateError::new(format!(
        "{} This command takes {}, and everything after -- is a positional argument.",
        detail,
        every_option_text(known_options)
    ));
}

/// Build the Node `parseArgs` detail for an unknown option token.
///
/// What:
///     returns the sentence `parseArgs` throws for a token it does not know.
/// Why:
///     the refusal carries the same wording as the TypeScript command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `Unknown option '${token}'. To specify a positional argument starting with a '-', place it at the end of the command after '--', as in '-- "${token}"`
/// ```
fn unknown_option_detail(token: &str) -> String {
    return format!(
        "Unknown option '{}'. To specify a positional argument starting with a '-', place it at the end of the command after '--', as in '-- \"{}\"",
        token, token
    );
}

/// Build the Node `parseArgs` detail for one option whose value is missing.
///
/// What:
///     returns either the ambiguous-argument sentence or the missing value sentence.
/// Why:
///     the TypeScript command prints these exact sentences through `caughtValueText`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ambiguous
///   ? `Option '${flag}' argument is ambiguous.\nDid you forget to specify the option argument for '${flag}'?\nTo specify an option argument starting with a dash use '${flag}=-XYZ'.`
///   : `Option '${flag} <value>' argument missing`
/// ```
fn missing_option_value_detail(
    flag: &str,
    ambiguous: bool,
) -> String {
    if ambiguous {
        return format!(
            "Option '{}' argument is ambiguous.\nDid you forget to specify the option argument for '{}'?\nTo specify an option argument starting with a dash use '{}=-XYZ'.",
            flag, flag, flag
        );
    }
    return format!("Option '{} <value>' argument missing", flag);
}

/// Split a command line into named values and positionals.
///
/// What:
///     `parse_gate_options` checks repeats,
///     parses known long options with one value each,
///     stops options at `--`,
///     and returns the values and positionals.
/// Why:
///     the verdict command refuses a mistyped option rather than reading it as the log path or the deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gateOptions({ argv, knownOptions });
/// ```
pub fn parse_gate_options(
    argv: &[String],
    known_options: &[&str],
) -> Result<GateOptions, NativeGateError> {
    let repeated: Vec<String> = repeated_flags(argv, known_options);
    if !repeated.is_empty() {
        return Err(NativeGateError::new(format!(
            "{} is given twice, so which of the two values names the gate is unknown.",
            repeated.join(", ")
        )));
    }
    let mut values: BTreeMap<String, String> = BTreeMap::new();
    let mut positionals: Vec<String> = Vec::new();
    let mut after_separator: bool = false;
    let mut index: usize = 0;
    while index < argv.len() {
        let argument: &String = match argv.get(index) {
            Some(value) => value,
            None => {
                break;
            }
        };
        if after_separator {
            positionals.push(argument.clone());
            index += 1;
            continue;
        }
        if argument == "--" {
            after_separator = true;
            index += 1;
            continue;
        }
        if argument.starts_with("--") {
            let (flag, attached): (&str, Option<String>) = match argument.split_once('=') {
                Some((name, value)) => (name, Some(value.to_string())),
                None => (argument.as_str(), None),
            };
            if !known_options.contains(&flag) {
                let detail: String = unknown_option_detail(flag);
                return Err(parse_options_refusal(&detail, known_options));
            }
            let option_value: String = match attached {
                Some(value) => value,
                None => {
                    index += 1;
                    match argv.get(index) {
                        Some(next) => {
                            if next.starts_with('-') && next != "-" {
                                let detail: String = missing_option_value_detail(flag, true);
                                return Err(parse_options_refusal(&detail, known_options));
                            }
                            next.clone()
                        }
                        None => {
                            let detail: String = missing_option_value_detail(flag, false);
                            return Err(parse_options_refusal(&detail, known_options));
                        }
                    }
                }
            };
            values.insert(flag.to_string(), option_value);
            index += 1;
            continue;
        }
        if argument.starts_with('-') && argument != "-" {
            let detail: String = unknown_option_detail(argument);
            return Err(parse_options_refusal(&detail, known_options));
        }
        positionals.push(argument.clone());
        index += 1;
    }
    return Ok(GateOptions {
        values,
        positionals,
    });
}

/// Tells whether text is a whole number from zero.
///
/// What:
///     scans ASCII digits by index rather than a regular expression,
///     and refuses empty text.
/// Why:
///     the command line accepts only decimal digits for counts and deadlines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isWholeNumberText(text) {
///   if (text === '') return false;
///   for (const c of text) if (c < '0' || c > '9') return false;
///   return true;
/// }
/// ```
pub fn is_whole_number_text(text: &str) -> bool {
    if text.is_empty() {
        return false;
    }
    for character in text.chars() {
        if !character.is_ascii_digit() {
            return false;
        }
    }
    return true;
}

/// Read one whole number from a positional or option value.
///
/// What:
///     returns a `u64` when the text is decimal digits,
///     and a refusal naming the value otherwise.
/// Why:
///     counts and deadlines are non-negative whole numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wholeNumber({ text, name }) {
///   if (!isWholeNumberText(text)) throw new NativeGateError(`${name} "${text}" is not a whole number from zero.`);
///   return Number(text);
/// }
/// ```
pub fn whole_number(
    text: &str,
    name: &str,
) -> Result<u64, NativeGateError> {
    if !is_whole_number_text(text) {
        return Err(NativeGateError::new(format!(
            "{} \"{}\" is not a whole number from zero.",
            name, text
        )));
    }
    match text.parse::<u64>() {
        Ok(value) => {
            return Ok(value);
        }
        Err(_error) => {
            return Err(NativeGateError::new(format!(
                "{} \"{}\" is not a whole number from zero.",
                name, text
            )));
        }
    }
}

/// Read one text option or its fallback.
///
/// What:
///     looks up `name` in the parsed values and clones it,
///     or clones `fallback`.
/// Why:
///     the verdict command's marker has a default while an explicit one wins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// options.values.get(name) ?? fallback
/// ```
pub fn text_option(
    options: &GateOptions,
    name: &str,
    fallback: &str,
) -> String {
    match options.values.get(name) {
        Some(value) => {
            return value.clone();
        }
        None => {
            return fallback.to_string();
        }
    }
}

/// Read one whole-number option or its fallback.
///
/// What:
///     returns the fallback when absent and parses the given value when present.
/// Why:
///     polling interval and tail length have defaults but a bad given value is a refusal naming the option.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const given = options.values.get(name);
/// return given === undefined ? fallback : wholeNumber({ text: given, name });
/// ```
pub fn number_option(
    options: &GateOptions,
    name: &str,
    fallback: u64,
) -> Result<u64, NativeGateError> {
    let given: Option<&String> = options.values.get(name);
    match given {
        None => {
            return Ok(fallback);
        }
        Some(value) => {
            return whole_number(value, name);
        }
    }
}
