//! What:
//! Removing one entry of a folder only while it still is the entry that was judged:
//! the identity a judgement keeps,
//! the second name a hard link gives that entry while the removal decides,
//! and the repair of the hidden names a kill leaves.
//! Why:
//! A name is not its entry.
//! Between the look that judged an entry and the step that removes its name,
//! another program can put a file of its own at that name,
//! and an unlink of the name then removes a file this call never judged.
//! So nothing below removes a visible name on the strength of an earlier look:
//! the entry is taken into a second name this process alone can name,
//! and the visible name is removed only while it still is the very entry that second name holds,
//! which device and inode answer and a content hash confirms.
//!
//! The steps of one removal,
//! each with what it proves and what a kill after it leaves:
//!
//! 1. **Judge** the entry once (`judge`).
//!    Proves which entry the caller means to remove:
//!    its device and inode,
//!    its size,
//!    and the SHA-256 of its bytes.
//!    A symbolic link,
//!    a directory,
//!    a named pipe or a device is not judged,
//!    so this module removes none of them;
//!    a file larger than the caller's bound is not judged either,
//!    because reading it could never end.
//!    *A kill leaves nothing:
//!    nothing has been named or changed.*
//! 2. **Link that entry under a hidden name** beside it (`hidden_name`,
//!    then `fs::hard_link`).
//!    Proves nothing by itself,
//!    and writes over nothing:
//!    a name already taken answers `EEXIST` and the next of the bounded attempts is tried,
//!    a name with nothing at its visible path answers `ENOENT` and the entry was already gone,
//!    and the link that succeeds holds whatever stood at the visible path at that instruction.
//!    A file system without hard links refuses with a sentence,
//!    and the entry stays where it is:
//!    an entry left one install longer costs nothing,
//!    and an entry removed that was not the one judged is a loss.
//!    *A kill leaves the second name,
//!    which is one more name of the entry and no lost byte;
//!    the visible name still holds it,
//!    and the repair step of the next pass removes the second name.*
//! 3. **Judge the entry the hidden name holds** and compare it with step 1.
//!    Proves whether the entry this call took is the one the caller judged.
//!    A difference is another program's entry put there between the caller's look and step 2:
//!    it is unlinked from the hidden name and left at its visible name.
//!    *A kill leaves the second name;
//!    the repair step removes it.*
//! 4. **Ask the caller** (`may_remove`) whether the entry may go now,
//!    from the record the caller re-reads at this instant.
//!    A caller that says no leaves the entry at its visible name untouched and the second name unlinked.
//!    *A kill leaves the second name;
//!    the repair step removes it.*
//! 5. **Judge the visible name once more** and compare it with step 1.
//!    Proves the visible name still is the entry this call holds.
//!    *A kill leaves the second name;
//!    the repair step removes it.*
//! 6. **Unlink the visible name,
//!    then the hidden one** (`fs::remove_file`,
//!    twice).
//!    Proves nothing:
//!    the entry it removes is the one step 5 judged,
//!    in the instant that unlink runs.
//!    *A kill between the two leaves the hidden name holding the only name of the removed entry;
//!    the repair step of the next pass decides it from the launcher's own record.*
//!
//! The names a file can stand under during one removal are its visible path
//! and one hidden name,
//! `.⟨name⟩.⟨pid⟩.⟨attempt⟩.retired`,
//! which no other process can name and which the repair step parses.
//! A hidden name whose process still runs is never touched:
//! it belongs to a removal that is happening.
//!
//! The limit no order of these steps closes:
//! a process that already holds a descriptor of an entry can write through it after the last look anyone takes,
//! the unlink included.
//! A file put at the visible name between step 5 and step 6 is what step 5 exists to catch,
//! and a file put there inside that window is removed as the name it stands at.
//! Content written through an already-open descriptor after step 5 is removed with the entry,
//! and no file system offers an unlink that proves the content at the same instruction.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // taking-an-entry-aside.ts
//! type Judged = { device: number; inode: number; size: number; content: Uint8Array };
//! type Removal = 'retired' | 'gone' | 'replaced' | 'kept';
//! export function judge(path: string, mostBytes: number): Judged | undefined;  // throws when it cannot be judged
//! export function removeIfStillTheJudgedEntry(path: string, judged: Judged, mostBytes: number, mayRemove: () => boolean): Removal;  // throws
//! export function leftoverOfAKilledRun(name: string): { stem: string; pid: number } | undefined;
//! ```

