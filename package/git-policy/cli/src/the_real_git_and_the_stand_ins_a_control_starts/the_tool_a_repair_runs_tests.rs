//! Finding a program on a search path and running it with a limit:
//! found,
//! missing,
//! not executable,
//! succeeded,
//! failed with its output,
//! stopped at the limit,
//! run in the named directory with the added variables.

use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::Capture;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::measuring_progress_of_a_program_and_what_it_started::Patience;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command::patience_of;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command::run_tool;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command::run_tool_reaping;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command_the_childs_end::reap_within_stop_grace;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command_words::failure_text;
use std::ffi::OsString;
use std::path::Path;
use std::path::PathBuf;
use std::process::Child;
use std::process::Command;
use std::process::Stdio;
use std::time::Instant;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command_answers::ToolCommand;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command_answers::ToolEnd;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command_answers::ToolLimits;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command_answers::ToolRun;
#[cfg(test)]
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command_the_childs_end::WAIT_FAILS_ONCE_THIS_FILE_EXISTS;
#[cfg(test)]
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command_the_childs_end::reap_within;
#[cfg(test)]
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command_words::OUTPUT_TAIL_BYTES;
#[cfg(test)]
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command_words::notices_said;
#[cfg(test)]
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command_words::tail_of;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
/// Import the span of time these controls write their bounds as.
/// A control file spells its own imports,
/// so this one is named here rather than taken from the module above,
/// and `std::time::SystemTime` is the wall clock these controls never read.
use std::time::Duration;

/// A limit long enough that no control reaches it unless the control is about the limit.
const GENEROUS: Duration = Duration::from_secs(60);

/// A ceiling no control reaches unless the control is about the ceiling.
const ROOMY: Duration = Duration::from_secs(3600);

/// What:
///  The bound after which a tool of these controls would be announced,
///  which none of them is about:
///  an hour,
///  so no tool a control here waits for is announced while it waits.
/// Why:
///  A notice inside a control puts a line on the descriptor the notice writes and makes a run's own output say
///  something no control asked for,
///  so the notice's own control below names the short bound it waits out and every other control names this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_NOTICE_INSIDE_A_CONTROL = 3_600_000;
/// ```
const NO_NOTICE_INSIDE_A_CONTROL: Duration = Duration::from_secs(3600);

/// What:
///  The longest a tool's start is given in these controls,
///  which none of them is about.
/// Why:
///  The fixture programs here answer their start at once,
///  and the two controls about a start that never answers name their own bound in milliseconds.
const A_START_NO_CONTROL_REACHES: Duration = Duration::from_secs(60);

/// What:
///  The bound after which a tool is announced in the two controls that read a notice,
///  which is short enough for a control to wait out.
/// Why:
///  A control that never sees the notice cannot prove what the notice does,
///  so the two that do name this one,
///  and every other control names the hour above so nothing is announced while it measures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // 2_000 ms, which is two seconds and the shortest a notice here is given.
/// ```
const THE_NOTICE_BOUND_A_CONTROL_WAITS_OUT: Duration = Duration::from_secs(2);

/// What:
///  The longest a notice's write is given in these controls,
///  which none of them is about.
/// Why:
///  The one control about a descriptor nobody drains gives its own value,
///  and every other control's notice has an ordinary standard error to write to.
const A_NOTICE_WRITE_NO_CONTROL_REACHES: Duration = Duration::from_millis(250);

/// What:
///  The limits of a control that is about the quiet window only.
/// Why:
///   The three bounds about the notice and the start stay the values no control here reaches,
///  so such a control measures the window it is about,
///  and a control that is about one of those names its own value instead.
///  The connected window is the same figure as the quiet window,
///  so no control meets a second one by accident.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const limits = (window) => ({ window, connectedWindow: window, ceiling: ROOMY, noticeAfter: NO_NOTICE_INSIDE_A_CONTROL, start: A_START_NO_CONTROL_REACHES, noticeWriteCeiling: A_NOTICE_WRITE_NO_CONTROL_REACHES });
/// ```
fn limits(window: Duration) -> ToolLimits {
    return ToolLimits {
        window,
        connected_window: window,
        ceiling: ROOMY,
        notice_after: NO_NOTICE_INSIDE_A_CONTROL,
        start: A_START_NO_CONTROL_REACHES,
        notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
    };
}

/// The window a control gives the clock for a tool that holds a connection open,
///  which is neither the quiet window nor the program's own figure.
const CONNECTED: Duration = Duration::from_millis(400);

/// How long a control waits for the stand-in's connection to arrive,
/// which only stops a hang.
const CONNECTION_PATIENCE: Duration = Duration::from_secs(20);

/// The pause between two looks for the stand-in's connection.
const SETTLE: Duration = Duration::from_millis(5);

/// A limit short enough to wait out.
const BRIEF: Duration = Duration::from_millis(300);

/// The status the failing fixture exits with.
const FAILING_STATUS: i32 = 7;

/// How long the slow fixture would sleep if nothing stopped it;
/// far past any limit used here.
const SLOW_SECONDS: u64 = 30;

/// The program runs in the named directory with the added variable,
/// and a zero status is a success.
#[test]
fn runs_in_the_directory_with_the_variables_and_reports_success() {
    let root: PathBuf = fixture("runs-success");
    let program: PathBuf = root.join("tool");
    let record: PathBuf = root.join("record");
    executable(
        program.as_path(),
        format!(
            "#!/bin/sh\npwd -P > '{}'\nprintf '%s' \"$REPAIR_PROBE\" >> '{}'\n",
            record.display(),
            record.display()
        )
        .as_bytes(),
    );
    let command: ToolCommand = ToolCommand {
        arguments: Vec::new(),
        directory: root.clone(),
        set: vec![(OsString::from("REPAIR_PROBE"), OsString::from("kept"))],
    };
    let run: ToolRun = run_tool(program.as_path(), &command, limits(GENEROUS));
    assert_eq!(run.end, ToolEnd::Succeeded);
    let recorded: String = std::fs::read_to_string(&record).expect("record");
    assert!(
        recorded.starts_with(root.to_str().expect("utf8 root")),
        "ran in {recorded}"
    );
    assert!(recorded.ends_with("kept"), "variable missing in {recorded}");
    remove(&root);
}

/// A failing status names itself and carries the tail of the output the program printed.
#[test]
fn reports_a_failure_with_its_status_and_output() {
    let root: PathBuf = fixture("runs-failure");
    let program: PathBuf = root.join("tool");
    executable(
        program.as_path(),
        format!("#!/bin/sh\necho 'reason printed on stderr' >&2\nexit {FAILING_STATUS}\n")
            .as_bytes(),
    );
    let command: ToolCommand = ToolCommand {
        arguments: Vec::new(),
        directory: root.clone(),
        set: Vec::new(),
    };
    let run: ToolRun = run_tool(program.as_path(), &command, limits(GENEROUS));
    let ToolEnd::Failed(text) = run.end else {
        panic!("expected a failure, got {:?}", run.end)
    };
    assert!(
        text.contains(FAILING_STATUS.to_string().as_str()),
        "status missing in {text}"
    );
    assert!(
        text.contains("reason printed on stderr"),
        "output missing in {text}"
    );
    remove(&root);
}

/// A program that has shown no sign of work for its window is stopped,
/// and the run says so.
#[test]
fn stops_a_program_that_shows_no_sign_of_work_for_its_window() {
    let root: PathBuf = fixture("runs-limit");
    let program: PathBuf = root.join("tool");
    executable(
        program.as_path(),
        format!("#!/bin/sh\nexec sleep {SLOW_SECONDS}\n").as_bytes(),
    );
    let command: ToolCommand = ToolCommand {
        arguments: Vec::new(),
        directory: root.clone(),
        set: Vec::new(),
    };
    let run: ToolRun = run_tool(program.as_path(), &command, limits(BRIEF));
    assert_eq!(run.end, ToolEnd::TimedOut);
    assert!(
        run.millis < u128::from(SLOW_SECONDS) * 1000,
        "the run waited {} ms for a program stopped at its limit",
        run.millis
    );
    remove(&root);
}

