//! The true-peak service actor thread and its event loop.
//!
//! The loop waits on the shared queues for the next read,
//!  mutation,
//!  flush barrier,
//!  save deadline,
//!  or shutdown.
//! It opens the encrypted cache library and runs the actor until the handle is dropped.

/// Import the path buffer for the cache root directory.
use std::path::PathBuf;
/// Import shared ownership for the queue handle.
use std::sync::Arc;

/// Import shared encrypted peak-cache types and the gain table from `truepeak-core`.
use truepeak_core::{
    CacheIdentity,
    GainsOfTracksHeldInMemory,
    KeystoreAnswer,
    KeystoreRetryClock,
    default_policy,
    stack_id,
};

/// Import the shared queue types and mutation variants.
use crate::service::{
    Read,
    SharedQueues,
};
/// Import the quiet keystore source,
/// answer sink and worker answer type.
use crate::service_keystore::{
    KeystoreAnswerSink,
    KeystoreSource,
    KeystoreWorkerAnswer,
};
/// Import the actor's mutable state.
use crate::service_actor::ActorState;
/// Library opening and legacy-file cleanup for the service run.
#[path = "service_run_open.rs"]
mod open;
/// Selection of the actor's next read,
/// mutation,
/// timer or shutdown work.
#[path = "service_run_next_work.rs"]
mod next_work_choice;
/// Import the next-work event type selected for the actor loop.
use next_work_choice::NextWork;

/// Re-export the stable decode-stack description for the service's host tests.
pub(crate) use crate::decoder_stack_description::DECODER_STACK_DESCRIPTION;

/// Hash the decoder-stack description with the shared crate's `stack_id`.
fn decoder_stack_id() -> u64 {
    return stack_id(DECODER_STACK_DESCRIPTION);
}

/// Cache identity of the Android service,
/// shared with host tests of the actor.
pub(crate) fn android_identity() -> CacheIdentity {
    return default_policy().cache_identity(decoder_stack_id());
}

