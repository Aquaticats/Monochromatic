//! What:
//!  Option parsers for campaign task arguments:
//!  timeouts,
//!  mutant-name patterns,
//!  file scopes,
//!  passes and baseline skips.
//! Why:
//!  Products share these rules across their scoped mutation tasks,
//!  and every rejection names the offending flag and value.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { parseTimeoutAndExamine, examinePatternOf, passesOf, parseFileScopes, baselineSkipArguments }
//! //   from './campaign-options.ts';
//! ```

/// Import the linear checks for decimal text and allowed characters.
use crate::mutation_arguments_character_sets::{
    is_positive_whole_number,
    uses_only,
};
/// Import the shared build timeout default and maximum.
use crate::mutation_arguments_constants::{
    BUILD_TIMEOUT_FLAG,
    DEFAULT_BUILD_TIMEOUT_SECONDS,
    EXAMINE_FLAG,
    MAXIMUM_BUILD_TIMEOUT_SECONDS,
    PASSES_FLAG,
    TIMEOUT_FLAG,
};
/// Import the tooling error returned by every rejection.
use crate::mutation_arguments_error::CargoMutantsToolingError;
/// Import the optional-text renderer used by the exact messages.
use crate::mutation_arguments_json_text::optional_text;
/// Import the typed one-or-two pass count.
use crate::mutation_arguments_passes::Passes;
/// Import the serializer derive for the parsed campaign options record.
use serde::Serialize;

/// Characters a mutation scope glob may contain between prefix and suffix.
const SCOPE_NAME_CHARACTERS: &str =
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_*?.-";
/// Characters of an `--examine` pattern:
/// names,
/// alternation,
/// grouping and wildcards.
const EXAMINE_CHARACTERS: &str =
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_|:.*?()\\ -";
/// Lowercase letters and underscore that may start a test-path segment.
const SEGMENT_START_CHARACTERS: &str = "abcdefghijklmnopqrstuvwxyz_";
/// Smallest number of segments a test path must have.
const MINIMUM_TEST_PATH_SEGMENTS: usize = 2;

/// What:
///  Timeout and pass rules a product gives to the campaign option parser.
/// Why:
///  Products choose their default and maximum test timeout and may opt into two passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TimeoutRules = {
///   defaultTimeoutSeconds: number;
///   maximumTimeoutSeconds: number;
///   defaultBuildTimeoutSeconds?: number;
///   maximumBuildTimeoutSeconds?: number;
///   acceptPasses?: boolean;
/// };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TimeoutRules {
    /// Test timeout in seconds when `--timeout` is absent.
    pub default_timeout_seconds: u64,
    /// Largest test timeout in seconds `--timeout` may request.
    pub maximum_timeout_seconds: u64,
    /// Build timeout when `--build-timeout` is absent,
    /// or `None` for the shared default.
    pub default_build_timeout_seconds: Option<u64>,
    /// Largest build timeout,
    /// or `None` for the shared maximum.
    pub maximum_build_timeout_seconds: Option<u64>,
    /// Whether the product accepts `--passes`.
    pub accept_passes: bool,
}

/// What:
///  Parsed timeout,
///  build timeout,
///  examine patterns,
///  leftover scope options and optional pass count.
/// Why:
///  The scoped task hands the leftover options to its file-scope parser and uses the rest directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TimeoutAndExamine = {
///   timeoutSeconds: number;
///   buildTimeoutSeconds: number;
///   examine: readonly string[];
///   scopeOptions: readonly string[];
///   passes?: 1 | 2;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeoutAndExamine {
    /// Per-mutant test timeout in seconds.
    pub timeout_seconds: u64,
    /// Per-mutant build timeout in seconds.
    pub build_timeout_seconds: u64,
    /// Mutant-name patterns in command-line order.
    pub examine: Vec<String>,
    /// Arguments left for the scope parser.
    pub scope_options: Vec<String>,
    /// Pass count when the product accepts `--passes`,
    /// otherwise absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub passes: Option<Passes>,
}

