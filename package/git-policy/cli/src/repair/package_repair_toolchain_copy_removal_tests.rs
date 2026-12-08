//! What:
//!  The controls of the two lines this file says about a launcher record a killed pass kept aside:
//!  in a service run each of them is one entry of the service's log,
//!  of priority `err`,
//!  carrying the time field `CLI_GIT_AT_MS`,
//!  which is the route `service_error!` gave them before this round.
//! Why:
//!  The two lines are said when the wrapper cannot put a record back and cannot name it for the person either,
//!  and a person who reads the journal by priority must still find them there
//!  (`journalctl --priority=err`).
//!  The library file may not name the program's macro,
//!  so the line it says through the tracer carries a field that asks the output layer for the service log's route,
//!  and this control holds both sites to it:
//!  the layer's route is the only thing between the event and the entry,
//!  so a layer that built a diagnostic line instead is what fails here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(entriesOf(() => removeWhatNoInstallRewrites(dest, []))).toEqual([{ priority: 'err', message: /could not be named/, fields: [['CLI_GIT_AT_MS', _]] }]);
//! ```

/// The launcher directory a record is kept in,
/// and the record's own key of the lock it names,
/// which the fixture writes so the aside reads as a record this release knows.
use super::super::names_and_bounds::{
    LAUNCHERS,
    LOCK_KEY,
};
/// The removal the two lines are said from,
///  which the fixture reaches through the module they stand in.
use super::remove_what_no_install_rewrites;
/// The program's one output layer, which a line said through the tracer reaches only once it is installed.
use crate::foundation::diagnostic_log::install_the_output_layer;
/// The service's priority of an entry,
///  which a control reads off a captured one.
use crate::service::journald_native_the_words_of_one_entry::Priority;
/// The capture of the entries a body of code writes on this thread.
use crate::service::service_timing_log_entry::capture::{
    Captured,
    entries_of,
};
/// A throwaway folder for one control.
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
/// The borrowed and owned paths a fixture and its files are built from.
use std::path::{
    Path,
    PathBuf,
};

/// The name of the launcher record both sites are about.
const THE_RECORD: &str = "mpm.launch";

/// The field `service_timing_log_entry::log_entry` gives every entry,
///  which is the one a person filters the journal by time with.
const THE_TIME_FIELD: &str = "CLI_GIT_AT_MS";

/// What:
///  `a_process_number_that_is_gone()` is a process number no live process holds,
///  which the aside's name must carry so the pass reads it as one a dead pass left.
/// Why:
///  A number that named a live process would make the pass leave the aside to it,
///  and a made-up number small enough to be a constant could name a process on a busy machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aProcessNumberThatIsGone = () => { for (let n = process.pid + 1000; ; n += 1) if (!existsSync(`/proc/${n}`)) return n; };
/// ```
fn a_process_number_that_is_gone() -> u32 {
    // The first number past this test binary's own, which no process of a fresh fixture holds.
    let mut candidate: u32 = std::process::id().saturating_add(1000);
    while Path::new(format!("/proc/{candidate}").as_str()).exists() {
        candidate = candidate.saturating_add(1);
    }
    return candidate;
}

/// What:
///  `a_record_a_dead_pass_left_aside(root, git_directory)` is a worktree whose launcher directory holds
///  the record's own name taken by one file,
///  and beside it a record a dead pass left aside,
///  so the pass cannot put the aside back and must name it for the person.
///  `git_directory` says whether the worktree has one,
///  which chooses which of the two lines is said.
/// Why:
///  The two lines are told apart by the reason the record could not be named:
///  no Git directory at all,
///  or one whose notice cannot be written.
///  The fixture makes each of those,
///  and nothing else about the repair is reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scene = (name, hasGit) => { const root = fixture(name); const dest = join(root, 'destination'); mkdir(join(dest, LAUNCHERS), {recursive: true}); write(join(dest, LAUNCHERS, THE_RECORD), 'taken'); write(join(dest, LAUNCHERS, `${THE_RECORD}.removing-${pid}-${'0'.repeat(8)}`), JSON.stringify({[LOCK_KEY]: '/tools/mpm'})); if (hasGit) { mkdir(join(dest, '.git')); write(join(dest, '.git', 'monochromatic-git-policy-cli'), 'a file where the notices folder would go'); } return dest; }
/// ```
fn a_record_a_dead_pass_left_aside(
    name: &str,
    has_a_git_directory: bool,
) -> PathBuf {
    // The root both of a disposable folder, whose own name a stranger needs no context to read.
    let root: PathBuf = fixture(name);
    let destination: PathBuf = root.join("destination");
    let launchers: PathBuf = destination.join(LAUNCHERS);
    std::fs::create_dir_all(launchers.as_path()).expect("the launcher directory");
    // The record's own name, taken by a file the pass may not replace, so putting the aside back fails.
    std::fs::write(launchers.join(THE_RECORD), "another record holds this name")
        .expect("the record");
    // The aside a dead pass left: a record this release reads, named for a process number nothing holds.
    let aside: String = format!(
        "{THE_RECORD}.removing-{}-0123456789abcdef",
        a_process_number_that_is_gone()
    );
    std::fs::write(
        launchers.join(aside.as_str()),
        format!("{{\"{LOCK_KEY}\":\"/tools/mpm\"}}"),
    )
    .expect("the aside");
    if !has_a_git_directory {
        return destination;
    }
    // A Git directory whose notices folder cannot be made, because a file stands where it would go.
    let git_directory: PathBuf = destination.join(".git");
    std::fs::create_dir_all(git_directory.as_path()).expect("the Git directory");
    std::fs::write(
        git_directory.join("monochromatic-git-policy-cli"),
        "a file where the notices folder would go",
    )
    .expect("the blocker");
    return destination;
}

