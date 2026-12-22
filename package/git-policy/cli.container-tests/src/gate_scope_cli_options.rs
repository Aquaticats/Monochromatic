//! Shared option refusals for the gate launch command lines parsed with clap.
//!
//! What:
//!  Turns clap's unknown-option and missing-value errors into the captured gate refusal sentences
//!  and checks repeated flags before the parse.
//! Why:
//!  Launch and main tip share one option table and one refusal wording.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gateOptions({ argv, knownOptions });
//! ```

/// Import clap's error context and kind types.
///
/// What:
///     `ContextKind` selects the clap context to read,
///     `ContextValue` holds the context text,
///     and `ErrorKind` classifies the parse failure.
/// Why:
///     the port formats the captured TypeScript diagnostics from clap's own error record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // parseArgs throws ERR_PARSE_ARGS_UNKNOWN_OPTION or ERR_PARSE_ARGS_INVALID_OPTION_VALUE.
/// ```
use clap::error::{
    ContextKind,
    ContextValue,
    ErrorKind,
};
/// Import the gate refusal type.
///
/// What:
///     `NativeGateError` is the gate commands' person-actionable refusal.
/// Why:
///     a rejected option is one sentence a person can act on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;
/// Import the existing repeated-flag check.
///
/// What:
///     `repeated_flags` returns known flags given more than once before `--` in the caller's option order.
/// Why:
///     both gate commands refuse a repeated option before clap keeps only one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { repeatedFlags } from './native-gate-arguments.ts';
/// ```
use crate::gate_verdict_arguments::repeated_flags;

/// Join the accepted options for a parse refusal.
///
/// What:
///     returns `no options` for an empty list or the flags joined by comma and space.
/// Why:
///     a person fixes a typo without a document when the refusal lists the accepted flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const every = knownOptions.length === 0 ? 'no options' : knownOptions.join(', ');
/// ```
pub fn every_option_text(known_options: &[&str]) -> String {
    if known_options.is_empty() {
        return String::from("no options");
    }
    return known_options.join(", ");
}

/// Build the Node parseArgs detail for an unknown option.
///
/// What:
///     formats the Node sentence naming the unknown token and the `--` placement hint.
/// Why:
///     the captured refusal keeps the Node wording before the accepted options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `Unknown option '${token}'. To specify a positional argument starting with a '-', place it at the end of the command after '--', as in '-- "${token}"`
/// ```
pub fn unknown_option_detail(token: &str) -> String {
    return format!(
        "Unknown option '{token}'. To specify a positional argument starting with a '-', place it at the end of the command after '--', as in '-- \"{token}\""
    );
}

/// Build the Node parseArgs detail for a missing option value.
///
/// What:
///     formats the ambiguous-argument or missing-value sentence.
/// Why:
///     the captured refusal keeps the Node wording before the accepted options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ambiguous
///   ? `Option '${flag}' argument is ambiguous.\nDid you forget to specify the option argument for '${flag}'?\nTo specify an option argument starting with a dash use '${flag}=-XYZ'.`
///   : `Option '${flag} <value>' argument missing`
/// ```
pub fn missing_option_value_detail(
    flag: &str,
    ambiguous: bool,
) -> String {
    if ambiguous {
        return format!(
            "Option '{flag}' argument is ambiguous.\nDid you forget to specify the option argument for '{flag}'?\nTo specify an option argument starting with a dash use '{flag}=-XYZ'."
        );
    }
    return format!("Option '{flag} <value>' argument missing");
}

/// Append the accepted option list to one parse detail.
///
/// What:
///     returns the detail followed by the shared option sentence.
/// Why:
///     Node's parseArgs message and the package's suffix form one refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${detail} This command takes ${every}, and everything after -- is a positional argument.`
/// ```
pub fn parse_options_refusal(
    detail: &str,
    known_options: &[&str],
) -> NativeGateError {
    return NativeGateError::new(format!(
        "{detail} This command takes {}, and everything after -- is a positional argument.",
        every_option_text(known_options)
    ));
}

/// Read one context string clap attached to an error.
///
/// What:
///     extracts a string or joined strings context value.
/// Why:
///     clap records the invalid argument text in its error context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.argumentName
/// ```
fn context_text(
    error: &clap::Error,
    kind: ContextKind,
) -> Option<String> {
    return match error.get(kind) {
        Some(ContextValue::String(text)) => Some(text.clone()),
        Some(ContextValue::Strings(texts)) => Some(texts.join(", ")),
        _ => None,
    };
}

/// Read the bare option or word clap named as invalid.
///
/// What:
///     takes the first token of the invalid-argument context and drops any `=value` suffix.
/// Why:
///     the captured sentence names the option without the attached value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// invalidArg.split(' ')[0].split('=')[0]
/// ```
pub fn invalid_argument_name(error: &clap::Error) -> Option<String> {
    let text: String = context_text(error, ContextKind::InvalidArg)?;
    let first: &str = text.split_whitespace().next()?;
    let bare: &str = first.split('=').next().unwrap_or(first);
    return Some(bare.to_owned());
}

/// Refuse a repeated known option before clap parses the line.
///
/// What:
///     returns one refusal naming every repeated flag,
///     or none when every known flag occurs once.
/// Why:
///     which of two values names the gate would otherwise be nobody's decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (repeated.length > 0) throw new NativeGateError(`${repeated.join(', ')} is given twice, so which of the two values names the gate is unknown.`);
/// ```
pub fn repeated_option_refusal(
    argv: &[String],
    known_options: &[&str],
) -> Option<NativeGateError> {
    let repeated: Vec<String> = repeated_flags(argv, known_options);
    if repeated.is_empty() {
        return None;
    }
    return Some(NativeGateError::new(format!(
        "{} is given twice, so which of the two values names the gate is unknown.",
        repeated.join(", ")
    )));
}

/// Turn one clap parse error into the captured gate refusal.
///
/// What:
///     maps unknown options and missing values to the exact TypeScript sentences
///     and renders other clap errors as their own trimmed text.
/// Why:
///     the Rust commands keep the existing user-facing command-line contract.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// catch (error) { throw new NativeGateError(`${caughtValueText(error)} This command takes ...`); }
/// ```
pub fn clap_refusal(
    error: &clap::Error,
    known_options: &[&str],
) -> NativeGateError {
    let named: Option<String> = invalid_argument_name(error);
    let rendered: String = error.to_string();
    match error.kind() {
        ErrorKind::UnknownArgument => {
            if let Some(name) = named.as_deref()
                && name.starts_with('-')
            {
                return parse_options_refusal(
                    unknown_option_detail(name).as_str(),
                    known_options,
                );
            }
            return NativeGateError::new(rendered.trim_end().to_string());
        }
        ErrorKind::InvalidValue | ErrorKind::MissingRequiredArgument
            if rendered.contains("a value is required") || rendered.contains("missing") =>
        {
            if let Some(name) = named.as_deref() {
                return parse_options_refusal(
                    missing_option_value_detail(name, false).as_str(),
                    known_options,
                );
            }
            return NativeGateError::new(rendered.trim_end().to_string());
        }
        _ => {
            return NativeGateError::new(rendered.trim_end().to_string());
        }
    }
}
