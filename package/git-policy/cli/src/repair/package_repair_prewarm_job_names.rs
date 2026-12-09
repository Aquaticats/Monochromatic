//! What:
//!  The names one filling of a workspace works in,
//!  and the proof they are this job's:
//!  the staging name beside the build directory it fills,
//!  the target directory the clean deletes from,
//!  the marker that claims both,
//!  and the code that takes the three names,
//!  writes the marker,
//!  and gives them back.
//! Why:
//!  `package_repair_prewarm_job.rs` would otherwise pass the file-size limit,
//!  and this job removes only directories it can prove it made,
//!  so the names and the marker that proves them belong together in a file of their own,
//!  which the filling and the add's own move of the state both read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const stagingOf = (destination: string) => `${destination}${STAGING_SUFFIX}`;
//! ```

/// Import the entry one workspace's filling is asked for,
/// which the library the split gives the repair owns.
use crate::repair::package_repair_prewarm_entry::PrewarmEntry;
/// Import the owned file-name buffer a suffixed name is built in.
use std::ffi::OsString;
/// Import native paths.
use std::path::{
    Path,
    PathBuf,
};
/// Tag used for diagnostics from this module.
pub(super) const TAG: &str = "packageRepairPrewarmJob";

// What a control writes at the marker's name between this run's look at it and this run's own claim of it,
// taken out when it runs so it runs once, and absent in a release build.
#[cfg(test)]
thread_local! {
    /// The writer a control stands in the window between the look at the marker's name and the claim of it.
    pub(crate) static WHEN_THE_MARKER_IS_CLAIMED: std::cell::RefCell<Option<Box<dyn FnOnce() -> std::io::Result<()>>>> = const { std::cell::RefCell::new(None) };
}

/// The suffix the service clones into beside a workspace's build directory,
/// which the add's own move of the copied state uses too.
pub const STAGING_SUFFIX: &str = ".monochromatic-prewarm";

/// What:
///  The environment variable that points a `cargo clean` at a build directory other than the one the workspace's
///  configuration resolves.
/// Why:
///  The filling deletes only from directories of its own,
///  and a literal path given this way is used verbatim `doc/decision/cargo-build-dir-host-cache.md` records that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_DIRECTORY_VARIABLE = 'CARGO_BUILD_BUILD_DIR';
/// ```
pub const BUILD_DIRECTORY_VARIABLE: &str = "CARGO_BUILD_BUILD_DIR";

/// What:
///  The environment variable that names the target directory a `cargo clean` deletes from,
///  so the filling deletes nothing from the worktree's own.
/// Why:
///  `cargo clean --package` removes final artifacts from the target directory as well as intermediates from the build
///  directory,
///  and the worktree's target directory may hold what a build made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TARGET_DIRECTORY_VARIABLE = 'CARGO_TARGET_DIR';
/// ```
pub const TARGET_DIRECTORY_VARIABLE: &str = "CARGO_TARGET_DIR";

/// What:
///  A name no other run has taken yet:
/// the name this run works from,
/// this process and the moment it asked.
/// Why:
///   Nothing may be removed that this job cannot prove it made,
/// and a name no other run has taken yet is proof enough:
/// the clone refuses a destination that exists,
/// and this run removes only the names it chose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anOwnName = (usual) => `${usual}-${process.pid}-${nanos.toString(16)}`;
/// ```
fn a_name_of_this_runs_own(usual: &Path) -> PathBuf {
    let since_the_epoch: std::time::Duration = std::time::SystemTime::now()
        .duration_since(std::time::SystemTime::UNIX_EPOCH)
        .unwrap_or_default();
    let nanos: u128 = since_the_epoch.as_nanos();
    let mut named: OsString = usual.as_os_str().to_os_string();
    named.push(format!("-{}-{nanos:x}", std::process::id()));
    return PathBuf::from(named);
}