/// What:
///  A tool that holds a connection open and shows nothing is ended at the window the limits state for it,
///  and not at the quiet window.
/// Why:
///   The window is the program's figure and it arrives as a value of the request since this round
///   (`package_repair_request.rs`,
///  `connected_window`):
///   a library that read the program's ceiling would name a program that is not beside it.
///  The stand-in opens a connection to a listener this control holds and then says nothing,
///  so a look at the tree finds one connection open and no work.
///  Its script runs under `bash` because `/dev/tcp` is a bash feature and `sh` is dash on some machines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = await runToolAwaiting(program, command, { window: GENEROUS, connected_window: CONNECTED, ceiling: ROOMY });
/// expect(run.end).toBe(TimedOut)
/// expect(run.millis).toBeLessThan(GENEROUS)
/// ```
#[test]
fn a_tool_that_holds_a_connection_open_is_stopped_at_the_window_the_limits_state() {
    let root: PathBuf = fixture("runs-connected-window");
    let listener: std::net::TcpListener =
        std::net::TcpListener::bind("127.0.0.1:0").expect("a listener");
    listener
        .set_nonblocking(true)
        .expect("a listener this control polls");
    let port: u16 = listener
        .local_addr()
        .expect("the listener's address")
        .port();
    let program: PathBuf = root.join("tool");
    // The stand-in opens the connection and then says nothing, for longer than the window it is judged at.
    executable(
        program.as_path(),
        format!("#!/bin/bash\nexec 3<>/dev/tcp/127.0.0.1/{port}\nexec sleep {SLOW_SECONDS}\n")
            .as_bytes(),
    );
    let command: ToolCommand = ToolCommand {
        arguments: Vec::new(),
        directory: root.clone(),
        set: Vec::new(),
    };
    let program_for_the_run: PathBuf = program.clone();
    let command_for_the_run: ToolCommand = command.clone();
    let run_handle = std::thread::spawn(move || {
        return run_tool(
            program_for_the_run.as_path(),
            &command_for_the_run,
            ToolLimits {
                window: GENEROUS,
                connected_window: CONNECTED,
                ceiling: ROOMY,
                notice_after: NO_NOTICE_INSIDE_A_CONTROL,
                start: A_START_NO_CONTROL_REACHES,
                notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
            },
        );
    });
    // What: the connection the stand-in opens, held open by this control until the run answers.
    // Why:  the clock reads the connection from the tree, so nothing ends the run at its connected window if no
    //       connection was ever established.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = acceptWithin(listener, CONNECTION_PATIENCE);
    // ```
    let mut held: Vec<std::net::TcpStream> = Vec::new();
    let deadline: std::time::Instant = std::time::Instant::now() + CONNECTION_PATIENCE;
    while held.is_empty() && std::time::Instant::now() < deadline {
        match listener.accept() {
            Ok((stream, _address)) => held.push(stream),
            Err(_not_yet) => std::thread::sleep(SETTLE),
        }
    }
    let run: ToolRun = run_handle.join().expect("the run's own thread");
    assert!(
        !held.is_empty(),
        "the stand-in never opened the connection the window is about"
    );
    assert_eq!(run.end, ToolEnd::TimedOut, "ran {} ms", run.millis);
    assert!(
        run.millis < u128::from(GENEROUS.as_millis()),
        "the run waited {} ms, which is the quiet window and not the connected one",
        run.millis
    );
    remove(&root);
}

/// A program that cannot start is a failure that names the cause,
/// never a panic.
#[test]
fn reports_a_program_that_cannot_start() {
    let root: PathBuf = fixture("runs-unstartable");
    let command: ToolCommand = ToolCommand {
        arguments: Vec::new(),
        directory: root.clone(),
        set: Vec::new(),
    };
    let run: ToolRun = run_tool(root.join("absent").as_path(), &command, limits(GENEROUS));
    assert!(matches!(run.end, ToolEnd::Failed(_)), "got {:?}", run.end);
    remove(&root);
}

/// Lines that only say the tool waited for another process are dropped from a failure's text;
/// the reason stays.
#[test]
fn a_failure_text_drops_wait_notices() {
    let text: String =
        tail_of(b"Blocking waiting for file lock on package cache\nerror: the real reason\n");
    assert_eq!(text, "error: the real reason");
}

/// A path of the shape pnpm printed:
/// the worktree,
/// the package,
/// and the store entry,
/// long enough that the kept tail of a one-line failure begins inside one.
fn a_path_of_the_shape_pnpm_printed(package: &str) -> String {
    return format!(
        "/var/mnt/encrypted/repository/Monochromatic/.claude/worktrees/pi-integration-pass-16-for-alpha-13/package/{package}/node_modules/{package}"
    );
}

/// What:
///  A one-line failure whose kept tail begins inside a path starts at a sentence,
///  and says that the tool printed more.
/// Why:
///   The service's journal line for a failed relink read
///   `pnpm: exit status 1: package/dsh-plugin/cost-dismissal/node_modules/zod". The link at "/var/`,
///   a fragment that named neither pnpm's claim nor its reason,
///   and the sentence that said why came after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(tailOf(loneLineOverTheBound).startsWith('The link at "'));
/// ```
#[test]
fn a_cut_failure_text_starts_at_a_sentence() {
    let link: String = a_path_of_the_shape_pnpm_printed("dsh-plugin-cost-dismissal");
    let store: String = a_path_of_the_shape_pnpm_printed("zod");
    let output: String = format!(
        "Error while trying to symlink \"{link}\" to \"{store}\". The link at \"{link}\" points at \"{store}\" and still does after it was removed to be retargeted. Details: File exists (os error 17)"
    );
    assert!(
        output.len() > OUTPUT_TAIL_BYTES,
        "the fixture is {} bytes and does not reach the bound",
        output.len()
    );
    let text: String = failure_text(output.as_bytes());
    assert!(
        text.starts_with("The link at \""),
        "the kept text began inside a sentence: {text:?}"
    );
    assert!(
        text.contains(link.as_str()),
        "the kept text does not name the link in full: {text:?}"
    );
    assert!(
        text.contains("Details: File exists (os error 17)"),
        "the kept text does not carry pnpm\u{27}s last sentence: {text:?}"
    );
    assert!(
        text.ends_with(&format!(
            "The tool printed {} bytes and only its end is kept here.",
            output.len()
        )),
        "the kept text does not end at a sentence that says what was left out: {text:?}"
    );
}

/// A failure whose output printed several lines keeps whole lines and never a fragment of one.
#[test]
fn a_cut_failure_text_keeps_whole_lines() {
    let progress: String = "progress ".repeat(80);
    let output: String = format!("{progress}\nerror: the real reason\n");
    let text: String = failure_text(output.as_bytes());
    assert!(
        output.len() > OUTPUT_TAIL_BYTES,
        "the fixture is {} bytes and does not reach the bound",
        output.len()
    );
    assert_eq!(
        text,
        format!(
            "error: the real reason The tool printed {} bytes and only its end is kept here.",
            output.len()
        )
    );
}

/// A failure whose output fit within the bound says nothing about a bound.
#[test]
fn a_short_failure_text_says_nothing_about_a_bound() {
    let text: String = failure_text(b"error: the real reason\n");
    assert_eq!(text, "error: the real reason");
}

/// The quiet window of the control below:
/// longer than the sampling interval of the progress meter.
const WORKING_WINDOW: Duration = Duration::from_millis(1200);

/// A tool that keeps printing is never stopped however long it runs:
/// the limit judges quiet time,
/// not wall time.
///  The fixture prints a line every pause for a multiple of the window,
/// with no busy loop.
#[test]
fn a_program_that_keeps_working_is_never_stopped_however_long_it_runs() {
    let root: PathBuf = fixture("runs-working");
    let program: PathBuf = root.join("tool");
    let rounds: u32 = 15;
    executable(
        program.as_path(),
        format!("#!/bin/sh\nn=0\nwhile [ $n -lt {rounds} ]; do echo progress; sleep 0.2; n=$((n + 1)); done\n").as_bytes(),
    );
    let command: ToolCommand = ToolCommand {
        arguments: Vec::new(),
        directory: root.clone(),
        set: Vec::new(),
    };
    let run: ToolRun = run_tool(program.as_path(), &command, limits(WORKING_WINDOW));
    assert_eq!(run.end, ToolEnd::Succeeded);
    assert!(
        run.millis > WORKING_WINDOW.as_millis() * 2,
        "the fixture ran only {} ms",
        run.millis
    );
    remove(&root);
}

/// The ceiling of the control below:
/// well past the quiet window,
/// well short of the fixture's length.
const SHORT_CEILING: Duration = Duration::from_secs(2);

/// Whether the process of this number exists and is not a zombie waiting to be reaped.
fn is_running(pid: i32) -> bool {
    // SAFETY: signal 0 only asks whether the process exists.
    if unsafe { libc::kill(pid, 0) } != 0 {
        return false;
    }
    return std::fs::read_to_string(format!("/proc/{pid}/stat")).map_or(true, |stat| {
        return !stat
            .rsplit(')')
            .next()
            .unwrap_or("")
            .trim_start()
            .starts_with('Z');
    });
}