/// What:
///  Prefix and suffix every product scope must carry.
/// Why:
///  The file-scope parser checks both ends before forwarding a glob to cargo-mutants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScopeRules = { prefix: string; suffix: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScopeRules {
    /// Directory every scope must name,
    /// such as `src/native/`.
    pub prefix: String,
    /// Extension every scope must name,
    /// such as `.rs`.
    pub suffix: String,
}

/// What:
///  Read one timeout value,
///  return the whole number of seconds it names or reject it.
/// Why:
///  `--timeout` and `--build-timeout` share the same grammar and maximum check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function secondsOf({ flag, value, maximumSeconds }): number {
///   if (value === undefined || !isPositiveWholeNumber({ text: value, maximumDigits: Infinity })
///       || Number(value) > maximumSeconds) throw ...
///   return Number(value);
/// }
/// ```
fn seconds_of(
    flag: &str,
    value: Option<&str>,
    maximum_seconds: u64,
) -> Result<u64, CargoMutantsToolingError> {
    // What: Check presence,
    //  decimal digits without a leading zero and the maximum.
    // Why: An absent or malformed text uses the same rejection sentence.
    let seconds: Option<u64> = match value {
        None => None,
        Some(text) => {
            if !is_positive_whole_number(text, None) {
                None
            } else {
                // What: Parse the unbounded digit text; overflow is above every u64 maximum.
                // Why: Any unparsable value exceeds the requested maximum and is rejected.
                text.parse::<u64>().ok()
            }
        }
    };
    // What: Match the parsed value against the product's maximum.
    // Why: A value over the maximum reports the same sentence as malformed text.
    match seconds {
        Some(number) if number <= maximum_seconds => return Ok(number),
        _ => {
            let shown: &str = optional_text(value);
            return Err(CargoMutantsToolingError::new(format!(
                "{flag} must be a whole number of seconds from 1 to {maximum_seconds}, got {shown}."
            )));
        }
    }
}

/// What:
///  Check one `--examine` pattern against the plain mutant-name character set.
/// Why:
///  Both the launcher and campaign tasks call this so the same pattern is accepted or rejected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// examinePatternOf('replace foo|bar')
/// ```
pub fn examine_pattern_of(value: Option<&str>) -> Result<String, CargoMutantsToolingError> {
    let accepted: bool = match value {
        Some(pattern) => uses_only(pattern, EXAMINE_CHARACTERS),
        None => false,
    };
    if !accepted {
        let shown: &str = optional_text(value);
        return Err(CargoMutantsToolingError::new(format!(
            "{EXAMINE_FLAG} must be a regular expression of plain characters, got {shown}."
        )));
    }
    // What: `as_deref` reads the present string without moving the optional text.
    // Why: Validation above proved the value exists.
    let pattern: &str = value.as_deref().unwrap_or("");
    return Ok(String::from(pattern));
}

/// What:
///  Check a `--passes` value,
///  returning one or two.
/// Why:
///  The launcher and campaign parser share this exact error message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// passesOf('2')
/// ```
pub fn passes_of(value: Option<&str>) -> Result<Passes, CargoMutantsToolingError> {
    return Passes::from_value(value);
}

