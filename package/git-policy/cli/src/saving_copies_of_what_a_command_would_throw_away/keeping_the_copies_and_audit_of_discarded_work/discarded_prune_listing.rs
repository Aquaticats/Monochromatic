//! What:
//!  Reading the folder of saved copies:
//! the directories named like the wrapper's own,
//! oldest first,
//! each with the size and identity the removal later meets,
//! and everything that could not be read,
//! said rather than skipped.
//! Why:
//!  A pass judges the folder from this listing and removes only what it saw,
//! so the listing is also where a directory that is gone,
//! replaced or unreadable is turned into a problem instead of a removal.
//! The folder is opened once without following a link,
//! and every directory is opened through that descriptor,
//! so the sizes are those of the directories a removal meets by identity
//! (`discarded_store.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { entries, problems, listedFiles } = listStamped(commonDir);
//! ```

/// The listing's shape and what a pass can say went wrong.
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discarded_prune_problems::{
    Listing,
    Problem,
    ProblemKind,
};
/// A directory's name as a time,
/// and the reading of that name.
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discarded_prune_stamps::{
    Stamped,
    parse_stamp,
};
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discarded_store::{
    OpenFailure,
    Store,
};
/// The opened folder,
/// the plain values of one directory and what a walk left.
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discarded_store_records::{
    Identity,
    Interrupted,
    Tally,
};
/// `OsStr` is a borrowed file name in the system's own bytes.
use std::ffi::OsStr;
/// `Path`/`PathBuf` are borrowed/owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  Every directory of the folder at `relative` below a Git directory,
/// oldest first,
/// with its size and what it was when
///  listed,
/// and what could not be read.
/// Why:
///   The folder is opened without following a link and each directory is opened through it,
/// so the sizes are those of the
///  directories that a later removal will meet by identity.
/// A directory that cannot be read has no size to judge by,
/// so it
///  is left out of the entries and named in the problems;
/// a folder that is absent is simply empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { entries, problems } = await listStampedBelow(commonDir, SAVED_DIRECTORY);
/// ```
pub(crate) fn list_stamped_below(
    common_dir: &Path,
    relative: &str,
) -> Listing {
    return match Store::open(common_dir, relative) {
        Ok(Some(store)) => list_in(&store, common_dir.join(relative).as_path()),
        Ok(None) => Listing::default(),
        Err(failure) => Listing {
            problems: vec![unusable(common_dir.join(relative).as_path(), &failure)],
            ..Listing::default()
        },
    };
}

/// The problem that says why the folder cannot be used.
pub(crate) fn unusable(
    saved_root: &Path,
    failure: &OpenFailure,
) -> Problem {
    let detail: String = match failure {
        OpenFailure::Link => String::from(
            "a symbolic link, or something that is not a directory, stands at it or at its parent `monochromatic-git-policy-cli`, and a removal never follows one",
        ),
        OpenFailure::Refused(error) => format!("it cannot be opened: {error}"),
    };
    return Problem {
        path: saved_root.to_path_buf(),
        kind: ProblemKind::StoreUnusable,
        detail,
    };
}

/// The text of an input or output error,
/// for the places that carry an error as words.
fn io_text<T>(result: std::io::Result<T>) -> Result<T, String> {
    return match result {
        Ok(value) => Ok(value),
        Err(error) => Err(error.to_string()),
    };
}

/// Order two listed directories by the time in their names,
/// a tie broken by name.
/// `sort_by` takes this function by path.
fn compare_by_time_then_name(
    left: &Stamped,
    right: &Stamped,
) -> std::cmp::Ordering {
    return left
        .millis
        .cmp(&right.millis)
        .then(left.name.cmp(&right.name));
}

/// What:
///  Something told for each directory the listing stands between its two looks at:
/// the identity its name answers with,
/// and the identity of the directory that name opens.
///  A `trait` is a named set of methods that different types can each supply,
/// like a TypeScript `interface`.
/// Why:
///   The controls change a directory in that moment,
/// so that the meeting a pass has with a sibling pass emptying that directory is certain rather than raced,
/// and the shipped listing changes nothing;
/// a value stands where a callback stood,
/// and a closure of the right shape is one too,
/// so a control passes one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface BeforeTheSecondLook { before(directory: string): void; }
/// ```
pub(crate) trait BeforeTheSecondLook {
    /// Called with the path of the directory whose identity is taken a second time.
    fn before(
        &mut self,
        directory: &Path,
    );
}

