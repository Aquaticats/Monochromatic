//! What:
//!  Placing the entries of one clone:
//! one file or link made like its source,
//! one slice of entries as one job of the blocking pool,
//! and every slice of one clone awaited together,
//! each answering the paths it left out.
//! Why:
//!  The clone shares the data instead of copying it where the filesystem allows a clone,
//! sets the mode and the times because Cargo decides freshness from them,
//! and splits the leaves over as many workers as the clone's size pays for.
//! The entries are shared with those jobs and never lent,
//! so a job owns what it reads and the walk is not held open by one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function place(source: string, destination: string, entry: Entry): string | undefined;
//! function placeSlice(entries: Entry[], positions: number[], source: string, destination: string): string[];
//! async function placeSlicesAwaiting(placing: ThePlacing, slices: number[][], places: PlacesOfAClone): Promise<string[][]>;
//! ```

/// Import the refusal a job of the blocking pool answers with.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_job::BlockingJobError;
/// Import the places a clone's steps take,
/// the one-step runner,
/// the entry it places,
/// and the two words a failed step is said in.
use crate::repairing_installed_packages::package_repair_tree_clone_entries_and_places::{
    Entry,
    Kind,
    PlacesOfAClone,
    SlicePlaced,
    run_a_clone_step,
    say_where,
};
/// Import the removal of a CMake cache that names another folder and its answer.
use crate::repairing_installed_packages::package_repair_tree_clone_open_files::{
    hold_open_file_room,
    is_out_of_open_files,
};
use crate::repairing_installed_packages::package_repair_tree_clone_cmake_cache::{
    CacheAnswer,
    remove_a_cmake_cache_that_names_another_folder,
};
/// Import the file times and metadata a placed file keeps.
use std::fs::{
    FileTimes,
    Metadata,
};
/// Import the link a source's link is recreated as.
use std::os::unix::fs::symlink;
/// Import the borrowed and owned filesystem paths a slice places between.
use std::path::{
    Path,
    PathBuf,
};
/// Import the shared entry list the jobs read from.
use std::sync::Arc;

/// What:
///  A copy that did not finish:
///  the operating system's own error,
///  and whether this call made the destination file it left behind.
/// Why:
///   A caller may remove a partial destination only when the copy made it.
///  A create that found a file already at the destination proves the file belongs to another command,
///  and a source that could not be opened proves this call made nothing at all,
///  so the error's kind alone cannot tell a caller whether the file is its own to remove
///  (issue 6426,
///  state F27:
///  another command's destination file was deleted).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CopyFileFailure = { error: Error; madeTheDestination: boolean }
/// ```
#[derive(Debug)]
pub struct CopyFileFailure {
    /// What:
    ///  The operating system's own error,
    ///  so a caller that is not this copy reads the cause from its kind.
    /// Why:
    ///  The repair decides from the error's kind whether an unreadable source is left out,
    ///  and the line a person reads prints the error itself.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error: Error
    /// ```
    pub error: std::io::Error,
    /// What:
    ///  Whether this call created `destination`,
    ///  which makes a partial file it left its own to remove.
    /// Why:
    ///  The clone removes a destination on a copy failure only when this flag says its own copy made it,
    ///  so it never deletes another command's file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// madeTheDestination: boolean
    /// ```
    pub made_the_destination: bool,
}

/// What:
///  The copy of one file a caller hands the tree placing:
///  the source and the destination go in,
///  and the operating system's own error and whether the copy made the destination come back.
/// Why:
///  The program's own exclusive copy is the one that creates the destination exclusively,
///  shares the disk's data where the file system allows a clone,
///  and refuses a source that is no regular file without waiting for a writer;
///  a lifted library may name no function of the program,
///  so the copy travels in as a value the caller gives,
///  the way the exclusive write does (`package_repair_request.rs`).
///  The clone-and-settle path therefore stays the program's,
///  and this library keeps no file-saving glue of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CopyFileExclusively = (source: string, destination: string) => void; // throws CopyFileFailure
/// ```
pub type CopyFileExclusively = fn(&Path, &Path) -> Result<(), CopyFileFailure>;