/// What:
///  Split timeout,
///  build timeout and examine options from the remaining scope options.
/// Why:
///  The last timeout wins while every examine pattern is collected,
///  and unknown options pass through for the scope parser to reject.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseTimeoutAndExamine({ options: ['--timeout', '60'], rules: { defaultTimeoutSeconds: 300, maximumTimeoutSeconds: 3600 } })
/// ```
pub fn parse_timeout_and_examine(
    options: &[String],
    rules: &TimeoutRules,
) -> Result<TimeoutAndExamine, CargoMutantsToolingError> {
    // What: `Option<u64>` tracks the last accepted timeout while every occurrence is checked.
    // Why: All values must be valid even though only the last one is returned.
    let mut last_timeout: Option<u64> = None;
    let mut last_build_timeout: Option<u64> = None;
    let mut last_passes: Option<Passes> = None;
    let mut examine: Vec<String> = Vec::new();
    let mut scope_options: Vec<String> = Vec::new();
    // What: Walk the arguments in flag-and-value pairs with a step of two.
    // Why: A trailing flag still has an absent value and is handled by its branch.
    let mut index: usize = 0;
    while index < options.len() {
        let flag: &str = options[index].as_str();
        // What: Read the next argument as the flag's value when present.
        // Why: `Option<&str>` represents the TypeScript `undefined` for a trailing flag.
        let value: Option<&str> = options.get(index + 1).map(String::as_str);
        if flag == EXAMINE_FLAG {
            examine.push(examine_pattern_of(value)?);
        } else if flag == TIMEOUT_FLAG {
            last_timeout = Some(seconds_of(flag, value, rules.maximum_timeout_seconds)?);
        } else if flag == BUILD_TIMEOUT_FLAG {
            let maximum: u64 = match rules.maximum_build_timeout_seconds {
                Some(configured) => configured,
                None => MAXIMUM_BUILD_TIMEOUT_SECONDS,
            };
            last_build_timeout = Some(seconds_of(flag, value, maximum)?);
        } else if flag == PASSES_FLAG && rules.accept_passes {
            last_passes = Some(passes_of(value)?);
        } else {
            scope_options.push(String::from(flag));
            // What: Match the optional value to keep both arguments of the pair.
            // Why: The TypeScript parser pushes an empty string when the value is absent.
            match value {
                Some(text) => scope_options.push(String::from(text)),
                None => scope_options.push(String::new()),
            }
        }
        index += 2;
    }
    // What: Fall back to the product's default timeout when no flag was given.
    // Why: The caller needs a concrete timeout for every campaign.
    let timeout_seconds: u64 = match last_timeout {
        Some(number) => number,
        None => rules.default_timeout_seconds,
    };
    // What: Fall back to the product or shared build-timeout default.
    // Why: A campaign command always receives a concrete build timeout.
    let build_timeout_seconds: u64 = match last_build_timeout {
        Some(number) => number,
        None => match rules.default_build_timeout_seconds {
            Some(configured) => configured,
            None => DEFAULT_BUILD_TIMEOUT_SECONDS,
        },
    };
    // What: Return passes only when the product accepts the option.
    // Why: Products without two passes leave `--passes` for the scope parser to reject.
    let passes: Option<Passes> = if rules.accept_passes {
        match last_passes {
            Some(chosen) => Some(chosen),
            None => Some(Passes::One),
        }
    } else {
        None
    };
    return Ok(TimeoutAndExamine {
        timeout_seconds,
        build_timeout_seconds,
        examine,
        scope_options,
        passes,
    });
}

/// What:
///  Check that a scope is a glob between the product prefix and suffix.
/// Why:
///  Every path segment must stay inside the product directory and use glob-safe characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isSourceGlob({ scope: 'src/native/lock.rs', rules: { prefix: 'src/native/', suffix: '.rs' } })
/// ```
fn is_source_glob(
    scope: &str,
    rules: &ScopeRules,
) -> bool {
    // What: Strip the prefix and suffix to obtain the part naming files below the directory.
    // Why: `Option<&str>` represents the failed match of a value that lacks either end.
    let Some(after_prefix) = scope.strip_prefix(rules.prefix.as_str()) else {
        return false;
    };
    let Some(name) = after_prefix.strip_suffix(rules.suffix.as_str()) else {
        return false;
    };
    for segment in name.split('/') {
        // What: Reject empty,
        //  current-directory and parent-directory segments.
        // Why: Those segments would name no file below the product directory.
        if segment.is_empty() || segment == "." || segment == ".." {
            return false;
        }
        if !uses_only(segment, SCOPE_NAME_CHARACTERS) {
            return false;
        }
    }
    return true;
}

