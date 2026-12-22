//! What:
//!  Builds the one-line POSIX shell body that runs one file's campaign
//!  and reruns it while its log shows the retry marker.
//! Why:
//!  Each unit runs the gate-slot limiter and the campaign task through a shell loop
//!  whose every caller-supplied value must reach the command as one literal argument.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { buildShellBody } from './shell-body.ts';
//! ```

/// What:
///  `is_safe_js_integer` and `js_number_to_text` implement JavaScript's safe-integer check and number spelling.
///       They are reused from the claim identity module instead of writing a second number formatter.
/// Why:
///  The attempt count must match JavaScript `Number.isSafeInteger` and `String(attempts)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number.isSafeInteger(attempts); String(attempts);
/// ```
use crate::claim_identity_number_text::{
    is_safe_js_integer,
    js_number_to_text,
};
/// What:
///  `CargoMutantsToolingError` is the operational error returned for a bad attempt count or NUL text.
///       `String` inside it owns the message (sibling borrowed `&str` cannot outlive the call),
///  and the struct is shared with the other mutation argument modules.
/// Why:
///  The shell body builder rejects inputs before a unit starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CargoMutantsToolingError } from './error.ts';
/// ```
use crate::mutation_arguments_error::CargoMutantsToolingError;
/// What:
///  `javascript_json_string` renders one value as `JSON.stringify` does.
///       `String` owns the rendered JSON text (sibling `&str` would borrow a temporary).
/// Why:
///  The NUL rejection sentence interpolates JSON.stringify of the offending value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value);
/// ```
use crate::mutation_arguments_json_text::javascript_json_string;

/// What:
///  `NODE_PROGRAM` is the program name that runs the gate-slot limiter script.
///       `&str` borrows the constant text because the name never changes (sibling `String` would allocate).
/// Why:
///  The shell body starts the limiter through Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nodeProgram = 'node';
/// ```
const NODE_PROGRAM: &str = "node";
/// What:
///  `SEARCH_PROGRAM` is the program name that searches a campaign log for the retry marker.
/// Why:
///  The shell loop stops at the first log without the marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const searchProgram = 'rg';
/// ```
const SEARCH_PROGRAM: &str = "rg";
/// What:
///  `TASK_RUNNER_PROGRAM` is the program name that runs the campaign task.
/// Why:
///  The shell body invokes Pants through `--no-pantsd run`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const taskRunnerProgram = 'pants';
/// ```
const TASK_RUNNER_PROGRAM: &str = "pants";
/// What:
///  `LOG_VARIABLE` names the shell variable holding the log path prefix.
/// Why:
///  The attempt log path is expanded by the shell as `$log.$attempt`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const logVariable = 'log';
/// ```
const LOG_VARIABLE: &str = "log";
/// What:
///  `ATTEMPT_VARIABLE` names the shell loop variable holding the attempt number.
/// Why:
///  Every attempt appends to its own log file named by `$log.$attempt`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const attemptVariable = 'attempt';
/// ```
const ATTEMPT_VARIABLE: &str = "attempt";

/// What:
///  `ShellBodyInput` holds the log prefix,
///  attempt count,
///  retry marker,
///  limiter path and arguments,
///  task and task arguments of one shell body.
///       Borrowed `&str` and slices avoid copying caller text (sibling owned `String` and `Vec<String>` would).
/// Why:
///  The builder takes one typed request so a caller cannot swap the log base with the task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShellBodyInput = {
///   readonly logBase: string;
///   readonly attempts: number;
///   readonly retryMarker: string;
///   readonly gateSlotPath: string;
///   readonly gateSlotArguments: readonly string[];
///   readonly task: string;
///   readonly taskArguments: readonly string[];
/// };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct ShellBodyInput<'text> {
    /// Log path prefix;
    /// attempt `n` writes `<logBase>.n`.
    pub log_base: &'text str,
    /// Runs before giving up,
    /// as a JavaScript number so rejected values match `String(attempts)`.
    pub attempts: f64,
    /// Fixed text whose presence in a log requests a rerun.
    pub retry_marker: &'text str,
    /// Path of the gate-slot limiter script.
    pub gate_slot_path: &'text str,
    /// Options of the gate-slot limiter,
    /// empty for its defaults.
    pub gate_slot_arguments: &'text [String],
    /// Pants target that runs the campaign.
    pub task: &'text str,
    /// Arguments after `--` on the task's command line.
    pub task_arguments: &'text [String],
}

