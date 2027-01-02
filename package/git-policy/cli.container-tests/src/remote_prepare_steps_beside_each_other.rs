//! What:
//!  The shell functions by which a rented machine script runs its steps,
//!  one after another or beside each other,
//!  and the reader of the marks those functions write.
//! Why:
//!  A step beside another writes into a file of its own that is printed whole when the step is waited for,
//!  so two steps never mix within a line.
//!  Every step marks in the gate's timeline when it began and when it ended with what status,
//!  and the gate's report reads those marks back as seconds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fetching = stepBeside('commit-fetch', fetchTheCommit);
//! await stepHere('git', installGit);
//! await fetching.wait();
//! ```

/// What:
///  Import the path of the gate's timeline on the rented machine.
///  `use` brings the name from the module after `crate::`,
///  which means this package.
/// Why:
///  Every step appends its two marks to the file the gate's report already copies off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RENTED_GATE_TIMELINE } from './remote_prepare_gate_script_words';
/// ```
use crate::remote_prepare_gate_script_words::RENTED_GATE_TIMELINE;

/// What:
///  Import the folder on the rented machine that holds everything a gate call writes there.
/// Why:
///  The files a step beside another writes go below it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RENTED_MACHINE_ROOT } from './remote_prepare_downloaded_release_constants';
/// ```
use git_policy_rented_try::remote_prepare_downloaded_release_constants::RENTED_MACHINE_ROOT;

/// Import the reader of the timeline's stamped lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { timedLinesOf } from './rented_options_log_lines';
/// ```
use crate::rented_options_log_lines::timed_lines_of;

/// What:
///  The word a timeline mark begins with when a step began.
///  `&str` is a borrowed view of text baked into the program (sibling `String` owns its bytes).
/// Why:
///  The shell writes it and the report reads it back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STEP_BEGAN_MARK = 'step-began ';
/// ```
pub const STEP_BEGAN_MARK: &str = "step-began ";

/// The word a timeline mark begins with when a step ended.
pub const STEP_ENDED_MARK: &str = "step-ended ";

