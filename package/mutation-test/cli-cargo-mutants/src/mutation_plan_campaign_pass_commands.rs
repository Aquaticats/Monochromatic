//! What:
//!  Pure command rewrites used by campaign passes:
//!  adding a nextest test selection and replacing the baseline run with a skip.
//! Why:
//!  Pass one selects tests without changing the campaign identity,
//!  and a baseline proof changes the container command without changing the key.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { selectTestsArguments, skipBaselineArguments } from './campaign-files.ts';
//! ```

/// What:
///  `CargoMutantsToolingError` is the operational failure returned for an empty filterset or missing baseline run.
/// Why:
///  The refusal messages are captured agent text in this package's own error type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CargoMutantsToolingError } from './error.ts';
/// ```
use crate::mutation_arguments_error::CargoMutantsToolingError;

/// What:
///  `FILTERSET_OPTION` is the single cargo-mutants test argument that starts a nextest filterset.
/// Why:
///  The expression must arrive as one argument rather than split words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const filtersetOption = '--cargo-test-arg=--filterset=';
/// ```
const FILTERSET_OPTION: &str = "--cargo-test-arg=--filterset=";
/// What:
///  `NO_TESTS_OPTION` is the nextest argument that lets an empty selection pass.
/// Why:
///  A pass that selects no test in a file must not fail cargo-mutants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noTestsOption = '--cargo-test-arg=--no-tests=pass';
/// ```
const NO_TESTS_OPTION: &str = "--cargo-test-arg=--no-tests=pass";
/// What:
///  `BASELINE_FLAG` is the cargo-mutants option naming the baseline strategy.
/// Why:
///  The command with `--baseline run` is rewritten to `--baseline skip`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// command.indexOf('--baseline');
/// ```
const BASELINE_FLAG: &str = "--baseline";
/// What:
///  `BASELINE_RUN` is the strategy value a skip replaces.
/// Why:
///  A command with any other strategy has no run to replace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// command[flagAt + 1] === 'run';
/// ```
const BASELINE_RUN: &str = "run";
/// What:
///  `BASELINE_SKIP` is the replacement strategy value.
/// Why:
///  The container then assumes the unmutated tree passes its tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'skip'
/// ```
const BASELINE_SKIP: &str = "skip";

/// What:
///  `is_java_script_trim_whitespace(character: char) -> bool` matches the whitespace
///  JavaScript `String.prototype.trim` removes.
///       `char` is one Unicode scalar (sibling `u8` would split multi-byte text),
///  and the result says whether the character is trimmed away.
/// Why:
///  The empty-filterset check trims the way TypeScript does before rejecting a blank expression.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (c.trim() !== c) && c !== '\u0085';
/// ```
fn is_java_script_trim_whitespace(character: char) -> bool {
    // What: Treat Unicode whitespace except next-line and the byte order mark as trimmed.
    // Why:  JavaScript trims U+FEFF but not U+0085.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (character.isWhitespace() && character !== '\u0085') || character === '\uFEFF';
    // ```
    return (character.is_whitespace() && character != '\u{85}') || character == '\u{feff}';
}

/// What:
///  `select_tests_arguments(command: &[String], filterset: &str) -> Result<Vec<String>, CargoMutantsToolingError>`
///  inserts the filterset and no-tests options before the first bare `--`.
///       The returned `Vec<String>` owns every argument and the inputs are borrowed.
/// Why:
///  Pass one runs only the tests reaching the mutated files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// selectTestsArguments({ command, filterset });
/// ```
pub fn select_tests_arguments(
    command: &[String],
    filterset: &str,
) -> Result<Vec<String>, CargoMutantsToolingError> {
    // What: Check whether the filterset is empty after JavaScript trimming.
    // Why:  An empty selection expression cannot select any test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (filterset.trim() === '') throw ...;
    // ```
    if filterset
        .trim_matches(is_java_script_trim_whitespace)
        .is_empty()
    {
        // What: Refuse the empty expression with the captured sentence.
        // Why:  Callers compare the message bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new CargoMutantsToolingError('A test selection needs a nextest filterset expression, but it is empty.');
        // ```
        return Err(CargoMutantsToolingError::new(
            "A test selection needs a nextest filterset expression, but it is empty.",
        ));
    }
    // What: Find the first bare separator or the command length.
    // Why:  The new options go before the first argument group after `--`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dashesAt = command.includes('--') ? command.indexOf('--') : command.length;
    // ```
    let dashes_at: usize = match command.iter().position(|argument| return argument == "--") {
        Some(position) => position,
        None => command.len(),
    };
    // What: Copy the command words before the separator.
    // Why:  Those are cargo-mutants' own flags and image arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments = [...command.slice(0, dashesAt)];
    // ```
    let mut arguments: Vec<String> = command[..dashes_at].to_vec();
    // What: Append the filterset option and the no-tests option as single arguments.
    // Why:  Nextest reads both before the forwarded test arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // arguments.push(`${filtersetOption}${filterset}`, noTestsOption);
    // ```
    arguments.push(format!("{FILTERSET_OPTION}{filterset}"));
    arguments.push(String::from(NO_TESTS_OPTION));
    // What: Copy the remaining command words after the new options.
    // Why:  The separator and forwarded arguments keep their order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // arguments.push(...command.slice(dashesAt));
    // ```
    arguments.extend_from_slice(&command[dashes_at..]);
    // What: Return the rewritten argument list.
    // Why:  Pass one hands this command to its container.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return arguments;
    // ```
    return Ok(arguments);
}

