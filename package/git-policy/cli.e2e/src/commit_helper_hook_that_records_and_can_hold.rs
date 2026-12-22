//! What:
//!  The hook program the concurrent suite registers as a config hook.
//! Why:
//!  Git runs this executable for each configured hook event;
//!  it appends one JSON line per run to `hooks.jsonl`,
//!  writes a `<token>.<event>` marker,
//!  can block on a hold file until released or timed out,
//!  appends the commit message trailer for `commit-msg`,
//!  and emulates lint-staged's backup and hide-unstaged sequence for a
//!  `pre-commit` hook in lint-staged mode.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // HOOK_PROGRAM in './hook-program-fixture.ts'
//! ```

use crate::commit_helper_program_environment::HelperEnvironment;
use crate::commit_helper_marker_barrier::{
    HOOK_BARRIER_DEADLINE_MILLISECONDS,
    HOOK_BARRIER_TIMED_OUT,
    barrier_elapsed_milliseconds,
    hold_path,
    release_path,
    wait_until_released,
    write_marker,
};
use crate::seeded_random_number_text::trim_javascript_whitespace;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use serde::Serialize;
use std::collections::HashSet;
use std::ffi::{
    OsStr,
    OsString,
};
use std::fs::{
    self,
    OpenOptions,
};
use std::io::{
    self,
    Write,
};
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// What:
///  The file the hook appends one JSON record to per run.
/// Why:
///  Scenarios read the canary log under its log directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.join(logs, 'hooks.jsonl')
/// ```
pub const HOOK_LOG_FILE_NAME: &str = "hooks.jsonl";

/// What:
///  The bytes the hook appends to a `commit-msg` message file.
/// Why:
///  A scenario with configured hooks checks that no external hook ran,
///  but the program's own append behavior remains part of the reference program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.appendFileSync(args[0], '\nE2E-Hook-Checked: yes\n');
/// ```
pub const COMMIT_MESSAGE_TRAILER: &str = "\nE2E-Hook-Checked: yes\n";

/// What:
///  The stash message lint-staged mode writes and later drops.
/// Why:
///  The hook stores a backup stash under this message and finds its entry in
///  `git stash list --format=%gd %gs` by this text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'lint-staged automatic backup'
/// ```
pub const LINT_STAGED_BACKUP_MESSAGE: &str = "lint-staged automatic backup";

/// What:
///  The ceiling one Git query of the lint-staged hook carries.
/// Why:
///  TypeScript's `execFileSync` sets no timeout;
///  this Rust port uses the wrapper's recorded control-query bound of sixty
///  seconds from
///  `package/git-policy/cli/src/the_real_git_and_the_stand_ins_a_control_starts/fixture_git_query_bounds.rs:15`,
///  so a stuck Git child is ended and reported as a rejected hook.
pub const GIT_QUERY_CEILING: Duration = Duration::from_secs(60);

/// What:
///  One hook invocation's event word and remaining hook arguments.
/// Why:
///  The first word chooses the event and defaults to `unknown`;
///  the rest are Git's hook arguments such as the message file path.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HookInvocation {
    /// What:
    /// Hook event word,
    /// such as `pre-commit` or `commit-msg`.
    pub event: String,
    /// What:
    /// Arguments Git passed after the event word.
    pub arguments: Vec<String>,
}

/// What:
///  One JSON line of the hook log.
/// Why:
///  Field order matches `JSON.stringify({event, token, pid, indexFile,
///  workTree, cwd})` so the captured lines compare byte for byte after the
///  documented PID and root normalization.
#[derive(Serialize)]
struct HookLogRecord<'a> {
    event: &'a str,
    token: &'a str,
    pid: u32,
    #[serde(rename = "indexFile")]
    index_file: &'a str,
    #[serde(rename = "workTree")]
    work_tree: &'a str,
    cwd: &'a str,
}