/// What:
///  Make one file or link in the destination like its source.
/// Why:
///   The clone shares the data;
/// the mode and the times are set after it,
/// because Cargo decides freshness from file times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function place(source: string, destination: string, entry: Entry): void;
/// ```
#[cfg(any(test, feature = "test-only-switches"))]
pub(super) fn place(
    source: &Path,
    destination: &Path,
    entry: &Entry,
    copy: CopyFileExclusively,
) -> Result<Option<PathBuf>, String> {
    let (skipped, _bytes): (Option<PathBuf>, u64) =
        place_with_bytes(source, destination, entry, copy)?;
    return Ok(skipped);
}

/// What:
///  Make one file or link in the destination like its source and say the bytes a regular file copied.
/// Why:
///   The count of bytes cloned is dropped nowhere:
///  the filling's record names it.
fn place_with_bytes(
    source: &Path,
    destination: &Path,
    entry: &Entry,
    copy: CopyFileExclusively,
) -> Result<(Option<PathBuf>, u64), String> {
    let from: PathBuf = source.join(&entry.relative);
    let to: PathBuf = destination.join(&entry.relative);
    if entry.kind == Kind::Link {
        let target: PathBuf = say_where(
            std::fs::read_link(&from),
            from.as_path(),
            "cannot be read as a link",
        )?;
        say_where(symlink(&target, &to), to.as_path(), "cannot be made")?;
        return Ok((None, 0));
    }
    let before: Metadata = say_where(std::fs::metadata(&from), from.as_path(), "cannot be read")?;
    if let Err(failure) = copy(&from, &to) {
        // A file without read permission cannot be cloned or copied by anyone but its owner's chmod, which the source is never given:
        //  the file stays out of the destination (a missing file only makes Cargo rebuild what needs it) and is named.
        let _check_room = hold_open_file_room(1);
        if matches!(std::fs::File::open(&from), Err(ref denied) if denied.kind() == std::io::ErrorKind::PermissionDenied)
        {
            // The partial file is removed only when this clone made it.
            // Why:
            //  A create that found something already at the destination belongs to another command,
            //  and a source this clone could not read proves it made nothing at all,
            //  so a file of another command's is never removed
            //  (issue 6426, state F27: another command's destination file was deleted).
            //  The answer says whether the copy made the destination, which the error's kind cannot:
            //  a source that cannot be read fails with `PermissionDenied` before any create is tried.
            if failure.made_the_destination {
                let _removed = std::fs::remove_file(&to);
            }
            return Ok((Some(entry.relative.clone()), 0));
        }
        return Err(format!(
            "{} cannot be cloned ({})",
            from.display(),
            failure.error
        ));
    }
    // What: a CMake cache that names another folder is removed from the copy before the copy is published.
    // Why:  the clone passes every file, so checking the name here costs no extra walk; a cache naming its own folder,
    //  a file that is no cache, and one that cannot be read or removed stay, with a warning in the job's log.
    // In TS: `if (removeACmakeCacheThatNamesAnotherFolder(to) === 'removed') return undefined;`
    let cache_answer: CacheAnswer = remove_a_cmake_cache_that_names_another_folder(to.as_path());
    if cache_answer == CacheAnswer::Removed {
        return Ok((None, before.len()));
    }
    say_where(
        std::fs::set_permissions(&to, before.permissions()),
        to.as_path(),
        "cannot take its mode",
    )?;
    let times: FileTimes = FileTimes::new()
        .set_accessed(before.accessed().unwrap_or(std::time::UNIX_EPOCH))
        .set_modified(before.modified().unwrap_or(std::time::UNIX_EPOCH));
    let _times_room = hold_open_file_room(1);
    match std::fs::File::open(&to) {
        Ok(made) => say_where(made.set_times(times), to.as_path(), "cannot take its times")?,
        // The copy already gave the destination the source's times, so a process out of open files loses nothing here.
        Err(refused) if is_out_of_open_files(&refused) => {}
        Err(refused) => return Err(format!("{} cannot be opened ({refused})", to.display())),
    }
    return Ok((None, before.len()));
}

