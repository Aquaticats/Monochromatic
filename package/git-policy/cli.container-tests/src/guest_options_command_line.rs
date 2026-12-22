//! What:
//!  Every piece of text one guest driver hands a shell or reads back out of
//!  a log:
//!  whole-second conversion,
//!  shell quoting,
//!  the guest command line,
//!  the two files a detached script runs from and the `DONE=` status line.
//! Why:
//!  The TypeScript module `mvm-guest-command-line.ts` keeps those string
//!  answers where a unit test can hold them.
//!  Porting them gives the eventual
//!  Rust runner the same command and script text without starting a guest.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function shellQuote(script: string): string { ... }
//! export function guestCommandLine(args): string { ... }
//! ```

/// Import the shared timeout bounds from the bounds module.
/// What:
///     `GUEST_TIMEOUT_MARGIN_SECONDS`,
/// `MILLISECONDS_PER_SECOND`,
///     `STEP_START_RECORD_POLL_SECONDS` and
///     `STEP_START_RECORD_WAIT_SECONDS` are the numeric bounds every guest
///     helper reads (sibling constants are modes and the swap size).
/// Why:
///     The guest timeout,
/// the launcher's start-record wait and its poll
///     interval all come from those one bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GUEST_TIMEOUT_MARGIN_SECONDS, MILLISECONDS_PER_SECOND, ... } from './mvm-guest-bounds.ts';
/// ```
use crate::guest_options_bounds::{
    GUEST_TIMEOUT_MARGIN_SECONDS,
    MILLISECONDS_PER_SECOND,
    STEP_START_RECORD_POLL_SECONDS,
    STEP_START_RECORD_WAIT_SECONDS,
};

/// Import the backend record every guest command line is built against.
/// What:
///     `GuestBackend` carries root words,
/// action words,
/// hostname rule and
///     shared folder (sibling modules resolve and tabulate backends).
/// Why:
///     A command line names the backend's hostname and asks for root with its
///     words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from './mvm-guest-backend.ts';
/// ```
use crate::guest_options_backend::GuestBackend;

/// The first word of the line a detached guest script writes when it ends,
/// followed by its exit status.
/// `&'static str` is baked into the executable (sibling `String` would own
/// an allocation for one constant).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENDED_MARK = 'DONE=';
/// ```
const ENDED_MARK: &str = "DONE=";

/// The status a launcher exits with when the step file it started never
/// recorded that its own shell ran.
/// `i64` prints directly into the shell's `exit` line (sibling `u8` would
/// need a cast before formatting).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const STEP_START_NEVER_RECORDED_STATUS = 3;
/// ```
pub const STEP_START_NEVER_RECORDED_STATUS: i64 = 3;

/// What:
///  The whole seconds a millisecond bound gives a shell's `timeout`,
///  rounding down as the drivers always did.
///  `milliseconds: i64` is the bound in milliseconds and the result is
///  `i64` whole seconds because the arithmetic uses signed values and can
///  fall below zero when the margin is subtracted (sibling `u64` would wrap
///  and `i32` is narrower).
/// Why:
///  A shell `timeout` refuses a fractional second,
///  so a bound is rounded down
///  to whole seconds before it is written into the guest command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function secondsOf({ milliseconds }: { milliseconds: number }): number {
///   return Math.floor(milliseconds / MILLISECONDS_PER_SECOND);
/// }
/// ```
pub fn seconds_of(milliseconds: i64) -> i64 {
    // What: `.div_euclid(MILLISECONDS_PER_SECOND)` divides toward negative
    // infinity for a positive divisor, matching JavaScript `Math.floor`.
    // Why: Rust `/` truncates toward zero, which would turn -1 ms into 0
    // seconds instead of the -1 second the TypeScript returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.floor(milliseconds / 1_000);
    // ```
    return milliseconds.div_euclid(MILLISECONDS_PER_SECOND);
}

