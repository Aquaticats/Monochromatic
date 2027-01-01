//! What:
//!  Controls of the record a command writes of itself and of the processes it starts:
//!  the one spelling the writer and the reader share,
//!  the two-space form older records carry,
//!  and the folder that must not grow with every command.
//! Why:
//!  The writer wrote `self  <pid>` with two spaces and the reader parsed only one,
//!  so a forwarded command's own record named nobody and its lock could never be proved abandoned,
//!  and a record with no parseable holder was never swept:
//!  every forwarded command left a file (a review of `675771e759`,
//! finding 1).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(holdersOf(recordText([['self', 42, id]]))).toEqual([[42, id]]);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_record_reads::{
    MOST_ENTRIES_READ,
    identities_recorded,
    sweep,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::{
    CHILD_KIND,
    RECORD_HEADER,
    SELF_KIND,
    folder_of,
    identity_of_birth,
    identity_of_process,
    record_line,
    record_text,
};
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
    spawn_owned_quiet,
};
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
};
use std::time::Duration;

/// How long the helper of the record sweep control waits before it would end on its own.
/// Why:
///  The control kills the helper as soon as it has read the identity,
///  and the test thread's fixtures end the helper's process group however the control ends,
///  so this number only covers a thread this host wakes very late:
///  it is the hold the crate's other identity readings take (`end_a_helper` in `abandoned_lock_proving_tests.rs`,
///  `a_dead_holder` in `binary_killed_holder_lock_tests.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELPER_HOLD_SECONDS = '600';
/// ```
const HELPER_HOLD_SECONDS: &str = "600";

/// How many records of processes that have ended the shrinking control's folder holds:
/// one more than one reading of the folder lists,
/// which is the smallest folder a single reading cannot empty,
/// so the count moves only through later readings and the control shows the passes walking the folder.
/// Why not a folder of one reading or fewer:
///  one pass would empty it,
///  and a pass that read the folder whole and removed the same litter would pass here too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECORDS_ONE_READING_LEAVES = MOST_ENTRIES_READ + 1;
/// ```
const RECORDS_ONE_READING_LEAVES: usize = MOST_ENTRIES_READ + 1;

/// How many sweeps the shrinking control runs at most,
/// in passes over the folder.
/// Why:
///  One sweep removes at most one reading of the folder,
///  so a folder of one reading past the bound is emptied by two sweeps,
///  and this ceiling is what ends a folder that stops shrinking instead of looping on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PASSES_AT_MOST = 4;
/// ```
const PASSES_AT_MOST: usize = 4;

/// How long the shrinking control waits for the helper it ended to be collected,
/// in seconds,
/// which is the backstop a loaded host needs for a collect that is immediate once the helper is killed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_CEILING_OF_THE_HELPERS_COLLECT = 30;
/// ```
const THE_CEILING_OF_THE_HELPERS_COLLECT: u64 = 30;

/// What:
///  How many files the folder holds now.
/// Why:
///  The shrinking control's claim is a count of the folder before and after a series of sweeps,
///  and this is the one measurement both ends of it take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordsIn = (folder) => readdirSync(folder).filter((name) => statSync(join(folder, name)).isFile()).length;
/// ```
fn records_in(folder: &Path) -> usize {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return 0;
    };
    // A subfolder is no record, so an entry whose own file type cannot be read is not counted either.
    return entries
        .flatten()
        .filter(|entry| return matches!(entry.file_type(), Ok(kind) if kind.is_file()))
        .count();
}