/// What:
///  Place every entry of one slice,
/// and return the paths the slice left out.
/// Why:
///   One worker takes a slice;
/// the first entry that cannot be placed ends the slice with its message.
/// The slice is a list of positions in `entries`,
/// so a job of the blocking pool owns nothing of the walk but the numbers,
///  and the entries stay shared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placeSlice(entries: Entry[], positions: number[], source: string, destination: string): string[] { return positions.flatMap((at) => place(source, destination, entries[at]) ?? []); }
/// ```
pub(super) fn place_slice(
    entries: &[Entry],
    positions: &[usize],
    source: &Path,
    destination: &Path,
    copy: CopyFileExclusively,
) -> Result<SlicePlaced, String> {
    let mut skipped: Vec<PathBuf> = Vec::new();
    let mut bytes: u64 = 0;
    for at in positions {
        let Some(entry) = entries.get(*at) else {
            continue;
        };
        let (left, placed_bytes): (Option<PathBuf>, u64) =
            place_with_bytes(source, destination, entry, copy)?;
        if let Some(path) = left {
            skipped.push(path);
        }
        bytes += placed_bytes;
    }
    return Ok(SlicePlaced {
        skipped,
        bytes,
    });
}

/// What:
///  One slice of leaves as the state of one job:
/// the entries,
/// the positions of this slice,
/// and the two directories.
/// Why:
///   A job of the pool is a function and the state it reads
/// (`blocking_jobs_within_the_budget.rs`),
/// so the slice travels as values the job owns and may be taken again where no thread can start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ASliceToPlace = [Entry[], number[], string, string, CopyFileExclusively];
/// ```
pub(super) type ASliceToPlace = (
    Arc<[Entry]>,
    Vec<usize>,
    PathBuf,
    PathBuf,
    CopyFileExclusively,
);

/// What the job of one slice reads,
/// placed as `place_slice` places it.
/// Why:
///   The budget runner takes a function and its state,
/// never a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const placeASliceOf = ([entries, positions, source, destination]) => placeSlice(entries, positions, source, destination);
/// ```
pub(super) fn place_a_slice_of(
    (entries, positions, source, destination, copy): ASliceToPlace
) -> Result<SlicePlaced, String> {
    return place_slice(
        entries.as_ref(),
        positions.as_slice(),
        source.as_path(),
        destination.as_path(),
        copy,
    );
}

/// What:
///  The leaves of a clone,
/// shared with the jobs that place them,
/// and the two directories they go between.
/// Why:
///   A job of the blocking pool must own what it reads,
/// so the entries a walk made are shared instead of lent,
/// and each job takes its own slice of them as one more share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ThePlacing = { entries: Entry[]; source: string; destination: string; copy: CopyFileExclusively };
/// ```
pub(super) struct ThePlacing {
    /// Every entry of the source,
    /// in path order.
    pub(super) entries: Arc<[Entry]>,
    /// The directory the entries come from.
    pub(super) source: PathBuf,
    /// The directory they are made in.
    pub(super) destination: PathBuf,
    /// The copy of one file the caller handed this clone.
    pub(super) copy: CopyFileExclusively,
}

/// No answer yet:
/// the value a slot of the report holds until its slice ends.
/// Why:
///   A `Vec` of these is made without a closure,
/// as the concurrent runner's own is
/// (`package_repair_cargo_concurrent.rs`,
/// `empty_answer`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const emptyAnswer = () => undefined;
/// ```
pub(super) fn empty_answer() -> Option<Result<SlicePlaced, String>> {
    return None;
}

