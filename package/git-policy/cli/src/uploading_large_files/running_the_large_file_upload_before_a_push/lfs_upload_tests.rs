//! Controls for the parent's run of the Git LFS upload.

use super::*;
use crate::uploading_large_files::deciding_when_a_push_uploads_and_reading_a_host_key_refusal::lfs_pre_push::failed_message;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_cause_and_words::{
    StopReport,
    StopWindow,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    ExitStatus,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// An argument list from words.
fn words(items: &[&str]) -> Vec<OsString> {
    return items.iter().map(OsString::from).collect();
}

/// A plan for `origin main`.
fn plan() -> UploadPlan {
    return UploadPlan {
        remotes: words(&["origin"]),
        refs: words(&["main"]),
        everything: false,
        submodules: false,
        full_scan: false,
        confirmed_tracking_refs: Vec::new(),
        objects: None,
        lfs_server: None,
    };
}

/// A stand-in `git-lfs` that records its arguments,
/// directory,
/// `git` and configuration variables,
/// then exits.
fn stand_in(
    directory: &std::path::Path,
    record: &std::path::Path,
    status: i32,
) {
    std::fs::create_dir_all(directory).expect("bin directory");
    let source: String = format!(
        "#!/bin/sh\n{{ printf '%s\\n' \"$@\"; pwd; command -v git; /usr/bin/env; }} > '{record}'\nexit {status}\n",
        record = record.display()
    );
    executable(directory.join("git-lfs").as_path(), source.as_bytes());
}

/// Run the interactive upload with the given `PATH` directories,
/// prefix and status,
/// returning result and diagnostics.
fn run(
    root: &std::path::Path,
    path: &[&std::path::Path],
    global_prefix: &[&str],
    upload: &UploadPlan,
) -> (Option<i32>, String) {
    return run_with(
        root,
        path,
        global_prefix,
        upload,
        &[(
            "XDG_STATE_HOME",
            root.join("state").to_str().expect("UTF-8"),
        )],
    );
}

/// The same with the given environment variables besides `PATH`,
/// and no variable added to the child's environment.
fn run_with(
    root: &std::path::Path,
    path: &[&std::path::Path],
    global_prefix: &[&str],
    upload: &UploadPlan,
    variables: &[(&str, &str)],
) -> (Option<i32>, String) {
    return run_with_overlay(root, path, global_prefix, upload, variables, &[]);
}

/// The same with the given variables added to the child's environment,
/// which is where the wrapper puts the no-prompt rule every command it runs carries.
fn run_with_overlay(
    root: &std::path::Path,
    path: &[&std::path::Path],
    global_prefix: &[&str],
    upload: &UploadPlan,
    variables: &[(&str, &str)],
    overlay: &[(&str, &str)],
) -> (Option<i32>, String) {
    let real: PathBuf = root.join("real");
    std::fs::create_dir_all(&real).expect("real git directory");
    executable(real.join("git").as_path(), b"#!/bin/sh\n");
    let joined = std::env::join_paths(path).expect("PATH");
    let mut environment: Vec<(OsString, OsString)> = vec![(OsString::from("PATH"), joined)];
    environment.extend(variables.iter().map(|(name, value)| {
        return (OsString::from(name), OsString::from(value));
    }));
    let mut diagnostics: Vec<u8> = Vec::new();
    let overlay_owned: Vec<(OsString, OsString)> = overlay
        .iter()
        .map(|(name, value)| {
            return (OsString::from(*name), OsString::from(*value));
        })
        .collect();
    let code = run_upload_interactive(
        upload,
        words(global_prefix).as_slice(),
        root,
        real.join("git").as_path(),
        environment.as_slice(),
        overlay_owned.as_slice(),
        &mut diagnostics,
    );
    return (
        code,
        String::from_utf8_lossy(diagnostics.as_slice()).into_owned(),
    );
}

/// A succeeding upload is silent,
/// gets the plan's arguments in the chosen directory,
/// and sees the real Git first.
#[test]
fn a_succeeding_upload_is_silent_and_sees_the_real_git_first() {
    let root = fixture("lfs-upload-ok");
    let record: PathBuf = root.join("record.txt");
    stand_in(root.join("bin").as_path(), record.as_path(), 0);
    let (code, diagnostics) = run(root.as_path(), &[root.join("bin").as_path()], &[], &plan());
    assert_eq!((code, diagnostics.as_str()), (None, ""));
    let seen: Vec<String> = std::fs::read_to_string(&record)
        .expect("record")
        .lines()
        .map(str::to_owned)
        .collect();
    let expected_arguments: Vec<String> = plan()
        .arguments(std::ffi::OsStr::new("origin"))
        .iter()
        .map(|word| {
            return word.to_string_lossy().into_owned();
        })
        .collect();
    let count: usize = expected_arguments.len();
    assert_eq!(seen[..count], expected_arguments[..]);
    assert_eq!(seen[count], root.to_string_lossy());
    assert_eq!(
        seen[count + 1],
        root.join("real/git").to_string_lossy(),
        "the real Git leads the child's PATH"
    );
    remove(root.as_path());
}

/// The `git-lfs` the caller's `PATH` finds first runs,
/// even though the real Git's directory leads the child's `PATH`.
#[test]
fn the_program_is_the_one_the_callers_path_finds_first() {
    let root = fixture("lfs-upload-order");
    let (first, second) = (root.join("first"), root.join("second"));
    let (first_record, second_record) = (root.join("first.txt"), root.join("second.txt"));
    stand_in(first.as_path(), first_record.as_path(), 0);
    stand_in(second.as_path(), second_record.as_path(), 0);
    let real_directory_program: PathBuf = root.join("real");
    std::fs::create_dir_all(&real_directory_program).expect("real directory");
    stand_in(
        real_directory_program.as_path(),
        root.join("real.txt").as_path(),
        0,
    );
    let (code, _) = run(
        root.as_path(),
        &[first.as_path(), second.as_path()],
        &[],
        &plan(),
    );
    assert_eq!(code, None);
    assert!(first_record.exists(), "the caller's first match ran");
    assert!(!second_record.exists() && !root.join("real.txt").exists());
    remove(root.as_path());
}

/// The global options travel to the child:
/// `-c` settings as the entries Git appends to `GIT_CONFIG_PARAMETERS`,
/// the repository options as their variables.
#[test]
fn the_global_options_reach_the_child() {
    let root = fixture("lfs-upload-prefix");
    let record: PathBuf = root.join("record.txt");
    stand_in(root.join("bin").as_path(), record.as_path(), 0);
    let prefix: Vec<&str> = vec![
        "-c",
        "lfs.url=http://example.invalid/x",
        "-c",
        "flag",
        "--git-dir=/g",
        "--work-tree",
        "/w",
    ];
    let (code, _) = run(
        root.as_path(),
        &[root.join("bin").as_path()],
        &prefix,
        &plan(),
    );
    assert_eq!(code, None);
    let seen: String = std::fs::read_to_string(&record).expect("record");
    for expected in [
        "GIT_CONFIG_PARAMETERS='lfs.url'='http://example.invalid/x' 'flag'='true'",
        "GIT_DIR=/g",
        "GIT_WORK_TREE=/w",
    ] {
        assert!(
            seen.lines().any(|line| {
                return line == expected;
            }),
            "{expected}: {seen}"
        );
    }
    remove(root.as_path());
}

/// A stand-in `git-lfs` that records the configuration variables it was given and nothing else of its environment,
/// then exits successfully.
/// Why:
///  A failing control prints what it recorded,
/// and the whole environment of a child holds what must never reach a log;
/// these variables are the fixture's own.
fn configuration_stand_in(
    directory: &std::path::Path,
    record: &std::path::Path,
) {
    std::fs::create_dir_all(directory).expect("bin directory");
    let source: String = format!(
        "#!/bin/sh\n/usr/bin/env | /usr/bin/grep '^GIT_CONFIG' > '{}'\nexit 0\n",
        record.display()
    );
    executable(directory.join("git-lfs").as_path(), source.as_bytes());
}

/// The `GIT_CONFIG_*` lines a stand-in recorded,
/// sorted,
/// so the whole numbered configuration can be compared at once.
fn recorded_configuration(record: &std::path::Path) -> Vec<String> {
    let text: String = std::fs::read_to_string(record).unwrap_or_default();
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    lines.sort();
    return lines;
}

/// The fixture's real Git stand-in and the environment of the child,
/// `PATH` included.
fn upload_environment(
    root: &std::path::Path,
    variables: &[(&str, &str)],
) -> (PathBuf, Vec<(OsString, OsString)>) {
    let real: PathBuf = root.join("real");
    std::fs::create_dir_all(&real).expect("real git directory");
    executable(real.join("git").as_path(), b"#!/bin/sh\n");
    let mut environment: Vec<(OsString, OsString)> = vec![(
        OsString::from("PATH"),
        std::env::join_paths([root.join("bin"), root.join("real")]).expect("PATH"),
    )];
    environment.push((
        OsString::from("XDG_STATE_HOME"),
        root.join("state").into_os_string(),
    ));
    environment.extend(variables.iter().map(|(name, value)| {
        return (OsString::from(*name), OsString::from(*value));
    }));
    return (real.join("git"), environment);
}

/// What:
///  The caller's `-c` pairs reach the child beside the pair the wrapper adds for its own lock ownership.
/// Why:
///   The invocation's overlay adds `core.lockfilePid` as a numbered pair,
/// and a caller's pair numbered into that same list lost to an inherited parameter,
/// so `-c remote.origin.pushurl=...` never reached `git-lfs`
/// and the object of the pushed pointer travelled to the fetch remote.
/// The caller's pair now travels where Git puts one,
///  in the parameters read after every numbered pair,
/// so it decides.
#[test]
fn the_callers_pairs_survive_the_pair_the_wrapper_adds_for_itself() {
    let root = fixture("lfs-upload-prefix-beside-overlay");
    let record: PathBuf = root.join("record.txt");
    configuration_stand_in(root.join("bin").as_path(), record.as_path());
    let (real_git, environment) = upload_environment(root.as_path(), &[]);
    // The overlay the invocation adds, computed from this environment as `plan_with_real_git` computes it.
    let overlay: Vec<(OsString, OsString)> =
        crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::child_environment_overlay(
            environment.as_slice(),
            real_git.as_path(),
        );
    let prefix: Vec<&str> = vec!["-c", "lfs.url=http://example.invalid/x"];
    let mut diagnostics: Vec<u8> = Vec::new();
    let code = run_upload_interactive(
        &plan(),
        words(prefix.as_slice()).as_slice(),
        root.as_path(),
        real_git.as_path(),
        environment.as_slice(),
        overlay.as_slice(),
        &mut diagnostics,
    );
    assert_eq!(
        code,
        None,
        "{}",
        String::from_utf8_lossy(diagnostics.as_slice())
    );
    let mut expected: Vec<String> = vec![
        String::from("GIT_CONFIG_COUNT=1"),
        String::from("GIT_CONFIG_KEY_0=core.lockfilePid"),
        String::from("GIT_CONFIG_VALUE_0=true"),
        String::from("GIT_CONFIG_PARAMETERS='lfs.url'='http://example.invalid/x'"),
    ];
    expected.sort();
    assert_eq!(recorded_configuration(record.as_path()), expected);
    remove(root.as_path());
}

/// What:
///  A caller's newer setting reaches the child after the same key in an inherited `GIT_CONFIG_PARAMETERS`,
/// in both spellings,
/// so the newer setting is the one Git reads last.
/// Why:
///   Git appends a command-line setting after the parameters it inherited;
/// a child given the caller's pair only as a numbered one read the inherited setting instead,
/// and the upload of a pushed pointer travelled to the server the caller had replaced.
#[test]
fn an_inherited_command_scope_does_not_override_the_callers_newer_setting() {
    const INHERITED: (&str, &str) = (
        "GIT_CONFIG_PARAMETERS",
        "'lfs.url'='http://old.invalid/lfs'",
    );
    const EXPECTED: &str = "GIT_CONFIG_PARAMETERS='lfs.url'='http://old.invalid/lfs' 'lfs.url'='http://new.invalid/lfs'";
    for (case, prefix) in [
        ("dash-c", vec!["-c", "lfs.url=http://new.invalid/lfs"]),
        ("config-env", vec!["--config-env=lfs.url=POLICY_PUSH_URL"]),
    ] {
        let root = fixture(format!("lfs-upload-inherited-{case}").as_str());
        let record: PathBuf = root.join("record.txt");
        configuration_stand_in(root.join("bin").as_path(), record.as_path());
        let (real_git, environment) = upload_environment(
            root.as_path(),
            &[INHERITED, ("POLICY_PUSH_URL", "http://new.invalid/lfs")],
        );
        let mut diagnostics: Vec<u8> = Vec::new();
        let code = run_upload_interactive(
            &plan(),
            words(prefix.as_slice()).as_slice(),
            root.as_path(),
            real_git.as_path(),
            environment.as_slice(),
            &[],
            &mut diagnostics,
        );
        assert_eq!(
            code,
            None,
            "{case}: {}",
            String::from_utf8_lossy(diagnostics.as_slice())
        );
        assert_eq!(
            recorded_configuration(record.as_path()),
            vec![String::from(EXPECTED)],
            "{case}"
        );
        remove(root.as_path());
    }
}

/// What:
///  A configuration the caller names through the environment reaches the child as the pair it sets,
/// in both spellings Git accepts.
/// Why:
///   `git-lfs` reads Git's configuration through `git config`,
/// so a `--config-env` that is not carried there is a setting the upload never sees;
/// a push URL given that way sent the object to the fetch remote while the ref went to the push remote.
#[test]
fn a_configuration_from_the_environment_reaches_the_child_in_both_spellings() {
    let root = fixture("lfs-upload-config-env");
    for prefix in [
        vec!["--config-env=remote.origin.pushurl=POLICY_PUSH_URL"],
        vec!["--config-env", "remote.origin.pushurl=POLICY_PUSH_URL"],
    ] {
        let record: PathBuf = root.join("record.txt");
        let _removed = std::fs::remove_file(record.as_path());
        configuration_stand_in(root.join("bin").as_path(), record.as_path());
        let (real_git, environment) = upload_environment(
            root.as_path(),
            &[("POLICY_PUSH_URL", "http://example.invalid/from-environment")],
        );
        let mut diagnostics: Vec<u8> = Vec::new();
        let code = run_upload_interactive(
            &plan(),
            words(prefix.as_slice()).as_slice(),
            root.as_path(),
            real_git.as_path(),
            environment.as_slice(),
            &[],
            &mut diagnostics,
        );
        assert_eq!(
            code,
            None,
            "{prefix:?}: {}",
            String::from_utf8_lossy(diagnostics.as_slice())
        );
        let mut expected: Vec<String> = vec![String::from(
            "GIT_CONFIG_PARAMETERS='remote.origin.pushurl'='http://example.invalid/from-environment'",
        )];
        expected.sort();
        assert_eq!(
            recorded_configuration(record.as_path()),
            expected,
            "{prefix:?}"
        );
    }
    remove(root.as_path());
}

/// What:
///  A `--config-env` the invocation's environment cannot answer starts no upload at all.
/// Why:
///   Git refuses such a command line itself,
/// so the push never runs;
/// an upload started now would send the objects to whichever server the setting that could not be read does not name.
#[test]
fn a_configuration_the_environment_cannot_answer_starts_no_upload() {
    let root = fixture("lfs-upload-config-env-unanswerable");
    for prefix in [
        vec!["--config-env=remote.origin.pushurl=POLICY_PUSH_URL_NOT_SET"],
        vec!["--config-env=remote.origin.pushurl"],
        vec!["--config-env=remote.origin.pushurl="],
    ] {
        let record: PathBuf = root.join("record.txt");
        let _removed = std::fs::remove_file(record.as_path());
        configuration_stand_in(root.join("bin").as_path(), record.as_path());
        let (real_git, environment) = upload_environment(
            root.as_path(),
            &[("POLICY_PUSH_URL", "http://example.invalid/from-environment")],
        );
        let mut diagnostics: Vec<u8> = Vec::new();
        let code = run_upload_interactive(
            &plan(),
            words(prefix.as_slice()).as_slice(),
            root.as_path(),
            real_git.as_path(),
            environment.as_slice(),
            &[],
            &mut diagnostics,
        );
        assert_eq!(code, None, "{prefix:?}");
        assert!(
            diagnostics.is_empty(),
            "{prefix:?}: {}",
            String::from_utf8_lossy(diagnostics.as_slice())
        );
        assert_eq!(
            recorded_configuration(record.as_path()),
            Vec::<String>::new(),
            "{prefix:?}: the upload ran"
        );
    }
    remove(root.as_path());
}

/// A failing upload stops with its own status and the explanation;
/// a missing program stops with status 1.
#[test]
fn a_failing_or_missing_upload_stops_with_the_explanation() {
    let root = fixture("lfs-upload-fail");
    let failing_status: i32 = 7;
    stand_in(
        root.join("bin").as_path(),
        root.join("record.txt").as_path(),
        failing_status,
    );
    let (code, diagnostics) = run(root.as_path(), &[root.join("bin").as_path()], &[], &plan());
    assert_eq!(code, Some(failing_status));
    assert!(
        diagnostics.contains(&failed_message(&format!(
            "exited with status {failing_status}"
        ))),
        "{diagnostics}"
    );
    let empty: PathBuf = root.join("empty");
    std::fs::create_dir(&empty).expect("empty directory");
    let (missing_code, missing) = run(root.as_path(), &[empty.as_path()], &[], &plan());
    let empty_path: Vec<(OsString, OsString)> =
        vec![(OsString::from("PATH"), empty.clone().into_os_string())];
    assert_eq!(
        (missing_code, missing),
        (
            Some(1),
            missing_program_message(&ProgramSearch::of(empty_path.as_slice()))
        )
    );
    remove(root.as_path());
}

//region A wrapper run in a process the control started

/// How long the upload would run if nothing stopped it,
/// in whole seconds;
/// far past the control.
const HOLD_SECONDS: u32 = 3_000;

/// The stall window these controls give the upload,
/// in whole seconds:
/// short enough to assert,
/// long enough that a process start under load fits inside it.
const STALL_SECONDS: &str = "2";

/// Environment variable naming the helper's scenario.
const HELPER_MODE_VARIABLE: &str = "CLI_GIT_LFS_UPLOAD_TEST_MODE";

/// Environment variable naming the fixture root the helper runs in.
const HELPER_ROOT_VARIABLE: &str = "CLI_GIT_LFS_UPLOAD_TEST_ROOT";

/// The filter that selects this file's helper entry inside the helper process.
const HELPER_FILTER: &str = "uploading_large_files::running_the_large_file_upload_before_a_push::lfs_upload::tests::helper_entry";

/// How long a control waits for one helper step before failing.
const HELPER_STEP_TIMEOUT: Duration = Duration::from_secs(120);

/// What:
///  A stand-in program that never answers,
/// which is the shape of a server that accepts the connection and never replies.
/// It records its own number and then waits far past every bound.
/// Why:
///   The bound must be shown to end the program and to report the stop,
/// not to wait for it to decide.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.writeFileSync(bin/git-lfs, `#!/bin/sh\necho $$ > '${pid}'\nexec sleep ${HOLD}`)
/// ```
fn never_answering_program(
    bin: &Path,
    pid_file: &Path,
) {
    std::fs::create_dir_all(bin).expect("bin directory");
    let source: String = format!(
        "#!/bin/sh\necho $$ > '{}'\nexec /usr/bin/sleep {HOLD_SECONDS}\n",
        pid_file.display()
    );
    executable(bin.join("git-lfs").as_path(), source.as_bytes());
}

/// Whether a process number still names a living process.
fn alive(pid: i32) -> bool {
    // SAFETY: signal 0 takes no pointers and only asks whether the number names a process.
    return unsafe { libc::kill(pid, 0) } == 0;
}

/// What:
///  The helper:
///  one upload run in a process of its own,
/// for the controls that send the wrapper a signal or leave a stand-in holding.
/// Why:
///   The guard's handlers are process-wide and the first guard of a process owns them
///  (`process/signal_relay.rs`),
/// so a signal sent to this test binary reaches every control sharing a threaded run,
/// and wherever no guard is installed at that instant the signal's default action ends the whole test binary.
/// A helper holds one upload and its own guard,
/// so the signal reaches only the program that helper waits for,
/// and the stand-in it starts stays in the helper's process group,
/// which `spawn_owned` ends with the test thread.
///  Outside the helper environment this test does nothing.
#[test]
fn helper_entry() {
    let Some(mode) = std::env::var_os(HELPER_MODE_VARIABLE) else {
        return;
    };
    let root: PathBuf = PathBuf::from(
        std::env::var_os(HELPER_ROOT_VARIABLE).expect("the helper is given its root"),
    );
    let bin: PathBuf = root.join("bin");
    let state: String = root.join("state").to_string_lossy().into_owned();
    let mut variables: Vec<(&str, &str)> = vec![("XDG_STATE_HOME", state.as_str())];
    if mode.to_string_lossy() == "stall" {
        variables.push((
            crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::PUSH_DEADLINE_VARIABLE,
            STALL_SECONDS,
        ));
    }
    let (code, diagnostics) = run_with(
        root.as_path(),
        &[bin.as_path()],
        &[],
        &plan(),
        variables.as_slice(),
    );
    std::fs::write(root.join("upload.code"), format!("{}\n", code.unwrap_or(0)))
        .expect("the helper records its status");
    std::fs::write(root.join("upload.diagnostics"), diagnostics)
        .expect("the helper records its diagnostics");
    std::process::exit(code.unwrap_or(0));
}

/// Start this test binary as the upload helper for one scenario.
fn spawn_upload_helper(
    mode: &str,
    root: &Path,
) -> Child {
    // Owned, so a helper still waiting when a control fails does not outlive it; its streams answer nothing the parent reads.
    let environment: [(&str, &std::ffi::OsStr); 2] = [
        (HELPER_MODE_VARIABLE, std::ffi::OsStr::new(mode)),
        (HELPER_ROOT_VARIABLE, root.as_os_str()),
    ];
    return monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::started(
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
            exact_test: HELPER_FILTER,
            environment: environment.as_slice(),
            standard_output: Stdio::null(),
            standard_error: Stdio::null(),
            ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
        },
    );
}

