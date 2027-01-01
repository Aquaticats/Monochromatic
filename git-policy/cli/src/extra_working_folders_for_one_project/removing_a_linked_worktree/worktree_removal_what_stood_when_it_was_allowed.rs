//! What:
//!     the list of what stood in a worktree's folder when its removal was allowed,
//!     and the question whether anything there now is newer.
//! Why:
//!     A deletion that a kill cut short can be finished hours later,
//!     when the folder looks like any other,
//!     so it may take only what stood there then.
//!     The change time of an entry answers that,
//!     because no program can set it back.
//!     The deletion changes some change times itself:
//!     a folder's when an entry leaves it or it gets its write bit,
//!     and a file's when another name of the same file is deleted.
//!     The list names those,
//!     so a second try does not take its own traces for someone's work.
//!     The kernel writes a change time in steps of some milliseconds,
//!     so two files can carry the same one although one came after the list:
//!     the list names every file of the newest instant it saw,
//!     and an entry of that instant it does not name is newer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! keepWhatStands(record, folder); // before the first deletion
//! const newer = whatIsNewer(record, folder); // the first entry that did not stand then, or undefined
//! ```

/// Import the writers of a private folder and a private file.
/// What:
///     `create_private_directory_all` makes a folder only this account may read;
/// `replace_private_file_unsynced` puts a whole file at a name without flushing it.
/// Why:
///     A list lost with the power only makes a later finish keep the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createPrivateDirectoryAll, replacePrivateFileUnsynced } from './privateStorage';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file_unsynced;
/// Import the reader that opens only a plain file.
/// What:
///     `read_plain_file` reads at most a stated number of bytes,
/// follows no link and never waits on a pipe.
/// Why:
///     A list is read with a bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readPlainFile } from './plainFile';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file;
/// Import the two keyed collections.
/// What:
///     `BTreeMap` is a `Map` and `BTreeSet` a `Set` that keep their keys in order.
/// Why:
///     Each entry is looked up by its device and inode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Map and Set
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import the extension that gives a path's metadata its Unix fields.
/// What:
///     `MetadataExt` adds `dev()`,
/// `ino()`,
/// `nlink()`,
/// `ctime()` and their like.
/// Why:
///     They are the facts compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: await fs.lstat(path)
/// ```
use std::os::unix::fs::MetadataExt;
/// Import the two path types.
/// What:
///     `Path` is a borrowed path and `PathBuf` an owned,
/// growable one (the siblings are `&str` and `String`).
/// Why:
///     Records and folders are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The most a list is read of.
/// A line is under 128 bytes,
/// so this holds half a million folders and shared files;
/// a longer list is not read,
/// and the finish then judges by the record alone,
/// which keeps more.
const LIST_LIMIT: u64 = 64 << 20;

/// The folder,
/// beside the records' folder,
/// that holds one list for each record.
const LIST_FOLDER: &str = "removals-handed-to-git-what-stood";

/// What:
///     what the list says of one file with more than one name:
///     how many names,
///     and when and how large its content was.
///     `u64` and `i64` are the widths the kernel answers in.
/// Why:
///     Deleting one of its names changes its change time and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Shared = { names: bigint; changedContentAt: bigint; nanos: bigint; bytes: bigint };
/// ```
struct Shared {
    /// How many names it had.
    names: u64,
    /// When its content last changed,
    /// whole seconds.
    seconds: i64,
    /// The nanoseconds beside them.
    nanoseconds: i64,
    /// Its size.
    bytes: u64,
}

/// What:
///     the list read back.
///     `(u64, u64)` is a pair:
///     a device and an inode,
///     which together name one entry.
/// Why:
///     Folders are asked whether they stood,
///     shared files whether only a name left them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Stood = { folders: Set<string>; shared: Map<string, Shared>; newest?: [bigint, bigint]; ofTheNewest: Set<string> };
/// ```
struct Stood {
    /// Every folder that stood.
    folders: BTreeSet<(u64, u64)>,
    /// Every file that had more than one name.
    shared: BTreeMap<(u64, u64), Shared>,
    /// The newest change time among all that stood,
    /// as whole seconds and the nanoseconds beside them;
    /// absent where its line is torn.
    newest: Option<(i64, i64)>,
    /// Every file whose change time is that newest one.
    of_the_newest: BTreeSet<(u64, u64)>,
}

