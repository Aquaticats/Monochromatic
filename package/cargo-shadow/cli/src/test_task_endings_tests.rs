//! What:
//! The endings of this package's `test` task,
//! each driven through the task's own script with a stand-in for the suite:
//! a whole run whose tests all passed,
//! a degraded run whose tests all passed,
//! and a degraded run in which one test failed.
//! Why:
//! A caller that reads only the status cannot tell a run that left tests out from a run of every test,
//! which the project's rule forbids ("A green test run counts only when its output contains the expected suite
//! and test names",
//! `AGENTS.md` rule `TRV`),
//! and the owner decided on 2026-11-15 that such a run ends with its own non-zero status
//! (`doc/decision/chromapm-and-cargo-shadow-owner-answers-2026-11-15.md`,
//! "cargo-shadow's test task on a machine with no user service manager:
//! 'Its own non-zero status (Recommended)'",
//! issue 6439).
//! The script the tasks in `BUILD` run is read out of `bin/test-suite.ts` rather than copied here,
//! so a control drives the words a person's run runs.
//! Nothing here starts a service manager or a test:
//! `cargo` and the two manager programs are stand-ins,
//! in a folder of the control's own,
//! with a `HOME` and a runtime directory of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // test-task-endings.test.ts
//! describe('the test task endings', () => {
//!   it('ends 0 when the whole run passed', ...)
//! })
//! ```

/// What:
/// `Bound` is the deadline a started program is given and `run_once` starts one program under that deadline in the containment it
/// is handed.
/// Why:
/// Nothing may wait forever,
/// and the task's own program is started here rather than in a scope:
/// a control that started a scope would ask this machine's service manager.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Bound, runOnce } from './bounded_run.ts';
/// ```
use crate::bounded_run::{
    Bound,
    run_once,
};
/// What:
/// `Containment` says how a run is contained,
/// and `ProcessGroup` is the variant that puts the program in a process group of its own instead of a scope.
/// Why:
/// A scope is made by asking the service manager,
/// which no control here may do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Containment } from './bounded_run_containment.ts';
/// ```
use crate::bounded_run_containment::Containment;
/// What:
/// `NOT_RUN_PREFIX` is the start of the line a test that cannot run prints,
/// the line the task reads those tests out of,
/// so the stand-in answers with the words the real tests use.
/// Why:
/// A stand-in whose answer is shaped differently from the real one would let a control pass over a task that
/// cannot read a real run.
use crate::cgroup_test_support::NOT_RUN_PREFIX;
/// What:
/// `scratch` is one empty folder under the build output,
/// removed when its guard drops.
/// Why:
/// The control writes stand-ins and a `HOME` of its own,
/// and never under `/tmp`.
use crate::test_scratch::scratch;
/// What:
/// `fs` is the file system's own functions:
/// it reads the task script `BUILD` names out of `bin/test-suite.ts` and writes the stand-ins.
/// Why:
/// A control that read a copy of the task would keep passing after the task changed.
use std::fs;
/// What:
/// `PermissionsExt` gives a file its mode bits,
/// which is what makes a written stand-in a program.
/// Why:
/// A stand-in that is not executable is passed over by the shell and by the task's own start of it.
use std::os::unix::fs::PermissionsExt;
/// What:
/// `Path` is a borrowed file-system path and `PathBuf` an owned one,
/// where the siblings a reader might expect are `&OsStr` and `String`.
/// Why:
/// The paths of a control's own folder are built once and named by later lines,
/// and `Path` alone cannot be stored in a value that outlives its borrow.
use std::path::{
    Path,
    PathBuf,
};

//region the endings' statuses
// What the region covers: the two statuses the controls assert, and why each is the number it is.

/// What:
/// `TESTS_LEFT_OUT_STATUS: i32` is sysexits' `EX_UNAVAILABLE`,
/// the status a degraded run ends with when none of the tests that ran failed.
/// Why:
/// It is the project's own answer for this task
/// (`doc/decision/chromapm-and-cargo-shadow-owner-answers-2026-11-15.md`),
/// and nothing else in play answers it:
/// mise ends `1` for its own failures and passes a task's status through,
/// and nextest's own statuses are `0`,
/// `4`,
/// `5`,
/// `10`,
/// `70`,
/// `80` to `82`,
/// `90`,
/// `92` to `96`,
/// `100` to `106`,
/// and `110`
/// (`NextestExitCode` in `nextest_metadata`,
/// read 2026-12-02).
/// Gotcha:
/// `i32` and not `u8`:
/// a process's status is read as `i32`,
/// and comparing the two widths costs a conversion at every assertion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TESTS_LEFT_OUT_STATUS = 69; // sysexits' EX_UNAVAILABLE
/// ```
const TESTS_LEFT_OUT_STATUS: i32 = 69;

/// What:
/// `FAILED_TEST_STATUS: i32` is nextest's own status for a run in which a test failed,
/// `NextestExitCode::TEST_RUN_FAILED`.
/// Why:
/// A degraded run in which a test did run and failed must still end with the failure's own status,
/// so a caller that accepts a degraded run still hears about the failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FAILED_TEST_STATUS = 100; // nextest's TEST_RUN_FAILED
/// ```
const FAILED_TEST_STATUS: i32 = 100;
//endregion

//region the words a stand-in answers with
// What the region covers: the one line the task parses a test's absence out of, and the reason a stand-in gives for it.

/// What:
/// `LEFT_OUT: [&str; 2]` holds the two test names the stand-in leaves out of a degraded run:
/// the question every test that needs a scope asks,
/// and one ordinary control.
/// Why:
/// The task finds those tests by their own lines,
/// so the names the stand-in prints are the names the task must report and leave out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEFT_OUT = [QUESTION, 'a_control_that_needs_a_scope'] as const;
/// ```
const LEFT_OUT: [&str; 2] = [QUESTION, "a_control_that_needs_a_scope"];