/// What:
///  A record's own line is written in one spelling,
///  and that line reads back as the holder it names.
/// Why:
///  This is the whole defect:
///  the writer's `record_text` and the reader's parse must agree,
///  and the same line must be the one the append path writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(recordText([['self', 42, id]])).toContain(`self 42 ${id}`);
/// ```
#[test]
fn the_self_line_reads_back_as_the_process_it_names() {
    let identity: String = identity_of_birth("linux:4242");
    let text: String = record_text(&[(SELF_KIND, 42, identity.clone())]);
    assert!(
        text.contains(format!("{SELF_KIND} 42 {identity}").as_str()),
        "one space after the kind: {text:?}"
    );
    let written: String = record_line(CHILD_KIND, 7, identity.as_str());
    assert_eq!(
        written,
        format!("{CHILD_KIND} 7 {identity}\n"),
        "the append path writes the same form"
    );
    let root: PathBuf = fixture("record-self-line");
    let folder: PathBuf = folder_of(root.as_path());
    std::fs::create_dir_all(folder.as_path()).expect("the folder");
    std::fs::write(folder.join("record"), format!("{text}{written}").as_bytes()).expect("a record");
    let named: Vec<String> = identities_recorded(root.as_path(), 42);
    assert_eq!(
        named,
        vec![identity.clone()],
        "the self line names the process it was written for: {text:?}"
    );
    let child: Vec<String> = identities_recorded(root.as_path(), 7);
    assert_eq!(child, vec![identity], "and a child line names its own");
    remove(root.as_path());
}

/// What:
///  A record of the two-space form,
/// which this branch wrote before the fix,
/// still names its holder.
/// Why:
///  Records of that form are on disk wherever the branch has run,
///  and a reader that dropped them would keep a killed command's lock for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(holdersOf(`self  ${pid} ${id}\n`)).toEqual([[pid, id]]);
/// ```
#[test]
fn the_two_space_form_of_a_record_still_names_its_holder() {
    let identity: String = identity_of_birth("linux:4343");
    let root: PathBuf = fixture("record-two-spaces");
    let folder: PathBuf = folder_of(root.as_path());
    std::fs::create_dir_all(folder.as_path()).expect("the folder");
    std::fs::write(
        folder.join("record"),
        format!("{RECORD_HEADER}\nself  99 {identity}\nchild  98 {identity}\n").as_bytes(),
    )
    .expect("a record of the older form");
    assert_eq!(
        identities_recorded(root.as_path(), 99),
        vec![identity.clone()],
        "the two-space self line reads back"
    );
    assert_eq!(
        identities_recorded(root.as_path(), 98),
        vec![identity],
        "and so does the two-space child line"
    );
    remove(root.as_path());
}

/// What:
///  A line that is not one of the two kinds,
///  and one whose number is not a number,
///  name nobody.
/// Why:
///  A record a person edited decides nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(holdersOf('other 1 x\nself nope x\n')).toEqual([]);
/// ```
#[test]
fn a_record_line_that_is_not_one_names_nobody() {
    let root: PathBuf = fixture("record-not-a-line");
    let folder: PathBuf = folder_of(root.as_path());
    std::fs::create_dir_all(folder.as_path()).expect("the folder");
    std::fs::write(
        folder.join("record"),
        format!(
            "{RECORD_HEADER}\nother 1 {}\nself nope {}\nbogus\n",
            identity_of_birth("linux:1"),
            identity_of_birth("linux:2")
        )
        .as_bytes(),
    )
    .expect("a record");
    assert!(
        identities_recorded(root.as_path(), 1).is_empty(),
        "a kind the reader does not know names nobody"
    );
    assert!(
        identities_recorded(root.as_path(), 0).is_empty(),
        "a number that is not one names nobody"
    );
    remove(root.as_path());
}

