//! What:
//!  Who is trying to settle one unfinished ZFS add,
//!  what the last try came to,
//!  and the word a person's add or removal leaves to make a running try let go.
//! Why:
//!  A try reads every file of the clone,
//!  so a command elsewhere must not make one,
//!  a try that cannot succeed must not be repeated until something changed,
//!  and a removal a person typed must not be refused because a try holds the slot.
//!  The commit service makes the tries,
//!  in a thread of its own,
//!  and the wrapper never starts itself,
//!  so a try cannot be ended from outside and lets go when it is asked.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Attempt = { nonce: string; state: 'asked' | 'running' | 'stays' | 'done'; pid: number; seen: string; said: string; tries: number };
//! const attempt = readAttempt(home, slot, nonce);
//! ```

/// Import the names of the files.
/// What:
///  `attempt_name`,
///  `give_way_name` and the names of the fill's records are file names of one slot.
/// Why:
///  Every name of the record folder is made in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { attemptName, giveWayName } from './add_capture_store';
/// ```
use super::add_capture_store::{
    kept_path_name,
    left_out_changes_name,
    restore_changes_name,
};
use super::unfinished_add_record_names::{
    attempt_name,
    give_way_name,
};
/// Import the name of the mount proof's record.
/// What:
///  `fill_tree_name` is the file name of one slot's proof record.
/// Why:
///  A rewritten proof record is a change worth another try.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fillTreeName } from './add_fill_tree_store';
/// ```
use super::add_fill_tree_store::fill_tree_name;
/// Import the reading of the mount table.
/// What:
///  `read_staging_mounts` turns the mount table at `MOUNTINFO_PATH` into one `MountFacts` per mount.
/// Why:
///  A reboot or a mount changes what a try would find,
///  and the table is read without opening any folder of the clone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MOUNTINFO_PATH, readStagingMounts, type MountFacts } from './mounted_disks_and_their_options';
/// ```
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::{
    MOUNTINFO_PATH,
    MountFacts,
    read_staging_mounts,
};
/// Import the add's binding record.
/// What:
///  `BindingRecord` is what the add wrote down about its clone.
/// Why:
///  Its slot path and clone name are asked about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BindingRecord } from './binding_record';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
/// Import the name of the binding file.
/// What:
///  `binding_name` is the file name of one slot's binding record.
/// Why:
///  A rewritten binding is a change worth another try.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { bindingName } from './registration_home';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::binding_name;
/// Import the checksum.
/// What:
///  `sha256` turns bytes into 32 bytes that change when any input byte does.
/// Why:
///  "Nothing changed" is one short comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256;
/// Import the trait that reads a file's times as numbers.
/// What:
///  A `trait` adds methods to a type;
/// this one adds `mtime` and `mtime_nsec`.
/// Why:
///  A rewritten file has a new modification time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statSync } from 'node:fs';
/// ```
use std::os::unix::fs::MetadataExt as _;
/// Import the hexadecimal text of bytes and its reverse.
/// What:
///  Each byte as two digits.
/// Why:
///  A reason holds newlines,
///  and one record line holds one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { bytesAsHexadecimal, hexadecimalAsBytes } from './binding_encoding';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::{
    bytes_as_hexadecimal,
    hexadecimal_as_bytes,
};
/// Import the reading of one plain file.
/// What:
///  `read_regular_file` reads a file up to a bound and refuses a link.
/// Why:
///  A record is never read through a link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readRegularFile } from './a_record_read_with_the_reason_it_was_refused';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::read_regular_file;
/// Import the writing of one private file.
/// What:
///  `replace_private_file` puts the whole new content in place at once.
/// Why:
///  A reader sees the old record or the new one,
///  never half of one,
///  so no lock is needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { replacePrivateFile } from './private_storage_replacing_a_record';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file;
/// Import the box of a value one thread changes.
/// What:
///  `RefCell` allows changing a value that is otherwise read-only.
/// Why:
///  The word a thread watches for is set when its try starts and taken away when it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a `let` variable.
/// ```
use std::cell::{
    Cell,
    RefCell,
};
/// Import borrowed and owned paths.
/// What:
///  `Path` is a borrowed path and `PathBuf` an owned one.
/// Why:
///  Every record is a file below the record folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: paths are strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The most bytes one attempt record may take.
const ATTEMPT_LIMIT: u64 = 256 * 1024;

/// How many looks a set-aside copy that cannot be compared gets before it is left for `doctor`.
/// Three:
/// the brief of 2026-12-25 asked for a few looks rather than reading a whole clone on every service pass (issue 7300).
pub(crate) const GIVEN_UP_CLONE_LOOK_LIMIT: u32 = 3;

