//! What:
//!  The stat data Git would record for the entries whose files moved under the live index,
//!  learned before the landing takes the index lock,
//!  and put into the index the landing installs while it holds the lock.
//! Why:
//!  A commit that copies an index reads and hashes every file whose recorded stat data is stale,
//!  so a landing refreshes it for the commits after it.
//!  Finding the stale entries asks the file system about every tracked file,
//!  and Git then reads the files it finds,
//!  which on a busy disk took 22 seconds of a lock that every other commit of the worktree waits for.
//!  All of that happens on a copy of the index before the lock is taken.
//!  Under the lock the landing only compares records it holds in memory,
//!  with no open,
//!  stat or read of a tracked file.
//!
//!  Another program may change the index or a file in between,
//!  and each case is safe.
//!  A record is put into the locked index only where the entry there is still the entry the refresh began from
//!  (the same path,
//!  object,
//!  mode,
//!  flags and stat data),
//!  so an entry another program wrote keeps what that program wrote.
//!  A file changed after the refresh no longer has the stat data recorded for it,
//!  so Git reads it again;
//!  a file written in the very second the refresh began is left out,
//!  because a later write within that second could leave the same stat data.
//!  An entry that became stale after the refresh stays stale,
//!  which costs a later commit one read and nothing else.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const refreshed = await refreshBeforeTheLock(git, repository, liveIndex, written, seq) // slow, no lock
//! // ... take the lock, build the index ...
//! refreshed.apply(lockedIndex, written) // memory only
//! ```

/// The whole index in memory,
///  one entry of it and the reader that makes it.
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::the_whole_index_in_memory::{
    FullEntry,
    FullIndex,
    parse_full_index,
};
/// The stat fields an entry records.
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::stat_fields_of_an_entry::StatData;
/// The layout of the repository,
///  which says how long an object name is in its index.
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repository_location_without_git::read_layout_in;
/// The length in bytes of an object name of one format.
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::name_length;
/// The refresh Git makes of an index whose stat data is stale,
///  and whether it was made.
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_index_stat_refresh::{
    REFRESH_NAMES_ONE_PATH_IN,
    StatRefresh,
    refresh_named_stat_data,
    refresh_stat_data,
    refresh_stat_data_when_stale,
};
/// The paths the refresh leaves out of its question.
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_index_stat_staleness_staging::WorktreeStaging;
/// A file read whole,
///  refused when it is not a regular file.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::read_regular_file;
/// The request and reply types of one Git run.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// Where the first entry of a path stands.
use crate::the_background_commit_helper::landing_commits::index_reset_selection::first_at;
/// The landing's own copy of an index,
///  removed when it is dropped.
use crate::the_background_commit_helper::landing_commits::service_land_copy::{
    PrivateCopy,
    put_the_live_times_back,
};
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// The most bytes of an index read into memory,
///  as `commit_index_stat_staleness_reading.rs` bounds it.
const INDEX_LIMIT: u64 = 1 << 30;

/// What:
///  One entry whose stat data the refresh changed:
///  what names it,
///  the record it had and the record Git gave it.
/// Why:
///  The record it had is how the locked index shows that nobody rewrote the entry in between.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RefreshedEntry = { path: Bytes; mode: number; id: Bytes; flags: number; extended: number; before: Stat; after: Stat };
/// ```
struct RefreshedEntry {
    /// The entry's path from the top of the worktree,
    ///  as bytes because a path need not be text.
    path: Vec<u8>,
    /// The entry's mode.
    mode: u32,
    /// The entry's object name.
    id: Vec<u8>,
    /// The entry's flags.
    flags: u16,
    /// The entry's extended flags.
    extended: u16,
    /// The stat data the live index recorded.
    before: StatData,
    /// The stat data Git recorded on the copy.
    after: StatData,
}

/// What:
///  Every entry one refresh changed,
///  in the order of the index,
///  and how many entries the index had.
///  `Default` makes an empty one.
/// Why:
///  An empty one is what a landing over a fresh index carries,
///  and it then does nothing under the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StatRefreshedBeforeTheLock = { entries: RefreshedEntry[]; total: number };
/// ```
#[derive(Default)]
pub(crate) struct StatRefreshedBeforeTheLock {
    /// The changed entries.
    entries: Vec<RefreshedEntry>,
    /// How many entries the index had.
    total: usize,
}

impl StatRefreshedBeforeTheLock {
    /// Whether no entry was refreshed.
    pub(crate) fn is_empty(&self) -> bool {
        return self.entries.is_empty();
    }