/// What:
///  Read a whole regular file of at most `limit` bytes,
///  never through a final link,
///  and never waiting for a writer when the name holds a named pipe.
///  `Result<Vec<u8>, std::io::Error>` is the bytes or the operating system's own reason,
///  and the sibling a reader might expect is a reason type of the program's own,
///  which a library file may not name.
/// Why:
///   The marker's name is a convention anyone can type,
///   so only the text this job wrote proves anything,
///   and a named pipe at that name would hold a plain read for ever:
///   the open answers at once and the handle's own metadata is what says whether it is a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytes = readRegularFile(marker, MARKER_TEXT.length + 1); // throws the system's own reason
/// ```
fn read_a_regular_file_without_waiting(
    path: &Path,
    limit: u64,
) -> std::io::Result<Vec<u8>> {
    // What: `Read` gives the handle `.read_to_end`, and `OpenOptionsExt` gives it `.custom_flags`.
    // Why:  the no-follow and no-block open flags are Unix open options, and the bytes are read in one pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // import { open, constants } from 'node:fs/promises';
    // ```
    use std::io::Read as _;
    use std::os::unix::fs::OpenOptionsExt as _;
    let mut options: std::fs::OpenOptions = std::fs::OpenOptions::new();
    options.read(true);
    options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    let file: std::fs::File = options.open(path)?;
    let metadata: std::fs::Metadata = file.metadata()?;
    if !metadata.is_file() {
        return Err(std::io::Error::from(std::io::ErrorKind::InvalidData));
    }
    if metadata.len() > limit {
        return Err(std::io::Error::from(std::io::ErrorKind::InvalidData));
    }
    let mut bytes: Vec<u8> = Vec::new();
    let mut bounded: std::io::Take<std::fs::File> = file.take(limit.saturating_add(1));
    bounded.read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(std::io::Error::from(std::io::ErrorKind::InvalidData));
    }
    return Ok(bytes);
}

/// What:
///  Write `bytes` to `path` under a name of this run's own,
///  and publish it there only when nothing holds that name,
///  with the mode only the account that made it may read and write.
/// Why:
///   The marker claims two names,
///   and its text is what proves a directory beside them is this job's,
///   so a reader must find the whole text or no file at all:
///   the bytes are written beside the name and published in one step,
///   and a name another writer took is `AlreadyExists` and leaves their file as it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const staging = `${marker}.staging-${process.pid}-${nanos}`; writeFileSync(staging, MARKER_TEXT, { mode: 0o600 }); renameateNoReplace(staging, marker);
/// ```
fn write_a_private_file_exclusively(
    path: &Path,
    bytes: &[u8],
) -> std::io::Result<()> {
    use std::io::Write as _;
    use std::os::unix::fs::OpenOptionsExt as _;
    let staging: PathBuf = a_name_of_this_runs_own(path);
    let mut options: std::fs::OpenOptions = std::fs::OpenOptions::new();
    options.write(true).create_new(true).mode(0o600);
    let mut staged: std::fs::File = options.open(staging.as_path())?;
    staged.write_all(bytes)?;
    drop(staged);
    // A control's own writer, at the one instruction this run's claim waits for: whatever it writes at the name is
    //  another command's file, and the publish below must leave it whole. Taken out, so it runs once; only a control
    //  build has it.
    #[cfg(test)]
    if let Some(write) = WHEN_THE_MARKER_IS_CLAIMED.with(|slot| return slot.borrow_mut().take()) {
        write()?;
    }
    let published: std::io::Result<()> = publish_a_file_without_replacing(staging.as_path(), path);
    // The staging name is this run's own, so it goes whether the publish took or not.
    let _removed = std::fs::remove_file(staging.as_path());
    return published;
}