/// What:
/// `QUESTION: &str` is the name of the test the task asks this host its question with,
/// copied from the task's own script (`QUESTION` in `bin/test-suite.ts`),
/// named by `BUILD`.
/// Why:
/// The task looks its answer up by that name in the output of the run that answered it,
/// and a stand-in that answered under another name would show nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUESTION = 'cgroup_probe_tests::probe_0_the_host_can_give_the_tests_a_delegated_scope';
/// ```
const QUESTION: &str = "cgroup_probe_tests::probe_0_the_host_can_give_the_tests_a_delegated_scope";

/// What:
/// `THE_STANDINS_REASON: &str` is the sentence a stand-in puts after a left-out test's name.
/// Why:
/// The task prints the reason the question gave,
/// so the answer has to carry one;
/// it says that a stand-in answered,
/// which no claim about a real host rests on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_STANDINS_REASON = 'a stand-in for the suite answered for this host';
/// ```
const THE_STANDINS_REASON: &str = "a stand-in for the suite answered for this host";
//endregion

//region the fixture a control runs the task in
// What the region covers: the folder, the three stand-in programs, and the run itself.

/// What:
/// `fn a_bound() -> Bound` is the deadline of the run a control makes:
/// sixty seconds,
/// with the words an error would use.
/// Why:
/// The script answers at once,
/// so the bound is a guard against a hang and never a measurement of the work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aBound = (): Bound => ({ limit: 60_000, what: 'the test task', rerun: 'the test task' })
/// ```
fn a_bound() -> Bound {
    // What:     `Bound { .. }` is the record of a deadline and the words around it; `Duration::from_secs` builds the
    //           span, and `to_string` allocates the owned text the record holds.
    // Why:      The run needs a deadline of its own and nothing else here is about time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { limit: 60_000, what: 'the test task', rerun: 'the test task' };
    // ```
    return Bound {
        limit: std::time::Duration::from_secs(60),
        what: "the test task".to_string(),
        rerun: "the test task".to_string(),
    };
}

/// What:
/// `struct Ran` is what one run of the task answered:
/// its status in the shell's own numbering,
/// and the two streams it wrote.
/// Why:
/// Every control asserts on the same three things,
/// so one value carries them from the run to the assertions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Ran = { status: number; stdout: string; stderr: string };
/// ```
struct Ran {
    /// What:
    /// `status: i32` is the number the shell reports for the process,
    /// where the siblings are `ExitStatus` (which also carries a signal),
    /// and `Option<i32>` (which is what the standard library answers with,
    /// and is `None` for a process a signal ended).
    /// Why:
    /// A control compares it with a number it names,
    /// and this task never ends a run by a signal.
    status: i32,
    /// What:
    /// `stdout: String` is the text the run wrote to standard output,
    /// owned by this record.
    /// Why:
    /// The whole-run arm writes nextest's own output there.
    stdout: String,
    /// What:
    /// `stderr: String` is the text the run wrote to standard error,
    /// owned by this record.
    /// Why:
    /// Every ending of this task is printed on standard error.
    stderr: String,
    /// What:
    /// `calls: String` is the stand-in cargo's record,
    /// including the runtime directory and bus address it was given.
    /// Why:
    /// A control reads the environment the host cargo run received without depending on this process's environment.
    calls: String,
    /// What:
    /// `podman_calls: String` is the stand-in podman's record.
    /// Why:
    /// A control proves the task asked podman for a container when its own runtime marker is set.
    podman_calls: String,
}

/// What:
/// `fn the_test_tasks_script() -> String` reads this package's `BUILD` and answers the program its `test` and
/// `test:push-check` tasks run,
/// whether the target carries the script inline or names `bin/test-suite.ts`.
/// Why:
/// The controls must drive the words a person's run runs,
/// and a copy of the script here would pass after the target had changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theTestTasksScript(): string  // reads BUILD target test's script, inline -e or bin/test-suite.ts
/// ```
fn the_test_tasks_script() -> String {
    // What: Read the target from the checkout nextest chose for this run.
    // Why: The target lives beside this crate's manifest, and a test's working directory is not that folder.
    let file: PathBuf = crate::test_scratch::crate_folder().join("BUILD");
    let text: String = fs::read_to_string(&file).expect("read this package's BUILD");
    let target_start: usize = text
        .find("    name=\"test\",\n")
        .expect("a target named test in BUILD");
    let block_start: usize = text[..target_start]
        .rfind("adhoc_tool(")
        .expect("the test target opens with adhoc_tool(");
    let block_end: usize = text[target_start..]
        .find("\n)")
        .expect("the test target closes on its own line");
    let block: &str = &text[block_start..target_start + block_end];
    let marker: &str = "args=[\"--input-type=module-typescript\", \"-e\", ";
    if let Some(marker_at) = block.find(marker) {
        let quoted_start: usize = marker_at + marker.len();
        let bytes: &[u8] = block.as_bytes();
        let mut at: usize = quoted_start + 1;
        let mut escaped: bool = false;
        while at < bytes.len() {
            let byte: u8 = bytes[at];
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                break;
            }
            at += 1;
        }
        let quoted: &str = &block[quoted_start..=at];
        let script: String =
            serde_json::from_str(quoted).expect("the -e argument is a JSON string");
        return script;
    }
    assert!(
        block.contains("args=[\"bin/test-suite.ts\"]"),
        "the test target names neither an inline -e script nor bin/test-suite.ts"
    );
    // What: Read the shared task program from the checkout nextest chose for this run.
    // Why: The program lives beside this crate's manifest, and a test's working directory is not that folder.
    let script_file: PathBuf = crate::test_scratch::crate_folder().join("bin/test-suite.ts");
    let script_text: String =
        fs::read_to_string(&script_file).expect("read this package's bin/test-suite.ts");
    // What: Drop the shebang line, which `node --eval` refuses as source.
    // Why: The task runs the file directly, while this control passes its text to `node --eval`.
    return script_text
        .lines()
        .filter(|line| return !line.starts_with("#!"))
        .collect::<Vec<&str>>()
        .join("\n");
}