/// What:
///  `step_function_lines_of` returns the shell lines defining the step functions of one script
///  and the trap that ends every open step when the script exits.
///  `Vec<String>` is a growable list of owned texts (sibling `[String; N]` has a fixed length).
///  `script_word` names the folder of this script's own step files.
/// Why:
///  `step_here` and `step_done` wrap lines that run in the script's own shell.
///  `step_beside` runs a shell function in a subshell beside what follows it,
///  and `step_wait` is the one place a later line may rely on that step:
///  it prints the step's output,
///  and ends the script with the step's status when the step failed.
///  `step_collect` does the same and lets the script go on.
///  The lines are POSIX shell,
///  because the preparation starts before `/bin/sh` is bash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stepFunctionLinesOf(scriptWord: string): string[]
/// ```
pub fn step_function_lines_of(script_word: &str) -> Vec<String> {
    // What:     `format!` is Rust's template string; `{NAME}` pastes a value in.
    // Why:      Each script keeps its step files apart from the other scripts' files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = `${RENTED_MACHINE_ROOT}/steps-of-${scriptWord}`;
    // ```
    let folder: String = format!("{RENTED_MACHINE_ROOT}/steps-of-{script_word}");
    // What:     `vec![..]` builds a `Vec`; `String::from` copies baked-in text into an owned `String`.
    //           A doubled brace `{{` inside `format!` is one literal brace.
    //           No trailing `;` on the last expression makes it the function's value.
    // Why:      The caller appends these lines to its script.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...];
    // ```
    return vec![
        // Files an earlier call left would be read as this call's.
        format!("rm --recursive --force {folder}"),
        format!("mkdir --parents {folder}"),
        String::from("step_here_open=''"),
        String::from("step_beside_open=''"),
        String::from("step_mark_ended() {"),
        format!(
            "  printf '%s {STEP_ENDED_MARK}%s %s\\n' \"$1\" \"$2\" \"$3\" >> {RENTED_GATE_TIMELINE}"
        ),
        String::from("}"),
        String::from("step_report_ended() {"),
        String::from("  echo \"RENTED-MACHINE: step $2 ended at $1 with status $3\""),
        String::from(
            "  if test \"$3\" != 0; then echo \"RENTED-MACHINE: step $2 failed with status $3\" >&2; fi",
        ),
        String::from("}"),
        String::from("step_began() {"),
        String::from("  step_began_at=$(date +%s)"),
        format!(
            "  printf '%s {STEP_BEGAN_MARK}%s\\n' \"$step_began_at\" \"$1\" >> {RENTED_GATE_TIMELINE}"
        ),
        String::from("  echo \"RENTED-MACHINE: step $1 began at $step_began_at\""),
        String::from("}"),
        String::from("step_ended() {"),
        String::from("  step_ended_at=$(date +%s)"),
        String::from("  step_mark_ended \"$step_ended_at\" \"$1\" \"$2\""),
        String::from("  step_report_ended \"$step_ended_at\" \"$1\" \"$2\""),
        String::from("}"),
        String::from("step_here() {"),
        String::from("  step_here_open=\"$1\""),
        String::from("  step_began \"$1\""),
        String::from("}"),
        String::from("step_done() {"),
        String::from("  step_ended \"$step_here_open\" 0"),
        String::from("  step_here_open=''"),
        String::from("}"),
        String::from("step_beside_close() {"),
        String::from("  set +e"),
        String::from("  step_closed_at=$(date +%s)"),
        format!("  echo \"$step_closed_at\" > \"{folder}/$step_beside_name.ended\""),
        format!("  echo \"${{dev_tools_used:-none}}\" > \"{folder}/$step_beside_name.used\""),
        format!(
            "  echo \"${{dev_tools_installed:-none}}\" > \"{folder}/$step_beside_name.installed\""
        ),
        String::from("  step_mark_ended \"$step_closed_at\" \"$step_beside_name\" \"$1\""),
        String::from("}"),
        String::from("step_beside() {"),
        String::from("  step_began \"$1\""),
        String::from("  step_beside_name=\"$1\""),
        String::from("  ("),
        String::from("    step_here_open=''"),
        String::from("    step_beside_open=''"),
        String::from("    dev_tools_used=none"),
        String::from("    dev_tools_installed=none"),
        String::from("    trap 'step_beside_close \"$?\"' EXIT"),
        String::from("    \"$2\""),
        format!("  ) > \"{folder}/$1.output\" 2>&1 &"),
        format!("  echo \"$!\" > \"{folder}/$1.pid\""),
        String::from("  step_beside_open=\"$step_beside_open $1\""),
        String::from("}"),
        String::from("step_collect() {"),
        String::from("  step_collected_status=0"),
        String::from("  case \"$step_beside_open \" in *\" $1 \"*) ;; *) return 0 ;; esac"),
        format!("  wait \"$(cat \"{folder}/$1.pid\")\" || step_collected_status=$?"),
        format!("  cat \"{folder}/$1.output\""),
        format!("  if test -n \"$(tail --bytes=1 \"{folder}/$1.output\")\"; then echo; fi"),
        format!("  if test -f \"{folder}/$1.ended\"; then"),
        format!("    step_collected_at=$(cat \"{folder}/$1.ended\")"),
        String::from("  else"),
        String::from("    step_collected_at=$(date +%s)"),
        String::from(
            "    step_mark_ended \"$step_collected_at\" \"$1\" \"$step_collected_status\"",
        ),
        String::from("  fi"),
        String::from(
            "  step_report_ended \"$step_collected_at\" \"$1\" \"$step_collected_status\"",
        ),
        format!("  if test -f \"{folder}/$1.used\"; then"),
        format!(
            "    for step_word in $(cat \"{folder}/$1.used\"); do if test \"$step_word\" != none; then dev_tools_record_used \"$step_word\"; fi; done"
        ),
        format!(
            "    for step_word in $(cat \"{folder}/$1.installed\"); do if test \"$step_word\" != none; then dev_tools_record_installed \"$step_word\"; fi; done"
        ),
        String::from("  fi"),
        String::from("  step_still_open=''"),
        String::from(
            "  for step_name in $step_beside_open; do if test \"$step_name\" != \"$1\"; then step_still_open=\"$step_still_open $step_name\"; fi; done",
        ),
        String::from("  step_beside_open=\"$step_still_open\""),
        String::from("}"),
        String::from("step_wait() {"),
        String::from("  step_collect \"$1\""),
        String::from(
            "  if test \"$step_collected_status\" != 0; then exit \"$step_collected_status\"; fi",
        ),
        String::from("}"),
        String::from("step_close() {"),
        String::from("  step_close_status=$?"),
        String::from("  set +e"),
        String::from(
            "  if test -n \"$step_here_open\"; then step_ended \"$step_here_open\" \"$step_close_status\"; step_here_open=''; fi",
        ),
        String::from(
            "  for step_close_name in $step_beside_open; do step_collect \"$step_close_name\"; done",
        ),
        String::from("  exit \"$step_close_status\""),
        String::from("}"),
        String::from("trap step_close EXIT"),
    ];
}

/// What:
///  `step_here_lines_of` wraps lines that run in the script's own shell into one named step.
///  `Vec<String>` is taken by value:
///  the function owns the lines and hands them back inside its answer.
///  `&str` is a borrowed name.
/// Why:
///  A variable or `export` those lines set stays set for the rest of the script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stepHereLinesOf = (name: string, body: string[]) => [`step_here ${name}`, ...body, 'step_done'];
/// ```
pub fn step_here_lines_of(
    name: &str,
    body: Vec<String>,
) -> Vec<String> {
    // What:     `mut` marks a list this function will grow.
    // Why:      The answer is the opening line, the body and the closing line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = [`step_here ${name}`, ...body, 'step_done'];
    // ```
    let mut lines: Vec<String> = vec![format!("step_here {name}")];
    // Move every body line into the answer.
    lines.extend(body);
    lines.push(String::from("step_done"));
    // Tail value: the wrapped lines.
    return lines;
}