/// What:
///  Quote one block of shell so a guest's `sh -ec` reads it as a single
///  word;
///  each single quote in the script becomes `'\''`.
///  `script: &str` borrows the script for this formatting pass (sibling
///  `String` would consume the caller's text) and the result is an owned
///  `String` shell word.
/// Why:
///  A guest script holds quotes of its own,
///  and a bare pair of quotes around
///  it would end at the script's first quote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shellQuote(script: string): string {
///   const escaped = script.replaceAll("'", `'\\''`);
///   return `'${escaped}'`;
/// }
/// ```
pub fn shell_quote(script: &str) -> String {
    // What: `.replace('\'', "'\\''")` replaces every single quote with the
    // close-escape-reopen sequence and returns an owned String.
    // Why: A shell reads `'\''` as one literal quote inside a single-quoted
    // word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const escaped = script.replaceAll("'", `'\\''`);
    // ```
    let escaped: String = script.replace('\'', "'\\''");
    // What: `format!` wraps the escaped script in one pair of single quotes.
    // Why: The guest's `sh -ec` receives the script as one word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `'${escaped}'`;
    // ```
    return format!("'{escaped}'");
}

/// What:
///  The whole seconds the guest's own `timeout` is given,
///  which fires the
///  margin before the host's bound;
///  `timeout_milliseconds: i64` is the
///  host's bound and the result is signed whole seconds.
/// Why:
///  The guest's `timeout` stops a runaway script inside the guest before
///  `mvm`'s kill loses the transport.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function guestSecondsOf({ timeoutMilliseconds }: { timeoutMilliseconds: number }): number {
///   return secondsOf({ milliseconds: timeoutMilliseconds }) - GUEST_TIMEOUT_MARGIN_SECONDS;
/// }
/// ```
pub fn guest_seconds_of(timeout_milliseconds: i64) -> i64 {
    // What: `seconds_of(timeout_milliseconds)` converts to whole seconds and
    // `- GUEST_TIMEOUT_MARGIN_SECONDS` removes the margin.
    // Why: The margin lets the guest write its own log line before the host
    // stops the client.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return secondsOf({ milliseconds: timeoutMilliseconds }) - GUEST_TIMEOUT_MARGIN_SECONDS;
    // ```
    return seconds_of(timeout_milliseconds) - GUEST_TIMEOUT_MARGIN_SECONDS;
}

/// What:
///  The command line a guest runs:
///  the guest's own name checked first,
///  then the script under the guest's `timeout`.
///  `name`,
///  `script` and `backend` are borrowed for this formatting pass
///  (sibling owned values would copy the backend record) and the result is an
///  owned command `String`.
/// Why:
///  A run outside the guest it was made for reads a different hostname and
///  stops before the script's first word,
///  keeping it from opening the host's
///  `/dev/zfs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function guestCommandLine({ name, timeoutMilliseconds, script, backend }: ...): string {
///   const guestWords = [...backend.rootWords, 'timeout', String(guestSecondsOf({ timeoutMilliseconds })), 'sh', '-ec', shellQuote(script)];
///   return `test "$(hostname)" = ${backend.hostnameOf(name)} && ${guestWords.join(' ')}`;
/// }
/// ```
pub fn guest_command_line(
    name: &str,
    timeout_milliseconds: i64,
    script: &str,
    backend: &GuestBackend,
) -> String {
    // What: `Vec::new()` creates the empty list of guest command words.
    // Why: Root words, timeout, shell and quoted script are joined by spaces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const guestWords: string[] = [];
    // ```
    let mut guest_words: Vec<String> = Vec::new();
    // What: `.iter().cloned().for_each` copies every backend root word into
    // the command word list.
    // Why: A rented guest's root command needs `sudo --non-interactive --`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // guestWords.push(...backend.rootWords);
    // ```
    for root_word in &backend.root_words {
        // What: `.clone()` copies the borrowed root word into an owned String.
        // Why: The command list owns every word before joining.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guestWords.push(rootWord);
        // ```
        guest_words.push(root_word.clone());
    }
    // What: `String::from("timeout")` owns the timeout command word.
    // Why: The guest's own `timeout` bounds the script.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // guestWords.push('timeout');
    // ```
    guest_words.push(String::from("timeout"));
    // What: `guest_seconds_of(timeout_milliseconds).to_string()` formats the
    // signed whole seconds as decimal text.
    // Why: A shell `timeout` takes its seconds as one word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // guestWords.push(String(guestSecondsOf({ timeoutMilliseconds })));
    // ```
    guest_words.push(guest_seconds_of(timeout_milliseconds).to_string());
    // What: `String::from("sh")` owns the shell program word.
    // Why: The script runs under the guest's POSIX shell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // guestWords.push('sh');
    // ```
    guest_words.push(String::from("sh"));
    // What: `String::from("-ec")` owns the shell option word.
    // Why: `-ec` runs one quoted command and exits nonzero on its first
    // error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // guestWords.push('-ec');
    // ```
    guest_words.push(String::from("-ec"));
    // What: `shell_quote(script)` quotes the script as one shell word.
    // Why: The guest shell reads the script byte for byte.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // guestWords.push(shellQuote(script));
    // ```
    guest_words.push(shell_quote(script));
    // What: `.join(" ")` joins the owned words with single spaces.
    // Why: The guest command line is one shell line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const joined = guestWords.join(' ');
    // ```
    let joined_words: String = guest_words.join(" ");
    // What: `backend.hostname_of(name)` returns the hostname this guest
    // answers on as an owned String.
    // Why: The check compares `hostname` output with it before running the
    // script.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hostname = backend.hostnameOf(name);
    // ```
    let hostname: String = backend.hostname_of(name);
    // What: `format!` builds the hostname check and the `&&` joined command.
    // Why: A command that reached another machine exits at the check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `test "$(hostname)" = ${hostname} && ${joined}`;
    // ```
    return format!("test \"$(hostname)\" = {hostname} && {joined_words}");
}

