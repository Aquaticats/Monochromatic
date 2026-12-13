//! What:
//!  At the end of a bound clone's removal,
//!  settle the staging claims
//!  belonging to its repository.
//!  A forwarded Git command never calls this.
//! Why:
//!  The removing command can die before it sees the handler's reply.
//!  Later removals can find that answer without a timer or a walk of the
//!  account's cache.
//!  A single unreadable claim cannot hide the others.
//!  See `doc/planning/cli-git-zfs-staging-under-cache-design.md`,
//!  "What the wrapper removes and when".
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const claim of thisRepo.claims) report(trySettle(claim));
//! ```

use super::staging_claim::{CLAIM_FOLDER, staging_claim_path};
use super::staging_claim_preparation::open_claims;
use super::staging_cleanup::{CleanupOutcome, CleanupRequest};
use super::removing_the_claimed_staging_folder::clean_up_staging_folder;
use super::staging_folder_name::{guid_of_claim_name, staging_folder_name};
use super::user_cache_pin::check_live_pin;
use super::user_cache_pin_home_and_cache::{open_cache,passwd_home_of};
use super::user_cache_pin_record::{USER_CACHE_PIN_PATH,read_pin};
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::{MOUNTINFO_PATH,read_staging_mounts};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::entry_names;
use std::ffi::OsString;
use std::fs::File;
use std::io::ErrorKind;
use std::path::{Path,PathBuf};

/// Resolve the account from the caller,
/// then hold and check the same cache
/// descriptor throughout the pass.
/// A command's HOME can point elsewhere.
fn pinned_cache() -> Result<(PathBuf, File), String> {
    let home = passwd_home_of(rustix::process::geteuid().as_raw())
        .map_err(|error| return error.message())?;
    let cache = open_cache(&home).map_err(|error| return error.message())?;
    let pin = read_pin(Path::new(USER_CACHE_PIN_PATH)).map_err(|error| return error.message())?;
    check_live_pin(&cache, &pin).map_err(|error| return error.message())?;
    return Ok((home.join(".cache"), cache));
}

/// Only a canonical claim filename selects a dataset.
/// Never use bytes from
/// the record itself as a path.
/// A failed record still gets its own notice.
fn report_claims(
    mut names: Vec<OsString>,
    mut settle: impl FnMut(DatasetGuid) -> CleanupOutcome,
) -> Vec<String> {
    names.sort_unstable();
    let mut notices = Vec::new();
    for name in names {
        let Some(guid) = name
            .to_str()
            .and_then(|text| return guid_of_claim_name(text).ok())
        else {
            notices.push(format!("Git kept the unrecognized staging entry {name:?}. Inspect it with `git monochromatic-git-policy-cli doctor` before changing it"));
            continue;
        };
        let folder = staging_folder_name(guid);
        match settle(guid) {
            CleanupOutcome::Removed{..}=>notices.push(format!("Git removed the empty staging folder {folder}, its record and its claim")),
            CleanupOutcome::ReleasedNoFolder=>notices.push(format!("Git released the claim for {folder}. No folder, pending publication or handler record remains")),
            CleanupOutcome::Kept{step,said}=>notices.push(format!("Git kept staging evidence for {folder} ({step}). {said}")),
        }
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
    let names = entry_names(&claims)
        .map_err(|error| return format!("could not list staging claims ({error})"))?;
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let (cache_path, cache) = pinned_cache()?;
    let mounts = || return read_staging_mounts(Path::new(MOUNTINFO_PATH));
    return Ok(report_claims(names, |guid| {
        let request = CleanupRequest {
            cache: &cache,
            cache_path: &cache_path,
            claim_directory: &claims,
            guid,
            finish_own_request: guid == requested,
            mounts: &mounts,
            claim_path: &staging_claim_path(common, guid),
        };
        return clean_up_staging_folder(&request);
    }));
}

/// Append evidence without changing the removal's own outcome.
/// In
/// particular a failed cleanup never asks Git to repeat a finished removal.
pub(crate) fn report_staging_after_removal(
    common: &Path,
    requested: DatasetGuid,
    lines: &mut String,
) {
    let notices = match for_this_repository(common, requested) {
        Ok(notices) => notices,
        Err(reason) => vec![format!(
            "Git left the staging claims under {} in place. {reason}. Check access and run `git monochromatic-git-policy-cli doctor` before the next removal",
            common.join(CLAIM_FOLDER).display()
        )],
    };
    for notice in notices {
        if !lines.is_empty() && !lines.ends_with('\n') {
            lines.push('\n');
        }
        lines.push_str(&notice);
    }
}

#[cfg(test)]
#[path = "staging_claim_sweep_tests.rs"]
mod tests;