/// What:
///  `step_beside_lines_of` turns lines into a shell function and starts it beside what follows.
///  `.replace('-', "_")` makes the step's name a shell function name,
///  which may hold no hyphen.
/// Why:
///  The script goes on at once,
///  and every line that needs the step's work comes after its `step_wait_line_of`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stepBesideLinesOf(name: string, body: string[]): string[]
/// ```
pub fn step_beside_lines_of(
    name: &str,
    body: Vec<String>,
) -> Vec<String> {
    // The shell function's name.
    let function: String = format!("step_body_of_{}", name.replace('-', "_"));
    let mut lines: Vec<String> = vec![format!("{function}() {{")];
    lines.extend(body);
    lines.push(String::from("}"));
    lines.push(format!("step_beside {name} {function}"));
    return lines;
}

/// What:
///  `step_wait_line_of` is the line that waits for a step started beside and ends the script when it failed.
/// Why:
///  One line per step is the order a script states between that step and what needs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stepWaitLineOf = (name: string) => `step_wait ${name}`;
/// ```
pub fn step_wait_line_of(name: &str) -> String {
    return format!("step_wait {name}");
}

/// What:
///  `OpenStep` records one step's name,
///  its beginning and,
///  once read,
///  its end and status.
///  `Option<(f64, String)>` is either nothing (`None`) or the pair (`Some`).
///  `f64` is a fractional number (sibling integer `i64`),
///  the form the timeline reader answers.
/// Why:
///  A step's end mark may come many marks after its beginning,
///  or never.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpenStep = { name: string; began: number; ended?: [number, string] };
/// ```
struct OpenStep {
    /// The step's name,
    /// owned because the record outlives the line it was read from.
    name: String,
    /// When the step began,
    /// in milliseconds since 1970.
    began: f64,
    /// When it ended and with what status,
    /// when the timeline says.
    ended: Option<(f64, String)>,
}

/// What:
///  `whole_seconds_between` is how many whole seconds lie from one time to a later one,
///  both in milliseconds.
///  `as i64` cuts the fraction off.
/// Why:
///  The marks are whole seconds of the machine's clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wholeSecondsBetween = (first: number, at: number) => Math.trunc((at - first) / 1000);
/// ```
fn whole_seconds_between(
    first: f64,
    at: f64,
) -> i64 {
    return ((at - first) / 1_000.0) as i64;
}

/// What:
///  `step_report_lines_of` returns one line for each step the timeline marks,
///  in the order the steps began:
///  its seconds,
///  its status and where it lay from the first step's beginning.
///  `&str` borrows the timeline text.
/// Why:
///  Two steps that ran beside each other show overlapping stretches,
///  so a reader sees what was won.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stepReportLinesOf(timeline: string): string[]
/// ```
pub fn step_report_lines_of(timeline: &str) -> Vec<String> {
    // Every step read so far, in the order of the beginnings.
    let mut steps: Vec<OpenStep> = Vec::new();
    // What:     `for line in ..` is TS's `for (const line of ..)`.
    // Why:      Each timeline line is a beginning, an end or another mark.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of timedLinesOf(timeline)) { ... }
    // ```
    for line in timed_lines_of(timeline) {
        // What:     `if let Some(name) = ..strip_prefix(..)` runs the block only when the text begins
        //           with the mark, and names what follows it.
        // Why:      A beginning opens a record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (line.text.startsWith(STEP_BEGAN_MARK)) { const name = line.text.slice(STEP_BEGAN_MARK.length); }
        // ```
        if let Some(name) = line.text.strip_prefix(STEP_BEGAN_MARK) {
            steps.push(OpenStep {
                // Copy the borrowed name into an owned `String`.
                name: name.to_string(),
                began: line.at_milliseconds,
                // `None`: no end read yet.
                ended: None,
            });
            continue;
        }
        let Some(rest) = line.text.strip_prefix(STEP_ENDED_MARK) else {
            continue;
        };
        // What:     `split_once(' ')` cuts at the first space into two borrowed halves, or `None`.
        // Why:      The mark is the step's name and then its status.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [name, status] = rest.split(' ');
        // ```
        let Some((name, status)) = rest.split_once(' ') else {
            continue;
        };
        // The first record of this name that has no end yet takes this one.
        for step in &mut steps {
            if step.name == name && step.ended.is_none() {
                step.ended = Some((line.at_milliseconds, status.to_string()));
                break;
            }
        }
    }
    // What:     `match steps.first()` is either the first record or nothing.
    // Why:      Every second is counted from the first step's beginning.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = steps[0]?.began ?? 0;
    // ```
    let first: f64 = match steps.first() {
        Some(step) => step.began,
        None => 0.0,
    };
    let mut lines: Vec<String> = Vec::new();
    // `&steps` lends the records for reading.
    for step in &steps {
        let began: i64 = whole_seconds_between(first, step.began);
        // `match` picks the sentence by whether the end was read.
        lines.push(match &step.ended {
            Some((at, status)) => {
                let ended: i64 = whole_seconds_between(first, *at);
                format!(
                    "step {}: {} s, status {status}, from second {began} to second {ended}",
                    step.name,
                    ended - began
                )
            }
            None => format!(
                "step {}: began at second {began} and marked no end",
                step.name
            ),
        });
    }
    return lines;
}