/// What:
///  Run one hook invocation with the system clock and standard sleeps.
/// Why:
///  The executable and real Git runs use the process clock;
///  tests with an injected clock call the sibling entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the top-level script of HOOK_PROGRAM
/// ```
pub fn run_hook(
    invocation: &HookInvocation,
    environment: &HelperEnvironment,
    stderr: &mut dyn Write,
) -> io::Result<()> {
    let start: Instant = Instant::now();
    let mut now_milliseconds = || {
        return barrier_elapsed_milliseconds(start);
    };
    let mut sleep = |duration: Duration| {
        return std::thread::sleep(duration);
    };
    return run_hook_with_clock(
        invocation,
        environment,
        &mut now_milliseconds,
        &mut sleep,
        stderr,
    );
}

/// What:
///  Run one hook invocation with a supplied elapsed-time source and sleep.
/// Why:
///  The barrier deadline must be testable without a real two-minute wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // HOOK_PROGRAM body with Date.now and pause injected
/// ```
pub fn run_hook_with_clock(
    invocation: &HookInvocation,
    environment: &HelperEnvironment,
    now_milliseconds: &mut dyn FnMut() -> u64,
    sleep: &mut dyn FnMut(Duration),
    stderr: &mut dyn Write,
) -> io::Result<()> {
    let token: String = environment.token_or_untokened();
    let log_directory: &Path = environment.log_directory_or_error()?;
    let log_path: PathBuf =
        environment.resolve_against_current_directory(&log_directory.join(HOOK_LOG_FILE_NAME));
    let current_directory_text: String = environment
        .current_directory
        .to_string_lossy()
        .into_owned();
    let record = HookLogRecord {
        event: &invocation.event,
        token: &token,
        pid: std::process::id(),
        index_file: environment.index_file_or_empty(),
        work_tree: environment.work_tree_or_empty(),
        cwd: &current_directory_text,
    };
    let line: String =
        serde_json::to_string(&record).map_err(io::Error::other)?;
    let mut log_file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)?;
    log_file.write_all(line.as_bytes())?;
    log_file.write_all(b"\n")?;
    let marker_directory: &Path = environment.marker_directory_or_error()?;
    let markers: PathBuf = environment.resolve_against_current_directory(marker_directory);
    write_marker(&markers, &token, &invocation.event)?;
    let hold: PathBuf = hold_path(&markers, &token, &invocation.event);
    if hold.exists() {
        let release: PathBuf = release_path(&markers, &token, &invocation.event);
        wait_until_released(
            &release,
            HOOK_BARRIER_DEADLINE_MILLISECONDS,
            HOOK_BARRIER_TIMED_OUT,
            now_milliseconds,
            sleep,
        )?;
    }
    if invocation.event == "commit-msg" {
        let Some(argument) = invocation.arguments.first() else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "commit-msg hook needs the message file path as its first argument",
            ));
        };
        let message_path: PathBuf =
            environment.resolve_against_current_directory(Path::new(argument));
        let mut message_file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&message_path)?;
        message_file.write_all(COMMIT_MESSAGE_TRAILER.as_bytes())?;
    }
    if (invocation.event == "pre-commit") && environment.hook_mode_is_lint_staged() {
        let patch_directory: PathBuf =
            environment.resolve_against_current_directory(log_directory);
        run_lint_staged(&patch_directory, &environment.current_directory, stderr)?;
    }
    return Ok(());
}

/// What:
///  Run one Git query with a ceiling and forward its stderr to the hook stderr.
/// Why:
///  Node's `execFileSync('git', args, { encoding: 'utf8' })` forwards child
///  stderr to the parent's stderr and returns stdout as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const git = (gitArgs) => execFileSync('git', gitArgs, { encoding: 'utf8' });
/// ```
fn run_git<I, S>(
    arguments: I,
    current_directory: &Path,
    stderr: &mut dyn Write,
) -> io::Result<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let mut command = Command::new("git");
    command.args(arguments);
    command.current_dir(current_directory);
    command.stdin(Stdio::null());
    let output = match output_of_within_bound(&mut command, GIT_QUERY_CEILING) {
        Ok(output) => output,
        Err(error) => {
            return Err(io::Error::new(
                error.kind(),
                format!("could not start git: {error}"),
            ));
        }
    };
    stderr.write_all(&output.stderr)?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "git exited with status {}",
            output.status
        )));
    }
    return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
}