/// Every function-like value with the right shape is such a step:
/// `before` just calls it.
impl<Step: FnMut(&Path)> BeforeTheSecondLook for Step {
    fn before(
        &mut self,
        directory: &Path,
    ) {
        self(directory);
    }
}

/// The step of the shipped listing,
/// which does nothing.
struct NothingBeforeTheSecondLook;

impl BeforeTheSecondLook for NothingBeforeTheSecondLook {
    fn before(
        &mut self,
        _directory: &Path,
    ) {
    }
}

/// The listing of an opened folder,
/// with a step run for each directory between the two looks taken at it;
/// `saved_root` is the path the problems and the removal records show.
pub(crate) fn list_in_with(
    store: &Store,
    saved_root: &Path,
    before: &mut dyn BeforeTheSecondLook,
) -> Listing {
    let mut listing: Listing = Listing::default();
    let names = match store.names() {
        Ok(found) => found,
        Err(error) => {
            listing.problems.push(Problem {
                path: saved_root.to_path_buf(),
                kind: ProblemKind::StoreUnusable,
                detail: format!("it cannot be read: {error}"),
            });
            return listing;
        }
    };
    for name in names {
        let text: String = name.to_string_lossy().into_owned();
        let Some(millis) = parse_stamp(text.as_str()) else {
            continue;
        };
        let path: PathBuf = saved_root.join(text.as_str());
        match survey_entry(store, name.as_os_str(), path.as_path(), before) {
            Ok(None) => {}
            Ok(Some((identity, tally))) => {
                listing.files += tally.names.len();
                listing.entries.push(Stamped {
                    name: text.clone(),
                    millis,
                    bytes: tally.bytes,
                    identity,
                });
                listing
                    .listed_files
                    .insert(text, tally.names.into_iter().collect());
            }
            Err(detail) => listing.problems.push(Problem {
                path,
                kind: ProblemKind::EntryUnreadable,
                detail,
            }),
        }
    }
    listing.entries.sort_by(compare_by_time_then_name);
    return listing;
}

/// The listing of an opened folder;
/// `saved_root` is the path the problems and the removal records show.
pub(crate) fn list_in(
    store: &Store,
    saved_root: &Path,
) -> Listing {
    return list_in_with(store, saved_root, &mut NothingBeforeTheSecondLook);
}

/// The identity and contents of the directory `name`,
/// nothing when `name` is not a directory (a link or a file),
/// or the
/// reason it cannot be read.
/// `before` runs once the identity of the name is taken and before the directory is opened,
/// so a control can change the directory in the moment the second look has not been taken yet.
fn survey_entry(
    store: &Store,
    name: &OsStr,
    path: &Path,
    before: &mut dyn BeforeTheSecondLook,
) -> Result<Option<(Identity, Tally)>, String> {
    let Some(seen) = io_text(store.directory_identity(name))? else {
        return Ok(None);
    };
    before.before(path);
    let Some(directory) = io_text(store.open_directory(name))? else {
        return Ok(None);
    };
    let opened: Identity = io_text(directory.identity())?;
    // The name must still stand for the directory the first look saw,
    // and the device and the inode number alone say so, never the change time:
    // a sibling pass emptying the directory moves that time,
    // and a file landing inside the tick the first look's stamp came from leaves it where it was,
    // so the change time says nothing about whether the name still stands for the same directory.
    // `discarded_store.rs` states this comparison in its own words,
    // `discarded_prune_removal.rs` compares these same two fields before it empties the directory,
    // and `SPEC.md`'s "The folder of saved copies" states both.
    // What these two fields cannot catch is a file system that hands an inode number out again:
    // a directory removed and made again at this name,
    // on this device,
    // with the number the file system gave the one that went,
    // is taken for the directory the name answered with;
    // the change time cannot narrow that either,
    // because a sibling pass's removals move it too.
    if opened.device != seen.device || opened.inode != seen.inode {
        return Err(String::from("it was replaced while it was being read"));
    }
    return match directory.survey() {
        Ok(tally) => Ok(Some((opened, tally))),
        // Removed by another pass while it was read: nothing to count.
        Err(Interrupted {
            error,
            ..
        }) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(Interrupted {
            error,
            ..
        }) => Err(error.to_string()),
    };
}