/// Waits a moment for a process to be gone:
/// the stop reaches it with a signal,
/// and its end is seen a moment later.
fn is_gone_soon(pid: i32) -> bool {
    let waiting_since: Instant = Instant::now();
    while is_running(pid) {
        if waiting_since.elapsed() > Duration::from_secs(10) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    return true;
}

/// Owner,
/// 2026-11-04,
/// "Silence plus a ceiling (Recommended)":
/// a tool that keeps printing is ended at the ceiling,
/// with its whole process group.
/// The fixture starts two helpers,
/// one that prints and one that has its output redirected away,
/// and the control records each by the number the shell gives the background job (`$!`),
/// which names the helper and not the shell that started it
/// (sol-2:
/// `$$` in a subshell is the parent's number),
/// then checks that both are gone.
#[test]
fn a_program_that_keeps_working_is_ended_at_its_ceiling_with_its_whole_process_group() {
    let root: PathBuf = fixture("runs-ceiling");
    let program: PathBuf = root.join("tool");
    let printing_record: PathBuf = root.join("printing-helper-pid");
    let silent_record: PathBuf = root.join("silent-helper-pid");
    let rounds: u32 = 100;
    executable(
        program.as_path(),
        format!(
            "#!/bin/sh\n(n=0; while [ $n -lt {rounds} ]; do echo helper; sleep 0.2; n=$((n + 1)); done) &\necho $! > '{printing}'\n(sleep 60) >/dev/null 2>&1 &\necho $! > '{silent}'\nn=0\nwhile [ $n -lt {rounds} ]; do echo progress; sleep 0.2; n=$((n + 1)); done\n",
            printing = printing_record.display(),
            silent = silent_record.display()
        )
        .as_bytes(),
    );
    let command: ToolCommand = ToolCommand {
        arguments: Vec::new(),
        directory: root.clone(),
        set: Vec::new(),
    };
    let run: ToolRun = run_tool(
        program.as_path(),
        &command,
        ToolLimits {
            window: WORKING_WINDOW,
            // The program's own window for a tool whose connection is open.
            connected_window: std::time::Duration::from_millis(150_000),
            ceiling: SHORT_CEILING,
            notice_after: NO_NOTICE_INSIDE_A_CONTROL,
            start: A_START_NO_CONTROL_REACHES,
            notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        },
    );
    assert_eq!(
        run.end,
        ToolEnd::CeilingReached(SHORT_CEILING),
        "ran {} ms",
        run.millis
    );
    assert!(
        run.millis >= SHORT_CEILING.as_millis() && run.millis < u128::from(SLOW_SECONDS) * 1000 / 2,
        "the run lasted {} ms against a ceiling of {SHORT_CEILING:?}",
        run.millis
    );
    for record in [&printing_record, &silent_record] {
        let pid: i32 = std::fs::read_to_string(record)
            .expect("the helper's number")
            .trim()
            .parse()
            .expect("a process number");
        assert!(
            is_gone_soon(pid),
            "the helper {pid} of the tool outlived the stop of its group"
        );
    }
    remove(&root);
}

/// The leader exits and a helper it started keeps the tool's output open (sol-2,
/// A):
/// the run ends with the leader's status,
/// and does not wait for the helper to close what it inherited.
/// The control has a deadline of its own around the run.
#[test]
fn a_helper_that_keeps_the_output_open_after_the_leader_exits_does_not_hold_the_run() {
    let root: PathBuf = fixture("runs-helper-holds-output");
    let program: PathBuf = root.join("tool");
    let record: PathBuf = root.join("helper-pid");
    executable(
        program.as_path(),
        format!(
            "#!/bin/sh\nsleep 40 &\necho $! > '{}'\necho leader-output\n",
            record.display()
        )
        .as_bytes(),
    );
    let command: ToolCommand = ToolCommand {
        arguments: Vec::new(),
        directory: root.clone(),
        set: Vec::new(),
    };
    let (sender, receiver) = std::sync::mpsc::channel();
    let started_in: PathBuf = program.clone();
    std::thread::spawn(move || {
        let _sent = sender.send(run_tool(
            started_in.as_path(),
            &command,
            ToolLimits {
                window: GENEROUS,
                // The program's own window for a tool whose connection is open.
                connected_window: std::time::Duration::from_millis(150_000),
                ceiling: GENEROUS,
                notice_after: NO_NOTICE_INSIDE_A_CONTROL,
                start: A_START_NO_CONTROL_REACHES,
                notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
            },
        ));
    });
    let run: ToolRun = receiver
        .recv_timeout(Duration::from_secs(15))
        .expect("the run ended without waiting for the helper to close the output");
    assert_eq!(run.end, ToolEnd::Succeeded);
    assert!(String::from_utf8_lossy(run.stdout.as_slice()).contains("leader-output"));
    let pid: i32 = std::fs::read_to_string(&record)
        .expect("the helper's number")
        .trim()
        .parse()
        .expect("a process number");
    // The helper is left alone on purpose (sol-2 round 2): a run that ended it would also pass the deadline above, so the control
    //  asks the helper itself before it cleans up.
    assert!(
        is_running(pid),
        "the helper of a tool that succeeded is left running"
    );
    // SAFETY: the control ends the helper it started.
    let _ended = unsafe { libc::kill(pid, libc::SIGKILL) };
    remove(&root);
}

/// The leader exits and a helper it started keeps writing to the tool's output (sol-1 and sol-2 round 2):
/// the run ends with the leader's status and a finite snapshot,
/// and the helper is left running.
/// The control has a deadline of its own around the run.
#[test]
fn a_helper_that_keeps_writing_after_the_leader_exits_does_not_hold_the_run() {
    let root: PathBuf = fixture("runs-helper-keeps-writing");
    let program: PathBuf = root.join("tool");
    let record: PathBuf = root.join("helper-pid");
    executable(
        program.as_path(),
        format!("#!/bin/sh\n(while :; do echo helper-output; sleep 0.01; done) &\necho $! > '{}'\necho leader-output\nsleep 0.3\n", record.display()).as_bytes(),
    );
    let command: ToolCommand = ToolCommand {
        arguments: Vec::new(),
        directory: root.clone(),
        set: Vec::new(),
    };
    let (sender, receiver) = std::sync::mpsc::channel();
    let started_in: PathBuf = program.clone();
    std::thread::spawn(move || {
        let _sent = sender.send(run_tool(
            started_in.as_path(),
            &command,
            ToolLimits {
                window: GENEROUS,
                // The program's own window for a tool whose connection is open.
                connected_window: std::time::Duration::from_millis(150_000),
                ceiling: GENEROUS,
                notice_after: NO_NOTICE_INSIDE_A_CONTROL,
                start: A_START_NO_CONTROL_REACHES,
                notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
            },
        ));
    });
    let run: ToolRun = receiver
        .recv_timeout(Duration::from_secs(15))
        .expect("the run ended without chasing the helper's output");
    assert_eq!(run.end, ToolEnd::Succeeded);
    assert!(String::from_utf8_lossy(run.stdout.as_slice()).contains("leader-output"));
    let pid: i32 = std::fs::read_to_string(&record)
        .expect("the helper's number")
        .trim()
        .parse()
        .expect("a process number");
    assert!(
        is_running(pid),
        "the helper that keeps writing is left running"
    );
    // SAFETY: the control ends the helper it started.
    let _ended = unsafe { libc::kill(pid, libc::SIGKILL) };
    remove(&root);
}

/// The ceiling ends the run even when a helper left the tool's process group while it holds the output (sol-2,
/// A):
/// the stop of the group does not reach it,
/// and the run must not wait for it either.
#[test]
fn a_helper_outside_the_process_group_that_holds_the_output_does_not_hold_the_ceiling() {
    let root: PathBuf = fixture("runs-helper-outside-group");
    let program: PathBuf = root.join("tool");
    let record: PathBuf = root.join("helper-pid");
    executable(
        program.as_path(),
        format!("#!/bin/sh\nsetsid sleep 40 &\necho $! > '{}'\nn=0\nwhile [ $n -lt 100 ]; do echo progress; sleep 0.2; n=$((n + 1)); done\n", record.display()).as_bytes(),
    );
    let command: ToolCommand = ToolCommand {
        arguments: Vec::new(),
        directory: root.clone(),
        set: Vec::new(),
    };
    let (sender, receiver) = std::sync::mpsc::channel();
    let started_in: PathBuf = program.clone();
    std::thread::spawn(move || {
        let _sent = sender.send(run_tool(
            started_in.as_path(),
            &command,
            ToolLimits {
                window: WORKING_WINDOW,
                // The program's own window for a tool whose connection is open.
                connected_window: std::time::Duration::from_millis(150_000),
                ceiling: SHORT_CEILING,
                notice_after: NO_NOTICE_INSIDE_A_CONTROL,
                start: A_START_NO_CONTROL_REACHES,
                notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
            },
        ));
    });
    let run: ToolRun = receiver
        .recv_timeout(Duration::from_secs(15))
        .expect("the ceiling ended the run without waiting for the helper");
    assert_eq!(run.end, ToolEnd::CeilingReached(SHORT_CEILING));
    let pid: i32 = std::fs::read_to_string(&record)
        .expect("the helper's number")
        .trim()
        .parse()
        .expect("a process number");
    // SAFETY: the control ends the helper it started.
    let _ended = unsafe { libc::kill(pid, libc::SIGKILL) };
    remove(&root);
}

/// A tool that finishes before the ceiling is not touched by it.
#[test]
fn a_program_that_finishes_before_its_ceiling_succeeds() {
    let root: PathBuf = fixture("runs-under-ceiling");
    let program: PathBuf = root.join("tool");
    executable(program.as_path(), b"#!/bin/sh\necho done\n");
    let command: ToolCommand = ToolCommand {
        arguments: Vec::new(),
        directory: root.clone(),
        set: Vec::new(),
    };
    let run: ToolRun = run_tool(
        program.as_path(),
        &command,
        ToolLimits {
            window: GENEROUS,
            // The program's own window for a tool whose connection is open.
            connected_window: std::time::Duration::from_millis(150_000),
            ceiling: GENEROUS,
            notice_after: NO_NOTICE_INSIDE_A_CONTROL,
            start: A_START_NO_CONTROL_REACHES,
            notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        },
    );
    assert_eq!(run.end, ToolEnd::Succeeded);
    remove(&root);
}

/// A leader that does not die when the group is stopped (a process in uninterruptible I/O ends only when the I/O does) is not waited
/// for without a bound (sol-2 round 2):
/// the reaping gives up after its budget,
/// reports that it did,
/// and hands the child to a thread
/// that reaps it whenever it does end.
#[test]
fn a_leader_that_does_not_end_is_handed_to_a_reaper_after_the_budget() {
    let mut command: Command = Command::new("sleep");
    command.arg("30");
    let child: Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command).expect("the leader");
    let pid: i32 = i32::try_from(child.id()).expect("a process number");
    let began: Instant = Instant::now();
    assert!(
        !run_on_runtime(reap_within(child, Duration::from_millis(300)))
            .expect("the runtime runs the reaping"),
        "the leader had not ended"
    );
    assert!(
        began.elapsed() < Duration::from_secs(10),
        "the reaping gave up after its budget"
    );
    assert!(
        is_running(pid),
        "the leader is still there: nothing waited for it"
    );
    // SAFETY: the control ends the process it started.
    let _ended = unsafe { libc::kill(pid, libc::SIGKILL) };
    assert!(
        is_gone_soon(pid),
        "the thread the leader was handed to reaped it when it ended"
    );
}