/// What:
///  Place each slice of leaf entries as one job of the blocking pool,
/// awaited on this task,
///  and give one answer per slice in slice order.
/// Why:
///   The entries,
/// the source and the destination are shared with the jobs,
/// which own what they read,
/// and the process's one bound on blocking jobs covers every slice.
/// The slices are started as tasks and collected in slice order:
/// the ordered runners take their consumer as a borrow that is not `Send`
/// (`parallel_runner_on_the_runtime_awaiting.rs`),
/// so neither runner can be awaited inside a task of another run,
/// and this clone is one item of the Cargo repair's run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answers = await Promise.all(slices.map((slice) => runBlockingJobWithinTheBudget(() => placeSlice(entries, slice, source, destination))));
/// ```
pub(super) async fn place_slices_awaiting(
    placing: ThePlacing,
    slices: Vec<Vec<usize>>,
    places: PlacesOfAClone,
) -> Vec<Result<SlicePlaced, String>> {
    let count: usize = slices.len();
    let entries: Arc<[Entry]> = placing.entries;
    let mut started: tokio::task::JoinSet<(usize, Result<SlicePlaced, String>)> =
        tokio::task::JoinSet::new();
    for (index, positions) in slices.into_iter().enumerate() {
        let theirs: Arc<[Entry]> = Arc::clone(&entries);
        let (source, destination): (PathBuf, PathBuf) =
            (placing.source.clone(), placing.destination.clone());
        let copy: CopyFileExclusively = placing.copy;
        started.spawn(async move {
            let placed = run_a_clone_step(
                places,
                (theirs, positions, source, destination, copy),
                place_a_slice_of,
            )
            .await;
            let answer: Result<SlicePlaced, String> = match placed {
                Ok(outcome) => outcome,
                // The entries of a slice that did not run are not in the destination, and the words say only that.
                Err(BlockingJobError::Panicked) => {
                    Err(String::from("a clone worker stopped unexpectedly"))
                }
                Err(refused) => Err(format!("a clone worker did not run ({refused})")),
            };
            return (index, answer);
        });
    }
    let mut answers: Vec<Option<Result<SlicePlaced, String>>> =
        std::iter::repeat_with(empty_answer).take(count).collect();
    while let Some(joined) = started.join_next().await {
        match joined {
            Ok((index, answer)) => answers[index] = Some(answer),
            // A task that panicked outside the guarded job placed nothing and must be read as such below.
            Err(_panicked) => {}
        }
    }
    let mut outcomes: Vec<Result<SlicePlaced, String>> = Vec::new();
    for (index, answer) in answers.into_iter().enumerate() {
        outcomes.push(match answer {
            Some(given) => given,
            None => Err(format!("a clone worker gave no answer (slice {index})")),
        });
    }
    return outcomes;
}

/// What:
///  Place one regular file of a clone for a control of the program:
///  the source folder and destination folder the clone uses,
///  the entry's path below them,
///  and the copy the caller hands the clone.
/// Why:
///   The program's own control of the copy's cleanup needs the one file-placing step with another command's file already at the destination,
///  which a whole clone refuses because it makes its own destination.
///  This seam exists only in a build made for tests,
///  so no release publishes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placeOneFileForAControl(source: string, destination: string, relative: string, copy: CopyFileExclusively): string | undefined;
/// ```
#[cfg(any(test, feature = "test-only-switches"))]
pub fn place_one_file_for_a_control(
    source: &Path,
    destination: &Path,
    relative: &Path,
    copy: CopyFileExclusively,
) -> Result<Option<PathBuf>, String> {
    // What: the one file entry names the path below the two folders and the kind the seam places.
    // Why:  the control's subject is one regular file whose destination another command holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entry = { relative, kind: 'file' };
    // ```
    let entry: Entry = Entry {
        relative: relative.to_path_buf(),
        kind: Kind::File,
    };
    // What: `place` is the clone's own single-file step, which this seam lends to the program's tests.
    // Why:  the control must drive the exact cleanup branch a copy failure reaches.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return place(source, destination, entry, copy);
    // ```
    return place(source, destination, &entry, copy);
}

/// The copy controls stay out of the release executable.
#[cfg(test)]
#[path = "package_repair_tree_clone_placing_tests.rs"]
mod tests;
