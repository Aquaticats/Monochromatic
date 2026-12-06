//! What:
//! The tests of a shadow's own search for the tool it calls its real `mpm`:
//! that two shadow copies which each come first for the other end at once,
//! that the first one starts the real tool and the second never runs,
//! that a shadow reached through a script is stopped on arrival,
//! and which arrival marker counts as one left by a shadow.
//! Why:
//! These are the runs whose failure mode is an unbounded start loop,
//! so each one is bounded by the shared `run_bounded` and by nothing else.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // never_start_another_shadow/shadows-that-must-not-start-each-other.ts
//! test('two copies end at once and the real tool is started by the first only', ...);
//! test('a script that starts the other shadow stops on arrival', ...);
//! ```

use std::ffi::OsString;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;

/// Imports the retry record,
/// the start check the shim runs on the program it found,
/// and the two reasons a start does not happen.
use mpm_shadow::{
    constants::EXEC_FAILED_EXIT_CODE,
    nesting::MAX_NESTING,
    real_binary::{
        Candidate,
        Lookup,
    },
    shim::{
        ProgramRun,
        start_and_wait,
    },
    start_failure::{
        StartFailure,
        StartRefusal,
        describe_start_failure,
    },
};

use super::fixtures_and_bounded_runs::{
    ARRIVAL_VARIABLE,
    OWN_VERSION,
    SHADOW_EXECUTABLE,
    SHADOW_FILE,
    TOOL,
    birth_of,
    command_for,
    copy_of_another_version,
    copy_program,
    expected_first_line,
    finished,
    link_as_tool,
    run_bounded,
    scratch,
    write_real_script,
};
#[test]
fn two_copies_of_different_versions_that_each_come_first_for_the_other_end_at_once_and_the_real_tool_is_started_by_the_first_only()
 {
    let root = scratch();
    let (first, second, real) = (
        root.path().join("first"),
        root.path().join("second"),
        root.path().join("real"),
    );
    copy_program(Path::new(SHADOW_EXECUTABLE), &first.join(SHADOW_FILE));
    copy_of_another_version(&second.join(SHADOW_FILE));
    let link: PathBuf = link_as_tool(&first);
    link_as_tool(&second);
    write_real_script(&real);

    let output = finished(run_bounded(command_for(&link, &[&first, &second, &real])));

    let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        stdout.lines().next(),
        Some(expected_first_line().as_str()),
        "stdout: {stdout}"
    );
    // The marker names the shadow that started the real tool: the first, never the second copy (which must not have been
    // started). Its two last fields are the number of shadow starts this chain has made (this start is the first, because
    // the test starts the shadow with an empty environment) and the name of the tool that start looked up
    // (`src/shadow_identity/arrival_marker.rs`).
    let marker: &str = stdout.lines().nth(1).unwrap_or_default();
    assert!(
        marker.ends_with(&format!(" {OWN_VERSION} hop=1 tool={TOOL}")),
        "the real tool was not started by the first shadow alone: {marker}"
    );
}