/// What:
/// `fn the_standin_for_cargo() -> String` builds the text of the stand-in program named `cargo`:
/// it records every call,
/// reads which of the task's four runs it is being asked for,
/// and answers nextest's own shape of output and status for that run and for the state the control names.
/// Why:
/// No control may run the real suite,
/// and the task reads its answers out of nextest's summary line and out of a test's own not-run line,
/// so the stand-in answers in those two shapes and nothing else.
/// A stand-in:
/// no claim about real cargo,
/// about nextest,
/// or about a host rests on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theStandinForCargo(): string  // a POSIX shell program, written to disk by the fixture
/// ```
fn the_standin_for_cargo() -> String {
    // What:     `format!` fills the stand-in's text with the names and the reason this file states once, so the shell
    //           program and the assertions cannot disagree about them; the shell reads `$*`, `${...}`-free, so no brace
    //           of the template collides with the program's own text.
    // Why:      A second copy of a test's name inside a shell string is a number or a name that can drift.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `#!/bin/sh\nprintf '%s\\n' "$*" >> "$CARGO_SHADOW_TEST_TASK_CALLS"\n...`;
    // ```
    return format!(
        "#!/bin/sh\n\
printf '%s\\n' \"$*\" >> \"$CARGO_SHADOW_TEST_TASK_CALLS\"\n\
printf 'XDG=%s DBUS=%s\\n' \"$XDG_RUNTIME_DIR\" \"$DBUS_SESSION_BUS_ADDRESS\" >> \"$CARGO_SHADOW_TEST_TASK_CALLS\"\n\
if [ \"$CARGO_SHADOW_TEST_TASK_STANDIN\" = leaves-a-closed-folder ] && [ ! -d \"$XDG_RUNTIME_DIR/closed\" ]; then\n\
  mkdir -p \"$XDG_RUNTIME_DIR/closed/inner\"\n\
  : > \"$XDG_RUNTIME_DIR/closed/inner/file\"\n\
  chmod 000 \"$XDG_RUNTIME_DIR/closed/inner\"\n\
  chmod 500 \"$XDG_RUNTIME_DIR/closed\"\n\
fi\n\
case \" $* \" in\n\
  *\" nextest list \"*) kind=list ;;\n\
  *\" --failure-output=final -E \"*) kind=report ;;\n\
  *\" --failure-output=final \"*) kind=learned ;;\n\
  *\" -E \"*) kind=question ;;\n\
  *) kind=whole ;;\n\
esac\n\
if [ \"$kind\" = list ]; then\n\
  printf '{{\"rust-build-meta\":{{\"target-directory\":\"%s\",\"non-test-binaries\":{{}}}},\"rust-suites\":{{\"fake\":{{\"testcases\":{{\"{question}\":{{}},\"{other}\":{{}}}},\"binary-path\":\"/tmp/fake-test-binary\"}}}}}}\\n' \"$PWD\"\n\
  exit 0\n\
fi\n\
if [ \"$kind\" = question ]; then\n\
  if [ \"$CARGO_SHADOW_TEST_TASK_STANDIN\" = delegated ] || [ \"$CARGO_SHADOW_TEST_TASK_STANDIN\" = delegated-left-out ]; then\n\
    printf 'Summary [   0.010s] 1 test run: 1 passed, 0 failed, 0 skipped\\n'\n\
    exit 0\n\
  fi\n\
  printf '{prefix}{question}]: {reason}\\n'\n\
  printf '{prefix}{other}]: {reason}\\n'\n\
  printf 'Summary [   0.010s] 1 test run: 0 passed, 1 failed, 0 skipped\\n'\n\
  exit {failed}\n\
fi\n\
if [ \"$kind\" = whole ]; then\n\
  if [ \"$CARGO_SHADOW_TEST_TASK_STANDIN\" = delegated-left-out ]; then\n\
    printf '        FAIL [   0.010s] (   1/4) fake {question}\\n'\n\
    printf '        FAIL [   0.010s] (   2/4) fake {other}\\n'\n\
    printf '{prefix}{question}]: {reason}\\n'\n\
    printf '{prefix}{other}]: {reason}\\n'\n\
    printf '{prefix}a_control_that_printed_the_line_and_passed]: {reason}\\n'\n\
    printf 'Summary [   0.010s] 4 tests run: 2 passed, 2 failed, 0 skipped\\n'\n\
    exit {failed}\n\
  fi\n\
  printf 'Summary [   0.010s] 4 tests run: 4 passed, 0 failed, 0 skipped\\n'\n\
  exit 0\n\
fi\n\
if [ \"$kind\" = learned ]; then\n\
  printf '        FAIL [   0.010s] (   1/4) fake {question}\\n'\n\
  printf '        FAIL [   0.010s] (   2/4) fake {other}\\n'\n\
  printf '{prefix}{question}]: {reason}\\n'\n\
  printf '{prefix}{other}]: {reason}\\n'\n\
  printf '{prefix}a_control_that_printed_the_line_and_passed]: {reason}\\n'\n\
  printf 'Summary [   0.010s] 4 tests run: 2 passed, 2 failed, 0 skipped\\n'\n\
  exit {failed}\n\
fi\n\
if [ \"$CARGO_SHADOW_TEST_TASK_STANDIN\" = left-out-and-failed ]; then\n\
  printf 'Summary [   0.010s] 2 tests run: 1 passed, 1 failed, 2 skipped\\n'\n\
  exit {failed}\n\
fi\n\
printf 'Summary [   0.010s] 2 tests run: 2 passed, 0 failed, 2 skipped\\n'\n\
exit 0\n",
        prefix = NOT_RUN_PREFIX,
        question = LEFT_OUT[0],
        other = LEFT_OUT[1],
        reason = THE_STANDINS_REASON,
        failed = FAILED_TEST_STATUS,
    );
}