/// A leader that ends is reaped within the budget.
#[test]
fn a_leader_that_ends_is_reaped_within_the_budget() {
    let mut command: Command = Command::new("true");
    let child: Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command).expect("the leader");
    assert!(
        run_on_runtime(reap_within(child, Duration::from_secs(10)))
            .expect("the runtime runs the reaping")
    );
}

/// A tool that writes more than the snapshot keeps,
/// then fails:
/// the person is told the start of its output is left out (sol-1 round 3,
/// P2 E:
/// the notes of the snapshot were dropped).
/// A tool that succeeds with output that could not be taken whole says so in `notes`,
/// which a parser of that output must look at.
#[test]
fn output_past_the_snapshot_is_disclosed_to_the_person() {
    let root: PathBuf = fixture("runs-output-past-the-limit");
    let program: PathBuf = root.join("tool");
    let too_much: usize = monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::STEP_OUTPUT_LIMIT + 1024;
    executable(program.as_path(), format!("#!/bin/sh\nhead --bytes={too_much} /dev/zero | tr '\\0' 'x'\necho the-reason >&2\nexit {FAILING_STATUS}\n").as_bytes());
    let command: ToolCommand = ToolCommand {
        arguments: Vec::new(),
        directory: root.clone(),
        set: Vec::new(),
    };
    let run: ToolRun = run_tool(
        program.as_path(),
        &command,
        ToolLimits {
            window: GENEROUS,
            // The program's own window for a tool whose connection is open.
            connected_window: std::time::Duration::from_millis(150_000),
            ceiling: GENEROUS,
            notice_after: NO_NOTICE_INSIDE_A_CONTROL,
            start: A_START_NO_CONTROL_REACHES,
            notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        },
    );
    let ToolEnd::Failed(text) = &run.end else {
        panic!("{run:?}")
    };
    assert!(
        text.contains("the-reason"),
        "the tail of the error output is shown: {text}"
    );
    assert!(
        text.contains("left out"),
        "the person is told output was left out: {text}"
    );
    let succeeding: PathBuf = root.join("succeeding");
    executable(
        succeeding.as_path(),
        format!("#!/bin/sh\nhead --bytes={too_much} /dev/zero | tr '\\0' 'x'\n").as_bytes(),
    );
    let succeeded: ToolRun = run_tool(
        succeeding.as_path(),
        &command,
        ToolLimits {
            window: GENEROUS,
            // The program's own window for a tool whose connection is open.
            connected_window: std::time::Duration::from_millis(150_000),
            ceiling: GENEROUS,
            notice_after: NO_NOTICE_INSIDE_A_CONTROL,
            start: A_START_NO_CONTROL_REACHES,
            notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        },
    );
    assert_eq!(succeeded.end, ToolEnd::Succeeded);
    assert!(
        succeeded.notes.iter().any(|note| {
            return note.contains("left out");
        }),
        "output that was cut is not a complete result: {:?}",
        succeeded.notes
    );
    remove(&root);
}

/// The stop path hands the killed leader to the reaper the run was given,
/// after the captured pages were released (sol-1 round 3,
/// P2 E and the test review:
/// nothing showed that `run_tool` reaps within a budget when a killed leader does not end).
/// The tool says
/// when it has written,
/// and the control checks that before it checks that the pages were released,
/// so a tool that had not run yet cannot make the emptiness hold by itself.
#[test]
fn a_stopped_tool_is_reaped_through_the_budgeted_reaper_after_its_output_is_released() {
    let root: PathBuf = fixture("runs-stop-reaper");
    let program: PathBuf = root.join("tool");
    let written: PathBuf = root.join("written");
    executable(
        program.as_path(),
        format!(
            "#!/bin/sh\necho before-the-stop\n: > '{}'\nsleep {SLOW_SECONDS}\n",
            written.display()
        )
        .as_bytes(),
    );
    let command: ToolCommand = ToolCommand {
        arguments: Vec::new(),
        directory: root.clone(),
        set: Vec::new(),
    };
    let calls = std::cell::Cell::new(0_u32);
    let verdict = std::cell::RefCell::new(String::new());
    let run: ToolRun = run_on_runtime(run_tool_reaping(
        program.as_path(),
        &command,
        ToolLimits {
            window: ROOMY,
            // The program's own window for a tool whose connection is open.
            connected_window: std::time::Duration::from_millis(150_000),
            ceiling: Duration::from_secs(3),
            notice_after: NO_NOTICE_INSIDE_A_CONTROL,
            start: A_START_NO_CONTROL_REACHES,
            notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        },
        &async |leader: Child, captured: &Capture| -> bool {
            calls.set(calls.get() + 1);
            let tool_had_written: bool = written.exists();
            let emptied: bool = captured.snapshot(1024).stdout.is_empty();
            *verdict.borrow_mut() = format!("written={tool_had_written} emptied={emptied}");
            // What: `reap_within_stop_grace(leader, captured)` is the crate's own reaper for a stopped leader: it waits
            //       for the leader within the grace the crate gives a child it has just killed, and hands one the kernel
            //       holds to a task of the runtime that reaps it later.
            // Why:  the reaper is the thing this control proves the repair calls, so it reaps the way the crate's own
            //       one does, and a bare `leader.wait()` on a leader the kernel never lets go would hold the whole run.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return reapWithinStopGrace(leader, captured); // false: a task of the runtime reaps it later
            // ```
            return reap_within_stop_grace(leader, captured).await;
        },
    ))
    .expect("the runtime runs the tool");
    assert_eq!(run.end, ToolEnd::CeilingReached(Duration::from_secs(3)));
    assert_eq!(
        calls.get(),
        1,
        "the stop path reaps through the reaper it was given"
    );
    assert_eq!(
        verdict.borrow().as_str(),
        "written=true emptied=true",
        "the tool had written, and what it wrote was released before the reaper ran"
    );
    remove(&root);
}