/// Actor loop serving reads ahead of mutations and debouncing saves.
pub(crate) fn run(
    cache_root: PathBuf,
    initial_answer: KeystoreAnswer,
    keystore_known: bool,
    source: KeystoreSource,
    shared: Arc<SharedQueues>,
    cap: usize,
    transient: usize,
    gain_table: GainsOfTracksHeldInMemory,
) {
    let identity = android_identity();
    let library = open::open_library(&cache_root, identity, cap, transient);
    let sink_shared = Arc::clone(&shared);
    #[cfg_attr(
        dylint_lib = "monochromatic_lint_closure",
        expect(
            avoidable_closure,
            reason = "the sink Arc keeps the closure and its shared queue owner for the actor's lifetime, while the callee's generic parameter has no 'static bound; see doc/closure-lint-suppressions.md"
        )
    )]
    let sink: KeystoreAnswerSink = Arc::new(move |worker_answer: KeystoreWorkerAnswer| {
        let read = match worker_answer {
            KeystoreWorkerAnswer::Initial {
                id,
                outcome,
            } => Read::KeystoreInitialAnswer {
                id,
                outcome,
            },
            KeystoreWorkerAnswer::Retry {
                attempt,
                outcome,
            } => Read::KeystoreRetryAnswer {
                attempt,
                outcome,
            },
            KeystoreWorkerAnswer::Late {
                attempt,
                outcome,
            } => Read::KeystoreLateAnswer {
                attempt,
                outcome,
            },
            KeystoreWorkerAnswer::Seal {
                attempt,
                secret,
                sealed,
            } => Read::KeystoreSealFinished {
                attempt,
                secret,
                sealed,
            },
        };
        sink_shared.push_read(read);
    });
    let mut actor = ActorState::new_with_gain_table(
        library,
        initial_answer,
        keystore_known,
        source,
        KeystoreRetryClock::production(),
        sink,
        gain_table,
        cap,
        transient,
    );
    if !keystore_known {
        actor.begin_initial_keystore_ask();
    }
    tracing::info!(degraded = actor.library.is_none(), "truepeak service actor started");
    loop {
        actor.poll_keystore_retry();
        let keystore_deadline = actor.next_keystore_deadline();
        match next_work_choice::next_work(
            &shared,
            actor.save_deadline(),
            keystore_deadline,
            actor.has_pending_gain_fill(),
            actor.has_pending_read_ahead(),
        ) {
            NextWork::Read(request) => match request {
                Read::Get {
                    unit,
                    listed,
                    reply,
                } => {
                    let _ = reply.send(actor.get(&unit, &listed));
                }
                Read::GetPage {
                    unit,
                    listed,
                    screen,
                    reply,
                } => {
                    let _ = reply.send(actor.get_page_reply(&unit, &listed, screen));
                }
                Read::PageAhead {
                    unit,
                    listed,
                    screen,
                    reply,
                } => {
                    actor.queue_read_ahead(&unit, &listed, screen, reply);
                }
                Read::RegisterView {
                    payload,
                    reply,
                } => {
                    let _ = reply.send(actor.register_view(payload));
                }
                Read::SealSelected {
                    plaintext,
                    reply,
                } => {
                    let _ = reply.send(actor.seal_selected(&plaintext));
                }
                Read::OpenSelected {
                    sealed,
                    wait_for_unlock,
                    reply,
                } => {
                    actor.open_selected_request(sealed, wait_for_unlock, reply);
                }
                Read::WalkEnded {
                    unit,
                } => actor.walk_ended(&unit),
                Read::AwaitUnlocked {
                    reply,
                } => actor.await_unlocked_request(reply),
                Read::Flush {
                    reply,
                } => {
                    actor.flush();
                    let _ = reply.send(());
                }
                Read::KeystoreInitialAnswer {
                    id,
                    outcome,
                } => actor.receive_keystore_initial_outcome(id, outcome),
                Read::KeystoreRetryAnswer {
                    attempt,
                    outcome,
                } => actor.receive_keystore_retry_outcome(attempt, outcome),
                Read::KeystoreLateAnswer {
                    attempt,
                    outcome,
                } => actor.receive_keystore_late_answer(attempt, outcome),
                Read::KeystoreSealFinished {
                    attempt,
                    secret,
                    sealed,
                } => actor.receive_keystore_seal_finished(attempt, secret, sealed),
                Read::MusicFolderLevels {
                    levels,
                } => actor.record_music_folder_levels(&levels),
                Read::MusicFolderForgotten {
                    uris,
                } => actor.forget_music_folder_levels(&uris),
                Read::SetStartableTracks {
                    request: startable,
                } => actor.set_startable_request(startable),
                Read::SetMemoryLimit {
                    megabytes,
                } => actor.set_memory_limit(megabytes),
                #[cfg(test)]
                Read::Hold {
                    started,
                    release,
                } => {
                    let _ = started.send(());
                    let _ = release.recv();
                }
            },
            NextWork::Mutation(mutation) => actor.apply_mutation(mutation),
            NextWork::FlushBarrier {
                pending,
                reply,
            } => {
                for mutation in pending {
                    actor.apply_mutation(mutation);
                }
                actor.flush();
                let _ = reply.send(());
            }
            NextWork::FolderLocks(report) => actor.try_folder_locks_report(&report.folder, &report.files),
            NextWork::PageReadAhead => actor.run_read_ahead_step(),
            NextWork::GainTableStep => actor.run_gain_table_step(),
            NextWork::SaveTick => actor.flush(),
            NextWork::KeystoreRetryTick => actor.poll_keystore_retry(),
            NextWork::Stop => {
                actor.flush();
                break;
            }
        }
        // What:     Publish the actor's unlocked state and drop queued folder reports once a lock opens.
        // Why:      The handle answers an open cache without reading arrays, and queued reports cost nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // shared.setCacheOpen(actor.unlocked);
        // ```
        shared.set_cache_open(actor.unlocked);
    }
    tracing::info!("truepeak service actor stopped");
}