/// What:
///  Publish the file at `staging` under `path`,
///  or fail with `AlreadyExists` when something holds that name already,
///  or with the filesystem's own answer.
/// Why:
///   A name another writer took is theirs,
///   and a filesystem that cannot rename without replacing takes the hard link that keeps the same promise,
///   so the caller never reads a replaced file as its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// renameat2(AT_FDCWD, staging, AT_FDCWD, path, RENAME_NOREPLACE)
/// ```
fn publish_a_file_without_replacing(
    staging: &Path,
    path: &Path,
) -> std::io::Result<()> {
    return match rename_only_where_the_name_is_free(staging, path) {
        Ok(()) => Ok(()),
        // A filesystem this kernel cannot ask takes the hard link, which publishes the same bytes under the name
        //  without replacing anything, and the staging name goes after it.
        Err(error) if no_rename_without_replacing(&error) => {
            std::fs::hard_link(staging, path)?;
            Ok(())
        }
        Err(error) => Err(error),
    };
}

/// What:
///  Move `from` to `to` in one step that refuses a name already there
///  (`renameat2(AT_FDCWD, from, AT_FDCWD, to, RENAME_NOREPLACE)`).
/// Why:
///   A rename that replaces would publish this run's bytes over a file somebody else made,
///   and one system call is what makes "only when the name is free" true of this run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// renameat2(AT_FDCWD, from, AT_FDCWD, to, RENAME_NOREPLACE)
/// ```
pub(super) fn rename_only_where_the_name_is_free(
    from: &Path,
    to: &Path,
) -> std::io::Result<()> {
    return rustix::fs::renameat_with(
        rustix::fs::CWD,
        from,
        rustix::fs::CWD,
        to,
        rustix::fs::RenameFlags::NOREPLACE,
    )
    .map_err(std::io::Error::from);
}

/// What:
///  Whether a refused rename says the filesystem knows no rename that never replaces (`EINVAL`,
///  `ENOSYS`,
///  `EOPNOTSUPP`),
///  and not that the name was taken or that the storage failed.
/// Why:
///   Such a filesystem takes the second call a caller keeps for it rather than reporting a repair the wrapper cannot make,
///   and another library file of this folder keeps its own copy of these ten lines for the same reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [EINVAL, ENOSYS, EOPNOTSUPP].includes(error.code)
/// ```
pub(super) fn no_rename_without_replacing(error: &std::io::Error) -> bool {
    if error.kind() == std::io::ErrorKind::Unsupported {
        return true;
    }
    return matches!(
        error.raw_os_error(),
        Some(code) if code == libc::EINVAL || code == libc::ENOSYS || code == libc::EOPNOTSUPP
    );
}

/// What:
///  The staging directory a workspace's build directory is cloned into.
/// Why:
///   It sits beside the destination,
/// so publishing it is one rename on one filesystem,
/// and its name is the destination's,
/// so no workspace can fill another's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stagingOf = (destination) => `${destination}${STAGING_SUFFIX}`;
/// ```
pub fn staging_of(destination: &Path) -> PathBuf {
    let mut named: OsString = destination.as_os_str().to_os_string();
    named.push(STAGING_SUFFIX);
    return PathBuf::from(named);
}

/// What:
///  The target directory the clean is given,
/// so it deletes nothing from the worktree's own.
/// Why:
///  `cargo clean --package` removes a package's final artifacts from the target directory as well as
///  its intermediates from the build directory,
/// and the worktree's target directory may hold what the copy carried and what a build made.
/// Naming a directory of this job's own keeps the filling's deletions inside directories it made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const targetOf = (staging) => `${staging}${TARGET_SUFFIX}`;
/// ```
pub(crate) fn target_of(staging: &Path) -> PathBuf {
    let mut named: OsString = staging.as_os_str().to_os_string();
    named.push(TARGET_SUFFIX);
    return PathBuf::from(named);
}

/// What the target directory of a clean is suffixed with,
/// beside the staging directory.
const TARGET_SUFFIX: &str = ".target";