#[test]
fn two_copies_with_no_real_tool_behind_them_end_at_once_with_a_not_found_status() {
    let root = scratch();
    let (first, second) = (root.path().join("first"), root.path().join("second"));
    copy_program(Path::new(SHADOW_EXECUTABLE), &first.join(SHADOW_FILE));
    copy_of_another_version(&second.join(SHADOW_FILE));
    let link: PathBuf = link_as_tool(&first);
    link_as_tool(&second);

    let output = finished(run_bounded(command_for(&link, &[&first, &second])));

    assert_eq!(
        output.status.code(),
        Some(127),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("no real"),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn a_launcher_record_that_names_another_shadow_version_is_skipped() {
    let root = scratch();
    let (first, second, launchers, real) = (
        root.path().join("first"),
        root.path().join("second"),
        root.path().join("launchers"),
        root.path().join("real"),
    );
    copy_program(Path::new(SHADOW_EXECUTABLE), &first.join(SHADOW_FILE));
    copy_of_another_version(&second.join(SHADOW_FILE));
    let link: PathBuf = link_as_tool(&first);
    // The launcher is a program of its own with a record beside it that names the program it starts; only its record leads to the other shadow.
    copy_program(Path::new("/usr/bin/true"), &launchers.join(TOOL));
    fs::write(
        launchers.join(format!("{TOOL}.launch")),
        format!(
            r#"{{"toolId":"t","lockFile":"/dev/null","real":"{}","scope":"repo"}}"#,
            second.join(SHADOW_FILE).display()
        ),
    )
    .expect("write the record");
    write_real_script(&real);

    let output = finished(run_bounded(command_for(
        &link,
        &[&first, &launchers, &real],
    )));

    let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        stdout.lines().next(),
        Some(expected_first_line().as_str()),
        "the launcher that leads to a shadow was started: {stdout}"
    );
}

#[test]
fn a_launcher_record_that_names_a_real_tool_is_not_skipped() {
    let root = scratch();
    let (first, launchers) = (root.path().join("first"), root.path().join("launchers"));
    copy_program(Path::new(SHADOW_EXECUTABLE), &first.join(SHADOW_FILE));
    let link: PathBuf = link_as_tool(&first);
    copy_program(Path::new("/usr/bin/true"), &launchers.join(TOOL));
    fs::write(
        launchers.join(format!("{TOOL}.launch")),
        r#"{"toolId":"t","lockFile":"/dev/null","real":"/usr/bin/true","scope":"repo"}"#,
    )
    .expect("write the record");

    let output = finished(run_bounded(command_for(&link, &[&first, &launchers])));

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn a_compiled_real_tool_still_runs_behind_the_shadow() {
    let root = scratch();
    let (first, real) = (root.path().join("first"), root.path().join("real"));
    copy_program(Path::new(SHADOW_EXECUTABLE), &first.join(SHADOW_FILE));
    let link: PathBuf = link_as_tool(&first);
    // A genuine compiled program without the shadow's identity, standing in for the real tool.
    copy_program(Path::new("/usr/bin/true"), &real.join(TOOL));

    let output = finished(run_bounded(command_for(&link, &[&first, &real])));

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn a_script_that_starts_the_other_shadow_stops_on_arrival_with_a_message_and_a_non_zero_status() {
    let root = scratch();
    let (first, second, scripts) = (
        root.path().join("first"),
        root.path().join("second"),
        root.path().join("scripts"),
    );
    copy_program(Path::new(SHADOW_EXECUTABLE), &first.join(SHADOW_FILE));
    copy_of_another_version(&second.join(SHADOW_FILE));
    link_as_tool(&second);
    let link: PathBuf = link_as_tool(&first);
    // No test of the script's bytes can tell that it leads to a shadow: only the start itself shows it.
    // The shadow starts this script as the real tool, so a child process writes it.
    crate::through_a_child_process::write_program(
        scripts.join(TOOL).as_path(),
        format!("#!/bin/sh\nexec '{}' \"$@\"\n", second.join(TOOL).display()).as_bytes(),
    );

    // The script comes after the first shadow on PATH, and the second shadow's link is not on PATH: the script is the real tool the first one finds.
    let output = finished(run_bounded(command_for(&link, &[&first, &scripts])));

    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(output.status.code(), Some(2), "stderr: {stderr}");
    assert!(stderr.contains("started by"), "stderr: {stderr}");
    assert!(output.stdout.is_empty(), "the real tool must not have run");
}

#[test]
fn an_arrival_marker_left_for_the_direct_parent_stops_the_shadow_and_one_left_for_anyone_else_does_not()
 {
    let root = scratch();
    let (first, real) = (root.path().join("first"), root.path().join("real"));
    copy_program(Path::new(SHADOW_EXECUTABLE), &first.join(SHADOW_FILE));
    let link: PathBuf = link_as_tool(&first);
    write_real_script(&real);
    let own_pid: u32 = std::process::id();

    // A start by this process: the shadow's parent is the process that wrote the marker, so it was started by a shadow.
    let mut for_parent: Command = command_for(&link, &[&first, &real]);
    for_parent.env(
        ARRIVAL_VARIABLE,
        format!(
            "spawn {own_pid} {} monochromatic-other-shadow 0.0.0",
            birth_of(own_pid)
        ),
    );
    let stopped = finished(run_bounded(for_parent));
    assert_eq!(
        stopped.status.code(),
        Some(2),
        "stderr: {}",
        String::from_utf8_lossy(&stopped.stderr)
    );

    // A marker that names another process, as one a real tool's own script inherits: ignored, the real tool runs.
    let mut for_someone_else: Command = command_for(&link, &[&first, &real]);
    for_someone_else.env(
        ARRIVAL_VARIABLE,
        format!(
            "spawn {} {} monochromatic-other-shadow 0.0.0",
            own_pid + 1,
            birth_of(own_pid)
        ),
    );
    let passed = finished(run_bounded(for_someone_else));
    assert!(
        passed.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&passed.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&passed.stdout).lines().next(),
        Some(expected_first_line().as_str())
    );

    // The right process number with another birth identity is a reused number: ignored.
    let mut reused: Command = command_for(&link, &[&first, &real]);
    reused.env(
        ARRIVAL_VARIABLE,
        format!("spawn {own_pid} 1 monochromatic-other-shadow 0.0.0"),
    );
    let passed_again = finished(run_bounded(reused));
    assert!(
        passed_again.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&passed_again.stderr)
    );
}

/// What:
/// The words a refused start of a shadow gets:
/// which path was found,
/// which shadow it is or leads to,
/// why starting it would loop,
/// and what repairs it.
/// Why:
/// The PATH lookup skips every shadow it can see,
/// so this refusal is what a start meets when the entry it chose changed between the lookup and the start
/// (an install writing a link or a launcher record in another session).
/// The words are then the only thing a person has to go on,
/// and the catch-all arm they used to reach told them to run the shadow by hand,
/// which shows a shadow answering and never that refusal.
#[test]
fn a_start_refused_because_the_program_is_a_shadow_says_what_was_found_and_what_repairs_it() {
    let root = scratch();
    let other: PathBuf = root.path().join("other").join(SHADOW_FILE);
    copy_of_another_version(&other);
    let arguments: Vec<OsString> = vec![OsString::from("installed")];

    let (refusal, retry) = match start_and_wait(&other, &arguments, 1) {
        ProgramRun::NotStarted {
            refusal,
            retry,
        } => (refusal, retry),
        other_run => panic!("a start of a shadow must be refused: {other_run:?}"),
    };
    assert!(
        matches!(refusal, StartRefusal::Shadow { .. }),
        "the refusal must keep its own reason, not travel as an error nothing classified: {refusal:?}"
    );
    // What:     The lookup that chose the path which turned out to be a shadow: the message carries it.
    // Why:      The list it holds is what the message prints instead of sending the reader to `command -v -a mpm`.
    let lookup: Lookup = Lookup {
        candidates: vec![Candidate {
            path: other.clone(),
            skipped_because: None,
        }],
        chosen: Some(other.clone()),
    };
    let text: String = describe_start_failure(&StartFailure {
        outer: &arguments,
        program: &other,
        refusal: &refusal,
        retry,
        depth: 0,
        lookup: &lookup,
    })
    .join("\n");

    for expected in [
        "mpm installed",
        &other.display().to_string(),
        "is or leads to",
        "a shadow",
        "a shadow looks for the real",
        "the `mpm` commands this run found on PATH",
        "126",
    ] {
        assert!(text.contains(expected), "{expected}: {text}");
    }
    assert!(
        !text.contains("by hand"),
        "running a shadow by hand shows a shadow answering, never this refusal: {text}"
    );
}

/// What:
/// The ring an `mpm` script on `PATH` makes when it runs this shadow as a child of its own,
/// which is the hand-off no check of a file sees.
/// Why:
/// This crate has two bounds on such a ring and they are not the same figure:
/// the count the shared marker carries reaches its cap at eight shadow starts,
/// and this crate's own nesting depth refuses at four,
/// so the ring ends on the tighter one.
/// Measured 2026-11-30T21:12:58-05:00 against the built shadow:
/// four starts of the script on `PATH`,
/// then the nesting refusal.
/// The fixture's own bound stands past both,
/// so a run that neither bound ended fails here instead of hanging the suite or leaving a ring behind.
#[test]
fn a_program_on_path_that_runs_this_shadow_as_a_child_ends_at_the_nesting_bound() {
    let root: tempfile::TempDir = scratch();
    let (first, scripts, real) = (
        root.path().join("first"),
        root.path().join("scripts"),
        root.path().join("real"),
    );
    copy_program(Path::new(SHADOW_EXECUTABLE), &first.join(SHADOW_FILE));
    let link: PathBuf = link_as_tool(&first);
    write_real_script(&real);
    fs::create_dir_all(&scripts).expect("make the folder");
    // One line per start of the program on PATH, with the marker it inherited, so the count comes from the runs themselves,
    // and the number of starts beside it, which the script reads and writes with the shell's own builtins.
    let log: PathBuf = root.path().join("starts.txt");
    let counter: PathBuf = root.path().join("starts.number");
    // The script's own bound is the wider of the two this crate has, so a run neither bound ended stops here.
    let fixture_bound: u32 = MAX_NESTING * 2;
    let script: String = format!(
        "#!/bin/sh\nn=0\nif [ -f '{counter}' ]; then read -r n < '{counter}'; fi\nn=$((n + 1))\nprintf '%s\\n' \"$n\" > '{counter}'\nprintf 'start %s\\n' \"${{MONOCHROMATIC_SHADOW_STARTED_BY:-none}}\" >> '{log}'\nif [ \"$n\" -gt {bound} ]; then\n  printf 'the fixture ended a ring that did not end\\n' >&2\n  exit 1\nfi\n'{shadow}' \"$@\"\n",
        counter = counter.display(),
        log = log.display(),
        bound = fixture_bound,
        shadow = link.display(),
    );
    let written: PathBuf = scripts.join(TOOL);
    crate::through_a_child_process::write_program(&written, script.as_bytes());

    // The script comes after this shadow on PATH and before the real tool, so it is the `mpm` the shadow finds.
    let output = finished(run_bounded(command_for(&link, &[&first, &scripts, &real])));

    let starts: u32 = fs::read_to_string(&counter)
        .expect("read the number of starts")
        .trim()
        .parse()
        .expect("the number of starts is a number");
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        !stderr.contains("the fixture ended a ring that did not end"),
        "neither of this crate's own bounds ended the ring: {stderr}"
    );
    assert_eq!(
        starts, MAX_NESTING,
        "the ring's starts on PATH: {starts}, stderr: {stderr}"
    );
    assert_eq!(
        output.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "stderr: {stderr}"
    );
    assert!(
        stderr.contains("this mpm-shadow was started by another mpm-shadow"),
        "stderr: {stderr}"
    );
    assert!(
        stderr.contains(&format!("nesting level {MAX_NESTING}, limit {MAX_NESTING}")),
        "stderr: {stderr}"
    );
    assert!(output.stdout.is_empty(), "the real tool must not have run");
}
