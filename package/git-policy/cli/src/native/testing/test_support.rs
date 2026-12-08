//! What:
//!  Disposable directories and real-Git fixtures shared by unit tests.
//! Why:
//!  Every test that touches the filesystem or a repository owns a fresh directory
//!      under the temporary directory and never reads the real home or global Git configuration.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const root = await mkdtemp(join(tmpdir(), 'native-')); await git(root, ['init']);
//! ```

/// Native string,
///  path and process types used by the fixtures.
/// Where the landing a run serves writes the step it is inside.
use crate::foundation::current_step_record::CurrentStepRecord;
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Output;

/// The real Git 2.56.0 executable installed in the verification image.
pub(crate) const REAL_GIT: &str = "/usr/bin/git";

/// What:
///  The Git-free half of the fixtures,
///  named here so every `crate::testing::test_support::name` path stays the same.
/// Why:
///  These helpers name no program and no program variable,
///  so they stand apart in `disposable_test_folders.rs`
///  (the source layout plan's section "The test helpers split").
///  A caller reaches them through this name exactly as it did before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './disposable_test_folders';
/// ```
pub(crate) use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    A_HIDDEN_PROGRAMS_UNLISTED_NAME,
    QUIET_WINDOW,
    age,
    an_empty_process_table,
    arm_watchdog,
    fixture,
    fixture_with_prefix,
    remove,
    saying_its_program_is,
    spawn_owned_quiet,
    track_for_this_thread,
};

/// What:
///  The fixture lifecycle both this target and the binary controls run on,
///  in one file both include by `#[path]` so a fix lands in both,
///  which this folder's `mod.rs` declares because the Git-free half reaches it too.
/// Why:
///  The two targets each kept a copy of these helpers and the copies drifted apart
/// (`doc/debt-ledger-2026-11-25.md`,
///  item 11),
/// so every helper of that lifecycle is written once in `fixture_support_shared_by_both_test_targets.rs`,
///  and this name keeps the module path every caller already writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // shared/fixture-support.ts
/// ```
pub(crate) use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_support_shared_by_both_test_targets;

/// The shared helpers,
/// named here so every `crate::testing::test_support::name` path stays the same.
pub(crate) use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_support_shared_by_both_test_targets::{
    FIXTURE_ROOT_VARIABLE,
    fixture_root,
    forbid_core_dumps,
    restore_owner_access,
    settle_fixture,
    system_temporary_directories,
    this_test_binary,
};

/// What:
///  Whether a test process still runs inside one fixture's folder,
///  named here so every `crate::testing::test_support::name` path stays the same.
/// Why:
///  A fixture that a process still works in cannot be removed,
///  and the file that answers the question is `test_alive.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { whileTestLives } from './test_alive';
/// ```
#[cfg(unix)]
pub(crate) use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_alive::while_test_lives;

/// What:
///  The owner of every helper process a control starts,
///  named here so every `crate::testing::test_support::name` path stays the same.
///  The owner is a file of its own because the binary controls' crate and the candidate consumer's crate include it by
///  path,
///  and the library's test-only modules are invisible to them.
/// Why:
///  One shape starts such a helper,
///  so one file decides when it dies.
///  `own_group` is not named here:
///  the library's own controls all start their helper through `spawn_owned`,
///  and a target
///  that starts one without it names the owner directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { spawnOwned } from './test_process_owner';
/// ```
pub(crate) use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;

/// The folder chooser and the runtime directory built to a length inside it,
/// named here so every `crate::testing::test_support::name` path stays the same.
pub(crate) use crate::testing::runtime_directory_folders::*;

/// What:
///  Shows each notice to a buffer and answers the words it wrote,
/// as a command's standard error would have received them
///  without the newline the show adds.
/// Why:
///   A record goes only once its words are written out,
/// so a control reads them through the step the person's terminal
///  receives them by,
/// and a record whose words could not be written stays as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// notices.map((notice) => { const out = []; notice.show(out); return out.join('').replace(/\n$/, '') })
/// ```
pub(crate) fn shown_notices(
    notices: Vec<crate::push::push_failure_notice_shown_then_removed::Notice>
) -> Vec<String> {
    let mut texts: Vec<String> = Vec::new();
    for notice in notices {
        let mut written: Vec<u8> = Vec::new();
        notice.show(&mut written).expect("a buffer takes the words");
        let text: String = String::from_utf8(written).expect("the words are UTF-8");
        texts.push(text.strip_suffix('\n').map(str::to_owned).unwrap_or(text));
    }
    return texts;
}

