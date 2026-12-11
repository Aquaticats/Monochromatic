//! What:
//!  Everything one unmount turn reads and acts on:
//!  the verified checkout,
//!  the clone's slot,
//!  the request's nonce,
//!  the mount the removal expects,
//!  the recorded slot identity,
//!  the account's cache and the `user-cache` pin,
//!  the calls and walks the turn makes,
//!  the force word the clone carries,
//!  and the preflight every removal asks before its first mount call.
//! Why:
//!  The facts and the seams travel together,
//!  so the caller cannot pass the slot of one clone with the GUID of another,
//!  and every check of the route takes one argument rather than a dozen.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type UnmountRequest = { checkout; slot; nonce; expected; slotIdentity; pin; cache; cachePath; boot; calls; walk; guids; force; preflight };
//! ```

use super::slot_walk_calls::{
    DatasetGuids,
    SlotWalk,
};
use super::staged_folder_identity::StagedFolderIdentity;
use super::unmount_checks::ExpectedMount;
use super::unmount_turn_preflight::ThePreflightBeforeTheBind;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_calls_contract::StagingCalls;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_record::UserCachePin;
use std::path::Path;

/// What:
///  Everything one unmount turn reads and acts on.
/// Why:
///  The facts and the seams travel together,
///  so the caller cannot pass the slot of one clone with the GUID of another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnmountRequest = { checkout; slot; nonce; expected; pin; cache; cachePath; boot; calls; walk; guids };
/// ```
pub struct UnmountRequest<'a> {
    /// The verified checkout.
    pub checkout: &'a Path,
    /// The clone's slot name.
    pub slot: &'a str,
    /// The intent's nonce.
    /// Why it is a nonce rather than its text:
    ///  the scan file is bound to it and a person reads that file back under
    ///  the same value,
    ///  and every removal is scanned,
    ///  so no caller may hand a string no parse has checked.
    pub nonce: &'a RequestNonce,
    /// The mount the removal expects.
    pub expected: &'a ExpectedMount,
    /// The slot folder's identity the store recorded.
    pub slot_identity: &'a StagedFolderIdentity,
    /// The `user-cache` pin.
    pub pin: &'a UserCachePin,
    /// The account's cache descriptor.
    pub cache: &'a std::fs::File,
    /// The cache folder's path.
    pub cache_path: &'a Path,
    /// This boot's identifier.
    pub boot: &'a str,
    /// The mount calls.
    pub calls: &'a dyn StagingCalls,
    /// The walks.
    pub walk: &'a dyn SlotWalk,
    /// The dataset GUID read.
    pub guids: &'a dyn DatasetGuids,
    /// The force word the clone's own force property carried,
    /// or nothing when it carried none this removal may read.
    /// Why:
    ///  The word decides only what the read does with the holders it saw:
    ///  a forced removal is the count that ends holders and takes their
    ///  namespaces' copies out,
    ///  and the word is the request's only once its nonce is the intent's,
    ///  so an ordinary removal carries nothing and ends no holder.
    pub(crate) force: Option<&'a RequestNonce>,
    /// The read-only preflight every removal makes over every holder namespace
    /// before this turn's first mount call,
    /// or nothing where the build that wired the turn answers none.
    /// Why a field of this crate's alone:
    ///  the trait it names answers inside the crate and is published nowhere,
    ///  so a wider field would publish a shape no other crate can build.
    pub(crate) preflight: Option<&'a dyn ThePreflightBeforeTheBind>,
}