/// What:
///  The marker that says the staging copy and the clean's target beside it are this job's own.
/// Why:
///   The two names are this job's by convention,
/// and a directory at one of them is this job's only when a filling of it said so:
/// the marker is written before anything is cloned or cleaned,
/// so a filling that was killed leaves the proof its successor needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const markerOf = (staging) => `${staging}${MARKER_SUFFIX}`;
/// ```
pub(crate) fn marker_of(staging: &Path) -> PathBuf {
    let mut named: OsString = staging.as_os_str().to_os_string();
    named.push(MARKER_SUFFIX);
    return PathBuf::from(named);
}

/// What the marker of the staging name is suffixed with,
/// beside the staging directory.
const MARKER_SUFFIX: &str = ".owner";

/// The text a marker carries,
/// so a person who finds one knows which program wrote it and what it claims.
pub(crate) const MARKER_TEXT: &[u8] =
    b"monochromatic-git-policy-cli's Cargo prewarm job wrote this file. \
The directory whose name is this file's name without '.owner' is its staging copy, \
and the '.target' directory beside it is the target its clean deletes from. \
Both are the wrapper's own and are removed or published when the filling ends.\n";

/// What:
///  Whether a marker is this job's:
/// the exact text its own filling wrote,
/// read only from a name that holds a regular file,
/// through an open that cannot wait.
/// Why:
///   The name alone is a convention anyone can type,
/// and only the text this job writes is proof that it made the directories the name is derived from.
/// The marker is published whole by an exclusive write,
/// so a file at that name either holds that text or is somebody else's.
/// A named pipe at that name would hold a plain read for ever,
/// because opening one for reading waits for a writer that may never come,
/// and one foreign object at the name would then stop the service's filling with no end
/// (SPEC.md,
/// "Every wait has a bound").
/// `read_regular_file` opens without waiting and reads only what the descriptor proves is a file,
/// so a pipe,
/// a socket or a link is somebody else's and answers at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const markerClaims = (marker) => readRegularFile(marker, MARKER_TEXT.length + 1)?.equals(MARKER_TEXT) ?? false;
/// ```
pub(super) fn marker_claims(marker: &Path) -> bool {
    let limit: u64 = (MARKER_TEXT.len() as u64).saturating_add(1);
    return matches!(read_a_regular_file_without_waiting(marker, limit), Ok(text) if text == MARKER_TEXT);
}

/// What:
///  The three names one filling of one workspace works in.
/// Why:
///   The staging copy is what the source's build state is cloned into and published from,
/// the target directory is what the clean deletes from,
/// and the marker is the proof a later filling needs before it removes either.
/// A workspace whose usual names another directory holds is filled under names of this run's own,
/// so filling it never means deleting somebody's work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheNames = { staging: string; target: string; marker?: string };
/// ```
pub(super) struct TheNames {
    /// The directory the source's build state is cloned into,
    /// and published from.
    pub(super) staging: PathBuf,
    /// The target directory the clean deletes from.
    pub(super) target: PathBuf,
    /// The marker that says the two names are this job's,
    /// when this run claimed the usual ones.
    pub(super) marker: Option<PathBuf>,
}