/// The words a try that lets go answers with.
pub(crate) const GAVE_WAY: &str =
    "a command of this worktree was asked for, so this try to settle the add let go";

/// The words a try that lets go because the service is stopping answers with.
pub(crate) const SERVICE_STOPPED: &str =
    "the commit service is stopping, so this try to settle the add let go";

/// What:
///  Where one try stands.
///  An `enum` is a value that is one of the listed names.
/// Why:
///  A command elsewhere does something different for each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AttemptState = 'asked' | 'running' | 'stays' | 'done';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AttemptState {
    /// The commit service was asked and has not started.
    Asked,
    /// The process `pid` names is trying.
    Running,
    /// The try found the add cannot be settled.
    Stays,
    /// The add was settled and no command has said so yet.
    Done,
}

impl AttemptState {
    /// The word the record holds for this state.
    fn word(self) -> &'static str {
        return match self {
            AttemptState::Asked => "asked",
            AttemptState::Running => "running",
            AttemptState::Stays => "stays",
            AttemptState::Done => "done",
        };
    }

    /// The state a record's word names,
    /// or nothing for another word.
    fn from_word(word: &str) -> Option<AttemptState> {
        // What: `for .. in [..]` walks a fixed list.
        // Why:  The words are written once, in `word`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const state of ['asked', 'running', 'stays', 'done']) if (state === word) return state;
        // ```
        for state in [
            AttemptState::Asked,
            AttemptState::Running,
            AttemptState::Stays,
            AttemptState::Done,
        ] {
            if state.word() == word {
                // What: `Some(x)` is "there is a value"; `None` is "there is none".
                // Why:  The language has no `undefined`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return state;
                // ```
                return Some(state);
            }
        }
        return None;
    }
}

/// What:
///  One record.
///  A `struct` is an object type with these fields.
/// Why:
///  What the next command needs to know without reading the clone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Attempt = { state: AttemptState; pid: number; seen: string; said: string; tries: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Attempt {
    /// Where the try stands.
    pub(crate) state: AttemptState,
    /// The process that wrote the record.
    pub(crate) pid: u32,
    /// What the add's records said when the try ended,
    /// empty where no try ended.
    pub(crate) seen: String,
    /// The reason the add stays,
    /// or the line that says how it was settled.
    pub(crate) said: String,
    /// How many looks at a set-aside copy could not compare it,
    /// so the pass may stop after a few instead of reading a large copy for ever;
    /// zero for every other record,
    /// and for a record an earlier release wrote.
    pub(crate) tries: u32,
}

/// Write the record of one slot's try.
/// A record that cannot be written costs another try later and nothing else,
/// so the failure is answered for the caller to say.
pub(crate) fn write_attempt(
    home: &Path,
    slot: &str,
    nonce: &str,
    attempt: &Attempt,
) -> std::io::Result<()> {
    // What: The kernel's birth identity of the process `attempt.pid` names now, or empty when none runs.
    // Why:  A later reader tells the same process from a stranger that was given the same number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let birth = processBirthIdentity(attempt.pid) ?? '';
    // ```
    let birth: String = match monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity(i64::from(attempt.pid)) {
        Ok(Some(found)) => found,
        Ok(None) | Err(_) => String::new(),
    };
    // What: `format!` builds text with values put into it, like a template string.
    // Why:  One `key=value` line for each field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = `nonce=${nonce}\nstate=...\n`;
    // ```
    let text: String = format!(
        "nonce={nonce}\nstate={}\npid={}\nbirth={birth}\nseen={}\nsaid={}\ntries={}\n",
        attempt.state.word(),
        attempt.pid,
        attempt.seen,
        // `&x` lends a value and `as_bytes` views text as its bytes.
        bytes_as_hexadecimal(attempt.said.as_bytes()),
        attempt.tries
    );
    return replace_private_file(home.join(attempt_name(slot)).as_path(), text.as_bytes());
}