/// Imports `OsString`,
/// which the hidden name of an entry is built in.
use std::ffi::OsString;
/// Imports the file system,
/// which answers the metadata of an entry and the link and unlink this module acts with.
use std::fs;
/// Imports `Read`,
/// which the content hash reads through.
use std::io::Read;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the hash type and the trait that feeds it.
use sha2::{
    Digest,
    Sha256,
};

/// Imports `all_ascii_digits` and `file_name_os` from `super::util`.
use super::util::{
    all_ascii_digits,
    file_name_os,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// How many hidden names beside one entry are tried before a removal refuses to take it aside.
/// Delegated pick under the rule that nothing waits without end and never writes over a person's file:
/// each attempt is one earlier removal's name,
/// and a folder holding every one of them is not one to keep guessing in.
pub(crate) const HIDDEN_NAME_ATTEMPTS: usize = 64;

/// The ending every hidden name this module makes carries.
const HIDDEN_SUFFIX: &str = ".retired";

/// The size of the buffer a content hash reads through.
const READ_CHUNK_BYTES: usize = 64 * 1024;

/// What:
/// The entry at a path when it was judged,
/// by everything that tells it from anything that takes its place.
/// Why:
/// The device and inode tell two files apart even when their bytes are equal,
/// the size is what a growing file moves first,
/// and the content hash catches an edit in place,
/// which keeps the inode and can put the modification time back.
/// A platform without inodes judges by size and content alone,
/// which is the strongest identity it offers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Judged {
    /// The file system the entry is on.
    #[cfg(unix)]
    device: u64,
    /// The entry's number on that file system.
    #[cfg(unix)]
    inode: u64,
    /// Its size in bytes.
    size: u64,
    /// SHA-256 of its bytes.
    content: [u8; 32],
}

/// What a removal did.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Removal {
    /// This call removed the entry that was judged.
    Retired,
    /// Nothing stood at the path any more.
    Gone,
    /// Something that was not judged stood there,
    /// so it was left where it was.
    Replaced,
    /// The entry was the one judged and stayed because the caller said to keep it.
    Kept,
}

/// What:
/// The two parts of a hidden name a killed run left:
/// the name the entry had in its folder,
/// and the process number of the removal that made the hidden name.
/// Why:
/// The repair step decides a leftover from these two alone,
/// and a name that does not carry both is not one this module made.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Leftover {
    /// The visible name the entry had in its folder.
    pub(crate) stem: String,
    /// The process number of the removal that made the hidden name.
    pub(crate) pid: u32,
}

/// What:
/// The judgement of the entry at `path`,
/// or `None` when nothing stands there.
/// Why:
/// A symbolic link is judged as what it is only by the caller that means to remove a link,
/// which this module does not:
/// every entry it removes is an ordinary file it wrote itself,
/// so anything else is refused with a sentence rather than removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function judge(path: string, mostBytes: number): Judged | undefined
/// ```
pub(crate) fn judge(
    path: &Path,
    most_bytes: u64,
) -> Result<Option<Judged>, String> {
    let metadata: fs::Metadata = match fs::symlink_metadata(path) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!(
                "cannot read {}: {error}",
                shown_in_a_sentence(path)
            ));
        }
    };
    if !metadata.file_type().is_file() {
        return Err(format!(
            "{} is not an ordinary file",
            shown_in_a_sentence(path)
        ));
    }
    if metadata.len() > most_bytes {
        return Err(format!(
            "{} is larger than the {most_bytes} bytes this tool reads of it",
            shown_in_a_sentence(path)
        ));
    }
    let mut file: fs::File = match fs::File::open(path) {
        Ok(opened) => opened,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!(
                "cannot open {}: {error}",
                shown_in_a_sentence(path)
            ));
        }
    };
    // What: the bytes are hashed in one pass through a fixed buffer, and the count is kept.
    // Why: a record is small but a launcher is a whole program, and neither may be held in memory whole twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let hasher = createHash('sha256'); let total = 0; let buffer = Buffer.alloc(65536);
    // ```
    let mut hasher: Sha256 = Sha256::new();
    let mut buffer: Vec<u8> = vec![0; READ_CHUNK_BYTES];
    let mut total: u64 = 0;
    loop {
        let read: usize = match file.read(&mut buffer) {
            Ok(count) => count,
            Err(error) => {
                return Err(format!(
                    "cannot read {}: {error}",
                    shown_in_a_sentence(path)
                ));
            }
        };
        if read == 0 {
            break;
        }
        total = total.saturating_add(read as u64);
        if total > most_bytes {
            return Err(format!(
                "{} grew past the {most_bytes} bytes this tool reads of it while it was read",
                shown_in_a_sentence(path)
            ));
        }
        hasher.update(&buffer[..read]);
    }
    drop(file);
    if total != metadata.len() {
        return Err(format!(
            "{} changed while this tool read it",
            shown_in_a_sentence(path)
        ));
    }
    let mut content: [u8; 32] = [0; 32];
    content.copy_from_slice(hasher.finalize().as_slice());
    return Ok(Some(Judged {
        #[cfg(unix)]
        device: device_of(&metadata),
        #[cfg(unix)]
        inode: inode_of(&metadata),
        size: metadata.len(),
        content,
    }));
}