/// What:
///  Take the names one workspace is filled under:
/// the usual ones when nothing is there or when this job's own marker claims what is,
/// and names of this run's own when another file or directory holds the usual ones.
/// Why:
///   The usual name is where a killed filling's leftovers sit,
/// and only the marker this job wrote proves they are its own,
/// so nothing at those names is removed without that proof and the filling still happens.
/// Two fillings of one workspace can run at once when a worktree is removed and added again at the
/// same path while its first record is still queued,
/// and then the second one removes the first one's staging copy and the first one reports a failure;
/// the loser touches nothing but directories this job made.
/// Another command can create the marker name between this run's look at it and its own exclusive
/// write of it,
/// and that write then answers that somebody's file is there:
/// this run writes nothing there and stages under names of its own.
///
/// # Errors
///
/// Leftovers this job's marker claims that cannot be removed,
/// and a marker that cannot be written.
pub(super) fn names_for(destination: &Path) -> Result<TheNames, String> {
    let usual: PathBuf = staging_of(destination);
    let usual_target: PathBuf = target_of(usual.as_path());
    let marker: PathBuf = marker_of(usual.as_path());
    if marker_claims(marker.as_path()) {
        // An earlier filling of this same workspace was interrupted, so what it left under these names is this job's.
        remove_if_any(usual.as_path())?;
        remove_if_any(usual_target.as_path())?;
        return Ok(TheNames {
            staging: usual,
            target: usual_target,
            marker: Some(marker),
        });
    }
    if usual.exists() || usual_target.exists() || marker.exists() {
        // Somebody else's file or directory holds one of the names, so this run stages under names of its own.
        return Ok(names_of_this_runs_own(usual.as_path()));
    }
    return match write_marker(marker.as_path())? {
        TheMarkersAnswer::WrittenByThisRun => Ok(TheNames {
            staging: usual,
            target: usual_target,
            marker: Some(marker),
        }),
        // Another command has the name: what is there is not this run's to remove, and this run stages
        //  under names of its own.
        TheMarkersAnswer::WrittenByAnother => Ok(names_of_this_runs_own(usual.as_path())),
    };
}

/// What:
///  The three names a filling of one workspace uses when another file or directory holds the usual
/// ones:
/// a staging name of this run's own,
/// its target beside it,
/// and no marker,
/// because this run wrote none.
/// Why:
///   A run that removes only names it chose itself cannot delete somebody else's work,
/// and a marker this run did not write is never its to remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesOfThisRunsOwn = (usual) => { const staging = anOwnName(usual); return { staging, target: targetOf(staging) }; };
/// ```
fn names_of_this_runs_own(usual: &Path) -> TheNames {
    let own: PathBuf = a_name_of_this_runs_own(usual);
    let own_target: PathBuf = target_of(own.as_path());
    return TheNames {
        staging: own,
        target: own_target,
        marker: None,
    };
}

/// What a run's exclusive write of one marker came to.
/// Why:
///   The marker is removed when the filling ends,
///   and removing the name is this run's only when the write that made it was this run's:
/// a name somebody else took is theirs,
/// whatever it holds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum TheMarkersAnswer {
    /// This run created the marker,
    /// so it is this run's to remove.
    WrittenByThisRun,
    /// Another writer had the name already,
    /// so this run wrote nothing there.
    WrittenByAnother,
}

/// What:
///  Write the marker that claims the two names of one workspace,
/// and say whether it is this run's.
/// Why:
///   An exclusive write makes two fillings of one workspace agree on one marker instead of replacing
/// each other's,
/// and the answer says which of them made it:
/// `AlreadyExists` means another command's file is at that name,
/// which may be a person's own note,
/// so this run neither treats it as its claim nor removes it later.
///
/// # Errors
///
/// A marker that cannot be written,
/// because what the names might hold can then no longer be told from somebody's work.
pub(crate) fn write_marker(marker: &Path) -> Result<TheMarkersAnswer, String> {
    return match write_a_private_file_exclusively(marker, MARKER_TEXT) {
        Ok(()) => Ok(TheMarkersAnswer::WrittenByThisRun),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            Ok(TheMarkersAnswer::WrittenByAnother)
        }
        Err(error) => Err(format!(
            "{} could not be written, so nothing of this workspace was filled ({error})",
            marker.display()
        )),
    };
}

