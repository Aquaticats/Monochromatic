//! What:
//!  At the end of a bound clone's removal,
//!  settle the staging claims belonging to its repository.
//!  A forwarded Git command never calls this.
//! Why:
//!  The removing command can die before it sees the handler's reply.
//!  Later removals can find that answer without a timer or a walk of the account's cache.
//!  A single unreadable claim cannot hide the others.
//!  One detailed notice names the folder of the clone this removal asked about,
//!  every other staging entry of the repository is one line with its count,
//!  and the notices stand before the removal's own lines so a refusal's reason is last.
//!  See `doc/planning/cli-git-zfs-staging-under-cache-design.md`,
//!  "What the wrapper removes and when".
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const notices = reportClaims(thisRepo.claims, requested, trySettle);
//! lines = [...notices, ...lines].join('\n');
//! ```

use super::staging_claim::{CLAIM_FOLDER, staging_claim_path};
use super::staging_claim_preparation::open_claims;
use super::staging_cleanup::{CleanupOutcome, CleanupRequest};
use super::removing_the_claimed_staging_folder::clean_up_staging_folder;
use super::staging_folder_name::{guid_of_claim_name, staging_folder_name};
use super::user_cache_pin::check_live_pin;
use super::user_cache_pin_home_and_cache::{open_cache,passwd_home_of};
use super::user_cache_pin_record::{USER_CACHE_PIN_PATH,read_pin};
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::{MOUNTINFO_PATH,MountFacts,read_staging_mounts};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::entry_names;
use std::ffi::OsString;
use std::fs::File;
use std::io::ErrorKind;
use std::path::{Path,PathBuf};

/// Resolve the account from the caller,
/// then hold and check the same cache descriptor throughout the pass.
/// A command's HOME can point elsewhere.
fn pinned_cache() -> Result<(PathBuf, File), String> {
    let home = match passwd_home_of(rustix::process::geteuid().as_raw()) {
        Ok(home) => home,
        Err(error) => return Err(error.message()),
    };
    let cache = match open_cache(&home) {
        Ok(cache) => cache,
        Err(error) => return Err(error.message()),
    };
    let pin = match read_pin(Path::new(USER_CACHE_PIN_PATH)) {
        Ok(pin) => pin,
        Err(error) => return Err(error.message()),
    };
    if let Err(error) = check_live_pin(&cache, &pin) {
        return Err(error.message());
    }
    return Ok((home.join(".cache"), cache));
}

/// What:
///  Settle every claim in this repository and report what each outcome became:
///  one detailed line for the clone this removal asked about,
///  and one line with the count of every other staging entry.
/// Why:
///  A person needs the folder of the clone being removed and its own outcome.
///  One line per other clone's leftover staging folder buries that outcome in a repository whose
///  refused removals each left a claim,
///  and `git monochromatic-git-policy-cli doctor` lists them all.
///  Every claim is still settled,
///  so one entry never hides another's recovery.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notices = reportClaims(names, requested, (guid) => settle(guid));
/// ```
/// Only a canonical claim filename selects a dataset.
/// Never use bytes from the record itself as a path.
trait ClaimSettler {
    /// Settle one claim and answer its outcome.
    fn settle(
        &mut self,
        guid: DatasetGuid,
    ) -> CleanupOutcome;
}

#[cfg(test)]
struct ClosureSettler<F>(F);

#[cfg(test)]
impl<F: FnMut(DatasetGuid) -> CleanupOutcome> ClaimSettler for ClosureSettler<F> {
    fn settle(
        &mut self,
        guid: DatasetGuid,
    ) -> CleanupOutcome {
        return (self.0)(guid);
    }
}

#[cfg(test)]
fn report_claims(
    names: Vec<OsString>,
    requested: DatasetGuid,
    settle: impl FnMut(DatasetGuid) -> CleanupOutcome,
) -> Vec<String> {
    let mut settler = ClosureSettler(settle);
    return report_claims_with(names, requested, &mut settler);
}

struct RepositorySettler<'a> {
    common: &'a Path,
    claims: &'a File,
    cache_path: &'a Path,
    cache: &'a File,
    requested: DatasetGuid,
}

fn this_process_mounts() -> std::io::Result<Vec<MountFacts>> {
    return read_staging_mounts(Path::new(MOUNTINFO_PATH));
}

impl ClaimSettler for RepositorySettler<'_> {
    fn settle(
        &mut self,
        guid: DatasetGuid,
    ) -> CleanupOutcome {
        let mounts: fn() -> std::io::Result<Vec<MountFacts>> = this_process_mounts;
        let request = CleanupRequest {
            cache: self.cache,
            cache_path: self.cache_path,
            claim_directory: self.claims,
            guid,
            finish_own_request: guid == self.requested,
            mounts: &mounts,
            claim_path: &staging_claim_path(self.common, guid),
        };
        return clean_up_staging_folder(&request);
    }
}