/// What:
///  The path of the file one detached script's step writes as its first line
///  inside the guest's shared folder.
///  `log` is borrowed and `backend` is borrowed for its shared folder;
///  the result is an owned path `String`.
/// Why:
///  The launcher waits for this record to learn that the step file's own
///  shell ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stepStartRecordPathOf({ log, backend }: ...): string {
///   return `${backend.guestSharedFolder}/${log}.started`;
/// }
/// ```
pub fn step_start_record_path_of(log: &str, backend: &GuestBackend) -> String {
    // What: `format!` builds `<guestSharedFolder>/<log>.started`.
    // Why: The record lives beside the log in the guest's shared folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${backend.guestSharedFolder}/${log}.started`;
    // ```
    return format!("{}/{log}.started", backend.guest_shared_folder);
}

/// What:
///  Which of a detached script's two files carries the check that the
///  command reached the guest it names.
///  The enum lists only the three choices the drivers use (sibling string
///  constants could hold a typo).
/// Why:
///  The three helper sets disagreed on placement,
///  and each driver's scripts
///  stay byte-identical only with its own answer kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestNameCheck = 'launcher' | 'step' | 'none';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GuestNameCheck {
    /// What:
    ///  Put `test "$(hostname)" = NAME || exit 1` first in the launcher.
    /// Why:
    ///  A command that reached another machine refuses before the step file
    ///  starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'launcher'
    /// ```
    Launcher,
    /// What:
    ///  Put the same check first in the step file.
    /// Why:
    ///  The detached script refuses itself and writes the status line the
    ///  host waits for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'step'
    /// ```
    Step,
    /// What:
    ///  Carry no check in either file.
    /// Why:
    ///  The host names the guest in `mvm exec` and `mvm` picks the domain.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'none'
    /// ```
    None,
}

/// What:
///  The two files one detached guest script runs from.
///  Both fields are owned `String` text because each file text is built by
///  joining lines (sibling `&str` could not own the result).
/// Why:
///  The host pushes the launcher and the step file into the guest's shared
///  folder under their own names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DetachedScriptFiles = { readonly step: string; readonly launch: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DetachedScriptFiles {
    /// What:
    ///  The bounded script itself,
    ///  which runs detached inside the guest;
    ///  `String` owns the joined lines.
    /// Why:
    ///  The launcher starts this file under `setsid nohup`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly step: string;
    /// ```
    pub step: String,
    /// What:
    ///  The launcher the host starts,
    ///  which returns once the script is
    ///  detached;
    ///  `String` owns the joined lines.
    /// Why:
    ///  `mvm exec` starts this file,
    ///  which waits briefly for the start record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly launch: string;
    /// ```
    pub launch: String,
}