/// What:
///  `quote_word` turns one caller-supplied value into a single-quoted shell word.
///       `&str` borrows the value (sibling `String` would take ownership),
///  and `Result<String, CargoMutantsToolingError>` returns the owned quoted word or the NUL refusal.
/// Why:
///  Every value reaching the shell must stay one literal argument and NUL cannot exist in one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quoteWord(value: string): string {
///   if (value.includes('\0')) throw new CargoMutantsToolingError(...);
///   return shellQuote(value);
/// }
/// ```
fn quote_word(value: &str) -> Result<String, CargoMutantsToolingError> {
    // What: Check whether the borrowed text holds a NUL character.
    // Why:  No shell argument can carry NUL, so the builder refuses it before quoting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (value.includes('\0')) throw new CargoMutantsToolingError(...);
    // ```
    if value.contains('\0') {
        // What: Render the offending value as JavaScript JSON text.
        // Why:  The captured error message quotes the value with JSON.stringify escapes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // JSON.stringify(value);
        // ```
        let shown: String = javascript_json_string(value);
        // What: Return the tooling refusal naming the NUL character.
        // Why:  The caller gets the exact sentence captured from TypeScript.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new CargoMutantsToolingError(`A shell body argument cannot contain a NUL character, got ${shown}.`);
        // ```
        return Err(CargoMutantsToolingError::new(format!(
            "A shell body argument cannot contain a NUL character, got {shown}."
        )));
    }
    // What: Replace every single quote inside the value with its shell escape spelling.
    // Why:  A single quote closes the single-quoted word, adds an escaped quote and reopens it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const replaced = value.replaceAll("'", "'\\''");
    // ```
    let replaced: String = value.replace('\'', "'\\''");
    // What: Wrap the replaced text in single quotes and hand the owned word back.
    // Why:  The word can stand anywhere a shell word is allowed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `'${replaced}'`;
    // ```
    return Ok(format!("'{replaced}'"));
}