/// What:
///  A folder of records whose holders are all gone and which no standing lock names is emptied,
///  including the records a forwarded command writes of itself.
/// Why:
///  The sweep is what keeps the folder small enough that every lookup reads it whole;
///  records of the self form were never swept before,
/// so every command left a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write(selfRecordOfADeadProcess); sweep(folder, []); expect(readdir(folder)).toEqual([]);
/// ```
#[test]
fn a_record_of_a_finished_command_is_swept_and_one_a_lock_needs_is_kept() {
    let root: PathBuf = fixture("record-sweep");
    let folder: PathBuf = folder_of(root.as_path());
    std::fs::create_dir_all(folder.as_path()).expect("the folder");
    // A helper that waits for this control to end it, because the identity of a program that has already exited is
    //  nothing to read: `talk` printed its usage and exited at once, and the read lost that race whenever the host woke
    //  this thread late (issue 6574). Quiet, because nothing reads its output and a stream left open holds this run's own
    //  output open after the control ended.
    let mut helper: std::process::Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::spawn_owned_quiet(
            std::process::Command::new("sleep").arg(HELPER_HOLD_SECONDS),
        )
        .expect("a helper starts");
    let gone: i64 = i64::from(helper.id());
    let identity: String = identity_of_process(gone).expect("its identity while it waits");
    helper.kill().expect("the helper is ended");
    // What: `wait_within` reaps the helper on this thread at its bound, so a helper the kernel held fails this control
    //       instead of holding the run.
    // Why: the same ceiling the two collects of this file already give a helper they ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const collected = waitWithin(helper, Duration.seconds(THE_CEILING_OF_THE_HELPERS_COLLECT));
    // ```
    wait_within(
        helper,
        Duration::from_secs(THE_CEILING_OF_THE_HELPERS_COLLECT),
    )
    .expect("the helper is collected once it ended");
    // One record of a command that ended, and one whose number a standing lock still names.
    std::fs::write(
        folder.join("finished"),
        record_text(&[(SELF_KIND, gone, identity.clone())]).as_bytes(),
    )
    .expect("a finished command's record");
    std::fs::write(
        folder.join("needed"),
        record_text(&[(CHILD_KIND, gone, identity.clone())]).as_bytes(),
    )
    .expect("a record a lock needs");
    sweep(root.as_path(), &[gone]);
    assert!(
        folder.join("finished").exists() && folder.join("needed").exists(),
        "a number a standing lock names keeps every record that names it"
    );
    sweep(root.as_path(), &[]);
    assert!(
        !folder.join("finished").exists(),
        "a record of a command that ended and that no lock names goes"
    );
    assert!(
        !folder.join("needed").exists(),
        "and so does the other, once no lock names the number"
    );
    remove(root.as_path());
}

/// What:
///  A folder holding one record more than one reading lists shrinks with each sweep,
///  and the record of a helper the control keeps alive stands at the end of them.
/// Why:
///  One reading lists `MOST_ENTRIES_READ` entries of the folder and the sweep removes the records of the gone holders
///  among them,
///  so the next reading begins with the names that stood behind those,
///  and a folder of 1,756,015 records shrinks where a listing of the whole folder per pass never let it
///  (issue 6923).
///  The smallest folder that shows this is the first the bound cannot empty in one reading:
///  one entry past it,
///  so a count that moves is a later reading's work and not the only reading a small folder takes.
///  The live record is what the sweep must never remove:
///  a record of a holder that still runs is the proof its own lock needs,
///  and a sweep that emptied the folder whole would pass a count and fail this line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = recordsIn(folder); for (let i = 0; i < PASSES_AT_MOST; i++) sweep(root, []); expect(recordsIn(folder)).toBeLessThan(before); expect(existsSync(live)).toBe(true);
/// ```
#[test]
fn a_folder_one_reading_cannot_empty_shrinks_with_each_pass_and_keeps_the_live_holders_record() {
    let root: PathBuf = fixture("record-folder-shrinks");
    let folder: PathBuf = folder_of(root.as_path());
    std::fs::create_dir_all(folder.as_path()).expect("the folder");
    // A helper this control holds alive for the whole folder's shrinking, so its record names a holder the sweep reads
    //  as running and must keep. Quiet, because nothing reads its output.
    let mut helper: Child =
        spawn_owned_quiet(Command::new("sleep").arg(HELPER_HOLD_SECONDS)).expect("a helper starts");
    // The number and the identity the helper's record stands on, read while it waits.
    let alive: i64 = i64::from(helper.id());
    let living: String = identity_of_process(alive).expect("the helper's identity while it waits");
    let live_record: PathBuf = folder.join("the-helper-that-runs");
    std::fs::write(
        live_record.as_path(),
        record_text(&[(SELF_KIND, alive, living)]).as_bytes(),
    )
    .expect("the record of the helper that runs");
    // A helper whose end gives the control the identity of a process that ended, which the folder's other records name.
    let mut ended: Child =
        spawn_owned_quiet(Command::new("sleep").arg(HELPER_HOLD_SECONDS)).expect("a helper starts");
    let gone: i64 = i64::from(ended.id());
    let dead: String = identity_of_process(gone).expect("its identity while it waits");
    ended.kill().expect("the helper is ended");
    wait_within(
        ended,
        Duration::from_secs(THE_CEILING_OF_THE_HELPERS_COLLECT),
    )
    .expect("the helper is collected once it ended");
    // The records of gone holders, one more than one reading of the folder lists.
    for number in 0..RECORDS_ONE_READING_LEAVES {
        // The name the writer gives a record: its process number and a digest, which no two of these share.
        let name: String = format!("{gone}-{number}.{:032x}", number + 1);
        std::fs::write(
            folder.join(name.as_str()),
            record_text(&[(SELF_KIND, gone, dead.clone())]).as_bytes(),
        )
        .expect("a record of a process that ended");
    }
    let before: usize = records_in(folder.as_path());
    assert_eq!(
        before,
        RECORDS_ONE_READING_LEAVES + 1,
        "the folder holds the gone holders' records and the live holder's one"
    );
    // Each pass's own reading, kept so a folder that stopped shrinking is reported with the count it stopped at.
    let mut counts: Vec<usize> = Vec::new();
    for _pass in 0..PASSES_AT_MOST {
        sweep(root.as_path(), &[]);
        counts.push(records_in(folder.as_path()));
    }
    assert!(
        counts.iter().any(|count| return *count < before),
        "a series of passes must leave fewer records than the folder began with, and the counts were {counts:?}"
    );
    assert!(
        counts.last() == Some(&1),
        "the passes must walk the whole folder and leave only the live holder's record, and the counts were {counts:?}"
    );
    assert!(
        live_record.exists(),
        "the record of a holder that still runs stands after every pass"
    );
    helper.kill().expect("the helper is ended");
    wait_within(
        helper,
        Duration::from_secs(THE_CEILING_OF_THE_HELPERS_COLLECT),
    )
    .expect("the helper is collected once it ended");
    remove(root.as_path());
}