/// The device the entry is on.
#[cfg(unix)]
fn device_of(metadata: &fs::Metadata) -> u64 {
    /// Imports `MetadataExt` from `std::os::unix::fs`,
    /// which carries the device and inode of an entry.
    use std::os::unix::fs::MetadataExt;
    return metadata.dev();
}

/// The entry's number on its file system.
#[cfg(unix)]
fn inode_of(metadata: &fs::Metadata) -> u64 {
    /// Imports `MetadataExt` from `std::os::unix::fs`,
    /// which carries the device and inode of an entry.
    use std::os::unix::fs::MetadataExt;
    return metadata.ino();
}

/// What:
/// The hidden name one attempt gives the entry at `path`.
/// Why:
/// The name carries this process's number,
/// so the repair step of another run can tell a name whose removal is happening from one a kill left,
/// and the attempt number,
/// so a name already taken is passed over rather than written into.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hiddenName(path: string, attempt: number): string
/// ```
pub(crate) fn hidden_name(
    path: &Path,
    attempt: usize,
) -> PathBuf {
    let mut name: OsString = OsString::from(".");
    name.push(file_name_os(path));
    name.push(format!(".{}.{attempt}{HIDDEN_SUFFIX}", std::process::id()));
    return path.with_file_name(name);
}

/// What:
/// The two parts of `name` when it is a hidden name this module made,
/// or `None` for every other name.
/// Why:
/// A repair step that guessed at names could take a person's own file for a leftover;
/// this is the one shape the two sides share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftoverOfAKilledRun(name: string): { stem: string; pid: number } | undefined
/// ```
pub(crate) fn leftover_of_a_killed_run(name: &str) -> Option<Leftover> {
    let body: &str = name.strip_prefix('.')?;
    let without_suffix: &str = body.strip_suffix(HIDDEN_SUFFIX)?;
    let (rest, attempt_text) = without_suffix.rsplit_once('.')?;
    if attempt_text.is_empty() || !all_ascii_digits(attempt_text) {
        return None;
    }
    let (stem, pid_text) = rest.rsplit_once('.')?;
    if stem.is_empty() || pid_text.is_empty() || !all_ascii_digits(pid_text) {
        return None;
    }
    let pid: u32 = pid_text.parse::<u32>().ok()?;
    return Some(Leftover {
        stem: stem.to_string(),
        pid,
    });
}

/// What:
/// Whether the process that made a hidden name is gone,
/// among the platforms that can answer.
/// Why:
/// A hidden name whose removal is still happening belongs to that removal,
/// and unlinking it would take the second name of a file another run is deciding about.
/// `/proc` answers this on Linux;
/// where it is absent or unreadable the answer is "not gone",
/// so nothing is touched on a guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theProcessThatMadeItIsGone(pid: number): boolean
/// ```
#[cfg(target_os = "linux")]
pub(crate) fn the_process_that_made_it_is_gone(pid: u32) -> bool {
    if pid == std::process::id() || !Path::new("/proc/self").exists() {
        return false;
    }
    return !Path::new("/proc").join(pid.to_string()).exists();
}

/// Whether the process that made a hidden name is gone;
/// no platform but Linux can answer,
/// so the answer is no.
#[cfg(not(target_os = "linux"))]
pub(crate) fn the_process_that_made_it_is_gone(_pid: u32) -> bool {
    return false;
}

/// What:
/// Unlinks `path` and says nothing,
/// because it is a name this call made and a failure changes nothing for the caller.
/// Why:
/// Every second name is dropped on the way out of a removal,
/// including the way out of a failure,
/// and none of those answers is a fact a person can act on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeAName(path: string): void
/// ```
pub(crate) fn remove_a_name(path: &Path) {
    let _ = fs::remove_file(path);
}