/// What:
///  Split a Git NUL-separated path list into non-empty entries.
/// Why:
///  The TypeScript splits on NUL and filters empty entries for staged and
///  unstaged lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split('\0').filter((entry) => entry !== '')
/// ```
fn split_nul_entries(text: &str) -> Vec<String> {
    return text
        .split('\0')
        .filter(|entry| return !entry.is_empty())
        .map(str::to_owned)
        .collect();
}

/// What:
///  Run lint-staged's backup-stash and hide-unstaged sequence for `pre-commit`.
/// Why:
///  The reference hook stores a backup stash,
///  checks out partially staged files,
///  reads every staged file and reapplies the patch before dropping the stash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (event === 'pre-commit' && process.env.E2E_HOOK_MODE === 'lint-staged') { ... }
/// ```
fn run_lint_staged(
    patch_directory: &Path,
    current_directory: &Path,
    stderr: &mut dyn Write,
) -> io::Result<()> {
    let backup_output: String = run_git(["stash", "create"], current_directory, stderr)?;
    let backup: String = trim_javascript_whitespace(&backup_output).to_owned();
    if !backup.is_empty() {
        run_git(
            [
                "stash",
                "store",
                "--quiet",
                "--message",
                LINT_STAGED_BACKUP_MESSAGE,
                backup.as_str(),
            ],
            current_directory,
            stderr,
        )?;
    }
    let staged_text: String = run_git(
        [
            "diff",
            "--staged",
            "--name-only",
            "-z",
            "--diff-filter=ACMR",
        ],
        current_directory,
        stderr,
    )?;
    let staged: Vec<String> = split_nul_entries(&staged_text);
    let unstaged_text: String =
        run_git(["diff", "--name-only", "-z"], current_directory, stderr)?;
    let unstaged: HashSet<String> = split_nul_entries(&unstaged_text).into_iter().collect();
    let partial: Vec<String> = staged
        .iter()
        .filter(|file| return unstaged.contains(*file))
        .cloned()
        .collect();
    let patch_path: PathBuf =
        patch_directory.join(format!("lint-staged-{}.patch", std::process::id()));
    if !partial.is_empty() {
        let mut diff_arguments: Vec<OsString> = vec![
            "diff".into(),
            "--binary".into(),
            "--unified=0".into(),
            "--no-color".into(),
            "--no-ext-diff".into(),
            "--src-prefix=a/".into(),
            "--dst-prefix=b/".into(),
            "--patch".into(),
            "--submodule=short".into(),
            "--output".into(),
            patch_path.clone().into_os_string(),
            "--".into(),
        ];
        for file in &partial {
            diff_arguments.push(OsString::from(file));
        }
        run_git(diff_arguments, current_directory, stderr)?;
        let mut checkout_arguments: Vec<OsString> = vec![
            "checkout".into(),
            "--force".into(),
            "--".into(),
        ];
        for file in &partial {
            checkout_arguments.push(OsString::from(file));
        }
        run_git(checkout_arguments, current_directory, stderr)?;
    }
    for file in &staged {
        let path: PathBuf = if Path::new(file).is_absolute() {
            PathBuf::from(file)
        } else {
            current_directory.join(file)
        };
        let _bytes: Vec<u8> = fs::read(path)?;
    }
    if !partial.is_empty() {
        let apply_arguments: Vec<OsString> = vec![
            "apply".into(),
            "-v".into(),
            "--whitespace=nowarn".into(),
            "--recount".into(),
            "--unidiff-zero".into(),
            patch_path.into_os_string(),
        ];
        run_git(apply_arguments, current_directory, stderr)?;
    }
    if !backup.is_empty() {
        let stash_list: String = run_git(
            ["stash", "list", "--format=%gd %gs"],
            current_directory,
            stderr,
        )?;
        let drop_reference: Option<&str> = stash_list
            .split('\n')
            .find(|line| return line.contains(LINT_STAGED_BACKUP_MESSAGE))
            .and_then(|entry| return entry.split(' ').next());
        if let Some(reference) = drop_reference {
            run_git(
                ["stash", "drop", "--quiet", reference],
                current_directory,
                stderr,
            )?;
        }
    }
    return Ok(());
}