/// What:
///  Whether a script's name check should be placed in the launcher,
///  step file or neither;
///  `GuestNameCheck` is a small copied enum (sibling
///  `&GuestNameCheck` would borrow for one call only).
/// Why:
///  The detached script builder branches on the placement choice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// nameCheck === 'step' ? ... : ...
/// ```
fn name_check_is_launcher(name_check: GuestNameCheck) -> bool {
    // What: `name_check == GuestNameCheck::Launcher` compares the enum.
    // Why: Only the launcher placement adds the check line there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return nameCheck === 'launcher';
    // ```
    return name_check == GuestNameCheck::Launcher;
}

/// What:
///  Whether the step file carries the name check and its refusal status
///  line;
///  `GuestNameCheck` is copied for the comparison.
/// Why:
///  Only the step placement puts the check and `DONE=1` line in the step
///  file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// nameCheck === 'step';
/// ```
fn name_check_is_step(name_check: GuestNameCheck) -> bool {
    // What: `name_check == GuestNameCheck::Step` compares the enum.
    // Why: Only the step placement adds the check to the step file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return nameCheck === 'step';
    // ```
    return name_check == GuestNameCheck::Step;
}

/// What:
///  The step and launcher files one detached guest script runs from.
///  `name`,
///  `script`,
///  `log` and `backend` are borrowed for this formatting
///  pass;
///  `timeout_milliseconds` is a signed bound and `name_check` is a
///  copied enum;
///  the returned `DetachedScriptFiles` owns both file texts.
/// Why:
///  The host reads the status line out of the shared folder after the script
///  has gone,
///  so a script that outlived its command still reports what it did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function detachedScriptFiles(args): DetachedScriptFiles { ... }
/// ```
pub fn detached_script_files(
    name: &str,
    script: &str,
    log: &str,
    timeout_milliseconds: i64,
    name_check: GuestNameCheck,
    backend: &GuestBackend,
) -> DetachedScriptFiles {
    // What: `backend.hostname_of(name)` returns the hostname this guest
    // answers on.
    // Why: Either file can carry the hostname check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hostname = backend.hostnameOf(name);
    // ```
    let hostname: String = backend.hostname_of(name);
    // What: `format!` builds the check line text.
    // Why: Both launcher and step placement use the same check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hostnameCheck = `test "$(hostname)" = ${hostname}`;
    // ```
    let hostname_check: String = format!("test \"$(hostname)\" = {hostname}");
    // What: `format!` builds the log path inside the guest's shared folder.
    // Why: The step file redirects its streams and appends its status there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sharedLog = `${backend.guestSharedFolder}/${log}`;
    // ```
    let shared_log: String = format!("{}/{log}", backend.guest_shared_folder);
    // What: `format!` builds the step file path in the same folder.
    // Why: The launcher starts that path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stepPath = `${backend.guestSharedFolder}/${log}.step.sh`;
    // ```
    let step_path: String = format!("{}/{log}.step.sh", backend.guest_shared_folder);
    // What: `step_start_record_path_of(log, backend)` returns the start-record
    // path.
    // Why: The step writes it and the launcher waits for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const startRecord = stepStartRecordPathOf({ log, backend });
    // ```
    let start_record: String = step_start_record_path_of(log, backend);
    // What: `STEP_START_RECORD_WAIT_SECONDS / STEP_START_RECORD_POLL_SECONDS`
    // computes how many looks the launcher takes.
    // Why: One look per second of its wait before refusing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const startLooks = STEP_START_RECORD_WAIT_SECONDS / STEP_START_RECORD_POLL_SECONDS;
    // ```
    let start_looks: i64 = STEP_START_RECORD_WAIT_SECONDS / STEP_START_RECORD_POLL_SECONDS;
    // What: `Vec::new()` creates the empty step-file line list.
    // Why: Lines are joined with newlines into the step file text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stepLines: string[] = [];
    // ```
    let mut step_lines: Vec<String> = Vec::new();
    // What: `format!` builds the first line, which writes the shell's pid
    // into the start record.
    // Why: The launcher learns that the step file's own shell ran.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stepLines.push(`echo "$$" > ${startRecord}`);
    // ```
    step_lines.push(format!("echo \"$$\" > {start_record}"));
    // What: `if name_check_is_step(name_check)` adds the step-placement check
    // and refusal line.
    // Why: A step-shaped check refuses with the status line the host waits
    // for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (nameCheck === 'step') stepLines.push(`...`);
    // ```
    if name_check_is_step(name_check) {
        // What: `format!` builds the check, `DONE=1` append and exit 1 line.
        // Why: The host reports the refusal at its next look rather than
        // waiting out the script's bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // stepLines.push(`${hostnameCheck} || { echo "DONE=1" >> ${sharedLog}; exit 1; }`);
        // ```
        step_lines.push(format!(
            "{hostname_check} || {{ echo \"{ENDED_MARK}1\" >> {shared_log}; exit 1; }}"
        ));
    }
    // What: `Vec::new()` creates the empty list of step action words.
    // Why: The action words are either the backend's override or its root
    // words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const actionWords = backend.actionWords ?? backend.rootWords;
    // ```
    let action_words: Vec<String> = match &backend.action_words {
        // What: `Some(words)` binds a backend's explicit action words.
        // Why: A backend whose commands already run as root drops only the
        // action script.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return words;
        // ```
        Some(words) => words.clone(),
        // What: `None` is the fallback branch using the backend's root words.
        // Why: Most backends use the same root words for launcher and action.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return backend.rootWords;
        // ```
        None => backend.root_words.clone(),
    };
    // What: `Vec::new()` creates the empty list of step command words.
    // Why: Action words, timeout, shell and quoted script are joined by
    // spaces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stepWords: string[] = [];
    // ```
    let mut step_words: Vec<String> = Vec::new();
    // What: `.extend(action_words)` moves the account or root words into the
    // step command list.
    // Why: The step runs under the backend's action account.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stepWords.push(...actionWords);
    // ```
    step_words.extend(action_words);
    // What: Push the timeout, seconds, shell, option and quoted script words.
    // Why: The step file runs the bounded script under `sh -ec`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stepWords.push('timeout', String(guestSecondsOf({ timeoutMilliseconds })), 'sh', '-ec', shellQuote(script));
    // ```
    step_words.push(String::from("timeout"));
    step_words.push(guest_seconds_of(timeout_milliseconds).to_string());
    step_words.push(String::from("sh"));
    step_words.push(String::from("-ec"));
    step_words.push(shell_quote(script));
    // What: `.join(" ")` joins the step command words with single spaces.
    // Why: The step file contains one shell command line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const joinedStepWords = stepWords.join(' ');
    // ```
    let joined_step_words: String = step_words.join(" ");
    // What: `format!` builds the line that runs the bounded script and
    // redirects both streams into the shared log.
    // Why: A failed script keeps its output beside the status line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stepLines.push(`${joinedStepWords} > ${sharedLog} 2>&1`);
    // ```
    step_lines.push(format!("{joined_step_words} > {shared_log} 2>&1"));
    // What: `String::from("status=$?")` owns the status-capture line.
    // Why: The status is written to the log after the script ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stepLines.push('status=$?');
    // ```
    step_lines.push(String::from("status=$?"));
    // What: `format!` builds the line appending `DONE=$status` to the log.
    // Why: The host reads that line to learn the script ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stepLines.push(`echo "DONE=$status" >> ${sharedLog}`);
    // ```
    step_lines.push(format!("echo \"{ENDED_MARK}$status\" >> {shared_log}"));
    // What: `String::new()` pushes the trailing empty line so joining ends
    // the file with a newline.
    // Why: The TypeScript file text ends with a newline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stepLines.push('');
    // ```
    step_lines.push(String::new());
    // What: `Vec::new()` creates the empty launcher line list.
    // Why: Lines are joined with newlines into the launcher text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const launchLines: string[] = [];
    // ```
    let mut launch_lines: Vec<String> = Vec::new();
    // What: `if name_check_is_launcher(name_check)` adds the launcher check.
    // Why: A wrong guest refuses before the step file starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (nameCheck === 'launcher') launchLines.push(`${hostnameCheck} || exit 1`);
    // ```
    if name_check_is_launcher(name_check) {
        // What: `format!` builds the check and immediate exit line.
        // Why: The host sees the refusal at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // launchLines.push(`${hostnameCheck} || exit 1`);
        // ```
        launch_lines.push(format!("{hostname_check} || exit 1"));
    }
    // What: `format!` builds the line that removes an earlier attempt's
    // start record.
    // Why: A record the launcher then finds is this attempt's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // launchLines.push(`rm --force ${startRecord}`);
    // ```
    launch_lines.push(format!("rm --force {start_record}"));
    // What: `Vec::new()` creates the empty launcher command word list.
    // Why: Root words, shell and step path are joined by spaces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const launchWords: string[] = [];
    // ```
    let mut launch_words: Vec<String> = Vec::new();
    // What: Copy backend root words into the launcher command list.
    // Why: A rented guest's launcher asks for root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // launchWords.push(...backend.rootWords);
    // ```
    for root_word in &backend.root_words {
        // What: `.clone()` copies the borrowed root word into the list.
        // Why: The launcher command owns every word before joining.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // launchWords.push(rootWord);
        // ```
        launch_words.push(root_word.clone());
    }
    // What: Push `sh` and the step file path.
    // Why: The launcher starts the step file with the guest's shell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // launchWords.push('sh', stepPath);
    // ```
    launch_words.push(String::from("sh"));
    launch_words.push(step_path);
    // What: `.join(" ")` joins the launcher command words with spaces.
    // Why: `setsid nohup` needs one shell command line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const joinedLaunchWords = launchWords.join(' ');
    // ```
    let joined_launch_words: String = launch_words.join(" ");
    // What: `format!` builds the `setsid nohup` background start line with
    // stdin and both streams sent to `/dev/null`.
    // Why: The step file keeps neither the command's terminal nor its pipes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // launchLines.push(`setsid nohup ${joinedLaunchWords} < /dev/null > /dev/null 2>&1 &`);
    // ```
    launch_lines.push(format!(
        "setsid nohup {joined_launch_words} < /dev/null > /dev/null 2>&1 &"
    ));
    // What: Push `looks=0`, the bounded wait loop, sleep, increment and done.
    // Why: The launcher waits a whole number of seconds for the record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // launchLines.push('looks=0', `while [ ! -e ${startRecord} ] && [ "$looks" -lt ${startLooks} ]; do`, ...);
    // ```
    launch_lines.push(String::from("looks=0"));
    launch_lines.push(format!(
        "while [ ! -e {start_record} ] && [ \"$looks\" -lt {start_looks} ]; do"
    ));
    launch_lines.push(format!("sleep {STEP_START_RECORD_POLL_SECONDS}"));
    launch_lines.push(String::from("looks=$((looks+1))"));
    launch_lines.push(String::from("done"));
    // What: `format!` builds the line that exits with the
    // `STEP_START_NEVER_RECORDED_STATUS` when the record never appeared.
    // Why: The host reads that status as the step never running.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // launchLines.push(`[ -e ${startRecord} ] || exit ${STEP_START_NEVER_RECORDED_STATUS}`);
    // ```
    launch_lines.push(format!(
        "[ -e {start_record} ] || exit {STEP_START_NEVER_RECORDED_STATUS}"
    ));
    // What: Push the success exit and a trailing empty line for the final
    // newline.
    // Why: The launcher returns zero once the record exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // launchLines.push('exit 0', '');
    // ```
    launch_lines.push(String::from("exit 0"));
    launch_lines.push(String::new());
    // What: Return the two joined file texts.
    // Why: The host pushes and starts each under its own name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { step: stepLines.join('\n'), launch: launchLines.join('\n') };
    // ```
    return DetachedScriptFiles {
        step: step_lines.join("\n"),
        launch: launch_lines.join("\n"),
    };
}

