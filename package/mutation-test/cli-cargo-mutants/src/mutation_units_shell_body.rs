//! What:
//!  Build the one-line shell body that runs one file's campaign and retries while its log
//!  shows the retry marker.
//! Why:
//!  `break` only works inside a real shell loop,
//!  and every caller-supplied value is single-quoted at final interpolation so hostile file
//!  names reach the commands as one literal argument each.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { buildShellBody } from './shell-body.ts';
//! ```

/// Import the operational error with the exact rejection text.
use crate::mutation_arguments_error::CargoMutantsToolingError;
/// Import JavaScript-compatible string quoting for rejected NUL values.
use crate::mutation_arguments_json_text::javascript_json_string;

/// What:
///  Program that runs the gate-slot limiter and its own entry point.
/// Why:
///  The shell body invokes the limiter before the task runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nodeProgram = 'node';
/// ```
const NODE_PROGRAM: &str = "node";

/// What:
///  Search tool that looks for the retry marker in a campaign log.
/// Why:
///  The loop breaks after the first log that lacks the marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const searchProgram = 'rg';
/// ```
const SEARCH_PROGRAM: &str = "rg";

/// What:
///  Task runner that starts the campaign task.
/// Why:
///  The limiter receives the task runner command after its own options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const taskRunnerProgram = 'pants';
/// ```
const TASK_RUNNER_PROGRAM: &str = "pants";

/// What:
///  Name of the shell variable that holds the log path prefix.
/// Why:
///  The loop redirects each attempt's output to `$log.$attempt`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const logVariable = 'log';
/// ```
const LOG_VARIABLE: &str = "log";

/// What:
///  Name of the shell loop variable that holds the attempt number.
/// Why:
///  Each attempt writes its own log file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const attemptVariable = 'attempt';
/// ```
const ATTEMPT_VARIABLE: &str = "attempt";

/// What:
///  Largest whole number JavaScript treats as a safe integer.
/// Why:
///  `Number.isSafeInteger` refused attempt counts above this bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number.MAX_SAFE_INTEGER
/// ```
const MAXIMUM_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

/// What:
///  `ShellBodyRequest` carries every input of one campaign shell body.
///  `String` and `Vec<String>` own the texts because the body is built after planning options return;
///  `attempts` is `u64` because a count cannot be negative and the captured parser rejects fractions.
/// Why:
///  Passing one typed request keeps log path,
///  limiter,
///  task and arguments together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShellBodyRequest = {
///   logBase: string; attempts: number; retryMarker: string; gateSlotPath: string;
///   gateSlotArguments: readonly string[]; task: string; taskArguments: readonly string[];
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellBodyRequest {
    /// Log path prefix;
    /// attempt `n` writes `<logBase>.n`.
    pub log_base: String,
    /// Runs before giving up.
    pub attempts: u64,
    /// Fixed text whose presence in a log requests a rerun.
    pub retry_marker: String,
    /// Path of the gate-slot limiter script.
    pub gate_slot_path: String,
    /// Options of the limiter,
    /// empty to use its defaults.
    pub gate_slot_arguments: Vec<String>,
    /// Task target that runs the campaign.
    pub task: String,
    /// Arguments after `--` on the task's command line.
    pub task_arguments: Vec<String>,
}

/// What:
///  Quote one caller-supplied value as a POSIX shell word,
///  refusing NUL in this package's tooling error type.
/// Why:
///  Single quotes keep spaces,
///  quotes,
///  dollar signs,
///  semicolons and newlines literal,
///  while no shell argument can hold a NUL character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (value.includes('\0')) throw new CargoMutantsToolingError(...);
/// return `'${value.replaceAll("'", "'\\''")}'`;
/// ```
fn quote_word(value: &str) -> Result<String, CargoMutantsToolingError> {
    // What: Refuse a NUL character before quoting.
    // Why: A process argument cannot carry NUL and the captured message quotes the value.
    if value.contains('\0') {
        let shown: String = javascript_json_string(value);
        return Err(CargoMutantsToolingError::new(format!(
            "A shell body argument cannot contain a NUL character, got {shown}."
        )));
    }
    // What: Start the single-quoted shell word.
    // Why: Everything inside single quotes is literal.
    let mut quoted: String = String::from("'");
    // What: Walk every character and spell each single quote as close,
    //  escaped quote and reopen.
    // Why: A single quote is the only character a single-quoted word cannot hold.
    for character in value.chars() {
        if character == '\'' {
            quoted.push_str("'\\''");
        } else {
            quoted.push(character);
        }
    }
    // What: Close the quoted word.
    // Why: The result is one complete shell word.
    quoted.push('\'');
    return Ok(quoted);
}

