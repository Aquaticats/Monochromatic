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
/// The folder chooser and the runtime directory built to a length inside it,
/// named here so every `crate::testing::test_support::name` path stays the same.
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
pub(crate) mod fixture_repository_makers;

/// The one writer of executable fixture files,
/// shared with the binary-level controls.
#[cfg(unix)]
#[path = "fixture_git_commands.rs"]
pub(crate) mod fixture_git_commands;
use crate::testing::test_support::fixture_git_commands::with_no_account_setting::git;

/// The sinks a control reads a notice from,
/// in a file of their own.
#[path = "fixture_notice_sinks.rs"]
pub(crate) mod fixture_notice_sinks;

/// The variables that isolate a fixture's Git children and name its cache place.
use crate::testing::fixture_environment_naming_a_cache_place::*;

/// The library's own fixture root, named here so this file's bodies call it once.
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_support_shared_by_both_test_targets::{
    fixture_root as the_librarys_fixture_root,
};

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

/// What:
///  This run's own fixture root,
///  the per-process folder every control's fixtures stand in.
/// Why:
///  The library that makes the folder names no part of this program,
///  so the statements this run makes are handed to it here,
///  once,
///  before it is asked anything
///  (`crate::testing::the_statements_of_the_run`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function fixtureRoot(): string { theRunStatesThis(); return theLibrary.fixtureRoot(); }
/// ```
pub(crate) fn fixture_root() -> std::path::PathBuf {
    crate::testing::the_statements_of_the_run::the_run_states_this();
    return the_librarys_fixture_root();
}

/// What:
///  One empty fixture folder for this test,
///  made after this run's statements are handed to the library.
/// Why:
///  Every test of this crate makes its fixtures through this file,
///  and the library names no part of this program,
///  so this is where the run states what it was given
///  (`crate::testing::the_statements_of_the_run`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function fixture(name: string): string { theRunStatesThis(); return theLibrary.fixture(name); }
/// ```
pub(crate) fn fixture(name: &str) -> std::path::PathBuf {
    crate::testing::the_statements_of_the_run::the_run_states_this();
    return monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture(name);
}

/// What:
///  One empty fixture folder under a prefix of the caller's,
///  made after this run's statements are handed to the library.
/// Why:
///  Same reason as `fixture` above.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function fixtureWithPrefix(prefix: string, name: string): string { theRunStatesThis(); return theLibrary.fixtureWithPrefix(prefix, name); }
/// ```
pub(crate) fn fixture_with_prefix(
    prefix: &str,
    name: &str,
) -> std::path::PathBuf {
    crate::testing::the_statements_of_the_run::the_run_states_this();
    return monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture_with_prefix(prefix, name);
}

/// What:
///  Remove one fixture folder this test made.
/// Why:
///  A control that keeps its own folder removes it through this file,
///  which names the library's one remover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function remove(root: string): void { theLibrary.remove(root); }
/// ```
pub(crate) fn remove(root: &std::path::Path) {
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root);
}