/// What:
///  The two repositories a fixture can be given:
///  one a Git whose configuration is exactly a person's makes,
///  and one made with Git's automatic maintenance off.
/// Why:
///  A control that must see every name below a fixture's Git directory
///  must not meet the maintenance run that a commit starts
///  (`doc/troubleshooting/git-automatic-maintenance-lock-under-a-copy.md`),
///  and a control whose subject is what such a run does asks for it itself.
#[path = "fixture_repository_makers.rs"]
mod fixture_repository_makers;

/// The fixture every control takes,
/// and the fixture whose commit starts no automatic maintenance.
pub(crate) use self::fixture_repository_makers::{
    repository,
    repository_without_automatic_maintenance,
};

/// The one writer of executable fixture files,
/// shared with the binary-level controls.
#[cfg(unix)]
#[path = "fixture_git_commands.rs"]
pub(crate) mod fixture_git_commands;

/// Run real Git in a fixture with no system or global configuration and a fixed identity.
pub(crate) use fixture_git_commands::{
    FIXTURE_GIT_BOUND,
    PIPE_GRACE,
    QueryAnswer,
    QueryEnding,
    git,
    git_output,
    real_git_within,
};

#[cfg(unix)]
pub(crate) use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;

#[cfg(unix)]
pub(crate) use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_inode::{
    renew_inode,
    the_same_object,
};

/// The sinks a control reads a notice from,
/// in a file of their own.
#[path = "fixture_notice_sinks.rs"]
mod fixture_notice_sinks;

pub(crate) use self::fixture_notice_sinks::{
    AStreamThatRefusesEveryByte,
    ActionSink,
    SharedSink,
    standard_error_whose_writer_refuses_every_line,
};

pub(crate) use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::{
    STILL_WORKING_WINDOW,
    WAIT_LOOK_EVERY,
    WaitingFor,
    finished_within,
    finished_within_at,
    wait_until,
    wait_until_for,
};

/// The variables that isolate a fixture's Git children and name its cache place,
/// re-exported here so every `crate::testing::test_support::isolated_overlay` path stays the same.
pub(crate) use crate::testing::fixture_environment_naming_a_cache_place::*;

/// What:
///  A transaction Git context running the real fixture Git with the isolating overlay.
/// Why:
///   Recovery and landing tests start Git through the production runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const context = { gitPath: '/usr/bin/git', overlay: isolatedOverlay(), globalPrefix: [] };
/// ```
pub(crate) fn git_context()
-> crate::transaction::transaction_git_request_and_reply_types::GitContext {
    return crate::transaction::transaction_git_request_and_reply_types::GitContext {
        real_git: PathBuf::from(REAL_GIT),
        overlay: isolated_overlay(),
        global_prefix: Vec::new(),
        // The fixture contexts name no repository, so the input files of their commands are made in the scratch
        // directory beside the fixtures, under the target directory and never in the system temporary directory.
        common_dir: Some(fixture_root()),
        step_record: CurrentStepRecord::nothing(),
    };
}

/// What:
///  An environment whose home is a directory beside the fixtures,
///  where the per-user scratch directory of a child runner is made.
/// Why:
///   Runners that take an environment make their output files under its home,
///  so tests give them one under the target directory and never the real home or the system temporary directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const env = { HOME: join(fixtureRoot(), 'scratch-home') };
/// ```
pub(crate) fn scratch_environment() -> Vec<(std::ffi::OsString, std::ffi::OsString)> {
    return vec![(
        std::ffi::OsString::from("HOME"),
        fixture_root().join("scratch-home").into_os_string(),
    )];
}

/// What:
///  Real Git's standard output with one trailing newline removed,
///  as text.
/// Why:
///   Tests compare object IDs and ref values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// git(directory, args).stdout.toString().trimEnd()
/// ```
pub(crate) fn git_text<S: AsRef<OsStr>>(
    directory: &Path,
    arguments: &[S],
) -> String {
    let output: Output = git(directory, arguments);
    let text: String = String::from_utf8(output.stdout).expect("UTF-8 Git output");
    return String::from(text.strip_suffix('\n').unwrap_or(text.as_str()));
}