fn report_claims_with<S: ClaimSettler>(
    mut names: Vec<OsString>,
    requested: DatasetGuid,
    settle: &mut S,
) -> Vec<String> {
    names.sort_unstable();
    let mut notices: Vec<String> = Vec::new();
    // What: how many entries name a clone other than the one this removal asked about.
    // Why:  they become one notice with their count, and `doctor` lists each of them by name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let others = 0;
    // ```
    let mut others: usize = 0;
    for name in names {
        // What: the clone GUID a canonical claim name names, or nothing for a name this route did not derive.
        // Why:  only a derived name may select a clone's folder, while an unrecognized entry is counted with the others.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guid = guidOfClaimName(name); // undefined for an unrecognized entry
        // ```
        let Some(name_text) = name.to_str() else {
            others += 1;
            continue;
        };
        let Some(guid) = guid_of_claim_name(name_text).ok() else {
            others += 1;
            continue;
        };
        // What: the outcome of this claim, settled whoever it belongs to.
        // Why:  another clone's claim may still complete here even though its notice joins the count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outcome = settle(guid);
        // ```
        let outcome: CleanupOutcome = settle.settle(guid);
        // What: whether this claim belongs to the clone whose removal produced these notices.
        // Why:  only that clone's notice names its folder; every other entry joins the one counted line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (guid !== requested) { others += 1; continue; }
        // ```
        if guid != requested {
            others += 1;
            continue;
        }
        let folder: String = staging_folder_name(guid);
        match outcome {
            CleanupOutcome::Removed{record:true,..}=>notices.push(format!("Git removed the empty staging folder {folder}, its record and its claim")),
            CleanupOutcome::Removed{record:false,..}=>notices.push(format!("Git removed the empty staging folder {folder} and its claim")),
            CleanupOutcome::ReleasedNoFolder=>notices.push(format!("Git released the claim for {folder}. No folder, pending publication or handler record remains")),
            CleanupOutcome::Kept{step,said}=>notices.push(format!("Git kept staging evidence for {folder} ({step}). {said}")),
        }
    }
    // What: one counted notice for every other staging entry of this repository.
    // Why:  the count is what a person needs, and `doctor` lists each claim or entry that remains.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (others > 0) notices.unshift(`Git checked other staging entries ... (${others}) ...`);
    // ```
    if others > 0 {
        notices.insert(
            0,
            format!(
                "Git checked other staging entries of this repository ({others}); list any that remain with `git monochromatic-git-policy-cli doctor`"
            ),
        );
    }
    return notices;
}

/// Skip the cache entirely when this repository has no staging claims.
/// The live mount check stays inside each attempt,
/// just before its rmdir.
fn for_this_repository(
    common: &Path,
    requested: DatasetGuid,
) -> Result<Vec<String>, String> {
    let claims = match open_claims(common, false) {
        Ok(claims) => claims,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(format!(
                "could not open the private staging directory ({error})"
            ));
        }
    };
    let names = match entry_names(&claims) {
        Ok(names) => names,
        Err(error) => return Err(format!("could not list staging claims ({error})")),
    };
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let (cache_path, cache) = pinned_cache()?;
    let mut settler = RepositorySettler {
        common,
        claims: &claims,
        cache_path: cache_path.as_path(),
        cache: &cache,
        requested,
    };
    return Ok(report_claims_with(names, requested, &mut settler));
}

/// What:
///  Put this repository's staging notices before the lines the removal itself produced,
///  so a refusal's reason stands last.
/// Why:
///  A script that reads the end of the command's output must find the removal's own outcome there,
///  never a notice about staging evidence.
///  A failed cleanup still never asks Git to repeat a finished removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lines = putTheNoticesBefore(reportStaging(common, requested), lines);
/// ```
pub(crate) fn report_staging_after_removal(
    common: &Path,
    requested: DatasetGuid,
    lines: &mut String,
) {
    let notices: Vec<String> = match for_this_repository(common, requested) {
        Ok(notices) => notices,
        Err(reason) => vec![format!(
            "Git left the staging claims under {} in place. {reason}. Check access and run `git monochromatic-git-policy-cli doctor` before the next removal",
            common.join(CLAIM_FOLDER).display()
        )],
    };
    put_the_notices_before_the_removals_own_lines(notices.as_slice(), lines);
}

/// What:
///  Place one removal's staging notices above the lines the removal itself produced.
/// Why:
///  The caller's own lines are the outcome a person or a script reads last,
///  and a pass with no notice leaves those lines exactly as they were.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const block = notices.join('\n');
/// lines = lines === '' ? block : `${block}\n${lines}`;
/// ```
fn put_the_notices_before_the_removals_own_lines(
    notices: &[String],
    lines: &mut String,
) {
    if notices.is_empty() {
        return;
    }
    // What: the notices as one block, one notice per line.
    // Why:  the separator rule joins every notice with a newline and leaves no trailing one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const block = notices.join('\n');
    // ```
    let block: String = notices.join("\n");
    if lines.is_empty() {
        *lines = block;
        return;
    }
    // What: the removal's own lines, taken out so the joined result can replace them.
    // Why:  `std::mem::take` leaves an empty string in the caller's variable for the assignment below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const own = lines; lines = `${block}\n${own}`;
    // ```
    let own: String = std::mem::take(lines);
    *lines = format!("{block}\n{own}");
}

#[cfg(test)]
#[path = "staging_claim_sweep_tests.rs"]
mod tests;