/// What:
/// The removal of the entry at `path` while it still is the entry `judged`,
/// with `may_remove` asked from the record the caller re-reads at that instant.
/// Why:
/// The caller's question is asked after the entry is held,
/// so the answer decides the entry in hand and not a path another program may have taken.
/// `may_remove` answers a failure as a failure:
/// a record that cannot be read at that instant proves nothing,
/// and nothing is removed on a guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function removeIfStillTheJudgedEntry(path, judged, mostBytes, mayRemove): Removal
/// ```
pub(crate) fn remove_if_still_the_judged_entry(
    path: &Path,
    judged: &Judged,
    most_bytes: u64,
    may_remove: &mut dyn FnMut() -> Result<bool, String>,
) -> Result<Removal, String> {
    // What: the first free hidden name, made with one hard link that writes over nothing.
    // Why: `EEXIST` is another removal's name or a person's file, and both are stepped over;
    //  `ENOENT` is an entry that is already gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let hidden: string | undefined; for (let attempt = 1; attempt <= 64; attempt++) { ... }
    // ```
    let mut attempt: usize = 1;
    let hidden: PathBuf = loop {
        if attempt > HIDDEN_NAME_ATTEMPTS {
            return Err(format!(
                "cannot find a free hidden name beside {}: {} names are taken",
                shown_in_a_sentence(path),
                HIDDEN_NAME_ATTEMPTS
            ));
        }
        let candidate: PathBuf = hidden_name(path, attempt);
        match fs::hard_link(path, &candidate) {
            Ok(()) => break candidate,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                attempt = attempt.saturating_add(1);
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Removal::Gone),
            Err(error) => {
                return Err(format!(
                    "cannot hold {} under a second name: {error}",
                    shown_in_a_sentence(path)
                ));
            }
        }
    };
    // What: the entry the hidden name holds, judged, and compared with the caller's.
    // Why: step 2 takes whatever stands at the visible path, so this is what says whether it is the
    //  entry the caller meant; a different one is unlinked from the hidden name and left at its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = judge(hidden, mostBytes); if (held === undefined || !equal(held, judged)) { removeAName(hidden); return 'replaced'; }
    // ```
    match judge(&hidden, most_bytes) {
        Ok(Some(held)) if held == *judged => {}
        Ok(_) => {
            remove_a_name(&hidden);
            return Ok(Removal::Replaced);
        }
        Err(why) => {
            remove_a_name(&hidden);
            return Err(why);
        }
    }
    match may_remove() {
        Ok(true) => {}
        Ok(false) => {
            remove_a_name(&hidden);
            return Ok(Removal::Kept);
        }
        Err(why) => {
            remove_a_name(&hidden);
            return Err(why);
        }
    }
    match judge(path, most_bytes) {
        Ok(Some(standing)) if standing == *judged => {}
        Ok(_) => {
            remove_a_name(&hidden);
            return Ok(Removal::Replaced);
        }
        Err(why) => {
            remove_a_name(&hidden);
            return Err(why);
        }
    }
    match fs::remove_file(path) {
        Ok(()) => {
            remove_a_name(&hidden);
            return Ok(Removal::Retired);
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            remove_a_name(&hidden);
            return Ok(Removal::Gone);
        }
        Err(error) => {
            remove_a_name(&hidden);
            return Err(format!(
                "cannot remove {}: {error}",
                shown_in_a_sentence(path)
            ));
        }
    }
}

/// What:
/// Unlinks the hidden name `path` while it still holds `judged`,
/// which is what the repair step answers for a leftover of a killed run.
/// Why:
/// A leftover is a name nothing else can name,
/// and a judgement immediately before the unlink is the narrowest proof this program can have;
/// a name that changed in between is left where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function removeTheLeftover(path: string, judged: Judged): void  // throws
/// ```
pub(crate) fn remove_the_leftover(
    path: &Path,
    judged: &Judged,
) -> Result<(), String> {
    match judge(path, judged.size) {
        Ok(Some(standing)) if standing == *judged => {
            return match fs::remove_file(path) {
                Ok(()) => Ok(()),
                Err(error) => Err(format!(
                    "cannot remove {}: {error}",
                    shown_in_a_sentence(path)
                )),
            };
        }
        Ok(_) => {
            return Err(format!(
                "{} is not the entry this run judged any more",
                shown_in_a_sentence(path)
            ));
        }
        Err(why) => return Err(why),
    }
}