/// What:
///     the path of the list that belongs to `record`.
/// Why:
///     The records' folder is listed for records,
///     so the lists stand beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listOf(record: string): string
/// ```
pub(crate) fn list_of(record: &Path) -> PathBuf {
    // What:     `.and_then(Path::parent)` asks for the parent of the parent; `unwrap_or(record)` falls back to the
    //           record itself where there is none.
    // Why:      A record always stands two folders down, so the fallback is never taken.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const beside = dirname(dirname(record));
    // ```
    let beside: &Path = record.parent().and_then(Path::parent).unwrap_or(record);
    return beside
        .join(LIST_FOLDER)
        .join(record.file_name().unwrap_or_default());
}

/// What:
///     every entry below `folder` and the folder itself,
///     each with its facts.
///     `Vec<(PathBuf, std::fs::Metadata)>` pairs a path with what the kernel says of it.
///     A folder that cannot be listed is answered as the failure.
/// Why:
///     Writing the list and asking it read the tree the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entries(folder: string): [string, Stats][] // throws the folder that cannot be listed
/// ```
fn entries(folder: &Path) -> Result<Vec<(PathBuf, std::fs::Metadata)>, PathBuf> {
    // What:     `let Ok(..) = .. else` takes the success value or leaves through the `else` branch.
    // Why:      A folder that cannot be examined cannot be vouched for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const top = lstatOrThrow(folder);
    // ```
    let Ok(top) = std::fs::symlink_metadata(folder) else {
        return Err(folder.to_path_buf());
    };
    let device: u64 = top.dev();
    let mut found: Vec<(PathBuf, std::fs::Metadata)> = vec![(folder.to_path_buf(), top)];
    // The next entry whose children are still to be read; the list itself serves as the work stack.
    let mut next: usize = 0;
    while next < found.len() {
        let (holder, held) = &found[next];
        next += 1;
        // A folder of another device is a mount: nothing below it belongs to the removal, and the deletion refuses it.
        // Another account's folder is left alone here as by the deletion: it is listed itself and not looked into.
        // `unsafe` marks the call into C that answers which account this process acts as.
        if !held.is_dir() || held.dev() != device || held.uid() != unsafe { libc::geteuid() } {
            continue;
        }
        let path: PathBuf = holder.clone();
        let Ok(listing) = std::fs::read_dir(path.as_path()) else {
            return Err(path);
        };
        for entry in listing {
            let Ok(child) = entry else {
                return Err(path);
            };
            // `symlink_metadata` describes a link itself, so no link is followed out of the folder.
            let Ok(description) = std::fs::symlink_metadata(child.path()) else {
                return Err(child.path());
            };
            found.push((child.path(), description));
        }
    }
    return Ok(found);
}