/// What:
///  Whether a log's last line is the one a detached guest script writes when
///  it ends.
///  `text` borrows the log line (sibling `String` would copy the whole log)
///  and the answer is a plain `bool`.
/// Why:
///  The host reads the last line alone while it waits,
///  so it must tell an
///  ended script from one still compiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endedLineHolds({ text }: { text: string }): boolean {
///   return text.trim().startsWith(ENDED_MARK);
/// }
/// ```
pub fn ended_line_holds(text: &str) -> bool {
    // What: `text.trim().starts_with(ENDED_MARK)` trims surrounding
    // whitespace and tests the `DONE=` prefix.
    // Why: A status line may carry surrounding whitespace and any status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text.trim().startsWith('DONE=');
    // ```
    return text.trim().starts_with(ENDED_MARK);
}

/// What:
///  Whether one detached guest script said how it ended,
///  and the digits that
///  line holds.
///  The enum's two variants are the TypeScript discriminated union (sibling
///  struct with an optional status would allow a missing status on the found
///  branch).
/// Why:
///  A caller reports a script that ended without a status separately from
///  one that printed `DONE=0`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DoneStatus = { readonly found: true; readonly status: string } | { readonly found: false };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DoneStatus {
    /// What:
    ///  The log names digits after a `DONE=` line;
    ///  `String` owns those digits
    ///  (sibling `&str` would borrow from the whole log text).
    /// Why:
    ///  The host reports the exact status word the script wrote.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { found: true, status: '1' }
    /// ```
    Named(String),
    /// What:
    ///  The log has no `DONE=` line naming a status.
    /// Why:
    ///  A script that ended without saying is reported as having no status.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { found: false }
    /// ```
    NotFound,
}