/// What:
///  `skip_baseline_arguments(command: &[String]) -> Result<Vec<String>, CargoMutantsToolingError>`
///  replaces the baseline run value with a skip without changing the input.
///       `&[String]` borrows the command and the result owns the rewritten list.
/// Why:
///  A baseline proof lets the container skip the repeated suite while the campaign key stays the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// skipBaselineArguments(command);
/// ```
pub fn skip_baseline_arguments(
    command: &[String]
) -> Result<Vec<String>, CargoMutantsToolingError> {
    // What: Find the baseline flag's position in the command.
    // Why:  Only the value immediately after it is replaced.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const flagAt = command.indexOf('--baseline');
    // ```
    let flag_at: Option<usize> = command
        .iter()
        .position(|argument| return argument == BASELINE_FLAG);
    // What: Check that the flag is followed by the run strategy.
    // Why:  A command without `--baseline run` has no baseline to skip.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (flagAt === -1 || command[flagAt + 1] !== 'run') throw ...;
    // ```
    let value_after_flag: Option<&String> = match flag_at {
        Some(position) => command.get(position + 1),
        None => None,
    };
    let has_baseline_run: bool =
        flag_at.is_some() && value_after_flag.map(String::as_str) == Some(BASELINE_RUN);
    if !has_baseline_run {
        // What: Refuse a command with no baseline run in the captured sentence.
        // Why:  Silently returning it would mislead the caller about skipped work.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new CargoMutantsToolingError('A baseline skip replaces a baseline run, but this campaign command has no --baseline run.');
        // ```
        return Err(CargoMutantsToolingError::new(
            "A baseline skip replaces a baseline run, but this campaign command has no --baseline run.",
        ));
    }
    // What: Read the validated baseline value position.
    // Why:  The rewrite replaces exactly that element.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const valueAt = command.indexOf('--baseline') + 1;
    // ```
    let value_at: usize = match flag_at {
        Some(position) => position + 1,
        None => {
            // What: Reach an unreachable state when the earlier check passed without a flag.
            // Why:  Silent fallback would hide a broken invariant.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error('unreachable');
            // ```
            return Err(CargoMutantsToolingError::new(
                "A baseline skip found no baseline flag after validating one.",
            ));
        }
    };
    // What: Copy every argument into the result list.
    // Why:  The input command stays unchanged for the campaign key and callers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments = [...command];
    // ```
    let mut arguments: Vec<String> = command.to_vec();
    // What: Replace the run value with skip.
    // Why:  cargo-mutants then skips its baseline suite run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // arguments[valueAt] = 'skip';
    // ```
    arguments[value_at] = String::from(BASELINE_SKIP);
    // What: Return the rewritten command list.
    // Why:  The container runs this command with its baseline skipped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return arguments;
    // ```
    return Ok(arguments);
}

/// What:
///  `with_baseline(command: &[String], baseline_proof: Option<&str>) -> Result<Vec<String>, CargoMutantsToolingError>`
///  applies the baseline decision to one pass's command.
///       `Option<&str>` borrows an optional proof text (sibling empty string would mean present).
/// Why:
///  A proof changes `--baseline run` to `--baseline skip`;
///  no proof keeps the command unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// baselineProof === undefined ? command : skipBaselineArguments(command);
/// ```
pub fn with_baseline(
    command: &[String],
    baseline_proof: Option<&str>,
) -> Result<Vec<String>, CargoMutantsToolingError> {
    // What: Match whether a baseline proof was supplied.
    // Why:  Only a present proof asks to skip the baseline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return baselineProof === undefined ? command : skipBaselineArguments(command);
    // ```
    return match baseline_proof {
        None => Ok(command.to_vec()),
        Some(_proof) => skip_baseline_arguments(command),
    };
}