/// What:
///  `the_one_entry_of(body)` is the single entry a body wrote on this thread,
///  and it fails by name when the body wrote none or more.
/// Why:
///  Two sites are two controls and one entry each,
///  and an entry that is missing says the line took another route:
///  which is what a layer that built a diagnostic line does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theOneEntryOf = (body) => { const entries = entriesOf(body); expect(entries).toHaveLength(1); return entries[0]; }
/// ```
fn the_one_entry_of(body: impl FnOnce()) -> Captured {
    let entries: Vec<Captured> = entries_of(body);
    assert_eq!(
        entries.len(),
        1,
        "one line of a repair run said in a service wrote {} entries of the service's log, and it is one entry of priority `err` with the time field: {entries:?}",
        entries.len()
    );
    return entries.into_iter().next().expect("the one entry");
}

/// A record that no install rewrites,
///  kept aside by a dead pass in a worktree with no Git directory,
///  is one entry of the service's log of priority `err`,
///  with the time field,
///  whose words name the file the person must move or remove.
#[test]
fn the_line_about_a_kept_record_with_no_git_directory_is_an_error_entry_of_the_service_s_log() {
    // The layer this program installs at its start, which a test binary's own start is no part of.
    install_the_output_layer();
    let destination: PathBuf =
        a_record_a_dead_pass_left_aside("toolchain-kept-record-with-no-git-directory", false);
    let entry: Captured = the_one_entry_of(|| {
        remove_what_no_install_rewrites(destination.as_path(), &[]);
    });
    assert_eq!(
        entry.priority,
        Priority::Error,
        "the line about a kept record is the journal's own error, and this entry was {:?}: {}",
        entry.priority,
        entry.message
    );
    assert!(
        entry
            .fields
            .iter()
            .any(|(name, value)| return name == THE_TIME_FIELD && !value.is_empty()),
        "the entry carries no `{THE_TIME_FIELD}`, so a person cannot filter the journal by the time of the line: {:?}",
        entry.fields
    );
    assert!(
        entry.message.contains(THE_RECORD),
        "the entry does not name the record the person must move or remove: {}",
        entry.message
    );
    remove(destination.parent().expect("the fixture root"));
}

/// A record kept aside by a dead pass in a worktree whose own Git directory cannot take the notice
///  is one entry of the service's log of priority `err`,
///  with the time field,
///  whose words name the reason the record could not be named for the person.
#[test]
fn the_line_about_a_kept_record_whose_notice_cannot_be_written_is_an_error_entry_of_the_service_s_log()
 {
    // The layer this program installs at its start, for the reason the control above states.
    install_the_output_layer();
    let destination: PathBuf = a_record_a_dead_pass_left_aside(
        "toolchain-kept-record-whose-notice-cannot-be-written",
        true,
    );
    let entry: Captured = the_one_entry_of(|| {
        remove_what_no_install_rewrites(destination.as_path(), &[]);
    });
    assert_eq!(
        entry.priority,
        Priority::Error,
        "the line about a kept record is the journal's own error, and this entry was {:?}: {}",
        entry.priority,
        entry.message
    );
    assert!(
        entry
            .fields
            .iter()
            .any(|(name, value)| return name == THE_TIME_FIELD && !value.is_empty()),
        "the entry carries no `{THE_TIME_FIELD}`, so a person cannot filter the journal by the time of the line: {:?}",
        entry.fields
    );
    assert!(
        entry.message.contains(THE_RECORD),
        "the entry does not name the record the person must move or remove: {}",
        entry.message
    );
    remove(destination.parent().expect("the fixture root"));
}