/// What:
///  Build the shell body that runs one file's campaign,
///  rerunning it while its log shows the retry marker.
/// Why:
///  Each attempt appends to `<log base>.<attempt>`,
///  and the loop stops after the first attempt whose log lacks the marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// buildShellBody({ logBase, attempts, retryMarker, gateSlotPath, gateSlotArguments, task, taskArguments })
/// ```
pub fn build_shell_body(request: &ShellBodyRequest) -> Result<String, CargoMutantsToolingError> {
    // What: Check the attempt count before building any shell words.
    // Why: Zero and unsafe integers are refused with the exact captured sentence.
    if request.attempts == 0 || request.attempts > MAXIMUM_SAFE_INTEGER {
        return Err(CargoMutantsToolingError::new(format!(
            "The attempt count must be a positive whole number, got {}.",
            request.attempts
        )));
    }
    // What: Write the attempt numbers as space-separated shell words.
    // Why: The shell for loop iterates over this explicit list.
    let mut attempt_numbers: String = String::new();
    let mut number: u64 = 1;
    while number <= request.attempts {
        if number > 1 {
            attempt_numbers.push(' ');
        }
        attempt_numbers.push_str(number.to_string().as_str());
        number += 1;
    }
    // What: Build the quoted campaign command words in TypeScript's evaluation order.
    // Why: The first NUL refusal names the same argument as the original function.
    let mut command_parts: Vec<String> = Vec::<String>::new();
    command_parts.push(String::from(NODE_PROGRAM));
    command_parts.push(quote_word(request.gate_slot_path.as_str())?);
    for argument in &request.gate_slot_arguments {
        command_parts.push(quote_word(argument.as_str())?);
    }
    command_parts.push(String::from(TASK_RUNNER_PROGRAM));
    command_parts.push(String::from("--no-pantsd"));
    command_parts.push(String::from("run"));
    command_parts.push(quote_word(request.task.as_str())?);
    command_parts.push(String::from("--"));
    for argument in &request.task_arguments {
        command_parts.push(quote_word(argument.as_str())?);
    }
    // What: Join the command words with single spaces.
    // Why: The limiter command is one shell command line inside the loop.
    let command: String = command_parts.join(" ");
    // What: Quote the log base after the command arguments.
    // Why: This preserves the TypeScript evaluation and rejection order.
    let log_word: String = quote_word(request.log_base.as_str())?;
    // What: Quote the retry marker last.
    // Why: The marker sits in the `rg` test at the end of the loop body.
    let marker_word: String = quote_word(request.retry_marker.as_str())?;
    // What: Spell the shell variable form of the attempt log path.
    // Why: The shell expands it to the current attempt number.
    let attempt_log: String = format!("\"${LOG_VARIABLE}.${ATTEMPT_VARIABLE}\"");
    // What: Build the seven shell statements of the loop body.
    // Why: Joining them with semicolons gives one-line `sh` program.
    let mut statements: Vec<String> = Vec::<String>::new();
    statements.push(format!("{LOG_VARIABLE}={log_word}"));
    statements.push(format!("for {ATTEMPT_VARIABLE} in {attempt_numbers}"));
    statements.push(format!("do {command} >> {attempt_log} 2>&1"));
    statements.push(format!(
        "if ! {SEARCH_PROGRAM} --quiet --fixed-strings -- {marker_word} {attempt_log}"
    ));
    statements.push(String::from("then break"));
    statements.push(String::from("fi"));
    statements.push(String::from("done"));
    return Ok(statements.join("; "));
}