/// What:
///  The record of one slot's try,
///  when it is of the add `nonce` names.
/// Why:
///  A record of an earlier add at the same slot says nothing about this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAttempt(home: string, slot: string, nonce: string): Attempt | undefined;
/// ```
pub(crate) fn read_attempt(
    home: &Path,
    slot: &str,
    nonce: Option<&str>,
) -> Option<Attempt> {
    let path: PathBuf = home.join(attempt_name(slot));
    // What: `.ok()?` turns a failure into "none" and returns it from this function at once.
    // Why:  A record that cannot be read is as good as none: a try is asked for again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let bytes; try { bytes = readRegularFile(path, LIMIT); } catch { return undefined; }
    // ```
    let bytes: Vec<u8> = read_regular_file(path.as_path(), ATTEMPT_LIMIT).ok()?;
    let text: String = String::from_utf8(bytes).ok()?;
    let mut state: Option<AttemptState> = None;
    let mut attempt: Attempt = Attempt {
        state: AttemptState::Asked,
        pid: 0,
        seen: String::new(),
        said: String::new(),
        tries: 0,
    };
    for line in text.lines() {
        // `?` returns "none" for a line without `=`.
        let (key, value) = line.split_once('=')?;
        // What: `if let .. && ..` runs the block when the value is there and the rest holds too.
        // Why:  A record of another add is none of this one's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (key === 'nonce' && nonce !== undefined && value !== nonce) return undefined;
        // ```
        if let Some(wanted) = nonce
            && key == "nonce"
            && value != wanted
        {
            return None;
        }
        if key == "state" {
            state = AttemptState::from_word(value);
        }
        if key == "pid" {
            attempt.pid = value.parse().ok()?;
        }
        if key == "seen" {
            attempt.seen = String::from(value);
        }
        // An older record has no such line, and nothing was tried yet.
        if key == "tries" {
            attempt.tries = value.parse().ok()?;
        }
        // A try that has not ended has said nothing, and no bytes spell as no digits.
        if key == "said" && !value.is_empty() {
            attempt.said =
                String::from_utf8_lossy(hexadecimal_as_bytes(value)?.as_slice()).into_owned();
        }
    }
    // What: `state?` takes the value out, or returns "none" where no line named a state.
    // Why:  A record without one is damaged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (state === undefined) return undefined;
    // ```
    attempt.state = state?;
    return Some(attempt);
}

/// What:
///  One short text of everything about an unfinished add that a command can read without opening the clone:
///  the program's release,
///  the binding,
///  the times and sizes of the fill's records,
///  and whether the clone is mounted at its slot.
/// Why:
///  A try that found the add cannot be settled is made again when this text differs,
///  and not before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatTheRecordsSay(home: string, slot: string, record: BindingRecord): string;
/// ```
pub(crate) fn what_the_records_say(
    home: &Path,
    slot: &str,
    record: &BindingRecord,
) -> String {
    // What: `env!` puts a value known while the program is built into it.
    // Why:  A new release may settle what an older one could not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let said = VERSION;
    // ```
    let mut said: String = String::from(env!("CARGO_PKG_VERSION"));
    for name in [
        binding_name(slot),
        fill_tree_name(slot),
        left_out_changes_name(slot),
        restore_changes_name(slot),
        kept_path_name(slot),
    ] {
        // What: `match` picks a branch by what came back: the file's facts, or a failure.
        // Why:  A record that is not there is a fact too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { const found = statSync(path); said += ...; } catch { said += 'none'; }
        // ```
        match std::fs::symlink_metadata(home.join(name)) {
            Ok(found) => said.push_str(
                format!(" {}.{}.{}", found.len(), found.mtime(), found.mtime_nsec()).as_str(),
            ),
            Err(_missing) => said.push_str(" none"),
        }
    }
    // What: `read_staging_mounts` reads the kernel's mount table through the plain-file reader;
    //  `unwrap_or_default` answers no mount where it cannot.
    // Why:  The table answers whether the clone is mounted without opening its folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = parseMountTable(readFileSync('/proc/self/mountinfo'));
    // ```
    let table: Vec<MountFacts> = read_staging_mounts(Path::new(MOUNTINFO_PATH)).unwrap_or_default();
    let slot_path: PathBuf = record.slot_path().unwrap_or_default();
    let mut mounted: bool = false;
    for found in &table {
        if found.mount_point == slot_path && found.source == record.clone_dataset {
            mounted = true;
        }
    }
    said.push_str(format!(" mounted={mounted}").as_str());
    return bytes_as_hexadecimal(sha256(said.as_bytes()).as_slice());
}

/// What:
///  A command's word that a running try is to let go.
/// Why:
///  The try holds the slot's claim and reads files of the clone,
///  and an add or a removal can have neither while it does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// askToGiveWay(home, slot);
/// ```
pub(crate) fn ask_to_give_way(
    home: &Path,
    slot: &str,
) -> std::io::Result<()> {
    let birth = monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::current_birth_identity().unwrap_or_default();
    let text: String = if birth.is_empty() {
        format!("pid={}\n", std::process::id())
    } else {
        format!("pid={}\nbirth={birth}\n", std::process::id())
    };
    return replace_private_file(home.join(give_way_name(slot)).as_path(), text.as_bytes());
}