/// What:
///  `build_shell_body(input: &ShellBodyInput<'_>) -> Result<String, CargoMutantsToolingError>`
///  builds the exact one-line `sh` program for one file's campaign.
///       `&ShellBodyInput` borrows all caller text and `String` owns the generated program.
/// Why:
///  The systemd-run argument builder passes this body unchanged to `sh -c`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// buildShellBody(input);
/// ```
pub fn build_shell_body(input: &ShellBodyInput<'_>) -> Result<String, CargoMutantsToolingError> {
    // What: Accept only a safe whole JavaScript number that is at least one.
    // Why:  The shell loop needs a finite list of attempt numbers and rejects every other count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!Number.isSafeInteger(attempts) || attempts < 1) throw ...;
    // ```
    if !is_safe_js_integer(input.attempts) || input.attempts < 1.0 {
        // What: Spell the rejected count as JavaScript String(number) does.
        // Why:  The captured refusal embeds numbers like 1.5 or 9007199254740992 exactly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // String(attempts);
        // ```
        let shown: String = js_number_to_text(input.attempts);
        // What: Refuse the count with the exact TypeScript sentence.
        // Why:  Callers compare the error message bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new CargoMutantsToolingError(`The attempt count must be a positive whole number, got ${shown}.`);
        // ```
        return Err(CargoMutantsToolingError::new(format!(
            "The attempt count must be a positive whole number, got {shown}."
        )));
    }
    // What: Convert the validated safe integer to a machine count for the loop bounds.
    // Why:  Every value is a whole number in one to two to the fifty-third power.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = Number(attempts);
    // ```
    let count: u64 = input.attempts as u64;
    // What: Build the space-separated attempt numbers the shell loops over.
    // Why:  The word list is written out rather than computed in the shell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attemptNumbers = Array.from({ length: attempts }, (_, i) => String(i + 1)).join(' ');
    // ```
    let mut attempt_numbers: Vec<String> = Vec::new();
    for number in 1..=count {
        // What: Push one decimal attempt number word.
        // Why:  Every loop iteration writes its own log suffix.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // numbers.push(String(number));
        // ```
        attempt_numbers.push(number.to_string());
    }
    let attempt_numbers_text: String = attempt_numbers.join(" ");
    // What: Start the quoted words of the campaign command with the Node program.
    // Why:  The limiter runs as `node 'path' ... pants --no-pantsd run 'task' -- ...`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const commandWords = [nodeProgram];
    // ```
    let mut command_words: Vec<String> = vec![String::from(NODE_PROGRAM)];
    // What: Quote the gate-slot limiter path and append it.
    // Why:  The path may hold spaces or shell metacharacters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // commandWords.push(quoteWord(gateSlotPath));
    // ```
    command_words.push(quote_word(input.gate_slot_path)?);
    for argument in input.gate_slot_arguments {
        // What: Quote and append one limiter option.
        // Why:  Every option stays one literal argument before the task runner.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const argument of gateSlotArguments) commandWords.push(quoteWord(argument));
        // ```
        command_words.push(quote_word(argument)?);
    }
    // What: Append the task runner program and its fixed run words.
    // Why:  Pants runs without its daemon and starts the requested target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // commandWords.push(taskRunnerProgram, '--no-pantsd', 'run');
    // ```
    command_words.push(String::from(TASK_RUNNER_PROGRAM));
    command_words.push(String::from("--no-pantsd"));
    command_words.push(String::from("run"));
    // What: Quote and append the task target.
    // Why:  The target text may hold shell metacharacters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // commandWords.push(quoteWord(task));
    // ```
    command_words.push(quote_word(input.task)?);
    // What: Append the separator before the task's own arguments.
    // Why:  The task parser reads every forwarded flag after this bare separator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // commandWords.push('--');
    // ```
    command_words.push(String::from("--"));
    for argument in input.task_arguments {
        // What: Quote and append one forwarded task argument.
        // Why:  Every value reaches the task exactly as written.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const argument of taskArguments) commandWords.push(quoteWord(argument));
        // ```
        command_words.push(quote_word(argument)?);
    }
    let command_text: String = command_words.join(" ");
    // What: Quote the log prefix for the shell assignment.
    // Why:  The log path may hold spaces or shell metacharacters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logAssignment = `log=${quoteWord(logBase)}`;
    // ```
    let log_assignment: String = format!("{LOG_VARIABLE}={}", quote_word(input.log_base)?);
    // What: Quote the retry marker for the fixed-string search.
    // Why:  The marker may hold spaces or quotes and stays one search argument.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marker = quoteWord(retryMarker);
    // ```
    let marker: String = quote_word(input.retry_marker)?;
    // What: Build the shell expansion of the current attempt's log path.
    // Why:  The shell appends each attempt to its own `<logBase>.<attempt>` file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attemptLog = `"$${logVariable}.$${attemptVariable}"`;
    // ```
    let attempt_log: String = format!("\"${LOG_VARIABLE}.${ATTEMPT_VARIABLE}\"");
    // What: Assemble the shell statements in the exact order TypeScript joins them.
    // Why:  Running the body must open one log per attempt and break at the first clean log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [logAssignment, `for ${attemptVariable} in ${attemptNumbersText}`, `do ${commandText} >> ${attemptLog} 2>&1`, `if ! ${searchProgram} --quiet --fixed-strings -- ${marker} ${attemptLog}`, 'then break', 'fi', 'done'].join('; ');
    // ```
    let statements: [String; 7] = [
        log_assignment,
        format!("for {ATTEMPT_VARIABLE} in {attempt_numbers_text}"),
        format!("do {command_text} >> {attempt_log} 2>&1"),
        format!("if ! {SEARCH_PROGRAM} --quiet --fixed-strings -- {marker} {attempt_log}"),
        String::from("then break"),
        String::from("fi"),
        String::from("done"),
    ];
    // What: Join the statements with semicolons and spaces and return the owned body.
    // Why:  The captured body is one line that `sh -c` executes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return statements.join('; ');
    // ```
    return Ok(statements.join("; "));
}