/// What:
/// `fn the_standin_for_podman() -> String` builds a stand-in for `podman` that records the call and answers 127,
/// which no podman run answers.
/// Why:
/// A control of the own-runtime marker must not start a real container,
/// and the record shows that the task asked for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theStandinForPodman(): string
/// ```
fn the_standin_for_podman() -> String {
    return "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$CARGO_SHADOW_TEST_TASK_PODMAN_CALLS\"\nexit 127\n".to_string();
}

/// What:
/// `fn the_standin_for_a_manager(program: &str) -> String` builds a stand-in named for one of the two manager
/// programs:
/// it records the call and answers 3,
/// which neither manager ever answers.
/// Why:
/// A control must start no service manager,
/// and a task that asked one would be shown by this record rather than by a manager on this machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theStandinForAManager(program: string): string
/// ```
fn the_standin_for_a_manager(program: &str) -> String {
    // What:     The program's name stands in the message the stand-in prints, so a reader of a failed control knows
    //           which of the two would have been asked.
    // Why:      A record alone does not say which manager program the task reached for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `#!/bin/sh\nprintf '%s\\n' "$0 $*" >> "$CARGO_SHADOW_TEST_TASK_MANAGER_CALLS"\nexit 3\n`;
    // ```
    return format!(
        "#!/bin/sh\n\
printf '%s\\n' \"{program} $*\" >> \"$CARGO_SHADOW_TEST_TASK_MANAGER_CALLS\"\n\
exit 3\n",
        program = program,
    );
}

/// What:
/// `fn write_a_program(path: &Path, text: &str)` writes one stand-in and gives it mode `0755`.
/// Why:
/// A file without its execute bit is passed over by a search of `PATH`,
/// so a stand-in written without one would make a control pass while nothing ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeAProgram(path: string, text: string): void  // fs.writeFileSync + fs.chmodSync(path, 0o755)
/// ```
fn write_a_program(
    path: &Path,
    text: &str,
) {
    // What:     `fs::write` writes the text over the file, making it if it is absent.
    // Why:      Each control starts from a folder of its own, so there is nothing to preserve.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.writeFileSync(path, text);
    // ```
    fs::write(path, text).expect("write a stand-in program");
    // What:     `Permissions::from_mode` builds the mode word from the number `0o755`, and `set_permissions` applies it.
    // Why:      The mode is what makes the file a program a `PATH` search runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.chmodSync(path, 0o755);
    // ```
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))
        .expect("make the stand-in executable");
}

/// What:
/// `fn run_the_task(state: &str) -> Ran` runs the plain `test` task in the named stand-in state.
/// Why:
/// The controls of the plain task name only the state they vary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runTheTask(state: string): Ran  // runTheTaskFor(TEST_TASK, state)
/// ```
fn run_the_task(state: &str) -> Ran {
    return run_the_task_for("//package/cargo-shadow/cli:test", state, false);
}