    /// What:
    ///  Has Git record the stat data of the refreshed paths in a copy the landing could not write itself.
    /// Why:
    ///  Where the in-process update declines,
    /// Git writes the index,
    /// and Git has to be asked again for the entries the refresh before the lock found stale.
    /// It is asked about those paths alone,
    /// so no file of the repository is walked under the lock
    /// (Git refreshes the whole index where more than half of it is stale,
    ///  as it does elsewhere).
    ///  The paths the reset just wrote are left out of the question:
    /// their entries hold the commit's own content.
    ///  A refresh that fails or is interrupted costs the landing its time and never its result:
    /// stat data is a cache,
    /// the copy is installed either way,
    /// and the step is ended at its class's ceiling
    /// (`transaction_git_step_rerun_and_end_rules.rs`).
    ///  The copy is as old as the live index while Git answers,
    /// because a stat check compares the fields it reads only to the second.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await refreshed.refreshWithGit(git, repository, written, copy)
    /// ```
    pub(crate) fn refresh_with_git(
        &self,
        git: &GitContext,
        repository: &Path,
        written: &[Vec<u8>],
        copy: &PrivateCopy,
    ) {
        let mut paths: Vec<Vec<u8>> = Vec::with_capacity(self.entries.len());
        for entry in &self.entries {
            if !written.contains(&entry.path) {
                paths.push(entry.path.clone());
            }
        }
        put_the_live_times_back(copy);
        let untouched: Option<(u64, std::time::SystemTime)> = file_stamp(copy.path());
        let _kept: bool = if paths.len() * REFRESH_NAMES_ONE_PATH_IN <= self.total {
            refresh_named_stat_data(git, repository, copy.path(), paths.as_slice())
        } else {
            refresh_stat_data(git, repository, copy.path())
        };
        if file_stamp(copy.path()) != untouched {
            copy.set_flushed(false);
        }
    }

    /// What:
    ///  Puts each refreshed record into `index` where its entry there is still the one the refresh began from,
    ///  leaving out the paths in `written`,
    ///  which the landing has just written itself.
    /// Why:
    ///  This is the only part of the refresh that runs under the lock,
    ///  and it touches memory alone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for (const r of this.entries) { const e = index.find(r.path); if (e && same(e, r) && !written.includes(r.path)) e.stat = r.after; }
    /// ```
    pub(crate) fn apply(
        &self,
        index: &mut FullIndex,
        written: &[Vec<u8>],
    ) {
        for refreshed in &self.entries {
            if written.contains(&refreshed.path) {
                continue;
            }
            // What: `first_at` is the position of the first entry at or after this path in the sorted entries.
            // Why:  the entry is found without looking at each one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const at = lowerBound(index.entries, refreshed.path);
            // ```
            let at: usize = first_at(index.entries.as_slice(), refreshed.path.as_slice());
            // What: `get_mut` answers a changeable reference to the entry, or `None` past the end.
            // Why:  only the stat data of that one entry changes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const entry = index.entries[at];
            // ```
            if let Some(entry) = index.entries.get_mut(at)
                && entry.path == refreshed.path
                && entry.stage() == 0
                && entry.mode == refreshed.mode
                && entry.id == refreshed.id
                && entry.flags == refreshed.flags
                && entry.extended == refreshed.extended
                && entry.stat == refreshed.before
            {
                entry.stat = refreshed.after;
            }
        }
    }
}

/// What:
///  The index of the bytes in `file`,
///  or nothing when it cannot be read or understood.
/// Why:
///  An index this cannot read gets no refresh,
///  which costs a later commit time and never a result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parsed = (bytes, hashLength) => parseFullIndex(bytes, hashLength) ?? undefined;
/// ```
fn parsed(
    bytes: &[u8],
    repository: &Path,
    git: &GitContext,
) -> Option<FullIndex> {
    // What: the environment Git children get, with the real Git named.
    // Why:  the layout is read as Git would read it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const overlay = withRealGit(git.overlay, git.realGit);
    // ```
    let overlay: Vec<(std::ffi::OsString, std::ffi::OsString)> =
        crate::reading_what_git_saved_on_disk::asking_the_real_git_which_settings_files_it_reads::git_system_config::with_real_git(
            git.overlay.as_slice(),
            git.real_git.as_path(),
        );
    // What: `?` answers nothing at once when the layout could not be read.
    // Why:  without the object format the bytes cannot be cut into entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const layout = readLayoutIn(repository, overlay); if (!layout) return undefined;
    // ```
    let layout = read_layout_in(repository, overlay.as_slice())?;
    return parse_full_index(bytes, name_length(layout.object_format));
}

/// What:
///  The records of `after` that differ from those of `before`,
///  for entries that are otherwise the same,
///  leaving out those of a file written at or after `began`.
/// Why:
///  Both indexes are sorted by path,
///  so one pass with a position in each finds every changed record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const changed = (before, after, began) => after.filter((a) => differsFrom(before, a) && a.stat.mtimeSec < began);
/// ```
fn changed(
    before: &[FullEntry],
    after: &[FullEntry],
    began: u32,
) -> Vec<RefreshedEntry> {
    let mut found: Vec<RefreshedEntry> = Vec::new();
    for new in after {
        if new.stage() != 0 || new.stat.mtime_sec >= began {
            continue;
        }
        let at: usize = first_at(before, new.path.as_slice());
        // What: `let ... else` takes the entry out, or runs the block when there is none.
        // Why:  an entry the old index lacks has no record to compare.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const old = before[at]; if (!old) continue;
        // ```
        let Some(old) = before.get(at) else {
            continue;
        };
        if old.path == new.path
            && old.stage() == 0
            && old.mode == new.mode
            && old.id == new.id
            && old.flags == new.flags
            && old.extended == new.extended
            && old.stat != new.stat
        {
            found.push(RefreshedEntry {
                path: new.path.clone(),
                mode: new.mode,
                id: new.id.clone(),
                flags: new.flags,
                extended: new.extended,
                before: old.stat,
                after: new.stat,
            });
        }
    }
    return found;
}

