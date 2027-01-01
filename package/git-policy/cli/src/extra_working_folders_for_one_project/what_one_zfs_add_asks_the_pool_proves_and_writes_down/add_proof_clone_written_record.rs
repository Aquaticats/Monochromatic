//! What:
//!  The record of what a new clone counted as written and when it was made,
//!  and the one question about that count that the pool answers.
//! Why:
//!  A settle compares a later reading of the clone with what was read before anybody could mount it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! recordTheWrittenSpaceOfANewClone(pool, home, slot, record);
//! const written = writtenSpaceWhenMade(home, slot, record);
//! const made = whenTheCopyWasMade(home, slot, record);
//! ```

/// Import the clocks read when a clone was made.
/// What:
///  `When` is one reading of the clocks,
///  and `read_when_now` takes one.
/// Why:
///  The record holds one beside the written space.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type When, readWhenNow } from './add_proof_when_a_clone_was_made';
/// ```
use super::add_proof_when_a_clone_was_made::{
    When,
    read_when_now,
};
/// Import the steps of one add.
/// What:
///  `Steps` is what one add hands each of its steps:
///  its pool device,
///  its record folder and the lines it prints.
/// Why:
///  The add records its new clone through them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Steps } from './add_route_steps_facts_and_refusal';
/// ```
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::Steps;
/// Import the opened pool device.
/// What:
///  `OpenedDevice` is the open handle of `/dev/zfs`.
/// Why:
///  It answers the question about the written space.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { OpenedDevice } from './add_zfs';
/// ```
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
/// Import the name of the record's file.
/// What:
///  `clone_written_name` answers the file name for one slot.
/// Why:
///  The add's other cleanup removes the record by the same name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cloneWrittenName } from './add_capture_store';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::clone_written_name;
/// Import the add's binding record.
/// What:
///  `BindingRecord` is what the add wrote down about its clone.
/// Why:
///  A record counts only for the add and the clone it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BindingRecord } from './binding_record';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
/// Import the bounded reader of a record file.
/// What:
///  `read_regular_file` reads a plain file up to a size,
///  and `ReadRefusal` says why it did not.
/// Why:
///  A record that is missing is told from one that is damaged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ReadRefusal, readRegularFile } from './a_record_read';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::{
    ReadRefusal,
    read_regular_file,
};
/// Import the writer that replaces a private record whole.
/// What:
///  `replace_private_file` writes a new file and renames it over the old one.
/// Why:
///  No reader sees half a record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { replacePrivateFile } from './private_storage_replacing_a_record';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file;
/// Import the writing of bytes to a stream.
/// What:
///  `Write` adds `write_all` to standard error.
/// Why:
///  A line is said at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.stderr.write
/// ```
use std::io::Write as _;
/// Import the borrowed and the owned path.
/// What:
///  `Path` is a borrowed view and `PathBuf` owns its bytes.
/// Why:
///  The record folder is borrowed,
///  the record's own path is built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The most bytes the record of a new copy's written space may take:
/// seven short lines,
/// each a key and a number,
/// a nonce or a boot identity.
const CLONE_WRITTEN_LIMIT: u64 = 1024;

/// What:
///  The questions the pool answers about a clone's written space.
///  A `trait` is an interface:
///  the live device answers it,
///  and a test answers it without a pool.
/// Why:
///  A settle reads a clone that was mounted,
///  so its value counts only after the pool closed its open transaction group,
///  while a new clone's value is read right after its clone request returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface ReadsWrittenSpace {
///   writtenAfterASync(pool: string, clone: string, snapshot: string): bigint;
///   writtenAfterTheCloneRequest(clone: string, snapshot: string): bigint;
/// }
/// ```
pub(crate) trait ReadsWrittenSpace {
    /// Sync the pool,
    /// then answer the space the clone references that its origin snapshot does not.
    fn written_after_a_sync(
        &self,
        pool: &str,
        clone: &str,
        snapshot: &str,
    ) -> Result<u64, String>;

    /// What:
    ///  Answer the space the clone references that its origin snapshot does not,
    ///  without syncing the pool.
    /// Why:
    ///  A clone request returns only after its transaction group finished,
    ///  and that group wrote the clone's zeroed log header,
    ///  so this is safe right after the request and before anybody can mount the copy.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// writtenAfterTheCloneRequest(clone: string, snapshot: string): bigint
    /// ```
    fn written_after_the_clone_request(
        &self,
        clone: &str,
        snapshot: &str,
    ) -> Result<u64, String>;
}

impl ReadsWrittenSpace for OpenedDevice {
    fn written_after_a_sync(
        &self,
        pool: &str,
        clone: &str,
        snapshot: &str,
    ) -> Result<u64, String> {
        self.sync_pool(pool)?;
        return self.written_since(clone, snapshot);
    }

    fn written_after_the_clone_request(
        &self,
        clone: &str,
        snapshot: &str,
    ) -> Result<u64, String> {
        return self.written_since(clone, snapshot);
    }
}

/// Say one line at once on standard error,
/// while the add still runs.
pub(crate) fn say(line: &str) {
    let mut error: std::io::Stderr = std::io::stderr();
    let _written: std::io::Result<()> =
        error.write_all(format!("monochromatic-git-policy-cli: {line}\n").as_bytes());
}

/// The lines that name one add and one copy,
/// which the record must hold word for word to count.
fn the_copy_a_record_is_about(record: &BindingRecord) -> Option<String> {
    let (Some(guid), Some(txg)) = (record.clone_guid, record.clone_createtxg) else {
        return None;
    };
    return Some(format!(
        "nonce={}\ncloneGuid={}\ncloneCreatetxg={txg}\nwritten=",
        record.nonce.as_str(),
        guid.file_name()
    ));
}