/// Take a command's word away,
/// once the command holds the slot.
pub(crate) fn withdraw_the_word_to_give_way(
    home: &Path,
    slot: &str,
) {
    let _removed: std::io::Result<()> = std::fs::remove_file(home.join(give_way_name(slot)));
}

/// What:
///  Whether the process the record of `slot` in `home` names still runs as the process it was written by.
/// Why:
///  A process number is given again after the ask or try it named ended,
///  and a stranger with that number must not hold the next ask or try off;
///  the same judge a give-way word uses reads the number and the birth identity the record holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theNamedOwnerStillRuns(home: string, slot: string): boolean {
///   return aWordAsksALiveProcess(join(home, `${slot}.attempt`));
/// }
/// ```
pub(crate) fn the_named_owner_still_runs(
    home: &Path,
    slot: &str,
) -> bool {
    return crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::a_word_asks_a_live_process(home.join(attempt_name(slot)).as_path());
}

/// What:
///  Whether the claim owner `owner` is the commit service's running try to settle `slot`.
/// Why:
///  A live claim on a slot is either an add still being made or the service's try to settle an add that was cut off,
///  and only the attempt record tells the two apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isTry = attempt?.state === 'running' && attempt.pid === owner && theNamedOwnerStillRuns(home, slot);
/// ```
pub(crate) fn the_live_owner_is_a_try_to_settle(
    home: &Path,
    slot: &str,
    owner: i64,
    nonce: Option<&str>,
) -> bool {
    let Some(attempt) = read_attempt(home, slot, nonce) else {
        return false;
    };
    return attempt.state == AttemptState::Running
        && i64::from(attempt.pid) == owner
        && the_named_owner_still_runs(home, slot);
}

/// Whether the word at `marker` is one of a command that still runs.
pub(crate) fn a_command_asks(marker: &Path) -> bool {
    return crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::a_word_asks_a_live_process(marker);
}

// What: `thread_local!` declares a variable of which every thread has its own.
//  `RefCell<Option<PathBuf>>` is a changeable box holding a path or nothing.
// Why:  Only the thread of a try watches for the word;
//  every other walk of the same code in the same process goes on.
//
// In TS you'd write (pseudocode):
// ```ts
// let watchedWord: string | undefined; // one per worker
// ```
thread_local! {
    /// The file whose presence ends the try this thread makes.
    static WATCHED_WORD: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
    /// Whether this thread's try was asked to let go during the work it ran.
    static LET_GO: Cell<bool> = const { Cell::new(false) };
}

/// Whether this thread's try let go because a command asked or the service stopped.
pub(crate) fn the_try_let_go() -> bool {
    return LET_GO.get();
}

/// The file a command of one slot leaves its word in.
fn the_word_of(watched: (&Path, &str)) -> PathBuf {
    return watched.0.join(give_way_name(watched.1));
}

/// Make this thread watch for the word of a command on `slot`,
/// or watch for nothing.
pub(crate) fn watch_for_the_word(watched: Option<(&Path, &str)>) {
    // `.map` hands a present value to a named function and leaves "none" as it is.
    let marker: Option<PathBuf> = watched.map(the_word_of);
    // What: `WATCHED_WORD.set(..)` puts the value into this thread's box.
    // Why:  The walks ask it through `give_way_if_asked`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // watchedWord = marker;
    // ```
    WATCHED_WORD.set(marker);
    if watched.is_some() {
        LET_GO.set(false);
    }
}

/// What:
///  Stop here when this thread makes a try and a command asked it to let go.
/// Why:
///  The walks of a clone ask it between one folder and the next,
///  so an add or a removal waits for one folder and not for the whole tree.
///
/// # Errors
/// A command asked,
/// in the words of `GAVE_WAY`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// giveWayIfAsked(); // throws
/// ```
pub(crate) fn give_way_if_asked() -> Result<(), String> {
    // `.with_borrow` lends the boxed value to a named function and answers what it answers.
    if WATCHED_WORD.with_borrow(the_word_stands) {
        LET_GO.set(true);
        return Err(String::from(GAVE_WAY));
    }
    // A service that was told to stop lets its looks end between two folders as a command asks it to.
    if monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::is_stopping() {
        LET_GO.set(true);
        return Err(String::from(SERVICE_STOPPED));
    }
    return Ok(());
}

/// Whether a command's word stands at the watched file.
fn the_word_stands(watched: &Option<PathBuf>) -> bool {
    return match watched {
        Some(marker) => a_command_asks(marker.as_path()),
        None => false,
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "unfinished_add_attempt_record_tests.rs"]
mod tests;