/// What:
///     write the list of what stands in `folder`,
///     unless `record` has one already.
/// Why:
///     It is written before the first deletion.
///     A later try must not write it anew:
///     what came since would be in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepWhatStands(record: string, folder: string): void // throws the operating system's refusal
/// ```
pub(crate) fn keep_what_stands(
    record: &Path,
    folder: &Path,
) -> std::io::Result<()> {
    let list: PathBuf = list_of(record);
    if list.exists() {
        return Ok(());
    }
    // A folder that cannot be listed leaves the list unwritten, and a later finish then judges by the record alone.
    let Ok(found) = entries(folder) else {
        return Ok(());
    };
    // What:     `String::new()` is an empty, growable text.
    // Why:      One line is added for each folder and each shared file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = '';
    // ```
    let mut text: String = String::new();
    // The newest change time that stands there, in the pair's order: seconds first, then nanoseconds.
    let mut newest: (i64, i64) = (i64::MIN, 0);
    for (_path, facts) in &found {
        newest = newest.max((facts.ctime(), facts.ctime_nsec()));
    }
    text.push_str(format!("t {} {}\n", newest.0, newest.1).as_str());
    for (_path, facts) in &found {
        if !facts.is_dir() && (facts.ctime(), facts.ctime_nsec()) == newest {
            text.push_str(format!("n {} {}\n", facts.dev(), facts.ino()).as_str());
        }
        if facts.is_dir() {
            text.push_str(format!("d {} {}\n", facts.dev(), facts.ino()).as_str());
        } else if facts.nlink() > 1 {
            text.push_str(
                format!(
                    "s {} {} {} {} {} {}\n",
                    facts.dev(),
                    facts.ino(),
                    facts.nlink(),
                    facts.mtime(),
                    facts.mtime_nsec(),
                    facts.size()
                )
                .as_str(),
            );
        }
    }
    // What:     `?` returns a failure at once; `.as_bytes()` lends the text as its bytes.
    // Why:      The file is this account's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(dirname(list), { recursive: true, mode: 0o700 }); writeFileSync(list, text);
    // ```
    if let Some(parent) = list.parent() {
        create_private_directory_all(parent)?;
    }
    return replace_private_file_unsynced(list.as_path(), text.as_bytes());
}

/// What:
///     read a list's lines.
///     `Option` is absent where there is no list.
/// Why:
///     A line that is torn is left out,
///     which only makes the finish keep more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function read(list: string): Stood | undefined
/// ```
fn read(list: &Path) -> Option<Stood> {
    // What:     `?` here returns `None` when there is no file; `.ok()` turns success-or-error into that form.
    // Why:      No list is an answer of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readOrUndefined(list);
    // ```
    let held: Vec<u8> = read_plain_file(list, LIST_LIMIT).ok()?;
    let text: std::borrow::Cow<'_, str> = String::from_utf8_lossy(held.as_slice());
    let mut stood: Stood = Stood {
        folders: BTreeSet::new(),
        shared: BTreeMap::new(),
        newest: None,
        of_the_newest: BTreeSet::new(),
    };
    for line in text.lines() {
        // What:     `.split(' ')` walks the words of the line; `Vec<&str>` collects them as borrowed pieces.
        // Why:      The first word says which kind of line it is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const words = line.split(' ');
        // ```
        let words: Vec<&str> = line.split(' ').collect();
        // `match` on the list of words: one shape for each kind of line.
        match words.as_slice() {
            ["t", seconds_word, nanoseconds_word] => {
                if let (Ok(seconds), Ok(nanoseconds)) =
                    (seconds_word.parse::<i64>(), nanoseconds_word.parse::<i64>())
                {
                    stood.newest = Some((seconds, nanoseconds));
                }
            }
            ["n", device_word, inode_word] => {
                if let (Ok(device), Ok(inode)) =
                    (device_word.parse::<u64>(), inode_word.parse::<u64>())
                {
                    stood.of_the_newest.insert((device, inode));
                }
            }
            ["d", device_word, inode_word] => {
                if let (Ok(device), Ok(inode)) =
                    (device_word.parse::<u64>(), inode_word.parse::<u64>())
                {
                    stood.folders.insert((device, inode));
                }
            }
            [
                "s",
                device_word,
                inode_word,
                names_word,
                seconds_word,
                nanoseconds_word,
                bytes_word,
            ] => {
                if let (Ok(device), Ok(inode), Ok(names), Ok(seconds), Ok(nanoseconds), Ok(bytes)) = (
                    device_word.parse::<u64>(),
                    inode_word.parse::<u64>(),
                    names_word.parse::<u64>(),
                    seconds_word.parse::<i64>(),
                    nanoseconds_word.parse::<i64>(),
                    bytes_word.parse::<u64>(),
                ) {
                    stood.shared.insert(
                        (device, inode),
                        Shared {
                            names,
                            seconds,
                            nanoseconds,
                            bytes,
                        },
                    );
                }
            }
            _ => {}
        }
    }
    return Some(stood);
}

