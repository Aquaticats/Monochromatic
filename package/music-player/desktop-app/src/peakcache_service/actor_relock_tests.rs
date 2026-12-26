//! Unit tests for the order sliced relock requests are served.
//!
//! What:
//! Two requests queued while one relock job is still being sliced must start in arrival order.
//! Why:
//! The newest request's paths can differ from the older request's,
//! and starting the newest first left the older list to run last and rebuild locks from rows that were already out of date.

use std::path::PathBuf;
use std::sync::Arc;

use truepeak_core::{
    GainsOfTracksHeldInMemory,
    KeystoreAnswer,
};

use super::super::actor::ActorState;
use super::super::keystore_retry::{
    RetryClock,
    constant_keystore_source,
};
use super::super::{
    SharedQueues,
    WakeSender,
};
use super::RELOCK_SLICE_ROWS;

/// Build an actor with no library and no listing rows,
/// enough to drive only the relock queueing.
fn empty_actor() -> ActorState {
    let shared = Arc::new(SharedQueues::new());
    let wake = WakeSender::from_shared(&shared);
    return ActorState::new(
        None,
        constant_keystore_source(KeystoreAnswer::Opened([0_u8; 32])),
        true,
        RetryClock::production(),
        crate::peakcache_events::noop_keystore_notice_sink(),
        wake,
        GainsOfTracksHeldInMemory::new(0),
        0,
    );
}

#[test]
fn two_requests_queued_during_a_slice_start_in_arrival_order() {
    let mut actor = empty_actor();
    let first_paths: Vec<PathBuf> = (0..RELOCK_SLICE_ROWS + 10)
        .map(|index| return PathBuf::from(format!("/lib/first-{index}.flac")))
        .collect();
    actor.start_relock_unit(first_paths);
    actor.run_relock_slice();
    assert!(
        actor.pending_relock.is_some(),
        "the first job still has rows left to gather"
    );
    let older = vec![PathBuf::from("/lib/older.flac")];
    let newer = vec![PathBuf::from("/lib/newer.flac")];
    actor.start_relock_unit(older.clone());
    actor.start_relock_unit(newer.clone());

    actor.run_relock_slice();
    let first_queued = actor
        .pending_relock
        .as_ref()
        .expect("the first job ended and started the older queued request");
    assert_eq!(
        first_queued.paths, older,
        "the older queued request must start before the newer one"
    );

    actor.run_relock_slice();
    let second_queued = actor
        .pending_relock
        .as_ref()
        .expect("the older request ended and started the newer queued request");
    assert_eq!(
        second_queued.paths, newer,
        "the newer queued request must run last"
    );
}

/// A renewal gathered across a new listing would cover a part of a folder,
/// so a listing drops the jobs and none starts while it runs.
#[test]
fn no_renewal_runs_across_a_listing() {
    let mut actor = empty_actor();
    let paths: Vec<PathBuf> = (0..RELOCK_SLICE_ROWS + 10)
        .map(|index| return PathBuf::from(format!("/lib/{index}.flac")))
        .collect();
    actor.start_relock_unit(paths.clone());
    actor.start_relock_unit(paths.clone());
    actor.refreshed_listings.insert(
        PathBuf::from("/lib/0.flac"),
        truepeak_core::PrivacyCacheListed {
            folder: Vec::new(),
            name: String::from("0.flac"),
            size: 1,
            mtime_ns: 1,
            btime_ns: None,
        },
    );
    actor.begin_listing();
    assert!(
        actor.refreshed_listings.is_empty(),
        "the previous listing's rows are forgotten"
    );
    assert!(
        actor.pending_relock.is_none(),
        "the listing dropped the running job"
    );
    actor.start_relock_unit(paths);
    assert!(
        actor.pending_relock.is_none(),
        "no job starts during a listing"
    );
}

/// Once a listing has its locks,
/// a request waits until a share of its tracks changed.
#[test]
fn a_few_changes_in_a_large_listing_start_no_renewal() {
    let mut actor = empty_actor();
    let tracks: usize = 32;
    let rows: Vec<crate::peakcache::pages::PageListingRow> = (0..tracks)
        .map(|index| {
            return crate::peakcache::pages::PageListingRow {
                path: PathBuf::from(format!("/lib/{index}.flac")),
                listed: truepeak_core::PrivacyCacheListed {
                    folder: Vec::new(),
                    name: format!("{index}.flac"),
                    size: index as u64 + 1,
                    mtime_ns: 1,
                    btime_ns: None,
                },
            };
        })
        .collect();
    actor.add_page_listing(vec![crate::peakcache::pages::PageListingChunk {
        identity: String::from("root:a"),
        rows,
    }]);
    let asked = vec![PathBuf::from("/lib/0.flac")];
    // A remembered row is what tells that this listing's locks were written.
    actor.relocked_rows.insert(
        asked[0].clone(),
        super::RelockedRow {
            size: 1,
            mtime_ns: 1,
            btime_ns: None,
            content: None,
        },
    );
    actor.relock_changed.insert(asked[0].clone());
    actor.start_relock_unit(asked.clone());
    assert!(
        actor.pending_relock.is_none(),
        "one change in thirty-two waits"
    );
    actor.relock_changed.insert(PathBuf::from("/lib/1.flac"));
    actor.start_relock_unit(asked.clone());
    assert!(
        actor.pending_relock.is_some(),
        "two changes in thirty-two renew"
    );
}