/// What:
///  Read the written space of a copy that was just made and keep it with the copy's identity.
/// Why:
///  Nobody can have mounted the copy yet,
///  so whatever it holds now is what ZFS itself wrote,
///  and a later read of the same value proves nobody wrote since.
///
/// # Errors
/// The record names no copy,
/// the pool cannot answer,
/// or the record cannot be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordTheWrittenSpaceOfANewClone(pool, home, slot, record): void
/// ```
pub(crate) fn record_the_written_space_of_a_new_clone(
    pool: &dyn ReadsWrittenSpace,
    home: &Path,
    slot: &str,
    record: &BindingRecord,
) -> Result<(), String> {
    let Some(copy) = the_copy_a_record_is_about(record) else {
        return Err(String::from("the record names no clone identity"));
    };
    let written: u64 = pool.written_after_the_clone_request(
        record.clone_dataset.as_str(),
        record.origin_snapshot.as_str(),
    )?;
    // The clone request returns only after its transaction group finished, including the zeroed log header
    // ZFS wrote into the clone (`module/zfs/dsl_dataset.c:1377` to `:1382` at tag `zfs-2.4.5`), and the mount
    // request is filed later, so the clocks are read after the clone and before anybody can mount the copy.
    // Every entry it inherited is older and every change made in it is not. A machine that cannot say them
    // leaves the lines out, and the value alone then decides.
    let when: String = match read_when_now() {
        Some(now) => format!(
            "boot={}\nrealtime={}\nsinceBoot={}\n",
            now.boot, now.realtime, now.since_boot
        ),
        None => String::new(),
    };
    let path: PathBuf = home.join(clone_written_name(slot));
    if let Err(error) = replace_private_file(
        path.as_path(),
        format!("{copy}{written}\n{when}").as_bytes(),
    ) {
        return Err(format!("{} cannot be written ({error})", path.display()));
    }
    return Ok(());
}

/// What:
///  [`record_the_written_space_of_a_new_clone`] over one add's own steps,
///  right after the clone was made.
/// Why:
///  Only there is it certain that nobody can have mounted the clone yet.
///  A clone a later step finds standing keeps the record a killed add wrote,
///  or has none,
///  and the frozen proof then decides.
///  A record that cannot be written is said and does not stop the add.
pub(crate) fn record_what_the_new_clone_counts_as_written(
    steps: &Steps<'_>,
    record: &BindingRecord,
) {
    steps.stops.after("clone-made");
    if let Err(reason) = record_the_written_space_of_a_new_clone(
        steps.device,
        steps.home_path,
        steps.route.slot.as_str(),
        record,
    ) {
        steps.out.borrow_mut().push(format!(
            "monochromatic-git-policy-cli: what the new clone counts as written could not be recorded ({reason}), so throwing it away unused would compare it first\n"
        ));
    }
}

/// What:
///  The lines the record holds for this add's copy,
///  after the words naming the add and the copy,
///  or `None` when no record says so.
/// Why:
///  An add of an earlier release,
///  a kill before the record was written,
///  a damaged record and a record of another copy all answer `None`,
///  and the frozen proof then decides.
fn what_the_record_holds(
    home: &Path,
    slot: &str,
    record: &BindingRecord,
) -> Option<String> {
    let copy: String = the_copy_a_record_is_about(record)?;
    let path: PathBuf = home.join(clone_written_name(slot));
    let bytes: Vec<u8> = match read_regular_file(path.as_path(), CLONE_WRITTEN_LIMIT) {
        Ok(found) => found,
        Err(ReadRefusal::Missing) => return None,
        Err(refusal) => {
            say(format!("{} cannot be read ({refusal:?})", path.display()).as_str());
            return None;
        }
    };
    let text: &str = std::str::from_utf8(bytes.as_slice()).ok()?;
    // Every line ends with a newline, so a record cut short never reads a shorter number as a whole one.
    let held: &str = text.strip_prefix(copy.as_str())?;
    if !held.ends_with('\n') {
        return None;
    }
    return Some(String::from(held));
}

/// What:
///  The written space this add's copy had when it was made,
///  or `None` when no record says so.
/// Why:
///  A value read later is compared with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writtenSpaceWhenMade(home, slot, record): bigint | undefined
/// ```
pub(crate) fn written_space_when_made(
    home: &Path,
    slot: &str,
    record: &BindingRecord,
) -> Option<u64> {
    let held: String = what_the_record_holds(home, slot, record)?;
    let (number, _when) = held.split_once('\n')?;
    return number.parse().ok();
}

/// The number after `key=` on the line that starts with it.
fn number_on_the_line(
    held: &str,
    key: &str,
) -> Option<i128> {
    return text_on_the_line(held, key)?.parse().ok();
}

/// What follows `key` on the line that starts with it.
fn text_on_the_line<'a>(
    held: &'a str,
    key: &str,
) -> Option<&'a str> {
    for line in held.lines() {
        if let Some(rest) = line.strip_prefix(key) {
            return Some(rest);
        }
    }
    return None;
}

/// What:
///  The clocks read when this add's copy was made,
///  or `None` when the record holds none,
///  as one an earlier release wrote does.
/// Why:
///  Change times are compared with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whenTheCopyWasMade(home, slot, record): When | undefined
/// ```
pub(crate) fn when_the_copy_was_made(
    home: &Path,
    slot: &str,
    record: &BindingRecord,
) -> Option<When> {
    let held: String = what_the_record_holds(home, slot, record)?;
    let boot: &str = text_on_the_line(held.as_str(), "boot=")?;
    return Some(When {
        boot: String::from(boot),
        realtime: number_on_the_line(held.as_str(), "realtime=")?,
        since_boot: number_on_the_line(held.as_str(), "sinceBoot=")?,
    });
}