/// What:
///     whether a file the list names under more than one name has since only lost names.
///     `Option<&Shared>` is the list's entry,
///     absent for a file it does not name.
/// Why:
///     Deleting one name changes the file's change time,
///     which alone must not stop a second try.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function onlyANameLeft(then: Shared | undefined, facts: Stats): boolean
/// ```
fn only_a_name_left(
    then: Option<&Shared>,
    facts: &std::fs::Metadata,
) -> bool {
    // What:     `let Some(..) = .. else` takes the present value or leaves through the `else` branch.
    // Why:      A file the list does not name has nothing to be compared with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!then) return false;
    // ```
    let Some(listed) = then else {
        return false;
    };
    return facts.nlink() < listed.names
        && facts.mtime() == listed.seconds
        && facts.mtime_nsec() == listed.nanoseconds
        && facts.size() == listed.bytes;
}

/// What:
///     the first entry below `folder` that did not stand there when the removal was allowed,
///     or `None`.
/// Why:
///     Anything newer is somebody's work until something else proves it is not.
///     With a list,
///     the newest change time it saw is the moment to compare with,
///     and a file of that same moment is older only where the list names it.
///     Without one,
///     the record's change time is,
///     which was written before Git ran:
///     a file of that same moment would have gone with Git's own deletion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatIsNewer(record: string, folder: string): string | undefined
/// ```
pub(crate) fn what_is_newer(
    record: &Path,
    folder: &Path,
) -> Option<PathBuf> {
    let list: PathBuf = list_of(record);
    let stood: Option<Stood> = read(list.as_path());
    // What:     `match` picks the moment to compare with: the list's own, or the change time of the record.
    // Why:      A list is written after Git's own deletion, the record before it.
    //           A list whose moment is torn vouches for nothing, so everything counts as newer.
    // Gotcha:   A pair compares by its first part and then its second, which orders two moments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const allowed = stood ? stood.newest : changeTimeOf(record);
    // ```
    let allowed: (i64, i64) = match stood.as_ref() {
        Some(listed) => match listed.newest {
            Some(moment) => moment,
            None => return Some(folder.to_path_buf()),
        },
        None => match std::fs::symlink_metadata(record) {
            Ok(marked) => (marked.ctime(), marked.ctime_nsec()),
            Err(_unread) => return Some(folder.to_path_buf()),
        },
    };
    let found: Vec<(PathBuf, std::fs::Metadata)> = match entries(folder) {
        Ok(found) => found,
        Err(unlisted) => return Some(unlisted),
    };
    for (path, facts) in found {
        let key: (u64, u64) = (facts.dev(), facts.ino());
        let changed: (i64, i64) = (facts.ctime(), facts.ctime_nsec());
        // What:     `match` picks by whether there is a list.
        // Why:      Two files of one instant look alike, and only the list tells which of them stood there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const older = changed < allowed || (changed === allowed && (!stood || stood.ofTheNewest.has(key)));
        // ```
        let older: bool = match stood.as_ref() {
            Some(listed) => {
                changed < allowed || (changed == allowed && listed.of_the_newest.contains(&key))
            }
            None => changed <= allowed,
        };
        // What:     `match (.., ..)` looks at two things at once: is it a folder, and is there a list.
        // Why:      A folder's change time says nothing once a list names it, because the deletion changes it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stoodThen = facts.isDirectory() && stood ? stood.folders.has(key) : older || onlyANameLeft(key);
        // ```
        let stood_then: bool = match (facts.is_dir(), stood.as_ref()) {
            (true, Some(listed)) => listed.folders.contains(&key),
            (false, Some(listed)) => older || only_a_name_left(listed.shared.get(&key), &facts),
            (_, None) => older,
        };
        if !stood_then {
            return Some(path);
        }
    }
    return None;
}

/// Remove the list of a record that is done with;
/// a list that cannot be removed is read by nothing without its record.
pub(crate) fn forget_what_stood(record: &Path) {
    let list: PathBuf = list_of(record);
    let _removed: std::io::Result<()> = std::fs::remove_file(list.as_path());
    let mut told: std::ffi::OsString = list.into_os_string();
    told.push(".told");
    let _unmarked: std::io::Result<()> = std::fs::remove_file(PathBuf::from(told));
}