/// A failure to wait for the tool is a stop like any other:
/// the process group is stopped,
/// the pages are released and the leader goes to the reaper (sol-1 round 4:
/// the wait error returned before any of that,
/// and a descendant holding the files kept the pages).
/// The seam makes the wait fail once the tool says it has written.
#[test]
fn a_wait_that_fails_stops_the_tool_and_releases_its_output() {
    let root: PathBuf = fixture("runs-wait-error");
    let program: PathBuf = root.join("tool");
    let written: PathBuf = root.join("written");
    executable(
        program.as_path(),
        format!(
            "#!/bin/sh\necho before-the-failure\n: > '{}'\nsleep {SLOW_SECONDS}\n",
            written.display()
        )
        .as_bytes(),
    );
    let command: ToolCommand = ToolCommand {
        arguments: Vec::new(),
        directory: root.clone(),
        set: Vec::new(),
    };
    WAIT_FAILS_ONCE_THIS_FILE_EXISTS.with(|seam| {
        *seam.borrow_mut() = Some(written.clone());
    });
    let calls = std::cell::Cell::new(0_u32);
    let verdict = std::cell::RefCell::new(String::new());
    let run: ToolRun = run_on_runtime(run_tool_reaping(
        program.as_path(),
        &command,
        ToolLimits {
            window: ROOMY,
            // The program's own window for a tool whose connection is open.
            connected_window: std::time::Duration::from_millis(150_000),
            ceiling: ROOMY,
            notice_after: NO_NOTICE_INSIDE_A_CONTROL,
            start: A_START_NO_CONTROL_REACHES,
            notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        },
        &async |leader: Child, captured: &Capture| -> bool {
            calls.set(calls.get() + 1);
            *verdict.borrow_mut() =
                format!("emptied={}", captured.snapshot(1024).stdout.is_empty());
            // What: the crate's own reaper for a stopped leader, on the runtime, within the grace it gives a child it has
            //       just killed.
            // Why:  a leader that does not end is this reaper's to wait for, and a bare `leader.wait()` would hold the run.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return reapWithinStopGrace(leader, captured);
            // ```
            return reap_within_stop_grace(leader, captured).await;
        },
    ))
    .expect("the runtime runs the tool");
    WAIT_FAILS_ONCE_THIS_FILE_EXISTS.with(|seam| {
        *seam.borrow_mut() = None;
    });
    let ToolEnd::Failed(text) = &run.end else {
        panic!("{run:?}")
    };
    assert!(text.contains("could not be waited for"), "{text}");
    assert_eq!(calls.get(), 1, "the leader goes to the reaper");
    assert_eq!(
        verdict.borrow().as_str(),
        "emptied=true",
        "the output was released"
    );
    remove(&root);
}

/// The wait for a tool is the runtime's:
/// a task beside it runs while the tool does,
/// and the run still reports its end.
#[test]
fn the_wait_for_a_running_tool_lets_other_tasks_run() {
    let root: PathBuf = fixture("runs-wait-beside-a-ticker");
    let program: PathBuf = root.join("tool");
    executable(program.as_path(), b"#!/bin/sh\nsleep 0.3\n");
    let command: ToolCommand = ToolCommand {
        arguments: Vec::new(),
        directory: root.clone(),
        set: Vec::new(),
    };
    let (run, ticks): (ToolRun, u32) =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::ticker_beside_a_wait::with_a_ticker_beside(run_tool_reaping(
            program.as_path(),
            &command,
            ToolLimits {
                window: GENEROUS,
                // The program's own window for a tool whose connection is open.
                connected_window: std::time::Duration::from_millis(150_000),
                ceiling: GENEROUS,
                notice_after: NO_NOTICE_INSIDE_A_CONTROL,
                start: A_START_NO_CONTROL_REACHES,
                notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
            },
            &async |leader: Child, _captured: &Capture| -> bool {
                return reap_within(leader, Duration::from_secs(1)).await;
            },
        ));
    assert_eq!(run.end, ToolEnd::Succeeded);
    assert!(
        ticks > 0,
        "the wait for the tool held the thread: the task beside it never ran"
    );
    remove(&root);
}

/// The reaping of a stopped leader is the runtime's too:
/// a task beside it runs through the whole budget when the leader does not end.
#[test]
fn the_reaping_of_a_leader_that_does_not_end_lets_other_tasks_run() {
    let mut command: Command = Command::new("sleep");
    command.arg("30");
    let child: Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command).expect("the leader");
    let pid: i32 = i32::try_from(child.id()).expect("a process number");
    let (reaped, ticks): (bool, u32) = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::ticker_beside_a_wait::with_a_ticker_beside(
        reap_within(child, Duration::from_millis(300)),
    );
    assert!(!reaped, "the leader had not ended");
    assert!(
        ticks > 0,
        "the reaping held the thread: the task beside it never ran"
    );
    // SAFETY: the control ends the process it started.
    let _ended = unsafe { libc::kill(pid, libc::SIGKILL) };
    assert!(
        is_gone_soon(pid),
        "the task the leader was handed to reaped it when it ended"
    );
}

/// What:
///  A tool that is still running when the notice bound has passed says once which tool it is,
/// where it runs,
/// and what ends it.
/// Why:
///  An add whose `pnpm` never ended printed its last line at two seconds and then nothing for 613 s,
/// though the quiet window that ends such a tool and the ceiling above it were both running
/// (`wait_ceilings.rs`,
/// `REPAIR_TOOL_NOTICE_AFTER`):
/// a wait nobody can see is indistinguishable from a hang.
/// The line is said once,
/// because a line every few seconds buries the output a person reads for everything else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = runTool(slow, command, limits); expect(noticesSaid().filter((line) => line.includes(root))).toHaveLength(1);
/// ```
#[test]
fn a_tool_that_outlasts_the_notice_bound_says_once_what_it_waits_for() {
    let root: PathBuf = fixture("says-what-it-waits-for");
    let program: PathBuf = root.join("pnpm");
    // Long past the notice bound, and short of the quiet window so the tool ends by itself.
    executable(program.as_path(), b"#!/bin/sh\necho working\nsleep 3\n");
    let command: ToolCommand = ToolCommand {
        arguments: vec![OsString::from("install"), OsString::from("--offline")],
        directory: root.clone(),
        set: Vec::new(),
    };
    let run: ToolRun = run_tool(
        program.as_path(),
        &command,
        ToolLimits {
            window: GENEROUS,
            // The program's own window for a tool whose connection is open.
            connected_window: std::time::Duration::from_millis(150_000),
            ceiling: ROOMY,
            notice_after: THE_NOTICE_BOUND_A_CONTROL_WAITS_OUT,
            start: A_START_NO_CONTROL_REACHES,
            notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        },
    );
    assert_eq!(run.end, ToolEnd::Succeeded);
    let said: Vec<String> = notices_said()
        .into_iter()
        .filter(|line| {
            return line.contains(root.display().to_string().as_str());
        })
        .collect();
    assert_eq!(said.len(), 1, "one line, and one only: {said:?}");
    let line: &String = &said[0];
    assert!(line.contains("pnpm"), "the line names the tool: {line}");
    assert!(
        line.contains("install --offline"),
        "the line names what it runs: {line}"
    );
    assert!(
        line.contains("60 seconds") && line.contains("60 minutes"),
        "the line names both bounds that end it: {line}"
    );
    remove(&root);
}

/// What:
///  A tool that ends before the notice bound says nothing about scaling.
/// Why:
///   Every add starts several tools,
/// and a line for each of them would bury the one line that says what became of the add;
/// a tool that works quickly is what the person expects and needs no telling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runTool(quick, command, limits); expect(noticesSaid().filter((line) => line.includes(root))).toHaveLength(0);
/// ```
#[test]
fn a_tool_that_ends_before_the_notice_bound_says_nothing() {
    let root: PathBuf = fixture("says-nothing-when-quick");
    let program: PathBuf = root.join("tool");
    executable(program.as_path(), b"#!/bin/sh\nexit 0\n");
    let command: ToolCommand = ToolCommand {
        arguments: Vec::new(),
        directory: root.clone(),
        set: Vec::new(),
    };
    let run: ToolRun = run_tool(
        program.as_path(),
        &command,
        ToolLimits {
            window: GENEROUS,
            // The program's own window for a tool whose connection is open.
            connected_window: std::time::Duration::from_millis(150_000),
            ceiling: ROOMY,
            notice_after: NO_NOTICE_INSIDE_A_CONTROL,
            start: A_START_NO_CONTROL_REACHES,
            notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        },
    );
    assert_eq!(run.end, ToolEnd::Succeeded);
    let said: Vec<String> = notices_said()
        .into_iter()
        .filter(|line| {
            return line.contains(root.display().to_string().as_str());
        })
        .collect();
    assert!(said.is_empty(), "a quick tool says nothing: {said:?}");
    remove(&root);
}

/// The longest a start may take before the run ends:
/// short,
/// so a control reaches it in milliseconds.
const BRIEF_START: Duration = Duration::from_millis(300);

/// How long the control below holds the child before its own `exec`:
/// well past the start bound and well inside this control's own deadline.
const HELD_BEFORE_EXEC: Duration = Duration::from_secs(4);

/// The numbers of this process's own children,
/// read from every thread of it,
/// because a child the blocking pool forked is listed under that thread.
fn children_of_this_process() -> Vec<i32> {
    let mut found: Vec<i32> = Vec::new();
    let Ok(threads) = std::fs::read_dir("/proc/self/task") else {
        return found;
    };
    for thread in threads.flatten() {
        let Ok(listed) = std::fs::read_to_string(thread.path().join("children")) else {
            continue;
        };
        found.extend(listed.split_whitespace().filter_map(|number| {
            return number.parse::<i32>().ok();
        }));
    }
    return found;
}