/// The names as the refresh takes the paths it leaves out.
fn as_names(paths: &[Vec<u8>]) -> Vec<std::ffi::OsString> {
    let mut names: Vec<std::ffi::OsString> = Vec::with_capacity(paths.len());
    for path in paths {
        // What: `OsStr::from_bytes` reads the bytes as a file name, and `to_os_string` copies them into an owned one.
        // Why:  a path need not be text, and the question takes owned names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // names.push(path);
        // ```
        names.push(
            <std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(path.as_slice())
                .to_os_string(),
        );
    }
    return names;
}

/// The second the file system gave `file` when it was written,
///  by the same clock it stamps the worktree's files with.
fn written_at(file: &Path) -> Option<u32> {
    let modified: std::time::SystemTime = std::fs::metadata(file).ok()?.modified().ok()?;
    let age: std::time::Duration = modified.duration_since(std::time::UNIX_EPOCH).ok()?;
    return u32::try_from(age.as_secs()).ok();
}

/// The length and writing time of `file`,
///  by which a rewrite of it shows.
fn file_stamp(file: &Path) -> Option<(u64, std::time::SystemTime)> {
    let metadata: std::fs::Metadata = std::fs::metadata(file).ok()?;
    return Some((metadata.len(), metadata.modified().ok()?));
}

/// What:
///  The refresh of a copy of `live`,
///  the index a landing is about to replace,
///  with no lock held.
///  The paths in `left_out` are those the landing writes itself.
/// Why:
///  Every failure answers an empty refresh:
///  stat data is a cache,
///  so the landing goes on without it.
///  The copy is as old as the live index while Git answers,
///  because a stat check compares times only to the second,
///  and only an entry as new as the index makes Git read its file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refreshBeforeTheLock = async (git, repository, live, leftOut, seq) => { /* copy, refresh, compare */ };
/// ```
pub(crate) fn refresh_before_the_lock(
    git: &GitContext,
    repository: &Path,
    live: &Path,
    left_out: &[Vec<u8>],
    seq: u64,
) -> StatRefreshedBeforeTheLock {
    // What: `PrivateCopy::beside` copies the index into a new folder of this service beside it; `Ok(...)` is the success case.
    // Why:  Git's refresh writes the index it is given, and the live one is only written under its lock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let copy; try { copy = await PrivateCopy.beside(live, seq); } catch { return empty; }
    // ```
    if !matches!(crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::mount_check_before_a_service_writes::standing_before_a_service_write(repository), crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::mount_check_before_a_service_writes::WorktreeWriteStanding::Writable) {
        return StatRefreshedBeforeTheLock::default();
    }
    let Ok(copy) = PrivateCopy::beside(live, seq) else {
        return StatRefreshedBeforeTheLock::default();
    };
    let Some(began) = written_at(copy.path()) else {
        return StatRefreshedBeforeTheLock::default();
    };
    // What: `.ok()` turns a refused read into nothing.
    // Why:  the bytes Git starts from are what the changed records are found against.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = readRegularFile(copy.path, INDEX_LIMIT);
    // ```
    let Ok(start) = read_regular_file(copy.path(), INDEX_LIMIT) else {
        return StatRefreshedBeforeTheLock::default();
    };
    put_the_live_times_back(&copy);
    let untouched: Option<(u64, std::time::SystemTime)> = file_stamp(copy.path());
    let left: Vec<std::ffi::OsString> = as_names(left_out);
    let _outcome: StatRefresh = refresh_stat_data_when_stale(
        git,
        repository,
        copy.path(),
        WorktreeStaging::Named(left.as_slice()),
    );
    // An index Git did not rewrite has no changed record, and reading it again would only cost time.
    if file_stamp(copy.path()) == untouched {
        return StatRefreshedBeforeTheLock::default();
    }
    let Ok(end) = read_regular_file(copy.path(), INDEX_LIMIT) else {
        return StatRefreshedBeforeTheLock::default();
    };
    let Some(before) = parsed(start.as_slice(), repository, git) else {
        return StatRefreshedBeforeTheLock::default();
    };
    let Some(after) = parsed(end.as_slice(), repository, git) else {
        return StatRefreshedBeforeTheLock::default();
    };
    return StatRefreshedBeforeTheLock {
        entries: changed(before.entries.as_slice(), after.entries.as_slice(), began),
        total: after.entries.len(),
    };
}

#[cfg(test)]
#[path = "index_stat_refreshed_before_the_lock_tests.rs"]
mod tests;
