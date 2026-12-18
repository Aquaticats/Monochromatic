//! What:
//!  The staging folder one removal's unmount needs,
//!  made by the wrapper before it asks the handler to bind it.
//! Why:
//!  The handler's unmount turn opens that folder first and answers `cancelled` at `staging-folder` when it is absent,
//!  and the accepted staging design gives the folder's creation to the wrapper:
//!  "The wrapper creates one folder per removal",
//!  at the pin-checked cache and after that check
//!  (`doc/decision/cli-git-zfs-staging-under-cache.md`,
//!  "Decision";
//!  `SPEC.md`,
//!  "the wrapper creates the folder with mode `0700` only after the `user-cache` pin check").
//!  The GUID and nonce identify the new request in the repository's claim.
//!  A standing folder without a claim can still be examined by the handler,
//!  but the wrapper cannot claim an older client's work after the fact.
//!  The seam exists because the folder's place and the pin are this account's:
//!  a control on a person's machine answers it with a fixture cache and a pin it
//!  builds from this machine's own mount facts,
//!  where the release reads the account's home and the root-written pin.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! theStagingFolder.makeTheFolder(cloneGuid, commonDir, nonce); // before the unmount is requested
//! ```

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_claim_preparation::{
    StagingClaimAttempt,
    prepare_claim,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin::check_live_pin;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_home_and_cache::open_cache;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_home_and_cache::passwd_home_of;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_record::USER_CACHE_PIN_PATH;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_record::{
    UserCachePin,
    read_pin,
};
use std::path::{
    Path,
    PathBuf,
};

use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_checks::STAGING_FOLDER_STEP;

/// The step word a refusal of this account's home names,
/// which is the handler's own for the same read.
const ACCOUNT_HOME_STEP: &str = "account-home";

/// The step word a refusal of the pin names,
/// which is the handler's own for the same record.
const USER_CACHE_PIN_STEP: &str = "user-cache-pin";

/// What:
///  The folder one removal's unmount binds,
///  as the step a removal takes before it asks the handler for anything.
/// Why:
///  A control answers this without an account's cache or a root-written pin,
///  and the release answers it with the staging module's own creation,
///  so the order that asks for an unmount is the same order in both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface RemovalStagingFolder { makeTheFolder(cloneGuid: DatasetGuid, commonDir: Path, nonce: string): void }
/// ```
pub trait RemovalStagingFolder {
    /// Make the folder this clone's unmount binds,
    /// or answer that one already stands.
    ///
    /// # Throws
    ///
    /// The account's home that could not be read,
    /// the pin that could not be read,
    /// the cache whose mount is not the pinned dataset,
    /// or an entry in the folder's name that is not a folder this route may use.
    fn make_the_folder(
        &self,
        clone_guid: DatasetGuid,
        common_dir: &Path,
        nonce: &str,
    ) -> Result<(), RemovalStop>;
}

/// What:
///  The release answer:
///  this account's passwd home,
///  the `user-cache` pin the one-time setup wrote,
///  and the staging module's own creation.
/// Why:
///  The pin is checked before anything is made,
///  so a cache whose mount is not the pinned dataset writes no entry on the home underlay,
///  which is the ordering the accepted staging design rests on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// prepareClaim({ commonDir, cache: checkedCache, cloneGuid, nonce });
/// ```
pub struct LiveRemovalStagingFolder {
    /// What:
    ///  The attempt that makes this removal's staging claim,
    ///  held for the removal's whole life.
    /// Why:
    ///  Dropping the folder value at the end of a removal attempt marks that attempt's claim ended,
    ///  so a long-lived service keeps no claim after its attempt failed or refused.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// attempt: RefCell<StagingClaimAttempt | undefined>;
    /// ```
    attempt: std::cell::RefCell<Option<StagingClaimAttempt>>,
}

impl LiveRemovalStagingFolder {
    /// What:
    ///  A live staging folder seam with no attempt started yet,
    ///  whose value lives as long as the removal attempt whose claim it holds.
    /// Why:
    ///  The attempt is made only when a removal first asks for its staging folder,
    ///  and dropping this value ends the attempt and gives its claim back.
    ///  A caller keeps this value for the whole removal and drops it only when the attempt has ended.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const live = new LiveRemovalStagingFolder(); // keep until the removal attempt ends
    /// ```
    pub fn new() -> LiveRemovalStagingFolder {
        return LiveRemovalStagingFolder {
            attempt: std::cell::RefCell::new(None),
        };
    }

    /// What:
    ///  Leave this attempt's claim for a detached child of this removal.
    /// Why:
    ///  A two-force removal hands its remaining work to a child of its own session,
    ///  and the parent's copy must not mark the claim ended while that child works;
    ///  the child's own copy of the attempt gives the claim back when the child ends,
    ///  and a killed child leaves the owner we wrote for the next command.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// staging.leaveClaimForTheChild(); // do not release in this process on drop
    /// ```
    pub(crate) fn leave_claim_for_the_child(&self) {
        // What: `RefCell::borrow_mut` takes the attempt out of the seam's option.
        // Why:  dropping it here would rewrite the claim ended, so it is leaked until this parent process exits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const held = this.attempt.take();
        // if (held) { /* intentionally not dropped; child's copy owns the ending */ }
        // ```
        if let Some(held) = self.attempt.borrow_mut().take() {
            std::mem::forget(held);
        }
    }
}

impl Default for LiveRemovalStagingFolder {
    /// What:
    ///  The default live staging folder seam,
    ///  which makes no attempt until a removal asks for its folder.
    /// Why:
    ///  The constructor takes no value and creates nothing,
    ///  so the type has one obvious default a caller may name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new LiveRemovalStagingFolder();
    /// ```
    fn default() -> LiveRemovalStagingFolder {
        return LiveRemovalStagingFolder::new();
    }
}

impl RemovalStagingFolder for LiveRemovalStagingFolder {
    fn make_the_folder(
        &self,
        clone_guid: DatasetGuid,
        common_dir: &Path,
        nonce: &str,
    ) -> Result<(), RemovalStop> {
        // SAFETY: `geteuid` has no preconditions and reads this process's own identity.
        let uid: u32 = unsafe { libc::geteuid() };
        let home: PathBuf = match passwd_home_of(uid) {
            Ok(home) => home,
            Err(refusal) => {
                return Err(a_staging_refusal(ACCOUNT_HOME_STEP, refusal.message()));
            }
        };
        let pin: UserCachePin = match read_pin(Path::new(USER_CACHE_PIN_PATH)) {
            Ok(pin) => pin,
            Err(refusal) => {
                return Err(a_staging_refusal(USER_CACHE_PIN_STEP, refusal.message()));
            }
        };
        let cache = match open_cache(&home) {
            Ok(cache) => cache,
            Err(refusal) => {
                return Err(a_staging_refusal(USER_CACHE_PIN_STEP, refusal.message()));
            }
        };
        match check_live_pin(&cache, &pin) {
            Ok(()) => {}
            Err(refusal) => {
                return Err(a_staging_refusal(USER_CACHE_PIN_STEP, refusal.message()));
            }
        }
        let mut stored = self.attempt.borrow_mut();
        if stored.is_none() {
            let begun = match StagingClaimAttempt::begin(common_dir, clone_guid) {
                Ok(begun) => begun,
                Err(said) => return Err(a_staging_refusal(STAGING_FOLDER_STEP, said)),
            };
            *stored = Some(begun);
        }
        let Some(attempt) = stored.as_ref() else {
            return Err(a_staging_refusal(
                STAGING_FOLDER_STEP,
                String::from("the staging claim attempt could not be held for this removal"),
            ));
        };
        return match prepare_claim(common_dir, &cache, clone_guid, nonce, attempt) {
            Ok(()) => Ok(()),
            Err(said) => Err(a_staging_refusal(STAGING_FOLDER_STEP, said)),
        };
    }
}

/// The stop one step of this folder leaves,
/// which names the step and the refusing code's own words.
fn a_staging_refusal(
    step: &str,
    said: String,
) -> RemovalStop {
    return RemovalStop::TheStagingFolderCouldNotBeMade {
        step: String::from(step),
        said,
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "removal_staging_folder_tests.rs"]
mod tests;

/// The control over the folder a forced removal makes under a reused clone name.
#[cfg(test)]
#[path = "removal_staging_folder_over_a_reused_name_tests.rs"]
mod over_a_reused_name_tests;