/// Wait until `path` appears while the helper runs,
/// or fail after the step timeout or when the helper ended.
fn wait_for_helper_file(
    path: &Path,
    helper: &mut Child,
) {
    let started: Instant = Instant::now();
    while !path.exists() {
        assert!(
            started.elapsed() < HELPER_STEP_TIMEOUT,
            "{} never appeared",
            path.display()
        );
        if let Some(status) = helper.try_wait().expect("the helper's status") {
            panic!(
                "the helper ended before {} appeared: {status:?}",
                path.display()
            );
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Wait,
/// bounded,
/// for the helper's own end.
fn finish_helper(helper: &mut Child) -> ExitStatus {
    let started: Instant = Instant::now();
    loop {
        if let Some(status) = helper.try_wait().expect("the helper's status") {
            return status;
        }
        assert!(
            started.elapsed() < HELPER_STEP_TIMEOUT,
            "the helper did not end"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Send one signal to the helper from this test process,
/// so the kernel records it as sent by a process and the helper's guard relays it.
fn send_to_helper(
    helper: &Child,
    signal: libc::c_int,
) {
    let target: libc::pid_t =
        libc::pid_t::try_from(helper.id()).expect("a helper pid fits the pid type");
    // SAFETY: `kill` takes no pointers, and the target is the helper this control started.
    let sent: libc::c_int = unsafe { libc::kill(target, signal) };
    assert_eq!(sent, 0, "the signal was delivered to the helper");
}

/// The answer the helper recorded:
/// its status and its diagnostics.
fn helper_answer(root: &Path) -> (i32, String) {
    let code: i32 = std::fs::read_to_string(root.join("upload.code"))
        .expect("the helper recorded its status")
        .trim()
        .parse()
        .expect("a status");
    let diagnostics: String = std::fs::read_to_string(root.join("upload.diagnostics"))
        .expect("the helper recorded its diagnostics");
    return (code, diagnostics);
}

//endregion

/// An upload ended by a signal says so by number,
/// and a signal sent to the wrapper reaches the child.
#[test]
fn an_upload_ended_by_a_signal_names_the_signal() {
    let root = fixture("lfs-upload-signal");
    let bin: PathBuf = root.join("bin");
    std::fs::create_dir(&bin).expect("bin directory");
    executable(
        bin.join("git-lfs").as_path(),
        b"#!/bin/sh\nkill -TERM $$\nsleep 5\n",
    );
    let (code, diagnostics) = run(root.as_path(), &[bin.as_path()], &[], &plan());
    assert!(code.is_some_and(|status| {
        return status != 0;
    }));
    assert!(
        diagnostics.contains(&format!("was ended by signal {}", libc::SIGTERM)),
        "{diagnostics}"
    );
    remove(root.as_path());
}

/// A push that recurses into submodules gets the notice before the upload runs.
#[test]
fn a_submodule_push_gets_the_notice() {
    let root = fixture("lfs-upload-submodules");
    stand_in(
        root.join("bin").as_path(),
        root.join("record.txt").as_path(),
        0,
    );
    let marked: UploadPlan = UploadPlan {
        submodules: true,
        ..plan()
    };
    let (code, diagnostics) = run(root.as_path(), &[root.join("bin").as_path()], &[], &marked);
    assert_eq!((code, diagnostics), (None, submodule_notice()));
    remove(root.as_path());
}

/// A signal sent to the wrapper while an upload runs reaches the upload:
/// the child is gone,
/// and the status is the signal's.
///  The wrapper runs in a helper process of its own,
/// because the guard's handlers are process-wide
///  (`process/signal_relay.rs`),
/// so a signal sent to this test binary would reach every control of a threaded run.
#[test]
fn a_signal_sent_to_the_wrapper_stops_the_upload() {
    let root: PathBuf = fixture("lfs-upload-relay");
    let bin: PathBuf = root.join("bin");
    let pid_file: PathBuf = root.join("upload.pid");
    never_answering_program(bin.as_path(), pid_file.as_path());
    let mut helper: Child = spawn_upload_helper("relay", root.as_path());
    // The stand-in appears only after the helper's guard is installed and its child started, so the number the helper was
    // given at spawn names the process this control signals, not one it read from a file.
    wait_for_helper_file(pid_file.as_path(), &mut helper);
    send_to_helper(&helper, libc::SIGTERM);
    let status: ExitStatus = finish_helper(&mut helper);
    assert!(
        status.code().is_some(),
        "the helper ended by its own answer, not a signal: {status:?}"
    );
    let (code, diagnostics) = helper_answer(root.as_path());
    assert_eq!(code, 128 + libc::SIGTERM, "{diagnostics}");
    assert!(
        diagnostics.contains(&format!("was ended by signal {}", libc::SIGTERM)),
        "{diagnostics}"
    );
    assert_eq!(
        status.code(),
        Some(128 + libc::SIGTERM),
        "the wrapper's own status is what the helper exits with"
    );
    let child: i32 = std::fs::read_to_string(pid_file.as_path())
        .expect("pid")
        .trim()
        .parse()
        .expect("a pid");
    assert!(
        !alive(child),
        "the upload was still running after the signal"
    );
    remove(root.as_path());
}

/// The line `git-lfs` printed in the incident,
/// with the token the `lfs.url` carries.
const INCIDENT_LINE: &str = "batch response: Fatal error: Server error https://user:secret@lfs.example.invalid/objects/batch from HTTP 503";

/// A stand-in `git-lfs` that counts its runs in `counter` and,
/// for the first `failures` runs,
/// prints the text of `message_file` on standard error and exits with `status`;
/// later runs succeed.
fn failing_stand_in(
    directory: &std::path::Path,
    counter: &std::path::Path,
    failures: u32,
    message: &str,
    status: i32,
) {
    std::fs::create_dir_all(directory).expect("bin directory");
    let message_file: PathBuf = directory.join("message.txt");
    std::fs::write(&message_file, format!("{message}\n")).expect("message");
    let source: String = format!(
        "#!/bin/sh\nn=$(/usr/bin/cat '{counter}' 2>/dev/null || echo 0)\nn=$((n + 1))\necho $n > '{counter}'\n\
         if [ \"$n\" -le {failures} ]; then /usr/bin/cat '{message_file}' >&2; exit {status}; fi\nexit 0\n",
        counter = counter.display(),
        message_file = message_file.display()
    );
    executable(directory.join("git-lfs").as_path(), source.as_bytes());
}

/// How many times the stand-in ran.
fn runs_of(counter: &std::path::Path) -> u32 {
    return std::fs::read_to_string(counter).map_or(0, |text| {
        return text.trim().parse().unwrap_or(0);
    });
}

/// A server error is not run again by the wrapper:
/// pick 12 of the shipped-limits audit (the coordinator's under the owner's delegation,
/// open to the owner's veto) classes an HTTP 5xx as outside our control,
/// retried by the service's push retry plan alone.
/// The upload runs once,
/// the program's status is kept,
/// the explanation follows,
/// and no retry is announced.
#[test]
fn a_server_error_ends_the_upload_at_once_with_the_explanation() {
    let root = fixture("lfs-upload-server-error-once");
    let counter: PathBuf = root.join("count.txt");
    failing_stand_in(
        root.join("bin").as_path(),
        counter.as_path(),
        99,
        INCIDENT_LINE,
        2,
    );
    let state: String = root.join("state").to_string_lossy().into_owned();
    let variables = [("XDG_STATE_HOME", state.as_str())];
    let (code, diagnostics) = run_with(
        root.as_path(),
        &[root.join("bin").as_path()],
        &[],
        &plan(),
        &variables,
    );
    assert_eq!(code, Some(2), "{diagnostics}");
    assert_eq!(
        runs_of(counter.as_path()),
        1,
        "the wrapper does not run the upload again: {diagnostics}"
    );
    assert!(!diagnostics.contains("retry 1"), "{diagnostics}");
    assert!(
        diagnostics.ends_with(&failed_message("exited with status 2")),
        "{diagnostics}"
    );
    assert!(!diagnostics.contains("secret"), "{diagnostics}");
    remove(root.as_path());
}

/// A refused credential,
/// a missing object,
/// a failure with no known wording and a server error beside a missing object are each run once,
/// as every other failure is:
/// the wrapper runs the upload again for none of them.
#[test]
fn every_failure_runs_the_upload_once() {
    let cases: [(&str, &str, i32); 4] = [
        (
            "auth",
            "batch response: Authorization error: https://u:secret@lfs.invalid/objects/batch",
            2,
        ),
        (
            "missing",
            "Git LFS upload failed:\n  (missing) big.bin (abc)",
            2,
        ),
        ("unknown", "something else went wrong", 1),
        (
            "mixed",
            "Server error https://u:secret@lfs.invalid/o from HTTP 503\n  (missing) big.bin (abc)",
            2,
        ),
    ];
    for (name, message, status) in cases {
        let root = fixture(&format!("lfs-upload-once-{name}"));
        let counter: PathBuf = root.join("count.txt");
        failing_stand_in(
            root.join("bin").as_path(),
            counter.as_path(),
            99,
            message,
            status,
        );
        let state: String = root.join("state").to_string_lossy().into_owned();
        let variables = [("XDG_STATE_HOME", state.as_str())];
        let (code, diagnostics) = run_with(
            root.as_path(),
            &[root.join("bin").as_path()],
            &[],
            &plan(),
            &variables,
        );
        assert_eq!(code, Some(status), "{name}: {diagnostics}");
        assert_eq!(runs_of(counter.as_path()), 1, "{name}: {diagnostics}");
        assert!(!diagnostics.contains("retry 1"), "{name}: {diagnostics}");
        assert!(
            !diagnostics.contains("u:secret"),
            "{name}: the credential of the fixture's URL is masked: {diagnostics}"
        );
        remove(root.as_path());
    }
}

/// A caller whose environment names no scratch location gets a refusal that says how to go on,
/// not an unmasked run.
#[test]
fn an_upload_that_cannot_capture_its_output_is_refused_with_the_ways_forward() {
    let root = fixture("lfs-upload-no-scratch");
    let counter: PathBuf = root.join("count.txt");
    failing_stand_in(
        root.join("bin").as_path(),
        counter.as_path(),
        0,
        INCIDENT_LINE,
        2,
    );
    let (code, diagnostics) = run_with(
        root.as_path(),
        &[root.join("bin").as_path()],
        &[],
        &plan(),
        &[],
    );
    assert_eq!(code, Some(1));
    assert!(
        diagnostics.contains("GIT_LFS_SKIP_PUSH=1") && diagnostics.contains("XDG_STATE_HOME"),
        "{diagnostics}"
    );
    assert_eq!(runs_of(counter.as_path()), 0, "nothing ran");
    remove(root.as_path());
}

/// What:
///  The coordinator's Git for a fixture whose `PATH` finds `bin` first,
///  with the upload switched on,
///  and the folders after `bin` given by the caller.
/// Why:
///   A control that proves the refusal for a `git-lfs` the list does not hold must not name `/usr/bin` or `/bin`:
/// a developer's machine and the container gate image install the real program there,
/// so the search found it and the control passed without checking the refusal (L5 of the alpha.45 release pass).
/// Naming only the fixture's own folders keeps the control the same on every machine.
fn push_git_through_a_list_of(
    bin: &std::path::Path,
    root: &std::path::Path,
    then: &[&std::path::Path],
) -> PushGit {
    let folders: Vec<&std::path::Path> = std::iter::once(bin).chain(then.iter().copied()).collect();
    let path: OsString = std::env::join_paths(folders).expect("a PATH");
    let mut environment: Vec<(OsString, OsString)> = vec![
        (OsString::from("PATH"), path),
        (OsString::from("GIT_CONFIG_NOSYSTEM"), OsString::from("1")),
        (
            OsString::from("GIT_CONFIG_GLOBAL"),
            OsString::from(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG),
        ),
    ];
    environment.extend(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::scratch_environment());
    return PushGit {
        global_prefix: Vec::new(),
        real_git: root.join("real-git"),
        cwd: root.to_path_buf(),
        environment,
        lfs: true,
    };
}

/// The coordinator's Git for a fixture whose `PATH` finds `bin` first,
/// with the upload switched on and the host's own program folders after it.
fn push_git_through(
    bin: &std::path::Path,
    root: &std::path::Path,
) -> PushGit {
    return push_git_through_a_list_of(
        bin,
        root,
        &[
            std::path::Path::new("/usr/bin"),
            std::path::Path::new("/bin"),
        ],
    );
}

/// A stand-in `git-lfs` that answers `status` after a moment,
/// so a wait that held its thread is visible beside it.
fn slow_stand_in(
    directory: &std::path::Path,
    status: i32,
) {
    std::fs::create_dir_all(directory).expect("bin directory");
    let source: String = format!("#!/bin/sh\nsleep 0.2\nexit {status}\n");
    executable(directory.join("git-lfs").as_path(), source.as_bytes());
}

/// What:
///  The awaited upload answers what the synchronous upload answers,
/// and a task beside it keeps running while the program does.
/// Why:
///   The landing round's push uploads the objects of its commits as a task,
/// and a difference between the faces would be an upload that reported another program's result,
/// or a round whose other directories stopped for the whole upload.
#[test]
fn the_awaited_upload_answers_what_the_synchronous_upload_answers() {
    for status in [0, 7] {
        let root: PathBuf = fixture(format!("lfs-upload-awaiting-{status}").as_str());
        std::fs::write(root.join("real-git"), b"#!/bin/sh\n").expect("stand-in real git");
        let bin: PathBuf = root.join("bin");
        slow_stand_in(bin.as_path(), status);
        let context: PushGit = push_git_through(bin.as_path(), root.as_path());
        let answer = run_upload_bounded(&context, &plan());
        let (awaited, ticks): (Result<Option<PushAttempt>, SingleFlightError>, u32) =
            monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::ticker_beside_a_wait::with_a_ticker_beside(
                run_upload_bounded_awaiting(&context, &plan()),
            );
        assert_eq!(format!("{awaited:?}"), format!("{answer:?}"), "{status}");
        assert!(
            ticks > 0,
            "the wait for the upload held the thread: the task beside it never ran"
        );
        remove(root.as_path());
    }
}

/// What:
///  The awaited upload asks for a place of the process's bound before it looks `git-lfs` up,
/// so the filesystem lookup is a job of the blocking pool and never the task that shares the round.
/// Why:
///   A lookup on the task would hold every other directory of the round,
/// and no job would ever ask for the place this control holds
///  (`testing/parallel_test_support.rs`).
/// The bound is made once for the whole process and is never resized,
/// so a hold that comes after another test's blocking job decides nothing,
/// and this body runs in a child of its own
/// (`foundation/blocking_jobs_within_the_budget.rs`,
/// issue 6477).
#[test]
fn the_awaited_upload_asks_for_a_place_of_the_processs_bound_before_it_reads_the_path() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_awaited_upload_asks_for_a_place_of_the_processs_bound_before_it_reads_the_path",
        || {
            let root: PathBuf = fixture("lfs-upload-awaiting-place");
            std::fs::write(root.join("real-git"), b"#!/bin/sh\n").expect("stand-in real git");
            let bin: PathBuf = root.join("bin");
            slow_stand_in(bin.as_path(), 0);
            let context: PushGit = push_git_through(bin.as_path(), root.as_path());
            let (given_back, finished) =
                monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::hold_the_only_place();
            let started = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::spawn_on_runtime(async move {
                return run_upload_bounded_awaiting(&context, &plan()).await;
            });
            assert!(
                started.is_some(),
                "the runtime has workers, so the awaiting upload can run on it"
            );
            let asked: bool = finished
                .recv_timeout(monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::PATIENCE)
                .expect("the holder of the place answered");
            assert!(
                asked,
                "the upload read the caller's PATH without asking for a place of the process's bound"
            );
            // The place it asked for is free again, so the upload finishes; the stand-in answers nothing and succeeds.
            let answered = std::thread::scope(|scope| {
                return scope
                    .spawn(|| {
                        return monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(async move {
                            return match started {
                                Some(handle) => handle.await.expect("the upload ran"),
                                None => panic!("the runtime has workers"),
                            };
                        });
                    })
                    .join()
                    .expect("the thread that waits for the upload ended");
            });
            assert!(
                answered
                    .expect("the runtime answered")
                    .expect("the stand-in git-lfs answers")
                    .is_none(),
                "the stand-in succeeds"
            );
            assert!(
                given_back.load(std::sync::atomic::Ordering::SeqCst),
                "the holder gave the place back after the ask"
            );
            remove(root.as_path());
        },
    );
}

//region An upload that shows no sign of work, and one that needed a login

/// How much longer than the stall window and the stop grace a control's run may take under host load,
/// in whole seconds.
const LOAD_ALLOWANCE_SECONDS: u64 = 60;

/// An upload that shows no sign of work is stopped at the push's stall window,
/// its program is ended,
/// and the person is told the stop,
/// never a status the program chose.
#[test]
fn an_upload_that_shows_no_sign_of_work_is_stopped_at_the_stall_window() {
    let root: PathBuf = fixture("lfs-upload-stall");
    let pid_file: PathBuf = root.join("upload.pid");
    let bin: PathBuf = root.join("bin");
    never_answering_program(bin.as_path(), pid_file.as_path());
    let started: Instant = Instant::now();
    let mut helper: Child = spawn_upload_helper("stall", root.as_path());
    let status: ExitStatus = finish_helper(&mut helper);
    let elapsed: Duration = started.elapsed();
    assert!(
        status.code().is_some(),
        "the helper ended by its own answer, not a signal: {status:?}"
    );
    let (code, diagnostics) = helper_answer(root.as_path());
    assert_eq!(
        code,
        i32::try_from(STOPPED_EXIT_CODE).unwrap_or(1),
        "{diagnostics}"
    );
    assert_eq!(
        status.code(),
        Some(code),
        "the wrapper's own status is what the helper exits with"
    );
    assert!(
        diagnostics.contains(&format!(
            "made no progress for {STALL_SECONDS} seconds and was stopped"
        )),
        "{diagnostics}"
    );
    assert!(
        diagnostics.contains("was not started and nothing was published"),
        "{diagnostics}"
    );
    assert!(
        elapsed
            < std::time::Duration::from_secs(
                STALL_SECONDS.parse::<u64>().expect("a whole number")
                    + STOP_GRACE.as_secs()
                    + LOAD_ALLOWANCE_SECONDS
            ),
        "the upload was stopped at its window and its grace, not when the program chose to end: {elapsed:?}"
    );
    let recorded: String = std::fs::read_to_string(pid_file.as_path()).unwrap_or_default();
    let pid: i32 = recorded.trim().parse().unwrap_or(0);
    assert!(pid > 0, "the stand-in recorded its number: {recorded:?}");
    assert!(
        !alive(pid),
        "the stopped upload's program is still running as {pid}"
    );
    remove(root.as_path());
}

/// The line Git and git-lfs print when a login is missing and no prompt may open,
/// as Git 2.56.0 writes it.
const LOGIN_NEEDED_LINE: &str =
    "fatal: could not read Username for 'https://lfs.example.invalid': No such device or address";

/// The line git-lfs 3.8.1 prints when every login it was given was refused,
/// which is a login failure too and is not the wrapper's refusal to prompt.
const REFUSED_LOGIN_LINE: &str = "too many authentication attempts";

/// A destination that carries a user and a token,
/// as the incident's `lfs.url` did.
const CREDENTIALED_DESTINATION: &str = "https://user:secret@lfs.example.invalid/objects";

/// A plan for that destination,
/// with no refs,
/// so the upload runs the scan form the incident's push used.
fn credentialed_plan() -> UploadPlan {
    return UploadPlan {
        remotes: words(&[CREDENTIALED_DESTINATION]),
        refs: Vec::new(),
        everything: true,
        submodules: false,
        full_scan: true,
        confirmed_tracking_refs: Vec::new(),
        objects: None,
        lfs_server: None,
    };
}

/// What:
///  A failed upload whose program said it needed a login is explained with the server's name,
/// the reason nothing asked,
/// and every way to give `git-lfs` a login,
/// with no credential in any of it.
/// Why:
///   This refusal is the wrapper's own doing (it refused to prompt),
/// so it is the one whose way forward only the wrapper can name
///  (`doc/troubleshooting/lfs-credential-in-url.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(diagnostics).toContain('the server `lfs.example.invalid`'); expect(diagnostics).not.toContain('user:secret');
/// ```
#[test]
fn an_upload_that_needed_a_login_names_the_server_and_how_to_give_one() {
    let root: PathBuf = fixture("lfs-upload-login");
    let counter: PathBuf = root.join("count.txt");
    failing_stand_in(
        root.join("bin").as_path(),
        counter.as_path(),
        99,
        LOGIN_NEEDED_LINE,
        128,
    );
    let state: String = root.join("state").to_string_lossy().into_owned();
    let variables = [("XDG_STATE_HOME", state.as_str())];
    // Every child is given the no-prompt rule, so the refusal's words must say that and never that a terminal decided it.
    let no_prompt: [(&str, &str); 4] = [
        (crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::ASKPASS_VARIABLE, ""),
        (
            crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::TERMINAL_PROMPT_VARIABLE,
            "0",
        ),
        (
            crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::SSH_ASKPASS_VARIABLE,
            crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::NO_ANSWER_PROGRAM,
        ),
        (
            crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::ASKPASS_REQUIRE_VARIABLE,
            crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::ASKPASS_REQUIRE_FORCE,
        ),
    ];
    let (code, diagnostics) = run_with_overlay(
        root.as_path(),
        &[root.join("bin").as_path()],
        &[],
        &credentialed_plan(),
        &variables,
        &no_prompt,
    );
    assert_eq!(code, Some(128), "{diagnostics}");
    assert!(
        diagnostics.contains("the server `lfs.example.invalid`"),
        "the server is named: {diagnostics}"
    );
    assert!(
        diagnostics.contains("never lets a command ask"),
        "the reason nothing asked is stated: {diagnostics}"
    );
    assert!(
        diagnostics.contains(crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::ASKPASS_REQUIRE_VARIABLE),
        "the words name the rule OpenSSH reads: {diagnostics}"
    );
    assert!(
        !diagnostics.contains("controlling terminal"),
        "no terminal decides this any more: {diagnostics}"
    );
    assert!(
        diagnostics.contains("credential.helper"),
        "the way to store a login is named: {diagnostics}"
    );
    assert!(
        diagnostics.contains("doc/troubleshooting/lfs-credential-in-url.md"),
        "the note is cited: {diagnostics}"
    );
    assert!(
        !diagnostics.contains("user:secret"),
        "the credential part of the destination is never repeated: {diagnostics}"
    );
    remove(root.as_path());
}

/// What:
///  A login failure whose stand-in has a terminal at it is explained with the same no-prompt rules,
///  because the wrapper tells every command never to ask.
/// Why:
///   The owner's answer of 2026-11-19T16:58:00-05:00 supersedes the rule that a command a person typed keeps Git's own
///   prompting for credentials:
///  a stand-in at a terminal opens `/dev/tty` and prints the refusal git-lfs prints when every login it was given is
///  rejected (`too many authentication attempts`),
///  and the words a person reads may not claim that a terminal changed what the wrapper allowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(diagnostics).toContain('never lets a command ask'); expect(diagnostics).not.toContain('controlling terminal');
/// ```
#[test]
fn an_upload_that_needed_a_login_at_a_terminal_is_told_the_same_rule() {
    let root: PathBuf = fixture("lfs-upload-login-at-terminal");
    let counter: PathBuf = root.join("count.txt");
    failing_stand_in(
        root.join("bin").as_path(),
        counter.as_path(),
        99,
        REFUSED_LOGIN_LINE,
        128,
    );
    let state: String = root.join("state").to_string_lossy().into_owned();
    let variables = [("XDG_STATE_HOME", state.as_str())];
    // The overlay every command is given now, so the stand-in's terminal is the only difference from the case above.
    let no_prompt: [(&str, &str); 4] = [
        (crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::ASKPASS_VARIABLE, ""),
        (
            crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::TERMINAL_PROMPT_VARIABLE,
            "0",
        ),
        (
            crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::SSH_ASKPASS_VARIABLE,
            crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::NO_ANSWER_PROGRAM,
        ),
        (
            crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::ASKPASS_REQUIRE_VARIABLE,
            crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::ASKPASS_REQUIRE_FORCE,
        ),
    ];
    let (code, diagnostics) = run_with_overlay(
        root.as_path(),
        &[root.join("bin").as_path()],
        &[],
        &credentialed_plan(),
        &variables,
        &no_prompt,
    );
    assert_eq!(code, Some(128), "{diagnostics}");
    assert!(
        diagnostics.contains("never lets a command ask"),
        "the rule is stated the same way: {diagnostics}"
    );
    assert!(
        !diagnostics.contains("controlling terminal"),
        "no terminal decides this any more: {diagnostics}"
    );
    assert!(
        diagnostics.contains("credential.helper"),
        "the way to store a login is named: {diagnostics}"
    );
    assert!(
        !diagnostics.contains("user:secret"),
        "the credential part of the destination is never repeated: {diagnostics}"
    );
    remove(root.as_path());
}

/// What:
///  An upload that fails because an SSH key's passphrase was never loaded says how to start an agent and load the key,
///  or to use a key without a passphrase,
///  and never assumes an agent is already there.
/// Why:
///   The owner's answers of 2026-11-19 and 2026-11-20:
///  a passphrase counts as a credential,
///  a key that no agent holds fails at once,
/// at a terminal or without one,
///  and OpenSSH's own words (`Permission denied (publickey).`) do not say what to do about it.
///  The project's answer of 2026-11-20 also says a person must be able to work with no agent at all
///  ("We must support situations in which ssh-agent isn't there"),
///  so the sentence starts the agent rather than naming a command whose socket it assumes.
///  Every bracket in what a person reads is closed,
///  which the earlier sentence failed at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(diagnostics).toContain('eval "$(ssh-agent)"'); expect(diagnostics).toContain('in pwsh'); expect(diagnostics).toContain('a key without a passphrase')
/// ```
#[test]
fn an_upload_whose_ssh_key_no_agent_holds_says_how_to_start_an_agent_or_use_a_key_without_a_passphrase()
 {
    let root: PathBuf = fixture("lfs-upload-ssh-key");
    let counter: PathBuf = root.join("count.txt");
    failing_stand_in(
        root.join("bin").as_path(),
        counter.as_path(),
        99,
        "ssh: connect to host 127.0.0.1 port 22: Permission denied (publickey).",
        128,
    );
    let state: String = root.join("state").to_string_lossy().into_owned();
    let variables = [("XDG_STATE_HOME", state.as_str())];
    let no_prompt: [(&str, &str); 4] = [
        (crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::ASKPASS_VARIABLE, ""),
        (
            crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::TERMINAL_PROMPT_VARIABLE,
            "0",
        ),
        (
            crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::SSH_ASKPASS_VARIABLE,
            crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::NO_ANSWER_PROGRAM,
        ),
        (
            crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::ASKPASS_REQUIRE_VARIABLE,
            crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::ASKPASS_REQUIRE_FORCE,
        ),
    ];
    let (code, diagnostics) = run_with_overlay(
        root.as_path(),
        &[root.join("bin").as_path()],
        &[],
        &credentialed_plan(),
        &variables,
        &no_prompt,
    );
    assert_eq!(code, Some(128), "{diagnostics}");
    assert!(
        diagnostics.contains("needed a login"),
        "the failure is read as a login the program could not get: {diagnostics}"
    );
    assert!(
        diagnostics.contains("`ssh-add`"),
        "the command that loads the key is named: {diagnostics}"
    );
    assert!(
        diagnostics.contains("`eval \"$(ssh-agent)\"`"),
        "the words say how to start an agent: {diagnostics}"
    );
    assert!(
        diagnostics.contains("`eval (ssh-agent -c)` in fish"),
        "the words name the form fish accepts, which the Bourne one is not: {diagnostics}"
    );
    assert!(
        diagnostics.contains("`ssh-agent -s | ForEach-Object { if ($_ -match '^(\\w+)=([^;]*)') { Set-Item \"Env:$($Matches[1])\" $Matches[2] } }` in pwsh"),
        "the words name the form pwsh accepts, which has no eval: {diagnostics}"
    );
    assert!(
        diagnostics.contains("a key without a passphrase"),
        "the words name the other way that needs no agent: {diagnostics}"
    );
    assert!(
        diagnostics.contains("passphrase"),
        "the words say what the agent would have answered: {diagnostics}"
    );
    assert!(
        !diagnostics.contains("known_hosts"),
        "a refused key is not a host key this machine does not know: {diagnostics}"
    );
    assert_eq!(
        diagnostics.matches('(').count(),
        diagnostics.matches(')').count(),
        "every bracket a person reads is closed: {diagnostics}"
    );
    remove(root.as_path());
}

/// What:
///  An upload refused because this machine does not know the SSH host key says to connect once with plain `ssh <host>`
///  or add the key to `known_hosts`,
///  then retry.
/// Why:
///   The project's answer of 2026-11-20 keeps the refusal the no-prompt rule causes at a terminal,
///  and OpenSSH's own `Host key verification failed.` says nothing about what to do;
///  no retry adds a host key,
///  and plain `ssh`,
///  which the wrapper does not touch,
///  still asks the question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(diagnostics).toContain('plain `ssh <host>`'); expect(diagnostics).toContain('known_hosts')
/// ```
#[test]
fn an_upload_refused_for_an_unknown_host_key_says_how_to_add_it() {
    let root: PathBuf = fixture("lfs-upload-unknown-host-key");
    let counter: PathBuf = root.join("count.txt");
    failing_stand_in(
        root.join("bin").as_path(),
        counter.as_path(),
        99,
        "Host key verification failed.\nfatal: Could not read from remote repository.",
        2,
    );
    let state: String = root.join("state").to_string_lossy().into_owned();
    let variables = [("XDG_STATE_HOME", state.as_str())];
    let (code, diagnostics) = run_with(
        root.as_path(),
        &[root.join("bin").as_path()],
        &[],
        &plan(),
        &variables,
    );
    assert_eq!(code, Some(2), "{diagnostics}");
    for said in ["plain `ssh <host>`", "`known_hosts`", "push again"] {
        assert!(diagnostics.contains(said), "{said} in {diagnostics}");
    }
    assert!(
        !diagnostics.contains("needed a login"),
        "a host key is not a credential the upload needed: {diagnostics}"
    );
    remove(root.as_path());
}

/// What:
///  The sentence names the host a destination written as a URL gives,
///  so a person told to connect once with plain `ssh` knows which machine to name.
/// Why:
///   An LFS server may live on another host than the Git remote,
///  and a sentence that says only `ssh <host>` leaves its reader to work out which host asked.
///  The host is the one the login sentence beside it names,
///  read the same way.
#[test]
fn an_upload_refused_for_an_unknown_host_key_names_the_host_the_destination_gives() {
    let destination: &std::ffi::OsStr =
        std::ffi::OsStr::new("ssh://git@git.example.invalid/owner/repo.git");
    let explanation: String = crate::uploading_large_files::running_the_large_file_upload_before_a_push::lfs_upload_explanations::explanation_after_failure(
        "exited with status 2",
        destination,
        b"Host key verification failed.\nfatal: Could not read from remote repository.",
    );
    assert!(
        explanation.contains("plain `ssh git.example.invalid`"),
        "the host is named: {explanation}"
    );
    assert!(
        !explanation.contains("`ssh <host>`"),
        "the placeholder is only for a destination that names no host: {explanation}"
    );
}

/// A failure that says nothing about a login gets no login paragraph:
/// a missing object keeps the words it had.
#[test]
fn a_failure_that_names_no_login_keeps_the_words_it_had() {
    let root: PathBuf = fixture("lfs-upload-no-login");
    let counter: PathBuf = root.join("count.txt");
    failing_stand_in(
        root.join("bin").as_path(),
        counter.as_path(),
        99,
        "Git LFS upload failed:\n  (missing) big.bin (abc)",
        2,
    );
    let state: String = root.join("state").to_string_lossy().into_owned();
    let variables = [("XDG_STATE_HOME", state.as_str())];
    let (code, diagnostics) = run_with(
        root.as_path(),
        &[root.join("bin").as_path()],
        &[],
        &credentialed_plan(),
        &variables,
    );
    assert_eq!(code, Some(2), "{diagnostics}");
    assert!(!diagnostics.contains("needed a login"), "{diagnostics}");
    assert_eq!(
        diagnostics,
        format!(
            "Git LFS upload failed:\n  (missing) big.bin (abc)\n{}",
            failed_message("exited with status 2")
        ),
        "{diagnostics}"
    );
    remove(root.as_path());
}

//endregion

//region The head of a relayed output, and the words of a stop

/// What:
///  A standard error longer than the relay cap is relayed as whole lines only,
///  the line the cap falls inside is dropped whole,
///  and the loss is said on a line of its own.
/// Why:
///   The audit's reproduction wrote filler so that the cap fell inside the password of a URL:
///  the mask ran after the cut,
///  a URL cut before its `@` shows no userinfo,
///  and the front of the password reached the terminal with no word that anything was missing.
///  The read is driven from a prepared file through the shipped `relayed_head`,
///  so a change to the shipped read,
/// its one byte past the cap or its notice fails this control;
///  a test that repeated those steps in its own body would pass with the shipped steps removed.
///  A file rather than a process,
///  because which ending a write of just over the cap gets is the timing of one look against one process:
///  a whole gate of 2026-11-20 saw this control fail once with `Some(124)` against `Some(1)`,
///  the flood look winning over the stand-in's own exit.
///  The process's own ending is kept by `an_upload_that_keeps_printing_past_the_cap_is_stopped_by_the_flood_look`,
///  whose stand-in stays alive after writing past the cap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = relayedHead(file.open(bytes)); expect(text).toContain(notice()); expect(text).not.toContain('planted')
/// ```
#[test]
fn a_relay_past_the_cap_keeps_no_part_of_a_cut_url_and_says_it_was_cut() {
    let secret: &str = "plantedsecretpasswordABCDEFGH";
    // Written from the parts, so the repository's credential scanner reads no URL userinfo here.
    let url: String = format!("https://user:{secret}@lfs.example.invalid/objects/batch");
    let first_line: &str = "first line\n";
    // The cap falls after `https://user:planted`, so the rest of the password is what a raw cut would keep.
    let kept_of_url: usize = format!("https://user:{}", &secret[..7]).len();
    let limit: usize = usize::try_from(MAX_RELAYED_BYTES).expect("a cap");
    let filler: usize = limit - kept_of_url - first_line.len();
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(first_line.as_bytes());
    bytes.extend(std::iter::repeat_n(b'x', filler));
    bytes.extend_from_slice(url.as_bytes());
    bytes.push(b'\n');
    let root: PathBuf = fixture("lfs-upload-relay-over-cap");
    let path: PathBuf = root.join("stderr.txt");
    std::fs::write(path.as_path(), bytes.as_slice()).expect("the prepared output");
    let mut captured: std::fs::File = std::fs::File::open(path.as_path()).expect("open");
    let relayed: Vec<u8> = relayed_head(&mut captured).expect("the shipped read answers");
    let diagnostics: String = String::from_utf8_lossy(relayed.as_slice()).into_owned();
    let kept: String = diagnostics
        .trim_end_matches(shortened_relay_notice().as_str())
        .to_string();
    assert!(
        diagnostics.len() > kept.len(),
        "the read says the output was longer than the cap: {}",
        &diagnostics[diagnostics.len().saturating_sub(400)..]
    );
    assert_eq!(
        kept, first_line,
        "only the whole lines the cap holds are kept"
    );
    assert!(
        !kept.contains("planted"),
        "no part of the password survives the cut"
    );
    assert!(!kept.contains(secret), "the planted secret is not relayed");
    let notice: String = shortened_relay_notice();
    assert!(
        notice.contains(&format!(
            "more than {MAX_RELAYED_BYTES} bytes of standard error"
        )),
        "the relay says the output was cut: {notice}"
    );
    assert!(
        notice.ends_with('\n'),
        "the explanation after the notice starts on a line of its own: {notice:?}"
    );
    assert!(
        diagnostics.ends_with(notice.as_str()),
        "the notice is what the relayed text ends with: {}",
        &diagnostics[diagnostics.len().saturating_sub(400)..]
    );
    remove(root.as_path());
}

/// What:
///  An upload whose stand-in keeps printing past the cap is stopped by the flood look,
///  with the program's own status replaced by the wrapper's stop,
/// and what it printed before the stop is still relayed masked.
/// Why:
///   Which ending a write just past the cap gets is the timing of one look against one process,
///  so the flood ending needs a program that is still alive after the write:
///  the stand-in writes past the cap and then waits,
///  which leaves the look no other ending to find,
///  and this control is the only one that claims the flood ending at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(code).toBe(124); expect(diagnostics).toContain('wrote more than 4194304 bytes of output and was stopped')
/// ```
#[test]
fn an_upload_that_keeps_printing_past_the_cap_is_stopped_by_the_flood_look() {
    let root = fixture("lfs-upload-flood");
    let bin: PathBuf = root.join("bin");
    let secret: &str = "plantedsecretpasswordABCDEFGH";
    // Written from the parts, so the repository's credential scanner reads no URL userinfo here.
    let url: String = format!("https://user:{secret}@lfs.example.invalid/objects/batch");
    std::fs::create_dir_all(bin.as_path()).expect("bin directory");
    executable(
        bin.join("git-lfs").as_path(),
        // The tools are named by absolute path: the fixture's `PATH` holds only the stand-in's own directory.
        format!("#!/bin/sh\n/usr/bin/head -c {} /dev/zero | /usr/bin/tr '\\0' 'x' >&2\nprintf '%s\\n' '{url}' >&2\nexec /usr/bin/sleep 30\n", MAX_RELAYED_BYTES).as_bytes(),
    );
    let state: String = root.join("state").to_string_lossy().into_owned();
    let variables = [("XDG_STATE_HOME", state.as_str())];
    let (code, diagnostics) = run_with(root.as_path(), &[bin.as_path()], &[], &plan(), &variables);
    assert_eq!(
        code,
        Some(i32::try_from(STOPPED_EXIT_CODE).unwrap_or(1)),
        "the flood look stopped it: {diagnostics}"
    );
    assert!(
        diagnostics.contains(&format!(
            "wrote more than {MAX_RELAYED_BYTES} bytes of output and was stopped"
        )),
        "the stop says why: {}",
        &diagnostics[diagnostics.len().saturating_sub(400)..]
    );
    assert!(
        !diagnostics.contains("planted"),
        "no part of the password survives the stop"
    );
    assert!(
        diagnostics.contains("This push was not started"),
        "the push is said not to have started"
    );
    remove(root.as_path());
}

/// A report of a connected stop that carried the given bytes.
fn connected_report(carried: u64) -> StopReport {
    return StopReport {
        window: StopWindow::Connected,
        limit: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::connected_window(&[]),
        moved: 0,
        elapsed: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::connected_window(&[]),
        carried,
        minimum: crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::push_minimum_rate::DEFAULT_PUSH_MINIMUM_RATE_BYTES,
    };
}

/// What:
///  A connected stop of an upload says which server held the connection,
///  names the rate setting only where the connection carried something,
///  and leaves its ways forward to one list.
/// Why:
///   Moving the floor does not let a server that sent nothing through:
///  no line speed is what stopped it,
///  so advice to lower the floor removes the only bound there is;
///  and the tail after a stop must not start a second list of ways forward nor glue
///  "so this push was not started" onto the end of the first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(silent).toContain('the server `lfs.example.invalid`'); expect(silent).not.toContain('CLI_GIT_PUSH_MINIMUM_RATE_BYTES')
/// ```
#[test]
fn a_connected_stop_names_the_server_and_offers_no_rate_setting_when_nothing_moved() {
    let silent: String = stopped_upload_words(
        &StopCause::Stalled(connected_report(0)),
        Some("lfs.example.invalid"),
    );
    assert!(
        silent.contains("the server `lfs.example.invalid`"),
        "the server that held the connection is named: {silent}"
    );
    assert!(
        !silent.contains(crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::push_minimum_rate::PUSH_MINIMUM_RATE_VARIABLE),
        "nothing moved, so no rate setting is offered: {silent}"
    );
    assert!(
        silent.contains("nothing moved"),
        "the stop says what the connection carried: {silent}"
    );
    let trickling: String = stopped_upload_words(
        &StopCause::Stalled(connected_report(4096)),
        Some("lfs.example.invalid"),
    );
    assert!(
        trickling.contains(crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::push_minimum_rate::PUSH_MINIMUM_RATE_VARIABLE),
        "a connection that carried something is offered the floor: {trickling}"
    );
    for words in [silent, trickling] {
        assert_eq!(
            words.matches("Ways forward:").count(),
            1,
            "one list of ways forward: {words}"
        );
    }
    let stop: String = format!(
        "{} {}\n",
        stopped_upload_words(&StopCause::Stalled(connected_report(0)), None),
        stopped_upload_tail()
    );
    assert_eq!(
        stop.matches("Ways forward:").count(),
        1,
        "the tail adds no second list of ways forward: {stop}"
    );
    assert!(
        !stop.contains("so this push was not started"),
        "the tail does not arrive inside the ways forward: {stop}"
    );
    assert!(
        stop.contains("This push was not started and nothing was published"),
        "the tail says what happened to the push: {stop}"
    );
    assert!(
        !stop.contains(".."),
        "the stop's own full stop and the tail's join are one full stop: {stop}"
    );
    assert!(
        stop.contains("answers this time. This push was not started"),
        "the two sentences meet at one full stop: {stop}"
    );
}

/// What:
///  A stopped upload names the server the plan read,
///  and the program's own words only when they name that same server.
/// Why:
///  `git-lfs` prints whatever it likes before it holds a connection:
///  a documentation link first and its error second must not make the stop name `docs.example.invalid`,
/// a host the upload never contacted;
///  and when the plan read no endpoint at all,
/// the program's own words are the only witness there is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(uploadServerOf(planWith('127.0.0.1:4000'), 'See https://docs.example.invalid/x')).toBe('127.0.0.1:4000')
/// ```
#[test]
fn a_stopped_upload_names_the_plans_server_unless_the_program_names_it_too() {
    let at_plan = |server: Option<&str>| -> UploadPlan {
        return UploadPlan {
            lfs_server: server.map(str::to_owned),
            ..plan()
        };
    };
    let word_of_docs: &[u8] =
        b"See https://docs.example.invalid/git-lfs/troubleshooting for the list of causes.\n";
    assert_eq!(
        upload_server_of(&at_plan(Some("127.0.0.1:4000")), word_of_docs),
        Some(String::from("127.0.0.1:4000")),
        "a host the program names and the plan did not is not the server"
    );
    let held: &[u8] = b"batch response: Post \"https://lfs:plantedpass@127.0.0.1:4000/lfs/objects/batch\": refused\n";
    assert_eq!(
        upload_server_of(&at_plan(Some("127.0.0.1:4000")), held),
        Some(String::from("127.0.0.1:4000")),
        "the program's own words confirm the plan's server, with no credential in the name"
    );
    assert_eq!(
        upload_server_of(&at_plan(None), held),
        Some(String::from("127.0.0.1:4000")),
        "a plan that read no server leaves the program's own words to name it"
    );
    assert_eq!(
        upload_server_of(&at_plan(None), b""),
        None,
        "a silent program with no plan names nothing"
    );
}

//endregion

/// What:
///  A `git-lfs` the lookup found and the system refused to start is reported as found and unstartable,
///  with the operating system's own error,
///  on both faces.
/// Why:
///   The audit's reproduction ran a `git-lfs` whose interpreter does not exist:
///  the file is there,
///  so reporting it as absent sends its reader to a `PATH` that is right.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(diagnostics).toContain('was found at'); expect(diagnostics).not.toContain('not found in any directory of PATH')
/// ```
#[test]
fn a_program_that_is_found_and_cannot_start_is_named_with_the_operating_systems_error() {
    let root: PathBuf = fixture("lfs-upload-start-failure");
    let bin: PathBuf = root.join("bin");
    std::fs::create_dir_all(bin.as_path()).expect("bin directory");
    executable(
        bin.join("git-lfs").as_path(),
        b"#!/nonexistent/interpreter-for-this-control\nexit 0\n",
    );
    let state: String = root.join("state").to_string_lossy().into_owned();
    let variables = [("XDG_STATE_HOME", state.as_str())];
    let (code, diagnostics) = run_with(root.as_path(), &[bin.as_path()], &[], &plan(), &variables);
    assert_eq!(code, Some(1), "{diagnostics}");
    assert!(
        diagnostics.contains(&format!("was found at {}", bin.join("git-lfs").display())),
        "the file that was found is named: {diagnostics}"
    );
    assert!(
        diagnostics.contains("No such file or directory"),
        "the operating system's error is named: {diagnostics}"
    );
    assert!(
        !diagnostics.contains("was not found in any directory of PATH"),
        "a program that is there is not reported as absent: {diagnostics}"
    );
    remove(root.as_path());
}

/// What:
///  The bounded face of the upload says the same thing,
///  and a `git-lfs` that is not on the caller's `PATH` keeps the missing-program refusal there.
/// Why:
///   The auto-push's attempt is the only place a person sees that failure,
///  and the audit could not exercise it (the bounded face had no control for either ending).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(attempt.output).toContain('could not be started'); expect(missing.output).toContain('not found in any directory of PATH')
/// ```
#[test]
fn the_bounded_face_names_a_found_program_that_cannot_start_and_refuses_a_missing_one() {
    let unstartable: PathBuf = fixture("lfs-upload-bounded-start-failure");
    std::fs::write(unstartable.join("real-git"), b"#!/bin/sh\n").expect("stand-in real git");
    let bin: PathBuf = unstartable.join("bin");
    std::fs::create_dir_all(bin.as_path()).expect("bin directory");
    executable(
        bin.join("git-lfs").as_path(),
        b"#!/nonexistent/interpreter-for-this-control\nexit 0\n",
    );
    let context: PushGit = push_git_through(bin.as_path(), unstartable.as_path());
    let attempt: PushAttempt = run_upload_bounded(&context, &plan())
        .expect("the upload answered")
        .expect("the upload failed");
    assert_eq!(attempt.exit_code, 1, "{}", attempt.output);
    assert!(
        attempt.output.contains("was found at"),
        "the file that was found is named: {}",
        attempt.output
    );
    assert!(
        attempt.output.contains("No such file or directory"),
        "the operating system's error is named: {}",
        attempt.output
    );
    assert!(
        !attempt
            .output
            .contains("was not found in any directory of PATH"),
        "{}",
        attempt.output
    );
    remove(unstartable.as_path());

    let absent: PathBuf = fixture("lfs-upload-bounded-missing-program");
    std::fs::write(absent.join("real-git"), b"#!/bin/sh\n").expect("stand-in real git");
    let empty: PathBuf = absent.join("bin");
    std::fs::create_dir_all(empty.as_path()).expect("bin directory");
    // The list names this folder alone: a real `git-lfs` in `/usr/bin`, which a developer's machine and the gate image
    //  have, must not answer the search the refusal is about (L5 of the alpha.45 release pass).
    let absent_context: PushGit =
        push_git_through_a_list_of(empty.as_path(), absent.as_path(), &[]);
    let refusal: PushAttempt = run_upload_bounded(&absent_context, &plan())
        .expect("the upload answered")
        .expect("the upload failed");
    assert_eq!(refusal.exit_code, 1, "{}", refusal.output);
    assert!(
        refusal
            .output
            .contains("was not found in the folders this push searches"),
        "{}",
        refusal.output
    );
    assert!(
        refusal.output.contains(&empty.display().to_string()),
        "the folder it searched is named: {}",
        refusal.output
    );
    assert!(
        !refusal.output.contains("could not be started"),
        "nothing claims a program that is absent was found: {}",
        refusal.output
    );
    remove(absent.as_path());
}

/// What:
///  The bounded face keeps the signal that ended `git-lfs`:
///  the status is `128 + N`,
///  the attempt carries the signal,
///  and the explanation says "was ended by signal N" instead of a status of `1`.
/// Why:
///   The audit's reproduction killed the stand-in with `SIGKILL`
///  and the recorded attempt said "exited with status 1",
///  the same words a program that chose status 1 gets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(attempt.signal).toBe(SIGKILL); expect(attempt.output).toContain('was ended by signal 9')
/// ```
#[test]
fn the_bounded_face_keeps_the_signal_that_ended_the_upload() {
    let root: PathBuf = fixture("lfs-upload-bounded-signal");
    std::fs::write(root.join("real-git"), b"#!/bin/sh\n").expect("stand-in real git");
    let bin: PathBuf = root.join("bin");
    std::fs::create_dir_all(bin.as_path()).expect("bin directory");
    executable(
        bin.join("git-lfs").as_path(),
        format!("#!/bin/sh\nkill -KILL $$\nsleep {HOLD_SECONDS}\n").as_bytes(),
    );
    let context: PushGit = push_git_through(bin.as_path(), root.as_path());
    let attempt: PushAttempt = run_upload_bounded(&context, &plan())
        .expect("the upload answered")
        .expect("the upload failed");
    assert_eq!(attempt.signal, Some(libc::SIGKILL), "{}", attempt.output);
    assert_eq!(
        attempt.exit_code,
        i64::from(crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::starting_git_with_the_callers_arguments::SIGNAL_EXIT_BASE + libc::SIGKILL),
        "{}",
        attempt.output
    );
    assert!(
        attempt
            .output
            .contains(&format!("was ended by signal {}", libc::SIGKILL)),
        "{}",
        attempt.output
    );
    assert!(
        !attempt.output.contains("exited with status 1"),
        "a signal is not a status the program chose: {}",
        attempt.output
    );
    remove(root.as_path());
}

/// What:
///  The awaiting push runs its pointer scan as a job of the blocking pool,
///  so another task of the same runtime runs while the scan is slow.
/// Why:
///   Without the budget the scan has no end,
///  and run on the task it would hold up every other directory the commit service's runtime shares.
#[test]
fn the_awaited_push_scans_off_the_runtime_without_holding_another_task() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_awaited_push_scans_off_the_runtime_without_holding_another_task",
        || {
            unsafe {
                std::env::set_var(
                    crate::uploading_large_files::reading_what_a_push_would_upload::large_files_found_in_the_commits_to_push::LFS_SCAN_MILLISECONDS_SWITCH,
                    "200",
                );
            }
            let root: PathBuf = fixture("lfs-awaiting-scan-off-runtime");
            let repo: PathBuf = root.join("repo");
            std::fs::create_dir(&repo).expect("repository directory");
            let git_bin = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
            git_bin(repo.as_path(), &["init", "--quiet", "--initial-branch=main"]);
            git_bin(
                repo.as_path(),
                &["config", "lfs.url", "http://127.0.0.1:9/never-contacted"],
            );
            let oid: String = "aa".repeat(32);
            let pointer: String = format!(
                "version https://git-lfs.github.com/spec/v1\noid sha256:{oid}\nsize 10\n"
            );
            std::fs::create_dir_all(repo.join("assets")).expect("assets directory");
            std::fs::write(repo.join("assets/one.bin"), pointer).expect("pointer");
            let stored: PathBuf = repo
                .join(".git/lfs/objects")
                .join(&oid[..2])
                .join(&oid[2..4]);
            std::fs::create_dir_all(stored.as_path()).expect("lfs storage");
            std::fs::write(stored.join(&oid), b"0123456789").expect("lfs object");
            git_bin(repo.as_path(), &["add", "--all"]);
            git_bin(
                repo.as_path(),
                &["commit", "--quiet", "--message=one"],
            );
            let origin: PathBuf = root.join("origin.git");
            git_bin(
                root.as_path(),
                &[
                    "init",
                    "--quiet",
                    "--bare",
                    "--initial-branch=main",
                    origin.to_str().expect("UTF-8"),
                ],
            );
            git_bin(
                repo.as_path(),
                &[
                    "remote",
                    "add",
                    "origin",
                    origin.to_str().expect("UTF-8"),
                ],
            );
            let bin: PathBuf = root.join("bin");
            std::fs::create_dir_all(bin.as_path()).expect("bin directory");
            executable(bin.join("git-lfs").as_path(), b"#!/bin/sh\nexit 0\n");
            let path: OsString = std::env::join_paths([
                bin.as_os_str(),
                std::ffi::OsStr::new("/usr/bin"),
                std::ffi::OsStr::new("/bin"),
            ])
            .expect("PATH");
            let mut environment: Vec<(OsString, OsString)> = vec![
                (OsString::from("PATH"), path),
                (OsString::from("GIT_CONFIG_NOSYSTEM"), OsString::from("1")),
                (
                    OsString::from("GIT_CONFIG_GLOBAL"),
                    OsString::from(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG),
                ),
            ];
            environment.extend(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::scratch_environment());
            let git: crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit =
                crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit {
                    global_prefix: Vec::new(),
                    real_git: PathBuf::from(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT),
                    cwd: repo.clone(),
                    environment,
                    lfs: true,
                };
            let arguments: Vec<OsString> = words(&["push", "origin", "main"]);
            let counter = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
            let counter_beside = std::sync::Arc::clone(&counter);
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("a current-thread runtime");
            let result = runtime.block_on(async move {
                let ticker = tokio::spawn(async move {
                    loop {
                        tokio::time::sleep(Duration::from_millis(1)).await;
                        if crate::uploading_large_files::reading_what_a_push_would_upload::large_files_found_in_the_commits_to_push::SCAN_IS_SLOW.load(std::sync::atomic::Ordering::SeqCst) {
                            counter_beside.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        }
                    }
                });
                let answer = crate::uploading_large_files::running_the_large_file_upload_before_a_push::lfs_bounded_push::run_push_awaiting(&git, arguments.as_slice()).await;
                ticker.abort();
                return answer;
            });
            assert!(result.is_ok(), "the push ran: {result:?}");
            assert!(
                counter.load(std::sync::atomic::Ordering::SeqCst) > 0,
                "another task of the same runtime did not run while the pointer scan held its thread"
            );
            remove(root.as_path());
        },
    );
}

//region A git-lfs stopped for no progress names its version and what happened

/// The version the stand-in `git-lfs` of these controls reports.
const GIT_LFS_STOPPED_VERSION: &str = "3.7.1";

/// A stand-in `git-lfs` that reports version 3.7.1,
/// on `push` prints the refusal line when one is given and then never ends,
/// and on every other command succeeds.
fn hanging_git_lfs_3_7_1(
    directory: &Path,
    refusal: Option<&str>,
) {
    std::fs::create_dir_all(directory).expect("bin directory");
    let refusal_command: String = match refusal {
        Some(line) => {
            let file: PathBuf = directory.join("push-refusal.txt");
            std::fs::write(file.as_path(), format!("{line}\n")).expect("refusal text");
            format!("/usr/bin/cat '{}' >&2\n", file.display())
        }
        None => String::new(),
    };
    let source: String = format!(
        "#!/bin/sh\nif [ \"$1\" = version ]; then printf '%s\\n' '{}'; exit 0; fi\n\
         if [ \"$1\" = push ]; then\n{refusal_command}exec /usr/bin/sleep {HOLD_SECONDS}\nfi\nexit 0\n",
        crate::the_real_git_and_the_stand_ins_a_control_starts::real_git_lfs_the_run_requires::GIT_LFS_3_7_1_VERSION_OUTPUT,
    );
    executable(directory.join("git-lfs").as_path(), source.as_bytes());
}

/// Only a version that can hang after a refused login,
/// or one that could not be read,
/// is told to upgrade.
#[test]
fn a_stopped_git_lfs_that_ends_by_itself_is_not_told_to_upgrade() {
    for version in ["3.8.0", "3.8.1", "4.0.0"] {
        let said: String = stopped_git_lfs_note(Some(version), true);
        assert!(said.contains(version), "{said}");
        assert!(!said.contains("upgrade"), "{said}");
        assert!(
            said.contains("The commits stay saved for the next push"),
            "{said}"
        );
    }
    for version in [Some(GIT_LFS_STOPPED_VERSION), Some("2.13.0"), None] {
        let said: String = stopped_git_lfs_note(version, true);
        assert!(said.contains("upgrade"), "{said}");
    }
}

/// What a stopped upload of the 3.7.1 stand-in must say.
fn assert_stopped_git_lfs_3_7_1_words(
    diagnostics: &str,
    cause: &str,
) {
    let version_phrase: String = format!("`git-lfs` version {GIT_LFS_STOPPED_VERSION}");
    for said in [
        version_phrase.as_str(),
        cause,
        "3.8.0 or later ends by itself",
        "The commits stay saved for the next push",
        "no work is lost",
    ] {
        assert!(diagnostics.contains(said), "{said:?} in {diagnostics}");
    }
}

/// What:
///  A typed upload whose `git-lfs` 3.7.1 never ends after the server refused the login,
///  or after nothing came back,
///  is stopped at the stall window,
///  and the message names the program,
///  its version,
///  what happened and 3.8.0.
/// Why:
///  On a rented machine with git-lfs 3.7.1 the program never ended after a refused login;
///  the wrapper's bound ends it,
///  and the person must be able to tell what version to upgrade.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { code, diagnostics } = runUpload(); expect(code).toBe(124); expect(diagnostics).toContain('3.7.1')
/// ```
#[test]
fn a_stopped_git_lfs_upload_names_its_version_and_what_happened() {
    for (case, refusal, cause) in [
        (
            "refused",
            Some(REFUSED_LOGIN_LINE),
            "the server refused the login",
        ),
        ("silent", None, "nothing came back from the server"),
    ] {
        let root: PathBuf = fixture(format!("lfs-upload-stopped-3-7-1-{case}").as_str());
        let bin: PathBuf = root.join("bin");
        hanging_git_lfs_3_7_1(bin.as_path(), refusal);
        let state: String = root.join("state").to_string_lossy().into_owned();
        let variables = [
            ("XDG_STATE_HOME", state.as_str()),
            (
                crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::PUSH_DEADLINE_VARIABLE,
                STALL_SECONDS,
            ),
        ];
        let started: Instant = Instant::now();
        let (code, diagnostics) =
            run_with(root.as_path(), &[bin.as_path()], &[], &plan(), &variables);
        let elapsed: Duration = started.elapsed();
        assert_eq!(
            code,
            Some(i32::try_from(STOPPED_EXIT_CODE).unwrap_or(1)),
            "{case}: {diagnostics}"
        );
        assert!(
            elapsed
                < Duration::from_secs(
                    STALL_SECONDS.parse::<u64>().expect("a whole number")
                        + STOP_GRACE.as_secs()
                        + LOAD_ALLOWANCE_SECONDS
                ),
            "{case}: the upload did not run into a wall-clock bound: {elapsed:?}"
        );
        assert!(
            diagnostics.contains(&format!(
                "made no progress for {STALL_SECONDS} seconds and was stopped"
            )),
            "{case}: {diagnostics}"
        );
        assert_stopped_git_lfs_3_7_1_words(diagnostics.as_str(), cause);
        remove(root.as_path());
    }
}

/// What:
///  The text with the digits after `bytes_moved=` and `elapsed_seconds=` left out.
/// Why:
///  Two uploads stopped the same way never moved the same number of bytes,
///  and only their words are compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll(/(bytes_moved|elapsed_seconds)=\d+/g, '$1=')
/// ```
fn without_the_measured_counts(text: &str) -> String {
    let mut kept: String = String::new();
    let mut in_a_count: bool = false;
    for character in text.chars() {
        in_a_count = character.is_ascii_digit()
            && (in_a_count || kept.ends_with("bytes_moved=") || kept.ends_with("elapsed_seconds="));
        if !in_a_count {
            kept.push(character);
        }
    }
    return kept;
}

/// What:
///  The bounded upload,
///  on both faces,
///  says the same of a stopped `git-lfs` 3.7.1.
/// Why:
///  The auto-push upload is the bounded face,
///  and its attempt is what the person reads on the next command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const attempt = await runUploadBounded(); expect(attempt.output).toContain('`git-lfs` version 3.7.1')
/// ```
#[test]
fn a_stopped_bounded_git_lfs_upload_names_its_version_and_what_happened() {
    let root: PathBuf = fixture("lfs-upload-bounded-stopped-3-7-1");
    std::fs::write(root.join("real-git"), b"#!/bin/sh\n").expect("stand-in real git");
    let bin: PathBuf = root.join("bin");
    hanging_git_lfs_3_7_1(bin.as_path(), Some(REFUSED_LOGIN_LINE));
    let mut context: PushGit = push_git_through(bin.as_path(), root.as_path());
    context.environment.push((
        OsString::from(
            crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::PUSH_DEADLINE_VARIABLE,
        ),
        OsString::from(STALL_SECONDS),
    ));
    let attempt: PushAttempt = run_upload_bounded(&context, &plan())
        .expect("the upload answers")
        .expect("the upload failed");
    assert_eq!(attempt.exit_code, STOPPED_EXIT_CODE, "{}", attempt.output);
    assert_stopped_git_lfs_3_7_1_words(attempt.output.as_str(), "the server refused the login");
    let awaited: PushAttempt = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
        run_upload_bounded_awaiting(&context, &plan()),
    )
    .expect("the runtime builds")
    .expect("the awaited upload answers")
    .expect("the awaited upload failed");
    assert_eq!(
        without_the_measured_counts(format!("{awaited:?}").as_str()),
        without_the_measured_counts(format!("{attempt:?}").as_str()),
        "the two faces report the same attempt"
    );
    remove(root.as_path());
}

/// What:
///  A slow upload whose `git-lfs` stays at 3.7.1 but keeps showing work past the stall window is not stopped.
/// Why:
///  Stopping a push that shows no progress must not stop one that is working,
///  and a version alone must not decide to end a working upload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { code, diagnostics } = runSlowUpload(); expect(code).toBeUndefined(); expect(diagnostics).toBe('')
/// ```
#[test]
fn a_slow_working_git_lfs_3_7_1_upload_is_not_stopped() {
    /// How many steps the stand-in shows work for:
    /// more than the stall window,
    /// so an early end is visible.
    const STEPS: u32 = 15;
    /// The pause between two steps,
    /// in seconds.
    const PAUSE_SECONDS: &str = "0.2";
    let root: PathBuf = fixture("lfs-upload-slow-3-7-1");
    let bin: PathBuf = root.join("bin");
    std::fs::create_dir_all(bin.as_path()).expect("bin directory");
    let source: String = format!(
        "#!/bin/sh\nif [ \"$1\" = version ]; then printf '%s\\n' '{}'; exit 0; fi\ni=0\n\
         while [ \"$i\" -lt {STEPS} ]; do printf '%4096s' '' > /dev/null; /usr/bin/sleep {PAUSE_SECONDS}; i=$((i+1)); done\nexit 0\n",
        crate::the_real_git_and_the_stand_ins_a_control_starts::real_git_lfs_the_run_requires::GIT_LFS_3_7_1_VERSION_OUTPUT,
    );
    executable(bin.join("git-lfs").as_path(), source.as_bytes());
    let state: String = root.join("state").to_string_lossy().into_owned();
    let variables = [
        ("XDG_STATE_HOME", state.as_str()),
        (
            crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::PUSH_DEADLINE_VARIABLE,
            STALL_SECONDS,
        ),
    ];
    let started: Instant = Instant::now();
    let (code, diagnostics) = run_with(root.as_path(), &[bin.as_path()], &[], &plan(), &variables);
    let elapsed: Duration = started.elapsed();
    assert_eq!(code, None, "{diagnostics}");
    assert_eq!(diagnostics, "");
    assert!(
        elapsed > Duration::from_secs(STALL_SECONDS.parse::<u64>().expect("a whole number")),
        "the slow upload outlasted the stall window and was still not stopped: {elapsed:?}"
    );
    remove(root.as_path());
}

//endregion
