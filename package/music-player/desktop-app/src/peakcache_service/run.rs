//! Actor loop and on-disk library opening for the encrypted peak cache.

/// Import the owned root path of the cache folder.
use std::path::PathBuf;
/// Import shared ownership for the actor queues.
use std::sync::Arc;

/// Import the cache identity,
/// library,
/// and budget types shared with `truepeak-core`.
use truepeak_core::{
    CacheIdentity,
    GainsOfTracksHeldInMemory,
    PrivacyCacheLibrary,
};
/// Import the shared callback the actor uses to report keystore notice events.
use crate::peakcache_events::KeystoreNoticeSink;
/// Import the shared quiet keystore source and retry clock types.
use super::keystore_retry::{
    KeystoreSource,
    RetryClock,
};

/// Import the actor state from the sibling module.
use super::actor::ActorState;
/// Import the work selector from the scheduling module.
use super::scheduling::{
    NextWork,
    next_work,
};
/// Import the queue types and wake sender from the service module.
use super::queues::passes_while_asleep;
/// Import the request and queue types the loop serves.
use super::{
    Read,
    SharedQueues,
    WakeSender,
};

/// Open the encrypted cache library at `root`.
pub(super) fn open_library(
    root: Option<PathBuf>,
    cleanup_legacy: bool,
    identity: CacheIdentity,
    cap: usize,
    transient: usize,
) -> Option<PrivacyCacheLibrary> {
    let Some(cache_dir) = root else {
        tracing::debug!("no cache root; running degraded (no persistence)");
        return None;
    };
    if cleanup_legacy && let Some(parent) = cache_dir.parent() {
        crate::peakcache::cleanup_legacy_plain_caches(parent);
    }
    match PrivacyCacheLibrary::open(&cache_dir, identity, cap, transient) {
        Ok(mut lib) => {
            // What:     Set the single-read page prefetch cap to the documented 512 KiB once for the opened library.
            // Why:      A page's records sit side by side so this one cap brings a whole page in with one read on any disk.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // lib.setReadSize(512 * 1024);
            // ```
            lib.set_read_size(truepeak_core::PRIVACY_CACHE_DEFAULT_READ_SIZE);
            return Some(lib);
        }
        Err(error) => {
            tracing::warn!(path = %cache_dir.display(), %error, "encrypted peak cache open failed; running degraded");
            return None;
        }
    }
}