/// What:
///  A start that gives no answer ends the run at its own bound,
///  and the child that finally appears is stopped instead of rewriting the new worktree.
/// Why:
///  `Command::spawn` returns only after the child's own `exec`:
///  the standard library reads the pipe `exec` closes,
///  and that `exec` can wait in the kernel with no end,
///  so a start that does not answer waits for ever while the quiet window,
///  the ceiling and the notice are all read from a clock the run has not reached.
///  A child that appears after the bound must not run,
///  because the run has already told the person the tool did not start and named the command to run by hand.
///  The seam holds the child before its own `exec`,
///  which is the only place a control can make a start itself take time;
///  on 6777017fc4 the run waited the whole hold and then ran the tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdBeforeExec(4_000); const run = await runToolReapingStartedWithin(tool, command, limits, 300, reap);
/// expect(run.end).toMatchObject({ kind: 'failed' }); await expect(theHeldChild).toBeGone();
/// ```
#[test]
fn a_start_that_gives_no_answer_ends_the_run_at_its_bound_and_stops_the_child_it_started_late() {
    let root: PathBuf = fixture("runs-start-bound");
    let program: PathBuf = root.join("tool");
    let ran: PathBuf = root.join("ran");
    executable(
        program.as_path(),
        format!(
            "#!/bin/sh\nsleep 2\n: > '{}'\nexec sleep {SLOW_SECONDS}\n",
            ran.display()
        )
        .as_bytes(),
    );
    let command: ToolCommand = ToolCommand {
        arguments: Vec::new(),
        directory: root.clone(),
        set: Vec::new(),
    };
    monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_start::HOLD_BEFORE_EXEC
        .with(|seam| seam.set(Some(HELD_BEFORE_EXEC)));
    let began: Instant = Instant::now();
    let run: ToolRun = run_on_runtime(run_tool_reaping(
        program.as_path(),
        &command,
        ToolLimits {
            window: BRIEF,
            // The program's own window for a tool whose connection is open.
            connected_window: std::time::Duration::from_millis(150_000),
            ceiling: SHORT_CEILING,
            notice_after: NO_NOTICE_INSIDE_A_CONTROL,
            start: BRIEF_START,
            notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        },
        &reap_within_stop_grace,
    ))
    .expect("the runtime runs the tool");
    let waited: Duration = began.elapsed();
    monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_start::HOLD_BEFORE_EXEC.with(|seam| seam.set(None));
    // The held child is this process's own, so the control can see it leave once the hold ends and the child execs.
    let held: Vec<i32> = children_of_this_process();
    assert!(
        waited < HELD_BEFORE_EXEC,
        "the run waited {waited:?} for a start it bounds at {BRIEF_START:?}"
    );
    assert!(
        run.millis < HELD_BEFORE_EXEC.as_millis(),
        "the run reported {} ms, past the {HELD_BEFORE_EXEC:?} the child was held",
        run.millis
    );
    let ToolEnd::Failed(text) = &run.end else {
        panic!(
            "a start that gave no answer is a failure of the start, not {:?}",
            run.end
        )
    };
    assert!(
        text.contains("could not start"),
        "the reason says the tool never started here: {text}"
    );
    assert!(
        text.contains("gave no answer"),
        "the reason names the start that did not answer: {text}"
    );
    assert!(
        !held.is_empty(),
        "the control's own child was held before its exec when the run ended"
    );
    for pid in held {
        assert!(
            is_gone_soon(pid),
            "the child {pid} the run left started outlived the answer that it did not start"
        );
    }
    assert!(
        !ran.exists(),
        "the tool ran in the worktree after the run said it did not start"
    );
    remove(&root);
}

/// What:
///  A start that gives no answer never lets the tool run.
/// Why:
///  The run that gives up on a start tells the person that nothing of the tool ran and names the command to run by hand
///  (`wait_ceilings.rs`,
///  `REPAIR_TOOL_START_CEILING`).
///  A tool that runs anyway has already opened,
///  truncated or replaced its files in the new worktree by the time any kill reaches it,
///  and a kill after its first write cannot restore a truncated lockfile or a half-written install.
///  The fixture's first action is that write,
///  which is the moment the promise is broken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdBeforeExec(4_000); const run = await runToolReapingStartedWithin(tool, command, limits, 300, reap);
/// expect(run.end).toMatchObject({ kind: 'failed' }); await expect(ran).not.toExist();
/// ```
#[test]
fn a_start_that_gives_no_answer_never_lets_the_tool_run() {
    let root: PathBuf = fixture("runs-start-never-runs");
    let program: PathBuf = root.join("tool");
    let ran: PathBuf = root.join("ran");
    executable(
        program.as_path(),
        format!(
            "#!/bin/sh\n: > '{}'\nexec sleep {SLOW_SECONDS}\n",
            ran.display()
        )
        .as_bytes(),
    );
    let command: ToolCommand = ToolCommand {
        arguments: Vec::new(),
        directory: root.clone(),
        set: Vec::new(),
    };
    monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_start::HOLD_BEFORE_EXEC
        .with(|seam| seam.set(Some(HELD_BEFORE_EXEC)));
    let run: ToolRun = run_on_runtime(run_tool_reaping(
        program.as_path(),
        &command,
        ToolLimits {
            window: BRIEF,
            // The program's own window for a tool whose connection is open.
            connected_window: std::time::Duration::from_millis(150_000),
            ceiling: SHORT_CEILING,
            notice_after: NO_NOTICE_INSIDE_A_CONTROL,
            start: BRIEF_START,
            notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        },
        &reap_within_stop_grace,
    ))
    .expect("the runtime runs the tool");
    monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_start::HOLD_BEFORE_EXEC.with(|seam| seam.set(None));
    let ToolEnd::Failed(text) = &run.end else {
        panic!(
            "a start that gave no answer is a failure of the start, not {:?}",
            run.end
        )
    };
    assert!(
        text.contains("could not start"),
        "the reason says the tool never started here: {text}"
    );
    // The child that waited at the gate is this process's own, so the control sees it leave before it reads the worktree:
    // a tool that ran would have run before the child was gone, and nothing it wrote could be undone afterwards.
    let waited: Vec<i32> = children_of_this_process();
    assert!(
        !waited.is_empty(),
        "the control's own child waited at the gate when the run answered"
    );
    for pid in waited {
        assert!(
            is_gone_soon(pid),
            "the child {pid} outlived the answer that nothing of it ran"
        );
    }
    assert!(
        !ran.exists(),
        "the tool ran in the worktree after the run said nothing of it ran"
    );
    remove(&root);
}

/// How long the control below holds the child once the run has let it go:
/// well past the start bound and well inside this control's own deadline.
const HELD_AFTER_THE_LET_GO: Duration = Duration::from_secs(4);