/// What:
///  Give the two names back when the filling of one workspace ends,
/// whatever it came to.
/// Why:
///   The target directory is the clean's and the marker is the claim's,
/// and both are removed here rather than on the failing paths alone,
/// so a successful filling leaves no directory of this job's behind for every build directory it fills.
/// The marker goes after the target,
/// so a filling that is killed in between leaves the proof its successor needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// removeIfAny(target); removeFile(marker, { force: true });
/// ```
pub(super) fn give_back(names: &TheNames) {
    if let Err(reason) = remove_if_any(names.target.as_path()) {
        // The filling itself is done and published, and this directory is this job's own: the next filling of the same
        //  workspace clears it.
        tracing::debug!(
            tag = TAG,
            message =
                format!("{reason}; the filling is done and the directory stays for the next one")
                    .as_str(),
        );
    }
    let Some(marker) = names.marker.as_ref() else {
        return;
    };
    match std::fs::remove_file(marker.as_path()) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => tracing::debug!(
            tag = TAG,
            message = format!(
                "{} could not be removed after the filling ({error})",
                marker.display()
            )
            .as_str(),
        ),
    }
}

/// What:
///  Remove a directory this job made when a step failed or a build got there first.
/// Why:
///   The names belong to this job alone,
/// and the caller removes only the names this run chose or its own marker claims,
/// so what they hold was made by an earlier filling of the same workspace and nothing a person or a
/// build made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// removeIfAny(path); // absent is fine
/// ```
pub(super) fn remove_if_any(path: &Path) -> Result<(), String> {
    return match std::fs::remove_dir_all(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("{} could not be removed ({error})", path.display())),
    };
}

/// What:
///  Remove the staging copy,
///  its target directory and the marker a filling of this workspace left behind
///  when it was killed after it published,
/// and nothing at all when this job's own marker is not there.
/// Why:
///   A publish is one rename that leaves no trace of the filling that made it,
/// so a kill between the publish and the giving back of the names strands an empty directory and its marker for ever:
/// every later filling of that workspace answers `Filled::Kept` at the destination and never looks at the names again.
/// The marker is what proves the names are this job's own,
/// so anything else standing there is somebody's work and stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const giveBackWhatAKilledFillingLeft = (destination) => { const staging = stagingOf(destination); const marker = markerOf(staging); if (!markerClaims(marker)) return; removeIfAny(staging); removeIfAny(targetOf(staging)); removeFileIfPresent(marker); };
/// ```
pub(super) fn give_back_what_a_killed_filling_left(entry: &PrewarmEntry) {
    let staging: PathBuf = match entry.staged_in.as_ref() {
        Some(staged) => staged.clone(),
        None => staging_of(entry.to.as_path()),
    };
    let marker: PathBuf = marker_of(staging.as_path());
    if !marker_claims(marker.as_path()) {
        return;
    }
    let names: TheNames = TheNames {
        staging: staging.clone(),
        target: target_of(staging.as_path()),
        marker: Some(marker),
    };
    if let Err(reason) = remove_if_any(names.staging.as_path()) {
        // Nothing of the worktree depends on this directory; the next filling of the same workspace tries again.
        tracing::debug!(
            tag = TAG,
            message =
                format!("{reason}; a staging copy a killed filling left stays for the next one")
                    .as_str(),
        );
    }
    give_back(&names);
}

/// What:
///  Make the directory the destination and its two staging names live in.
/// Why:
///   The names are taken before the clone,
/// and the marker that claims them sits beside the destination,
/// so that directory must exist before the marker is written.
/// Cargo keys an external build directory by the workspace's path,
/// and the name it keys it by is two levels below the root a person's configuration names
/// (`build-dir = "~/build/{workspace-path-hash}"` resolves to `~/build/8d/0e503e8832e433`),
/// so neither level exists before the first build of a new worktree,
/// and Cargo makes them itself before a build.
/// The clone makes the same directory before it publishes anything,
/// so making it here changes nothing the clone would leave.
///
/// # Errors
///
/// A directory that cannot be made,
/// which fills nothing and says why.
pub(super) fn make_the_destinations_own_directory(entry: &PrewarmEntry) -> Result<(), String> {
    let Some(parent) = entry.to.parent() else {
        return Ok(());
    };
    return match std::fs::create_dir_all(parent) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!(
            "{} could not be made, so nothing of this workspace was filled ({error})",
            parent.display()
        )),
    };
}