/// Actor loop serving reads strictly ahead of writes and flushing automatically.
pub(super) fn run(
    root: Option<PathBuf>,
    cleanup_legacy: bool,
    keystore_source: KeystoreSource,
    keystore_is_test: bool,
    retry_clock: RetryClock,
    shared: Arc<SharedQueues>,
    events: KeystoreNoticeSink,
    gains: GainsOfTracksHeldInMemory,
    cap: usize,
    transient: usize,
) {
    let identity = crate::peakcache::cache_identity();
    // What:     Keep what opening the store takes, to be taken once. `Some` is the present form of `Option`,
    //           TypeScript's `T | undefined`.
    // Why:      A cache that sleeps opens no store: the first work that needs it does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let unopened: { root: string | undefined; cleanupLegacy: boolean } | undefined = { root, cleanupLegacy };
    // let transientNow = transient;
    // ```
    let mut unopened: Option<(Option<PathBuf>, bool)> = Some((root, cleanup_legacy));
    let mut transient_now: usize = transient;
    let wake_sender = WakeSender::from_shared(&shared);
    let mut actor = ActorState::new(
        None,
        keystore_source,
        keystore_is_test,
        retry_clock,
        events,
        wake_sender,
        gains,
        cap,
    );
    tracing::info!("encrypted peak cache actor started");
    loop {
        actor.poll_keystore_retry();
        let save_deadline = actor.save_deadline();
        let retry_deadline = actor.next_retry_deadline();
        let work: NextWork = next_work(
            &shared,
            save_deadline,
            retry_deadline,
            actor.read_ahead_wants_work(),
            actor.gain_fill_wants_work(),
            actor.preload_wants_work(),
            actor.relock_wants_work(),
        );
        // Work that needs the store is sent only by a cache that is awake, so the first of it opens the store.
        let needs_store: bool = match &work {
            NextWork::Read(request) => !passes_while_asleep(request),
            NextWork::WriteBatch(_) | NextWork::RelockUnit(_) => true,
            // A test's flush barrier takes the queued writes with it.
            #[cfg(test)]
            NextWork::FlushBarrier { pending_writes, .. } => !pending_writes.is_empty(),
            _ => false,
        };
        // `take` empties the `Option` and hands out what was in it, so the store is opened once.
        if needs_store && let Some((store_root, cleanup)) = unopened.take() {
            actor.library = open_library(store_root, cleanup, identity, actor.memory_cap, transient_now);
            tracing::info!(degraded = actor.library.is_none(), "encrypted peak cache store opened");
        }
        match work {
            NextWork::Read(request) => match request {
                Read::GetPath {
                    path,
                    reply,
                    wake,
                } => {
                    let _ = reply.send(actor.get_path(&path));
                    if let Some(thread) = wake {
                        thread.unpark();
                    }
                }
                Read::KnownPaths {
                    paths,
                    reply,
                } => {
                    let _ = reply.send(actor.known_paths(&paths));
                }
                Read::BeginListing => actor.begin_listing(),
                Read::TryFolderLocks {
                    folder,
                } => actor.try_folder_locks(&folder),
                Read::FinishListing {
                    reply,
                } => actor.finish_listing(reply),
                Read::WaitUnlocked {
                    reply,
                } => actor.wait_unlocked(reply),
                Read::WaitUnlockSettled {
                    reply,
                } => actor.wait_unlock_settled(reply),
                Read::AddPageListing {
                    pages,
                } => actor.add_page_listing(pages),
                Read::AddRescanListing {
                    pages,
                } => actor.add_rescan_listing(pages),
                Read::RemoveListings {
                    paths,
                } => actor.remove_listings(&paths),
                Read::RefreshListings {
                    listed,
                } => actor.refresh_listings(listed),
                Read::SetStartableTracks {
                    current,
                    page_anchor,
                    visible,
                } => actor.set_startable_tracks(current, page_anchor, visible),
                Read::SetMemoryCap {
                    cap: chosen_cap,
                    transient: chosen_transient,
                } => {
                    transient_now = chosen_transient;
                    actor.set_memory_cap(chosen_cap, chosen_transient);
                }
                Read::RecordGains {
                    entries,
                } => {
                    for (path, gain, kind) in &entries {
                        actor.record_music_folder_gain(path, *gain, *kind);
                    }
                }
                Read::ForgetGains {
                    paths,
                    ticket,
                    done,
                } => {
                    for path in &paths {
                        actor.forget_gain(path);
                    }
                    // `Ordering::Release` shows the dropped rows to whoever reads this number.
                    done.store(ticket, std::sync::atomic::Ordering::Release);
                }
                Read::LookupPage {
                    paths,
                    reply,
                    wake,
                } => {
                    let _ = reply.send(actor.lookup_page(&paths, true));
                    // What:     Unpark the waiting controller thread after the answer is in its channel.
                    // Why:      The controller loop picks the answer up on its next pass instead of parking until its fallback timeout.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (wake) wake.postWakeUp();
                    // ```
                    if let Some(thread) = wake {
                        thread.unpark();
                    }
                }
                #[cfg(test)]
                Read::SetReadAheadPaused {
                    paused,
                    reply,
                } => {
                    actor.set_read_ahead_paused(paused);
                    let _ = reply.send(());
                }
                #[cfg(test)]
                Read::DrainReadAhead {
                    reply,
                } => {
                    actor.drain_read_ahead();
                    let _ = reply.send(());
                }
                #[cfg(test)]
                Read::Stats {
                    reply,
                } => {
                    let _ = reply.send(actor.read_stats());
                }
                #[cfg(test)]
                Read::Flush {
                    reply,
                } => {
                    actor.flush();
                    let _ = reply.send(());
                }
                #[cfg(test)]
                Read::HoldActorForTest {
                    entered,
                    release,
                } => {
                    let _ = entered.send(());
                    let _ = release.recv();
                }
                #[cfg(test)]
                Read::SeedGainForTest {
                    path,
                    gain,
                    reply,
                } => {
                    actor.record_measured_gain(&path, gain);
                    let _ = reply.send(());
                }
                Read::SealSelected {
                    plaintext,
                    reply,
                    wake,
                } => {
                    let _ = reply.send(actor.seal_selected(&plaintext));
                    if let Some(thread) = wake {
                        thread.unpark();
                    }
                }
                Read::OpenSelected {
                    sealed,
                    reply,
                    wake,
                } => {
                    let _ = reply.send(actor.open_selected(&sealed));
                    if let Some(thread) = wake {
                        thread.unpark();
                    }
                }
                Read::UnlockKeystore {
                    reply,
                } => actor.unlock_keystore(reply),
                Read::OpaqueRef {
                    path,
                    reply,
                } => {
                    let _ = reply.send(actor.opaque_ref(&path));
                }
                Read::RetryUnlock => {
                    actor.retry_unlock();
                }
                Read::KeystoreInitialAnswer {
                    id,
                    answer,
                } => actor.receive_initial_keystore_answer(id, answer),
                Read::KeystoreRetryAnswer {
                    attempt,
                    answer,
                } => actor.receive_keystore_retry_answer(attempt, answer),
                #[cfg(test)]
                Read::KeystoreRetryTick {
                    reply,
                } => {
                    actor.poll_keystore_retry();
                    let _ = reply.send(());
                }
            },
            NextWork::ReadAhead => {
                let _ = actor.run_read_ahead_step();
            }
            NextWork::GainFill => actor.run_gain_fill_slice(),
            NextWork::Preload => actor.run_gain_preload(),
            NextWork::WriteBatch(batch) => actor.put_batch(batch),
            #[cfg(test)]
            NextWork::FlushBarrier {
                pending_writes,
                reply,
            } => {
                if !pending_writes.is_empty() {
                    actor.put_batch(pending_writes);
                }
                // What:     Flush now, or hold the test's reply until an in-flight unlock answer replays and saves.
                // Why:      writes that started a quiet ask are held until the worker answer opens the store.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // actor.flushOrDefer(reply);
                // ```
                actor.flush_or_defer(reply);
            }
            NextWork::RelockUnit(paths) => actor.start_relock_unit(paths),
            NextWork::RelockSlice => actor.run_relock_slice(),
            #[cfg(test)]
            NextWork::WriteBarrier {
                reply,
            } => {
                let _ = reply.send(());
            }
            NextWork::SaveTick => actor.flush(),
            NextWork::RetryTick => actor.poll_keystore_retry(),
            NextWork::Stop => {
                actor.flush();
                break;
            }
        }
    }
    tracing::info!("encrypted peak cache actor stopped");
}
