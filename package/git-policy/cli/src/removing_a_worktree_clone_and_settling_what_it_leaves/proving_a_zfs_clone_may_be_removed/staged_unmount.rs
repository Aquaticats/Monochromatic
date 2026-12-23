//! What:
//!  One unmount request made through the staging protocol both a removal and an add's settle use:
//!  the staging folder and its claim made before the intent is written,
//!  the request and its answer,
//!  and the cleanup of the repository's staging claims after the attempt.
//! Why:
//!  The handler's unmount turn opens the staging folder the route's claim reserves before it binds or moves anything,
//!  and answers `staging-folder` when that folder is absent.
//!  Since the staging claim belongs to one attempt and ends with it,
//!  the same order serves a removal and an add's settle,
//!  and a second copy of the order drifted from the first once already.
//!  The cleanup after the attempt is the one the removal's command path runs,
//!  so an add's settle leaves no claim of its own behind either.
//! Gotcha:
//!  The folder is made before the caller's values are built,
//!  because a refused value must still leave the folder and its claim for the cleanup the caller runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const proof = await requestAStagedUnmount({ commonDir, cloneGuid, staging, unmount }, nonce => values(nonce), (answer, nonce) => verify(answer, nonce));
//! const notices = cleanUpAfterTheUnmount(commonDir, cloneGuid);
//! ```

use super::removal_staging_folder::RemovalStagingFolder;
use super::removal_stop::RemovalStop;
use super::unmount_request::{
    RemovalIntent,
    RemovalUnmount,
    UnmountAnswer,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_claim_sweep::report_staging_after_removal;
use monochromatic_zfs_request_to_openzfs_kernel_device::NvList;
use std::path::Path;

/// A hook that does nothing before the wait.
fn no_after_the_intent() -> Result<(), String> {
    return Ok(());
}

/// What:
///  The four seams one staged unmount request uses.
/// Why:
///  The common directory and clone GUID are the staging claim's key,
///  the staging seam makes its folder and holds its attempt,
///  and the unmount seam writes the intent and waits for the receipt.
///  One value keeps a caller from pairing one clone's folder with another clone's request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AStagedUnmount = { commonDir: string; cloneGuid: string; staging: RemovalStagingFolder; unmount: RemovalUnmount };
/// ```
pub(crate) struct AStagedUnmount<'a> {
    /// The repository whose staging claim this attempt makes.
    pub(crate) common_dir: &'a Path,
    /// The clone the handler and the staging folder both name.
    pub(crate) clone_guid: DatasetGuid,
    /// The folder and claim seam held for this attempt.
    pub(crate) staging: &'a dyn RemovalStagingFolder,
    /// The request that writes the intent and waits for the answer.
    pub(crate) unmount: &'a dyn RemovalUnmount,
}

/// What:
///  The values one staged unmount request carries.
pub(crate) trait BuildsTheIntentValues {
    /// Build the request's values under the intent's nonce.
    fn values(
        self,
        nonce: &RequestNonce,
    ) -> Result<NvList, RemovalStop>;
}

impl<F: FnOnce(&RequestNonce) -> Result<NvList, RemovalStop>> BuildsTheIntentValues for F {
    fn values(
        self,
        nonce: &RequestNonce,
    ) -> Result<NvList, RemovalStop> {
        return self(nonce);
    }
}

/// What:
///  The check one staged unmount request makes of its answer.
pub(crate) trait ChecksTheUnmountAnswer<T> {
    /// Check the answer under the one nonce both sides carry.
    fn check(
        self,
        answer: &UnmountAnswer,
        nonce: &RequestNonce,
    ) -> Result<T, RemovalStop>;
}

impl<T, F: FnOnce(&UnmountAnswer, &RequestNonce) -> Result<T, RemovalStop>>
    ChecksTheUnmountAnswer<T> for F
{
    fn check(
        self,
        answer: &UnmountAnswer,
        nonce: &RequestNonce,
    ) -> Result<T, RemovalStop> {
        return self(answer, nonce);
    }
}