/// What:
///  Whether one word is ASCII decimal digits and nothing else;
///  `word` is borrowed and the scan makes one pass because a pulled log has no bound.
///  `bool` is the answer.
/// Why:
///  A `DONE=` line names a status only when its remainder is digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdsOnlyDigits({ word }: { word: string }): boolean { ... }
/// ```
fn holds_only_digits(word: &str) -> bool {
    // What: `word.is_empty()` tests for an empty status word.
    // Why: Empty text is not a status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (word.length === 0) return false;
    // ```
    if word.is_empty() {
        // What: `false` is the empty-word answer.
        // Why: A status needs at least one digit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return false;
        // ```
        return false;
    }
    // What: `.chars().all(|character| return character.is_ascii_digit())`
    // tests every character in one pass.
    // Why: Only ASCII digits form a status word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const character of word) { if (code < 48 || code > 57) return false; }
    // ```
    return word
        .chars()
        .all(|character| return character.is_ascii_digit());
}

/// What:
///  The status a detached guest script ended with,
///  read from the first line
///  of the log that is `DONE=` followed only by decimal digits.
///  `text` borrows the whole log (sibling `String` would copy the log) and
///  the returned `DoneStatus` owns the status digits.
/// Why:
///  The host reports the script's status after the script and its log are
///  both gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function doneStatusOf({ text }: { text: string }): DoneStatus {
///   const named = text.split('\n')
///     .filter((line) => line.startsWith(ENDED_MARK))
///     .map((line) => line.slice(ENDED_MARK.length))
///     .filter((word) => holdsOnlyDigits({ word }));
///   const [status] = named;
///   return status === undefined ? { found: false } : { found: true, status };
/// }
/// ```
pub fn done_status_of(text: &str) -> DoneStatus {
    // What: `text.split('\n')` walks every log line.
    // Why: The first whole-number status line in the log is the answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of text.split('\n')) { ... }
    // ```
    for line in text.split('\n') {
        // What: `line.strip_prefix(ENDED_MARK)` borrows the optional text
        // after `DONE=` when the line starts with that mark.
        // Why: Only a line starting with the mark can name a status.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!line.startsWith(ENDED_MARK)) continue;
        // const word = line.slice(ENDED_MARK.length);
        // ```
        let word: Option<&str> = line.strip_prefix(ENDED_MARK);
        // What: `if let Some(status_word) = word` binds the text after the
        // mark.
        // Why: A non-matching line is skipped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const word = line.slice(ENDED_MARK.length);
        // ```
        if let Some(status_word) = word {
            // What: `if holds_only_digits(status_word)` tests whether the
            // remainder is a whole number.
            // Why: A line such as `DONE=x` names no status.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!holdsOnlyDigits({ word })) continue;
            // ```
            if holds_only_digits(status_word) {
                // What: `status_word.to_owned()` copies the digits into an
                // owned String.
                // Why: The returned `DoneStatus` outlives the borrowed log.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { found: true, status };
                // ```
                return DoneStatus::Named(status_word.to_owned());
            }
        }
    }
    // What: `DoneStatus::NotFound` is the no-status branch.
    // Why: A log with no valid status line names no status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { found: false };
    // ```
    return DoneStatus::NotFound;
}