/// The lines without their additive `hint` fields,
/// which the incumbent's shape does not have.
pub(crate) fn strip_hint_fields(text: &str) -> String {
    let marker: &str = ",\"hint\":\"";
    let mut rest: String = text.to_owned();
    while let Some(start) = rest.find(marker) {
        let bytes: &[u8] = rest.as_bytes();
        let mut end: usize = start + marker.len();
        while bytes[end] != b'"' {
            end += if bytes[end] == b'\\' { 2 } else { 1 };
        }
        rest = format!("{}{}", &rest[..start], &rest[end + 1..]);
    }
    return rest;
}

/// What:
///  The number of descriptors this process holds now,
///  the directory handle of the listing itself not counted.
/// Why:
///   A limit is set from the count a control read,
///  so the control sweeps exactly the room it means to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const openDescriptors = () => readdirSync('/proc/self/fd').length - 1;
/// ```
pub(crate) fn open_descriptors() -> usize {
    let listed: usize = std::fs::read_dir("/proc/self/fd")
        .expect("the descriptor listing")
        .count();
    return listed - 1;
}

/// What:
///  Sets the soft descriptor limit,
///  in the child of a control's own where a test may lower it,
///  and answers the one it replaced,
///  so the caller restores it.
/// Why:
///   A descriptor limit is the privilege-free way to make an open fail at `EMFILE`,
///  which is how a control makes the reads of `/proc` a look needs fail.
///   The limit belongs to the whole process,
///  and `cargo test` runs a crate's tests as threads of one process,
///  so a lowering here reaches every other test of the run (issue 6492):
///  the refusal turns that into a failure of the control that asked,
///  every time it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// refuseOutsideTheChild(); const before = getrlimit('nofile'); setrlimit('nofile', { soft }); return before;
/// ```
pub(crate) fn set_soft_limit(soft: u64) -> rustix::process::Rlimit {
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::descriptor_limit_child_test_support::refuse_outside_the_child();
    let before: rustix::process::Rlimit =
        rustix::process::getrlimit(rustix::process::Resource::Nofile);
    let lowered: rustix::process::Rlimit = rustix::process::Rlimit {
        current: Some(soft),
        maximum: before.maximum,
    };
    rustix::process::setrlimit(rustix::process::Resource::Nofile, lowered)
        .expect("a soft limit below the hard one can be set");
    return before;
}

/// Puts a soft descriptor limit back to the value `set_soft_limit` answered,
/// which only the child that lowered it calls.
pub(crate) fn restore_limit(before: rustix::process::Rlimit) {
    rustix::process::setrlimit(rustix::process::Resource::Nofile, before)
        .expect("the limit can be raised back to the hard one");
}

/// What:
///  Opens descriptors until `free` of them are left under the limit,
///  and answers the ones held.
/// Why:
///   The caller drops them when the step under test is done,
///  so exactly `free` opens work for as long as that step runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = openUntilFree(free); // dropped when the step ends
/// ```
pub(crate) fn leave_free(free: usize) -> Vec<std::fs::File> {
    let mut held: Vec<std::fs::File> = Vec::new();
    loop {
        match std::fs::File::open("/dev/null") {
            Ok(file) => held.push(file),
            Err(error) => {
                assert_eq!(
                    error.raw_os_error(),
                    Some(libc::EMFILE),
                    "only the limit stops the opens: {error}"
                );
                break;
            }
        }
    }
    // Give back `free` of them, so that exactly that many opens still work.
    for _ in 0..free {
        held.pop();
    }
    // What the step under test sees must be exactly that room:
    // an open one past it fails with `EMFILE`,
    // so a limit that was set from a stale count is reported here and not as a look that answered.
    let mut probes: Vec<std::fs::File> = Vec::new();
    for _ in 0..free {
        probes.push(
            std::fs::File::open("/dev/null").expect("the room that was given back is usable"),
        );
    }
    let refused: std::io::Error = std::fs::File::open("/dev/null")
        .expect_err("the limit refuses the open after the room it leaves");
    assert_eq!(
        refused.raw_os_error(),
        Some(libc::EMFILE),
        "only the limit stops the open after the room it leaves: {refused}"
    );
    drop(probes);
    return held;
}

/// Controls for the fixture helpers above.
#[path = "test_support_tests.rs"]
mod tests;

/// The owner of a process that really started and was then killed,
/// a fixture a control builds instead of waiting for a real crash.
pub(crate) use crate::testing::test_support_dead_copy_owner::dead_copy_owner;