impl AStagedUnmount<'_> {
    /// What:
    ///  Make the staging folder,
    ///  build the request's values under the intent's nonce,
    ///  ask for the unmount,
    ///  and check the answer.
    /// Why:
    ///  The handler opens the staging folder before anything else,
    ///  so it is made before the request,
    ///  and the caller's check runs on the answer under the one nonce both sides carry.
    ///
    /// # Errors
    /// The intent's nonce cannot be made,
    /// the staging folder or its claim cannot be made,
    /// the caller cannot build its values,
    /// the request or its receipt refused,
    /// or the caller's check refused.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const proof = await staged.request(nonce => values, (answer, nonce) => verify(answer, nonce));
    /// ```
    pub(crate) fn request<T>(
        &self,
        values_of: impl FnOnce(&RequestNonce) -> Result<NvList, RemovalStop>,
        check: impl FnOnce(&UnmountAnswer, &RequestNonce) -> Result<T, RemovalStop>,
    ) -> Result<T, RemovalStop> {
        return self.request_with_named_seams(values_of, check);
    }

    /// What:
    ///  The staged unmount request over named values and one named check.
    /// Why:
    ///  A caller's values and check are named values,
    ///  and the same order still makes the folder,
    ///  writes the intent and checks the answer.
    pub(crate) fn request_with_named_seams<T, Values, Check>(
        &self,
        values_of: Values,
        check: Check,
    ) -> Result<T, RemovalStop>
    where
        Values: BuildsTheIntentValues,
        Check: ChecksTheUnmountAnswer<T>,
    {
        let intent: RemovalIntent = RemovalIntent::fresh()?;
        return self.request_the_intent_with_named_seams(&intent, values_of, check);
    }

    /// What:
    ///  Ask for the unmount under an intent the caller already made and recorded.
    /// Why:
    ///  A comparison clone writes its destruction plan with the request's nonce before it asks,
    ///  so the handler finds the plan under the same nonce the intent carries.
    ///
    /// # Errors
    /// The staging folder or its claim cannot be made,
    /// the caller cannot build its values,
    /// the request or its receipt refused,
    /// or the caller's check refused.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const proof = await staged.requestTheIntentWithNamedSeams(intent, values, check);
    /// ```
    pub(crate) fn request_the_intent_with_named_seams<T, Values, Check>(
        &self,
        intent: &RemovalIntent,
        values_of: Values,
        check: Check,
    ) -> Result<T, RemovalStop>
    where
        Values: BuildsTheIntentValues,
        Check: ChecksTheUnmountAnswer<T>,
    {
        let mut no_hook = no_after_the_intent;
        return self.request_the_intent_with_named_seams_and_hook(
            intent,
            values_of,
            check,
            &mut no_hook,
        );
    }

    /// What:
    ///  Ask for the unmount under an intent the caller already made,
    ///  calling a hook once the intent stands and before the wait begins.
    /// Why:
    ///  A caller whose staging state or kill point lies between the durable intent and the
    ///  handler's answer reaches that moment through this hook.
    ///
    /// # Errors
    /// The staging folder or its claim cannot be made,
    /// the caller cannot build its values,
    /// the hook refuses,
    /// the request or its receipt refused,
    /// or the caller's check refused.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const proof = await staged.requestTheIntentWithNamedSeamsAndHook(intent, values, check, hook);
    /// ```
    pub(crate) fn request_the_intent_with_named_seams_and_hook<T, Values, Check>(
        &self,
        intent: &RemovalIntent,
        values_of: Values,
        check: Check,
        after_the_intent: &mut dyn FnMut() -> Result<(), String>,
    ) -> Result<T, RemovalStop>
    where
        Values: BuildsTheIntentValues,
        Check: ChecksTheUnmountAnswer<T>,
    {
        self.staging
            .make_the_folder(self.clone_guid, self.common_dir, intent.nonce.as_str())?;
        let values: NvList = values_of.values(&intent.nonce)?;
        let answer: UnmountAnswer = self.unmount.request_the_unmount_after_the_intent(
            &intent.mount_intent(),
            &values,
            self.clone_guid,
            after_the_intent,
        )?;
        return check.check(&answer, &intent.nonce);
    }
}

/// What:
///  Clean this repository's staging evidence after one unmount attempt,
///  and answer the lines a person reads about what stayed or went.
/// Why:
///  The removal command and an add's settle run the same cleanup after their unmount attempt,
///  so both leave an ended attempt's claim takeable and an empty folder removed,
///  and one function keeps the wording and order they both print.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = cleanUpAfterTheUnmount(commonDir, cloneGuid);
/// ```
pub(crate) fn clean_up_after_the_unmount(
    common_dir: &Path,
    clone_guid: DatasetGuid,
) -> Vec<String> {
    let mut text: String = String::new();
    report_staging_after_removal(common_dir, clone_guid, &mut text);
    return text.lines().map(String::from).collect::<Vec<String>>();
}