/// `fn run_the_task_for(task: &str, state: &str) -> Ran` makes a folder of its own,
/// writes the three stand-ins and the two directories a program of this account expects,
/// and runs the task's own script under the named task with `PATH` beginning at the stand-ins.
/// Why:
/// Every control differs only in the task and state it names,
/// so the fixture lives here once,
/// and a control that forgot one of these settings would write under the account's `HOME` or reach a real manager.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runTheTaskFor(task: string, state: string): Ran  // mkdtemp, write stand-ins, spawnSync('node', ['--input-type=module-typescript', '--eval', script], { env })
/// ```
fn run_the_task_for(
    task: &str,
    state: &str,
    own_runtime: bool,
) -> Ran {
    // What:     `scratch()` is the empty folder this control owns, removed when the guard drops.
    // Why:      The stand-ins, a `HOME` and the task's kept output all live in it, and none of them outlives the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch();
    // ```
    let folder: tempfile::TempDir = scratch();
    // What:     `join("bin")` is the folder the three stand-ins are written into.
    // Why:      `PATH` names one folder, so a single entry shadows all three programs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const programs = path.join(folder.path(), 'bin');
    // ```
    let programs: PathBuf = folder.path().join("bin");
    // What:     `create_dir_all` makes the folder and any parent it needs.
    // Why:      The task starts before any file below it has been written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.mkdirSync(programs, { recursive: true });
    // ```
    fs::create_dir_all(&programs).expect("make the stand-ins' folder");
    // What:     `join("home")` is the account's home directory for the run, and `join("runtime")` the runtime
    //           directory the launcher of a scope would look in.
    // Why:      The task and anything it starts read both from the environment, and neither may name the account's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = path.join(folder.path(), 'home');
    // const runtime = path.join(folder.path(), 'runtime');
    // ```
    let home: PathBuf = folder.path().join("home");
    let runtime: PathBuf = folder.path().join("runtime");
    let account_runtime: PathBuf = folder.path().join("account-runtime");
    // What:     Two more `create_dir_all` calls make those two folders.
    // Why:      A program handed a directory that does not exist answers differently from one handed a real one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.mkdirSync(home, { recursive: true });
    // fs.mkdirSync(runtime, { recursive: true });
    // ```
    fs::create_dir_all(&home).expect("make the run's home directory");
    fs::create_dir_all(&runtime).expect("make the run's runtime directory");
    fs::create_dir_all(&account_runtime).expect("make the account runtime sentinel");
    // What:     The two record files are named once and read afterwards.
    // Why:      The control proves the task asked no manager, and that proof is a file that stays empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const calls = path.join(folder.path(), 'cargo-calls.log');
    // const managerCalls = path.join(folder.path(), 'manager-calls.log');
    // ```
    let calls: PathBuf = folder.path().join("cargo-calls.log");
    let manager_calls: PathBuf = folder.path().join("manager-calls.log");
    let podman_calls: PathBuf = folder.path().join("podman-calls.log");
    // What:     `write_a_program` is called for `cargo` and for each of the two manager programs.
    // Why:      All three are first on `PATH`, so nothing the task starts reaches the real one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeAProgram(path.join(programs, 'cargo'), theStandinForCargo());
    // writeAProgram(path.join(programs, 'systemctl'), theStandinForAManager('systemctl'));
    // writeAProgram(path.join(programs, 'systemd-run'), theStandinForAManager('systemd-run'));
    // ```
    write_a_program(&programs.join("cargo"), &the_standin_for_cargo());
    write_a_program(&programs.join("podman"), &the_standin_for_podman());
    write_a_program(
        &programs.join("systemctl"),
        &the_standin_for_a_manager("systemctl"),
    );
    write_a_program(
        &programs.join("systemd-run"),
        &the_standin_for_a_manager("systemd-run"),
    );
    // What:     `std::env::var("PATH")` reads the path list this test was started with, which holds node;
    //           `format!` puts the stand-ins' folder in front of it.
    // Why:      `node` must still be found, and `cargo` must not be.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = `${programs}:${process.env.PATH}`;
    // ```
    let path: String = format!(
        "{}:{}",
        programs.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    // What:     `the_test_tasks_script()` answers the program as owned text, kept in a variable so the borrow below
    //           outlives the argument list.
    // Why:      An array of arguments cannot mix a borrowed string literal with a temporary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = theTestTasksScript();
    // ```
    let script: String = the_test_tasks_script();
    // What:     `Command::new("node")` is the program the task's `shell` line names, and the two arguments are the mode
    //           and the program, exactly as mise passes them.
    // Why:      A control that ran the script another way would not be the task's own invocation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command('node').args(['--input-type=module-typescript', '--eval', script]);
    // ```
    let mut command: std::process::Command = std::process::Command::new("node");
    command.args(["--input-type=module-typescript", "--eval", script.as_str()]);
    // What:     `current_dir` is the folder the task runs in, so the run's own kept output lands below it.
    // Why:      A failing run writes its whole output to `target/test-runs` under the working directory, and that folder
    //           must be the control's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.cwd(folder.path());
    // ```
    command.current_dir(folder.path());
    // What:     `env` sets the four variables the run reads, marks whether this is the push-check task, `env_remove`
    //           takes the session bus away, and `state` is the stand-in's own answer.
    // Why:      The bus address would let anything the task started ask this machine's session bus, even with a `HOME` of
    //           its own, which the driver's rules forbid for this machine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.env('HOME', home).env('XDG_RUNTIME_DIR', runtime).env('PATH', path)
    //   .env('CARGO_SHADOW_PUSH_CHECK', task === PUSH_CHECK_TASK ? '1' : '0')
    //   .env('CARGO_SHADOW_TEST_TASK_STANDIN', state).env('CARGO_SHADOW_TEST_TASK_CALLS', calls)
    //   .env('CARGO_SHADOW_TEST_TASK_MANAGER_CALLS', managerCalls).envDelete('DBUS_SESSION_BUS_ADDRESS');
    // ```
    command.env("HOME", &home);
    if own_runtime {
        command.env("XDG_RUNTIME_DIR", &account_runtime);
        command.env(
            "DBUS_SESSION_BUS_ADDRESS",
            "unix:path=/sentinel/account-bus",
        );
        command.env("CARGO_SHADOW_TESTS_OWN_RUNTIME", "1");
    } else {
        command.env("XDG_RUNTIME_DIR", &runtime);
        command.env_remove("DBUS_SESSION_BUS_ADDRESS");
        command.env_remove("CARGO_SHADOW_TESTS_OWN_RUNTIME");
    }
    command.env(
        "CARGO_SHADOW_PUSH_CHECK",
        if task == "//package/cargo-shadow/cli:test:push-check" {
            "1"
        } else {
            "0"
        },
    );
    command.env("PATH", &path);
    command.env("CARGO_SHADOW_TEST_TASK_STANDIN", state);
    command.env("CARGO_SHADOW_TEST_TASK_CALLS", &calls);
    command.env("CARGO_SHADOW_TEST_TASK_MANAGER_CALLS", &manager_calls);
    command.env("CARGO_SHADOW_TEST_TASK_PODMAN_CALLS", &podman_calls);
    // What:     `run_once` runs it under the bound in the containment it is handed, and `expect` panics with our message where
    //           the program could not be started or outlived its bound; `.output` is the streams and the end it left.
    // Why:      A run that hung would hold the suite, and the process group keeps this machine's service manager out of the
    //           control's own run entirely.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = runOnce(command, undefined, aBound(), false, 'process-group').output;
    // ```
    let output: std::process::Output = run_once(
        &mut command,
        None,
        &a_bound(),
        false,
        None,
        &Containment::ProcessGroup,
    )
    .expect("run the test task's own program")
    .output;
    // What:     `String::from_utf8_lossy` reads each stream as text, replacing a byte that is not UTF-8, and `into_owned`
    //           copies it out of the borrowed view `Cow` hands back.
    // Why:      The assertions read text, and a message may hold a byte that is not text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stderr = output.stderr.toString('utf8');
    // ```
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
    // What:     `fs::read_to_string` reads the manager record, and `unwrap_or_default` answers empty text when the file was
    //           never made, which is what no call at all leaves.
    // Why:      A file that is absent and a file that is empty both mean that no manager was asked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const asked = fs.existsSync(managerCalls) ? fs.readFileSync(managerCalls, 'utf8') : '';
    // ```
    let asked: String = fs::read_to_string(&manager_calls).unwrap_or_default();
    // What:     `assert_eq!` fails the control with both texts when anything asked a manager.
    // Why:      No control may start a service manager, and this is the control of that.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(asked).toBe('');
    // ```
    assert_eq!(
        asked, "",
        "the test task asked a service manager, which no control may do: {asked}"
    );
    // What:     `output.status.code()` answers the shell's number for the program, or `None` where a signal ended it,
    //           and `unwrap_or(1)` substitutes this task's own error status.
    // Why:      A run ended by a signal ends no control's own run,
    //           and a control that read it as 0 would pass over a broken run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = output.status.code ?? 1;
    // ```
    let status: i32 = output.status.code().unwrap_or(1);
    // What:     `Ran { .. }` is this file's own record of one run; its tail position makes it the return value.
    // Why:      The control's assertions read all three fields.
    // Gotcha:
    // there is no trailing `;`, so this is the function's answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { status, stdout, stderr };
    // ```
    let recorded_calls: String = fs::read_to_string(&calls).unwrap_or_default();
    let recorded_podman_calls: String = fs::read_to_string(&podman_calls).unwrap_or_default();
    return Ran {
        status,
        stdout,
        stderr,
        calls: recorded_calls,
        podman_calls: recorded_podman_calls,
    };
}
//endregion

//region the controls
// What the region covers: one control per ending, each asserting its status and the line that names it.

/// What:
/// `fn the_ending_line(ran: &Ran) -> String` answers the line of the run's standard error that begins the ending's
/// own sentence,
/// and panics where the run printed none.
/// Why:
/// Every ending says in words which status it reached,
/// so a caller that reads only the status is not the only reader who can tell them apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theEndingLine(ran: Ran): string  // the stderr line starting with 'cargo-shadow tests: ending: '
/// ```
fn the_ending_line(ran: &Ran) -> String {
    // What:     `lines()` splits the text at newlines without keeping them, `find` takes the first line that starts with
    //           the prefix, and `map(str::to_string)` copies it into an owned `String`.
    // Why:      The line is what the caller reads, and its own words say which ending the run reached.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = ran.stderr.split('\n').find((l) => l.startsWith('cargo-shadow tests: ending: '));
    // ```
    let line: Option<String> = ran
        .stderr
        .lines()
        .find(|one: &&str| {
            return one.starts_with("cargo-shadow tests: ending: ");
        })
        .map(str::to_string);
    // What:     `unwrap_or_else` answers a message instead of the line when none was printed, so the panic below names what
    //           the run did print.
    // Why:      A control that only said "no line" would hide the run's own words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = line ?? `<no ending line; stderr was:\n${ran.stderr}>`;
    // ```
    let found: String = line.unwrap_or_else(|| {
        return format!("<no ending line; the run wrote:\n{}>", ran.stderr);
    });
    return found;
}

/// What:
/// `fn assert_the_ending(ran: &Ran, status: i32)` asserts that the run ended with `status` and that the line it printed
/// names that same status.
/// Why:
/// An ending is two things at once,
/// the status a script reads and the words a person reads,
/// and a control of one of them alone lets the other drift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertTheEnding(ran: Ran, status: number): void  // expect(ran.status).toBe(status); expect(theEndingLine(ran)).toContain(`(status ${status})`)
/// ```
fn assert_the_ending(
    ran: &Ran,
    status: i32,
) {
    // What:     `assert_eq!` fails with both numbers when the status is not the one this control expects.
    // Why:      The status is what a session or a script reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(ran.status).toBe(status);
    // ```
    assert_eq!(
        ran.status, status,
        "the task ended {} where this control expects {status}; the run wrote:\n{}\n{}",
        ran.status, ran.stdout, ran.stderr
    );
    // What:     The ending's line is read once, and its last words are the status in parentheses.
    // Why:      A person who reads the last lines of a run is told the same number a script reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(theEndingLine(ran)).toContain(`(status ${status}).`);
    // ```
    let line: String = the_ending_line(ran);
    // What:     `format!` builds the words the line must end with.
    // Why:      The line's own sentence is the ending's meaning, and the parentheses carry the number it means.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wanted = `(status ${status}).`;
    // ```
    let wanted: String = format!("(status {status}).");
    // What:     `ends_with` answers whether the line closes with those words.
    // Why:      Any other place for the number would let a line about one ending sit beside another's status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line.endsWith(wanted)).toBe(true);
    // ```
    assert!(
        line.ends_with(&wanted),
        "the ending's line does not name status {status}: {line}"
    );
}

/// What:
/// `fn a_whole_run_that_passed_ends_with_zero()` drives the arm where this host can give the tests a delegated control
/// group and the whole suite ran and passed.
/// Why:
/// The mended task must not turn a full run's success into the left-out status,
/// which is the one way a fix for the other ending could go wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ends 0 when the whole run passed', () => { assertTheEnding(runTheTask('delegated'), 0); });
/// ```
#[test]
fn a_whole_run_that_passed_ends_with_zero() {
    // What:     `run_the_task("delegated")` asks the stand-in for the host that answers the question with 0.
    // Why:      That is the state this machine is in, and its ending is the one a gate depends on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ran = runTheTask('delegated');
    // ```
    let ran: Ran = run_the_task("delegated");
    // What:     `assert_the_ending` checks the status and the line that names it.
    // Why:      A whole run's success must end 0, and it must say so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assertTheEnding(ran, 0);
    // ```
    assert_the_ending(&ran, 0);
}

/// What:
/// `fn a_delegated_run_that_left_out_failed_tests_keeps_the_suite_accounting_exact()` drives the gate path where the host
/// answers the question with 0,
/// two tests fail by naming themselves not run,
/// and a passing control prints the same wording.
/// Why:
/// The push-check task on GitHub's runner takes this path;
/// a passing control that prints the not-run line must not be listed as left out or count toward the accounting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('accepts a delegated run that left out exactly the failed not-run tests', () => { ... });
/// ```
#[test]
fn a_delegated_run_that_left_out_failed_tests_keeps_the_suite_accounting_exact() {
    let ran: Ran = run_the_task_for(
        "//package/cargo-shadow/cli:test:push-check",
        "delegated-left-out",
        false,
    );
    assert_the_ending(&ran, 0);
    assert!(
        ran.stderr.contains("2 tests will not run here")
            && !ran
                .stderr
                .contains("a_control_that_printed_the_line_and_passed")
            && ran.stderr.contains("the push-check task accepts"),
        "the delegated run did not leave out exactly the failed not-run tests or did not accept them; the run wrote:\n{}",
        ran.stderr
    );
}

/// What:
/// `fn a_degraded_run_whose_tests_passed_ends_with_the_status_of_its_own()` drives the arm where this host cannot give the
/// tests a delegated control group,
/// and every test that ran passed.
/// Why:
/// This is the ending the whole issue is about:
/// on `main` it ended 0,
/// the same status as a run of every test (issue 6439).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ends 69 when tests were left out and none failed', () => { const ran = runTheTask('left-out'); assertTheEnding(ran, TESTS_LEFT_OUT_STATUS); expect(ran.stderr).toContain('2 tests will not run here'); });
/// ```
#[test]
fn a_degraded_run_whose_tests_passed_ends_with_the_status_of_its_own() {
    // What:     `run_the_task("left-out")` asks the stand-in for a host whose question fails, whose run leaves two tests
    //           out and whose report run passes everything.
    // Why:      That is the state a container and a check with no user manager are in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ran = runTheTask('left-out');
    // ```
    let ran: Ran = run_the_task("left-out");
    // What:     The ending must be the left-out status, and its line must name it.
    // Why:      A caller that reads only the status learns from this number that tests did not run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assertTheEnding(ran, TESTS_LEFT_OUT_STATUS);
    // ```
    assert_the_ending(&ran, TESTS_LEFT_OUT_STATUS);
    // What:     `format!` builds the sentence the task prints before it runs the report run, and `contains` asks whether the
    //           run wrote it.
    // Why:
    //           The issue asks that the run says in words what it left out, and the count is part of that.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(ran.stderr).toContain(`2 tests will not run here`);
    // ```
    let counted: String = format!("{} tests will not run here", LEFT_OUT.len());
    // What:     `assert!` fails with the run's own words when the sentence is absent.
    // Why:      A status alone does not say what was left out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(ran.stderr.includes(counted)).toBe(true);
    // ```
    assert!(
        ran.stderr.contains(&counted),
        "the degraded run did not say how many tests it left out; the run wrote:\n{}",
        ran.stderr
    );
}

/// What:
/// `fn a_run_that_failed_keeps_the_failure_status()` drives the arm where tests were left out and one of the tests that
/// ran failed.
/// Why:
/// A caller that learns to accept the left-out status must still hear about a failure,
/// so the failure's own status outranks it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ends 100 when a test failed', () => { assertTheEnding(runTheTask('left-out-and-failed'), FAILED_TEST_STATUS); });
/// ```
#[test]
fn a_run_that_failed_keeps_the_failure_status() {
    // What:     `run_the_task("left-out-and-failed")` asks the stand-in for the same degraded host with one failure in the
    //           report run.
    // Why:      That is the arm where two endings meet, and the failure is the one that must be read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ran = runTheTask('left-out-and-failed');
    // ```
    let ran: Ran = run_the_task("left-out-and-failed");
    // What:     The ending must be nextest's failed-test status, and its line must say so.
    // Why:      A degraded run with a failure is never acceptable, whatever a caller does with the left-out status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assertTheEnding(ran, FAILED_TEST_STATUS);
    // ```
    assert_the_ending(&ran, FAILED_TEST_STATUS);
}

/// What:
/// `fn the_push_check_task_accepts_a_degraded_run_only_after_naming_its_tests()` drives the arm where this host cannot
/// give the tests a delegated control group and the push-check task ran.
/// Why:
/// Pants maps any nonzero task status to its own failure status,
/// so the push-check task reports success for a degraded run whose own ending is 69,
/// after printing every test it left out and its reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reports status 0 for the push-check task on a degraded run', () => { const ran = runTheTaskFor(PUSH_CHECK_TASK, 'left-out'); assertTheEnding(ran, 0); expect(ran.stderr).toContain('2 tests will not run here'); });
/// ```
#[test]
fn the_push_check_task_accepts_a_degraded_run_only_after_naming_its_tests() {
    let ran: Ran = run_the_task_for(
        "//package/cargo-shadow/cli:test:push-check",
        "left-out",
        false,
    );
    assert_the_ending(&ran, 0);
    assert!(
        ran.stderr.contains("2 tests will not run here")
            && ran.stderr.contains("the push-check task accepts"),
        "the push-check task did not name the tests it left out and say it accepted them; the run wrote:\n{}",
        ran.stderr
    );
}

/// What:
/// `fn the_push_check_task_keeps_a_failed_test_status()` drives the push-check task where one test that ran failed.
/// Why:
/// Accepting the left-out ending must never turn a failed test into success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps 100 for the push-check task when a test failed', () => { assertTheEnding(runTheTaskFor(PUSH_CHECK_TASK, 'left-out-and-failed'), 100); });
/// ```
#[test]
fn the_push_check_task_keeps_a_failed_test_status() {
    let ran: Ran = run_the_task_for(
        "//package/cargo-shadow/cli:test:push-check",
        "left-out-and-failed",
        false,
    );
    assert_the_ending(&ran, FAILED_TEST_STATUS);
}

/// What:
/// `fn the_task_refuses_arguments_after_a_double_dash()` drives the arm where a person passes a word after `--`.
/// Why:
/// The task takes no arguments and must refuse them before running the suite,
/// so a filter cannot silently run every test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses arguments after --', () => { const word = 'a_filter'; const output = spawn('node', ['bin/test-suite.ts', word]); expect(output.status).toBe(1); expect(output.stderr).toContain('takes no arguments'); });
/// ```
#[test]
fn the_task_refuses_arguments_after_a_double_dash() {
    // What:     Run the real task script with one word after it, as mise does for a word after `--`.
    // Why:      The guard must answer before the suite is asked anything, so no stand-in cargo is needed.
    let script: PathBuf = crate::test_scratch::crate_folder().join("bin/test-suite.ts");
    let word: &str = "a_filter";
    let output: std::process::Output = std::process::Command::new("node")
        .arg(&script)
        .arg(word)
        .output()
        .expect("run the task script with a word after it");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(
        output.status.code(),
        Some(1),
        "the task did not refuse {word}; it wrote:\n{stderr}"
    );
    assert!(
        stderr.contains("takes no arguments")
            && stderr.contains(word)
            && stderr.contains("none of its body ran"),
        "the task refusal did not name the word or say its body did not run; it wrote:\n{stderr}"
    );
}

/// What:
/// `fn the_test_task_gives_host_tests_a_disposable_runtime_and_asks_no_session_bus()` drives the arm where the `test`
/// target carries its own runtime marker beside a sentinel account runtime and a sentinel session bus.
/// Why:
/// The task must pass the host cargo run a runtime directory under its own `target/test-runs` and no session bus,
/// and must ask podman for a container for the tests that need a user manager.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('gives host tests a disposable runtime and asks no session bus', () => { ... });
/// ```
#[test]
fn the_test_task_gives_host_tests_a_disposable_runtime_and_asks_no_session_bus() {
    let ran: Ran = run_the_task_for("//package/cargo-shadow/cli:test", "left-out", true);
    assert_the_ending(&ran, TESTS_LEFT_OUT_STATUS);
    assert!(
        !ran.podman_calls.is_empty(),
        "the task did not ask podman for a container:\n{}",
        ran.stderr
    );
    let runtime_lines: Vec<&str> = ran
        .calls
        .lines()
        .filter(|line: &&str| return line.starts_with("XDG="))
        .collect();
    assert!(
        !runtime_lines.is_empty(),
        "the task ran no cargo command whose environment was recorded:\n{}",
        ran.stderr
    );
    for line in runtime_lines {
        let rest: &str = line
            .strip_prefix("XDG=")
            .expect("a recorded environment line starts with XDG=");
        let (runtime, bus) = rest
            .split_once(" DBUS=")
            .expect("a recorded environment line names both variables");
        assert_eq!(
            bus, "",
            "the host cargo run was given a session bus address: {line}"
        );
        assert!(
            runtime.contains("/target/test-runs/cargo-shadow-tests-runtime-"),
            "the host cargo run did not receive the disposable runtime directory: {line}"
        );
        assert!(
            !runtime.contains("account-runtime"),
            "the host cargo run received the account's runtime directory: {line}"
        );
    }
}

/// What:
/// `fn a_folder_a_test_left_closed_changes_no_ending()` lets the stand-in for the tests leave a folder nobody may read,
/// with a file in it,
/// where the task cleans up afterwards.
/// Why:
/// The removal of such a folder is refused until somebody opens it,
/// and a removal that throws replaces the ending the tests earned:
/// a run at GitHub whose 1831 tests had all passed ended red that way on 2026-12-24.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ends as the tests ended although one left a closed folder', () => { ... });
/// ```
#[test]
fn a_folder_a_test_left_closed_changes_no_ending() {
    let ran: Ran = run_the_task_for(
        "//package/cargo-shadow/cli:test",
        "leaves-a-closed-folder",
        true,
    );
    assert_the_ending(&ran, TESTS_LEFT_OUT_STATUS);
    assert!(
        !ran.stderr.contains("stays behind") && !ran.stderr.contains("could not be opened"),
        "the task did not remove the folder it was left with:\n{}",
        ran.stderr
    );
}

/// What:
/// `fn kept_log_path_for(stderr: &str, prefix: &str) -> String` finds the line in `stderr` that starts with `prefix`
/// and returns the path after it.
/// Why:
/// A degraded run that fails writes two kept logs back to back in the same second,
/// so the control below reads both printed paths to prove neither overwrites the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keptLogPathFor(stderr: string, prefix: string): string { ... }
/// ```
fn kept_log_path_for(
    stderr: &str,
    prefix: &str,
) -> String {
    // What:     `for line in stderr.lines()` walks every line of the run's standard error.
    // Why:      Each kept-output notice stands on its own line.
    for line in stderr.lines() {
        // What:     `strip_prefix(prefix)` returns `Some(rest)` when `line` starts with `prefix`, and `None` otherwise.
        // Why:      The rest of the line is the exact path the task printed for that kept log.
        if let Some(rest) = line.strip_prefix(prefix) {
            // What:     `rest.trim().to_string()` allocates an owned `String` without surrounding whitespace.
            // Why:      The caller compares the two paths after this function returns.
            return rest.trim().to_string();
        }
    }
    // What:     `panic!` ends the test when no line carried the expected notice.
    // Why:      A failing degraded run must print both kept-log paths.
    panic!("no line started with {prefix:?} in:\n{stderr}");
}

/// What:
/// `fn a_degraded_run_that_failed_keeps_both_logs_at_distinct_paths()` proves that a failing degraded run writes its
/// discovery log and its report log to two different paths instead of clobbering the first with the second.
/// Why:
/// Both `keep` calls run back to back in the same second under the same process id;
/// without a distinct role suffix in each filename,
/// the second write overwrites the first log on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps discovery and report logs at distinct paths', () => { ... });
/// ```
#[test]
fn a_degraded_run_that_failed_keeps_both_logs_at_distinct_paths() {
    // What:     Run the stand-in degraded failure arm so the task saves both the discovery run and the report run.
    // Why:      That is the arm that calls `keep` twice in a row.
    let ran: Ran = run_the_task("left-out-and-failed");
    // What:     Read the path printed for the discovery run.
    // Why:      This must differ from the report run's path.
    let discovery_path: String = kept_log_path_for(
        &ran.stderr,
        "cargo-shadow tests: the whole output of the run that looked for the tests this host cannot run is in ",
    );
    // What:     Read the path printed for the failing report run.
    // Why:      This must differ from the discovery run's path.
    let report_path: String = kept_log_path_for(
        &ran.stderr,
        "cargo-shadow tests: the whole output of this failing run is in ",
    );
    // What:     `assert_ne!` fails when both notices name the exact same file.
    // Why:      Writing both logs to one path loses the discovery run's output.
    assert_ne!(
        discovery_path, report_path,
        "both kept-log notices named the same path, overwriting the discovery log:\n{}",
        ran.stderr
    );
}
//endregion
