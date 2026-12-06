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

use crate::lock_holder_record_reads::{
    MOST_ENTRIES_READ,
    identities_recorded,
    sweep,
};
use crate::lock_holder_records::{
    CHILD_KIND,
    RECORD_HEADER,
    SELF_KIND,
    folder_of,
    identity_of_birth,
    identity_of_process,
    record_line,
    record_text,
};
use crate::process::child_waited_for_within_a_ceiling::wait_within;
use crate::test_support::{
    fixture,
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
    let mut helper: std::process::Child = crate::test_support::spawn_owned_quiet(
        std::process::Command::new("sleep").arg(HELPER_HOLD_SECONDS),
    )
    .expect("a helper starts");
    let gone: i64 = i64::from(helper.id());
    let identity: String = identity_of_process(gone).expect("its identity while it waits");
    helper.kill().expect("the helper is ended");
    helper
        .wait()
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
///  A folder of records of processes that ended,
///  written whole and named the way the writer names one,
///  when the run names the folder and how many records it wants there.
/// Why:
///  The measurement of a great folder needs one,
///  and writing 1,756,015 records costs minutes on every run of this suite,
///  so the folder is made only by a run that states both facts
///  (`CLI_GIT_RECORD_FOLDER_TO_FILL`,
///  `CLI_GIT_RECORDS_TO_FILL`,
///  `doc/the-record-folder-one-pass-lists-a-bounded-window-and-later-passes-walk-the-rest-2026-12-06.md`).
///  A run that states neither makes nothing and passes,
///  which is every ordinary run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [folder, count] = [process.env.FILL_FOLDER, process.env.FILL_COUNT]; if (!folder || !count) return; for (let i = 0; i < count; i++) writeRecord(folder, i, deadIdentity);
/// ```
#[test]
fn a_folder_of_gone_holders_records_is_made_when_the_run_names_one() {
    // The two facts a run states to ask for the folder, and nothing at all in an ordinary run.
    let Ok(named_folder) = std::env::var("CLI_GIT_RECORD_FOLDER_TO_FILL") else {
        return;
    };
    let Ok(named_count) = std::env::var("CLI_GIT_RECORDS_TO_FILL") else {
        return;
    };
    // The count the run asked for, and how many records are there already, so a run repeated over one folder adds only
    //  what it asked for past what stands.
    let wanted: usize = named_count.parse().expect("a count of records");
    let folder: PathBuf = PathBuf::from(named_folder);
    std::fs::create_dir_all(folder.as_path()).expect("the folder of records");
    let standing: usize = records_in(folder.as_path());
    let missing: usize = wanted.saturating_sub(standing);
    // A helper read while it waits and then ended, which gives the identity every record names: an identity of this
    //  machine's boot that no process has, which the proof reads as gone.
    let mut helper: Child =
        spawn_owned_quiet(Command::new("sleep").arg(HELPER_HOLD_SECONDS)).expect("a helper starts");
    let gone: i64 = i64::from(helper.id());
    let dead: String = identity_of_process(gone).expect("its identity while it waits");
    helper.kill().expect("the helper is ended");
    wait_within(
        helper,
        Duration::from_secs(THE_CEILING_OF_THE_HELPERS_COLLECT),
    )
    .expect("the helper is collected once it ended");
    for number in standing..standing + missing {
        // The process number the record is named after, which is no process of this table.
        let pid: i64 = 900_000 + i64::try_from(number).expect("a count this small fits");
        // The name the writer gives a record: the number it names and a digest, which no two of these share.
        let name: String = format!("{pid}.{:032x}", number + 1);
        std::fs::write(
            folder.join(name.as_str()),
            record_text(&[(SELF_KIND, gone, dead.clone())]).as_bytes(),
        )
        .expect("a record of a process that ended");
    }
    eprintln!(
        "records in {}: {} (asked for {wanted})",
        folder.display(),
        records_in(folder.as_path())
    );
}