/// What:
///  A full reading of records the sweep must keep cannot hide the next record forever.
/// Why:
///  In the checkout from issue 6923 a different machine wrote every record in the first reading.
///  The sweep has to reach the local record behind them without removing any of those records.
///  Use our own live process to fill the retained part regardless of the file system's listing order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const pass of attempts) sweep(root, []);
/// expect(readdirSync(folder).sort()).toEqual(retained.sort());
/// ```
#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
#[test]
fn the_pass_after_a_full_reading_of_retained_records_reaches_a_finished_holder() {
    let root: PathBuf = fixture("retained-holder-records");
    let folder: PathBuf = folder_of(root.as_path());
    std::fs::create_dir_all(folder.as_path()).expect("the record folder");
    let alive: i64 = i64::from(std::process::id());
    let own: String = identity_of_process(alive).expect("the running test's identity");
    let keep: String = record_text(&[(SELF_KIND, alive, own)]);
    for number in 0..RECORDS_ONE_READING_LEAVES {
        std::fs::write(folder.join(number.to_string()), keep.as_bytes())
            .expect("the retained record");
    }
    // Rewrite the last entry in place. Choosing by name could put it inside the initial reading.
    let last: PathBuf = std::fs::read_dir(folder.as_path())
        .expect("the listing")
        .nth(MOST_ENTRIES_READ)
        .expect("the entry beyond a full reading")
        .expect("the name")
        .path();
    let mut ended: Child =
        spawn_owned_quiet(Command::new("sleep").arg(HELPER_HOLD_SECONDS)).expect("a helper starts");
    let gone: i64 = i64::from(ended.id());
    let dead: String = identity_of_process(gone).expect("the helper's identity");
    ended.kill().expect("the helper is ended");
    wait_within(
        ended,
        Duration::from_secs(THE_CEILING_OF_THE_HELPERS_COLLECT),
    )
    .expect("the helper is collected");
    std::fs::write(
        last.as_path(),
        record_text(&[(SELF_KIND, gone, dead)]).as_bytes(),
    )
    .expect("the last record");
    sweep(root.as_path(), &[]);
    assert!(
        last.exists(),
        "the first reading must stop before the last record"
    );
    assert_eq!(records_in(folder.as_path()), RECORDS_ONE_READING_LEAVES);
    for _pass in 1..PASSES_AT_MOST {
        sweep(root.as_path(), &[]);
    }
    assert!(
        !last.exists(),
        "the retained records must not hide the finished holder"
    );
    assert_eq!(records_in(folder.as_path()), MOST_ENTRIES_READ);
    remove(root.as_path());
}