/// The number a fixture wrote to `path`,
/// once it is there:
/// a control's own look at a process it started.
fn read_a_pid_within(path: &Path) -> i32 {
    let waiting_since: Instant = Instant::now();
    while waiting_since.elapsed() < Duration::from_secs(5) {
        if let Ok(text) = std::fs::read_to_string(path)
            && let Ok(number) = text.trim().parse::<i32>()
        {
            return number;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!(
        "the fixture never wrote a process number to {}",
        path.display()
    );
}

/// What:
///  A child the run never took is stopped with the whole group it leads,
///  not only with its leader.
/// Why:
///  A start hands its child to a wait that may stop waiting:
/// the ceiling,
/// a cancelled add,
///  a failed hand-over.
///  Whatever way that value is dropped,
/// the group must end,
/// because pnpm and Cargo start helpers that open and rewrite files of the new worktree themselves.
///  The fixture starts a helper of its own,
/// so the control sees the group end and not only its leader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = spawn(tool, { detached: true }); drop(notYetTaken(child));
/// expect(await bothGone([leader, helper])).toBe(true);
/// ```
#[test]
fn a_child_the_run_never_took_is_stopped_with_the_group_it_leads() {
    let root: PathBuf = fixture("stops-a-child-never-taken");
    let program: PathBuf = root.join("tool");
    let helper: PathBuf = root.join("helper.pid");
    executable(
        program.as_path(),
        format!("#!/bin/sh\nsleep {SLOW_SECONDS} &\nprintf '%s\\n' \"$!\" > '{}'\nexec sleep {SLOW_SECONDS}\n", helper.display()).as_bytes(),
    );
    let mut command: Command = Command::new(program.as_path());
    command.current_dir(&root).stdin(Stdio::null());
    let started: Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command).expect("the fixture starts");
    let leader: i32 = i32::try_from(started.id()).expect("a child number");
    let kept: monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_start::AChildNotYetTaken =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_start::AChildNotYetTaken::new(started);
    let helper_pid: i32 = read_a_pid_within(helper.as_path());
    drop(kept);
    assert!(
        is_gone_soon(leader),
        "the child {leader} the run never took outlived the value that owned it"
    );
    assert!(
        is_gone_soon(helper_pid),
        "the helper {helper_pid} of the child {leader} outlived the stop of its group"
    );
    remove(&root);
}

/// What:
///  A child the run let go and whose own start then gave no answer is stopped,
///  and the answer says it was stopped instead of promising that nothing ran.
/// Why:
///  The one thing a start cannot promise after it lets the child go is that nothing of the tool ran,
/// because the tool owns its own `exec` from that moment:
/// it can be slow in the kernel,
/// and it can write before any stop lands.
///  A stop is still what ends it,
/// and the person must be told which of the two happened,
///  or a partial install and a truncated lockfile stay unexplained.
///  The seam holds the child after it was let go,
/// which is the only place a control can make its own `exec` take time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdAfterTheLetGo(4_000); const run = await runToolReapingStartedWithin(tool, command, limits, 300, reap);
/// expect(run.end.reason).not.toContain('nothing of it ran'); expect(run.end.reason).toContain('was stopped');
/// ```
#[test]
fn a_child_that_was_let_go_and_did_not_come_up_is_stopped_and_said_to_be_stopped() {
    let root: PathBuf = fixture("runs-let-go-without-an-answer");
    let program: PathBuf = root.join("tool");
    let ran: PathBuf = root.join("ran");
    executable(
        program.as_path(),
        format!(
            "#!/bin/sh\n: > '{}'\nexec sleep {SLOW_SECONDS}\n",
            ran.display()
        )
        .as_bytes(),
    );
    let command: ToolCommand = ToolCommand {
        arguments: Vec::new(),
        directory: root.clone(),
        set: Vec::new(),
    };
    monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_start::HOLD_AFTER_THE_LET_GO
        .with(|seam| seam.set(Some(HELD_AFTER_THE_LET_GO)));
    let began: Instant = Instant::now();
    let run: ToolRun = run_on_runtime(run_tool_reaping(
        program.as_path(),
        &command,
        ToolLimits {
            window: BRIEF,
            // The program's own window for a tool whose connection is open.
            connected_window: std::time::Duration::from_millis(150_000),
            ceiling: SHORT_CEILING,
            notice_after: NO_NOTICE_INSIDE_A_CONTROL,
            start: BRIEF_START,
            notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        },
        &reap_within_stop_grace,
    ))
    .expect("the runtime runs the tool");
    let waited: Duration = began.elapsed();
    monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_start::HOLD_AFTER_THE_LET_GO.with(|seam| seam.set(None));
    assert!(
        waited < HELD_AFTER_THE_LET_GO,
        "the run waited {waited:?} for a start it bounds at {BRIEF_START:?}"
    );
    let ToolEnd::Failed(text) = &run.end else {
        panic!(
            "a start whose own `exec` did not answer is a failure of the start, not {:?}",
            run.end
        )
    };
    assert!(
        text.contains("could not start"),
        "the reason says the tool never started here: {text}"
    );
    assert!(
        text.contains("let go") && text.contains("stopped"),
        "the reason says the child was stopped after it was let go: {text}"
    );
    assert!(
        !text.contains("nothing of it ran"),
        "the reason promises that nothing ran about a child it let go: {text}"
    );
    for pid in children_of_this_process() {
        assert!(
            is_gone_soon(pid),
            "the child {pid} that was let go outlived the stop of the start"
        );
    }
    assert!(
        !ran.exists(),
        "the child that was held after it was let go never reached the tool's own exec"
    );
    remove(&root);
}

/// The bound the audit of 0.6.1-alpha.12 used to reach a start's timeout while its blocking job still ran.
const AUDIT_START_BOUND: Duration = Duration::from_millis(50);

/// The delay the audit of 0.6.1-alpha.12 put between a successful start and the end of its job.
const AUDIT_HOLD_AFTER_THE_START: Duration = Duration::from_millis(250);

/// Whether the kernel has released this number:
/// a child that was collected leaves no entry,
/// while a zombie still has one.
fn is_collected_soon(pid: i32) -> bool {
    let waiting_since: Instant = Instant::now();
    let listed: PathBuf = PathBuf::from(format!("/proc/{pid}/stat"));
    while listed.exists() {
        if waiting_since.elapsed() > Duration::from_secs(10) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    return true;
}

/// What:
///  A start that hands its child over after the bound leaves nothing running,
///  is collected,
///  and its answer never promises that nothing ran while the tool could have.
/// Why:
///  The audit of 0.6.1-alpha.12 (`kimi-audit-alpha-12-package-repair-on-add-and-commit`) put a delay between a
///  successful start and the end of the blocking job,
/// with the 50 ms start bound the controls reach:
/// the answer then said that nothing of the tool ran,
///  and the tool wrote its marker a second later with no owner.
///  Whoever gives up on a start still owns whatever that start produces,
/// so the child is held behind the gate until the run decides,
/// the job's value owns the child whenever the run stops waiting for it,
/// and the one answer that cannot promise the tool never ran says it was stopped instead.
///  The tool's own first write takes time of its own,
/// and the bound that ends the start must not race it:
/// a gate on four CPUs held the tool's `/bin/sh` past the 50 ms bound,
/// the stop landed before its first write,
///  and this control failed on evidence it never gave the run (issue 6399).
/// So the control names the file the fixture writes its number into,
/// and the run waits for that write before it gives up,
///  whatever order the fixture's own start takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdAfterTheStart(250); waitForToolNumber(pidFile); const run = await runToolReapingStartedWithin(tool, command, limits, 50, reap);
/// expect(run.end.reason).not.toContain('nothing of it ran'); expect(await collected(child)).toBe(true); await sleep(1_200);
/// expect(await exists(marker)).toBe(false);
/// ```
#[test]
fn a_child_handed_over_after_the_bound_is_stopped_collected_and_never_promised_unrun() {
    let root: PathBuf = fixture("runs-audit-hand-over-after-the-bound");
    let program: PathBuf = root.join("tool");
    let marker: PathBuf = root.join("survived");
    let recorded: PathBuf = root.join("pid");
    // The audit's fixture: the tool records its own number and writes a marker a second after it starts.
    executable(
        program.as_path(),
        format!("#!/bin/sh\nprintf '%s\\n' \"$$\" > '{}'\nsleep 1\n: > '{}'\nexec sleep {SLOW_SECONDS}\n", recorded.display(), marker.display()).as_bytes(),
    );
    let command: ToolCommand = ToolCommand {
        arguments: Vec::new(),
        directory: root.clone(),
        set: Vec::new(),
    };
    monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_start::HOLD_AFTER_THE_START
        .with(|seam| seam.set(Some(AUDIT_HOLD_AFTER_THE_START)));
    // The tool writes its own number first, and the run does not give up on the child before that write landed: what the
    // control checks below is the scene it names, and never which of the two won a race.
    monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_start::WAIT_FOR_THE_TOOLS_NUMBER
        .with(|seam| *seam.borrow_mut() = Some(recorded.clone()));
    let run: ToolRun = run_on_runtime(run_tool_reaping(
        program.as_path(),
        &command,
        ToolLimits {
            window: GENEROUS,
            // The program's own window for a tool whose connection is open.
            connected_window: std::time::Duration::from_millis(150_000),
            ceiling: ROOMY,
            notice_after: NO_NOTICE_INSIDE_A_CONTROL,
            start: AUDIT_START_BOUND,
            notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        },
        &reap_within_stop_grace,
    ))
    .expect("the runtime runs the tool");
    monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_start::HOLD_AFTER_THE_START.with(|seam| seam.set(None));
    monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_start::WAIT_FOR_THE_TOOLS_NUMBER
        .with(|seam| *seam.borrow_mut() = None);
    let ToolEnd::Failed(text) = &run.end else {
        panic!(
            "a start that gave no answer is a failure of the start, not {:?}",
            run.end
        )
    };
    assert!(
        text.contains("could not start"),
        "the reason says the tool never started here: {text}"
    );
    assert!(
        !text.contains("nothing of it ran"),
        "the answer promises that nothing ran about a child it let go: {text}"
    );
    let pid: i32 = read_a_pid_within(recorded.as_path());
    assert!(
        is_collected_soon(pid),
        "the child {pid} the start handed over was left running or uncollected"
    );
    // The marker is what the tool writes a second after it starts, which is long after the answer: a child that was
    // stopped never reaches it, and one that was left running does.
    std::thread::sleep(Duration::from_millis(1_200));
    assert!(
        !marker.exists(),
        "the tool wrote after the start was answered, so the child was left running"
    );
    remove(&root);
}

/// What:
///  The longest this control lets the tool run:
///  past the notice bound,
///  so the notice is written while the tool still runs,
///  and short enough to wait out.
const NOTICE_CONTROL_CEILING: Duration = Duration::from_secs(3);

/// How long the control waits for a run that must end at its ceiling:
/// the notice bound,
/// the ceiling,
/// and room for a loaded host.
const NOTICE_CONTROL_BOUND: Duration = Duration::from_secs(30);

/// Descriptor 2 as it was before a control put a pipe on it,
/// and the putting back that happens whether or not the control's own assertions are reached.
/// Why:
///  A control that leaves a full pipe on descriptor 2 makes its own failure message wait in the kernel,
/// so the descriptor goes back before any assertion runs,
/// and a panic on the way still puts it back.
struct StandardErrorPutBack {
    saved: libc::c_int,
}

impl StandardErrorPutBack {
    /// Put descriptor 2 back now,
    /// so a failing control's message reaches the stream the test run reads.
    fn put_back(self) {
        drop(self);
    }
}

impl Drop for StandardErrorPutBack {
    fn drop(&mut self) {
        if self.saved >= 0 {
            // SAFETY: `self.saved` is the duplicate of descriptor 2 this control made, and nothing else closes it.
            unsafe {
                libc::dup2(self.saved, 2);
                libc::close(self.saved);
                self.saved = -1;
            }
        }
    }
}

/// What:
///  A standard error whose reader stopped draining does not hold the loop that ends the tool.
/// Why:
///  The line that says what a repair tool waits for is written by the loop that reads the quiet window and
/// `REPAIR_TOOL_CEILING`,
/// and `std::io::stderr()` is a blocking write:
/// a reader that stopped draining held the loop inside the kernel,
/// so neither bound ever fired and the tool the repair owns was never stopped.
/// The line is advisory beside the tool's own result,
/// so its write is abandoned at a bound of its own
/// (`wait_ceilings.rs`,
/// `REPAIR_NOTICE_WRITE_CEILING`).
/// Descriptor 2 is a full pipe for this control,
/// which nextest runs in a process of its own (`what_the_wrapper_and_the_commit_helper_say_to_each_other/the_names_states_lease_and_verdicts_of_a_queued_work_item/work_item_tests.rs`,
/// `a_failing_standard_error_does_not_stop_the_queue`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pipe = fullPipeOnDescriptor2(); const run = within(30_000, runTool(slow, command, { window: 60_000, ceiling: 3_000 }));
/// restoreDescriptor2(pipe); expect(run.end).toEqual({ kind: 'ceiling', afterMs: 3_000 });
/// ```
#[test]
fn a_standard_error_whose_reader_stopped_draining_does_not_hold_the_tool_past_its_ceiling() {
    let root: PathBuf = fixture("runs-a-full-standard-error");
    let program: PathBuf = root.join("tool");
    executable(
        program.as_path(),
        format!("#!/bin/sh\nsleep {SLOW_SECONDS}\n").as_bytes(),
    );
    let command: ToolCommand = ToolCommand {
        arguments: Vec::new(),
        directory: root.clone(),
        set: Vec::new(),
    };
    // A pipe nothing drains, filled to its own capacity: the next write waits in the kernel.
    let mut ends: [libc::c_int; 2] = [0; 2];
    assert_eq!(
        unsafe { libc::pipe(ends.as_mut_ptr()) },
        0,
        "a pipe for standard error"
    );
    let (unread, writer): (libc::c_int, libc::c_int) = (ends[0], ends[1]);
    let capacity: usize = usize::try_from(unsafe { libc::fcntl(writer, libc::F_GETPIPE_SZ) })
        .expect("the pipe's own capacity");
    let filler: Vec<u8> = vec![b'x'; capacity];
    let filled: isize = unsafe { libc::write(writer, filler.as_ptr().cast(), capacity) };
    assert_eq!(
        filled,
        isize::try_from(capacity).expect("the pipe's capacity as an isize"),
        "the pipe is full"
    );
    let saved: libc::c_int = unsafe { libc::dup(2) };
    assert!(saved >= 0, "descriptor 2 is open");
    let put_back: StandardErrorPutBack = StandardErrorPutBack {
        saved,
    };
    assert!(
        unsafe { libc::dup2(writer, 2) } >= 0,
        "descriptor 2 is the pipe"
    );
    unsafe { libc::close(writer) };
    let _unread: std::fs::File =
        unsafe { <std::fs::File as std::os::fd::FromRawFd>::from_raw_fd(unread) };
    let (sender, answers): (
        std::sync::mpsc::Sender<ToolRun>,
        std::sync::mpsc::Receiver<ToolRun>,
    ) = std::sync::mpsc::channel::<ToolRun>();
    std::thread::spawn(move || {
        let _sent = sender.send(run_tool(
            program.as_path(),
            &command,
            ToolLimits {
                window: GENEROUS,
                // The program's own window for a tool whose connection is open.
                connected_window: std::time::Duration::from_millis(150_000),
                ceiling: NOTICE_CONTROL_CEILING,
                notice_after: THE_NOTICE_BOUND_A_CONTROL_WAITS_OUT,
                start: A_START_NO_CONTROL_REACHES,
                notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
            },
        ));
    });
    let answered: Result<ToolRun, std::sync::mpsc::RecvTimeoutError> =
        answers.recv_timeout(NOTICE_CONTROL_BOUND);
    put_back.put_back();
    let run: ToolRun = answered
        .expect("the write of the notice held the loop, so the run never reached its ceiling");
    assert_eq!(
        run.end,
        ToolEnd::CeilingReached(NOTICE_CONTROL_CEILING),
        "the ceiling still ends the tool"
    );
    let said: Vec<String> = notices_said()
        .into_iter()
        .filter(|line| return line.contains(root.display().to_string().as_str()))
        .collect();
    assert_eq!(
        said.len(),
        1,
        "the notice of the wait was made, and one only: {said:?}"
    );
    remove(&root);
}

/// What:
///  The clock a repair tool runs under is given the program's connected window,
///  and not the tool's own quiet window in its place.
/// Why:
///  The two figures are different on purpose:
///  a tool may show no sign of work for its quiet window while it works (600 s),
///  and a tool whose connection to a registry is open and silent is ended at the program's window for a remote that has
///  not answered,
///  which is 150 s (`CONNECTED_PUSH_QUIET_WINDOW`),
///  which every caller hands the repair's request.
///  A clock handed the quiet window here would let a silent open connection run four times as long,
///  which no move of a wait may do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const limits = { window: 600_000, connected_window: 150_000, ceiling: 1_080_000 }; const patience = patienceOf(limits);
/// expect(patience.stall).toBe(600_000); expect(patience.connected).toBe(150_000); expect(patience.connected).not.toBe(patience.stall);
/// ```
#[test]
fn the_clock_a_repair_tool_runs_under_is_bound_by_the_program_s_connected_window() {
    // What: The limits a tool runs under, as the program builds them: the repair's own quiet window and the program's window for a silent remote.
    // Why:  The two must not be one number, or a regression that hands one for the other would read green.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const limits = { window: TOOL_QUIET_WINDOW, connected_window: CONNECTED_PUSH_QUIET_WINDOW, ceiling: ROOMY, notice_after, start, notice_write_ceiling };
    // ```
    let the_limits: ToolLimits = ToolLimits {
        window: monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::TOOL_QUIET_WINDOW,
        connected_window: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::CONNECTED_PUSH_QUIET_WINDOW,
        ceiling: ROOMY,
        // What: The three bounds the program owns beside the window, named from their own constants.
        // Why:  A control states the limits a run meets, and none of these three is the figure under test.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // notice_after: REPAIR_TOOL_NOTICE_AFTER, start: REPAIR_TOOL_START_CEILING, notice_write_ceiling: REPAIR_NOTICE_WRITE_CEILING
        // ```
        notice_after: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::REPAIR_TOOL_NOTICE_AFTER,
        start: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::REPAIR_TOOL_START_CEILING,
        notice_write_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::REPAIR_NOTICE_WRITE_CEILING,
    };
    // What: The patience the tool's clock is built from.
    // Why:  The control asks the function the production line calls, so the two figures are the ones a run meets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const patience = patienceOf(limits);
    // ```
    let patience: Patience = patience_of(&the_limits);
    let Patience::Progress {
        stall,
        connected,
    } = patience
    else {
        panic!("a repair tool's clock measures progress, not a fixed time");
    };
    assert_eq!(
        stall,
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::TOOL_QUIET_WINDOW,
        "the quiet window a tool may use up while it works is the repair's own"
    );
    assert_eq!(
        connected,
        crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::CONNECTED_PUSH_QUIET_WINDOW,
        "a tool whose connection is open and silent is bound by the program's window for a remote that has not answered"
    );
    assert_ne!(
        connected, stall,
        "and that window is not the tool's quiet window handed in twice"
    );
}