/// What:
///  Accept only repeated `--file <glob>` scopes in command-line order.
/// Why:
///  Anything else is a usage error before cargo-mutants receives the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseFileScopes({ options: ['--file', 'src/native/lock.rs'], rules: { prefix: 'src/native/', suffix: '.rs' } })
/// ```
pub fn parse_file_scopes(
    options: &[String],
    rules: &ScopeRules,
) -> Result<Vec<String>, CargoMutantsToolingError> {
    let mut scopes: Vec<String> = Vec::new();
    let mut index: usize = 0;
    while index < options.len() {
        let flag: &str = options[index].as_str();
        // What: Read the glob after the flag, absent when the flag ends the arguments.
        // Why: Both cases are usage errors with the same sentence shape.
        let scope: Option<&str> = options.get(index + 1).map(String::as_str);
        if flag != "--file" || scope.is_none() {
            // What: Build the `got` tail from the flag and an optional scope text.
            // Why: The TypeScript message prints the present words with one space between them.
            let mut got: String = String::from(flag);
            if let Some(text) = scope {
                got.push(' ');
                got.push_str(text);
            }
            return Err(CargoMutantsToolingError::new(format!(
                "Only repeated --file <glob> options are accepted, got {got}."
            )));
        }
        // What: `unwrap_or_default` yields the scope text or the empty string.
        // Why: The presence check above guarantees the scope exists here.
        let scope_text: &str = scope.unwrap_or_default();
        if !is_source_glob(scope_text, rules) {
            return Err(CargoMutantsToolingError::new(format!(
                "--file must be a {}*{} glob, got {scope_text}.",
                rules.prefix, rules.suffix
            )));
        }
        scopes.push(String::from(scope_text));
        index += 2;
    }
    return Ok(scopes);
}

/// What:
///  Check for a Rust test path of two or more `::`-separated segments.
/// Why:
///  A baseline skip accepts only paths whose segments are lowercase names starting with a letter or underscore.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isTestPath(text: string): boolean {
///   const segments = text.split('::');
///   return segments.length >= 2 && segments.every(segment =>
///     usesOnly({ text: segment, allowed: segmentStartCharacters + decimalDigits })
///     && segmentStartCharacters.includes(segment[0] ?? ''));
/// }
/// ```
fn is_test_path(text: &str) -> bool {
    let mut allowed_segment: String = String::from(SEGMENT_START_CHARACTERS);
    allowed_segment.push_str("0123456789");
    // What: Collect segments to require at least the minimum count.
    // Why: A single segment such as `one` is not a test path.
    let mut segment_count: usize = 0;
    for segment in text.split("::") {
        segment_count += 1;
        if !uses_only(segment, allowed_segment.as_str()) {
            return false;
        }
        // What: Read the first character of the segment.
        // Why: Digits may continue a segment but may not start one.
        let Some(first) = segment.chars().next() else {
            return false;
        };
        if !SEGMENT_START_CHARACTERS.contains(first) {
            return false;
        }
    }
    return segment_count >= MINIMUM_TEST_PATH_SEGMENTS;
}

/// What:
///  Test-path arguments that skip one named test in the baseline and every mutant run.
/// Why:
///  An unset or empty variable yields no arguments while a malformed path is rejected before any command runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// baselineSkipArguments({ variable: 'NATIVE_MUTATION_BASELINE_SKIP' })
/// ```
pub fn baseline_skip_arguments(
    variable: &str,
    value: Option<&str>,
) -> Result<Vec<String>, CargoMutantsToolingError> {
    let text: &str = match value {
        Some("") | None => return Ok(Vec::new()),
        Some(present) => present,
    };
    if !is_test_path(text) {
        return Err(CargoMutantsToolingError::new(format!(
            "{variable} must be a test path, got {text}."
        )));
    }
    return Ok(vec![
        String::from("--"),
        String::from("--"),
        String::from("--skip"),
        String::from(text),
    ]);
}
