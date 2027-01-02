//! What:
//!     Observing the pending pop-up question's file again on a worker before applying a confirmed answer.
//! Why:
//!     The confirmation observation lives in a sibling file under the repository code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function spawnConfirmObservation(runtime: Runtime, job: PipeJob): void
//! ```

/// What:
///     `crate::win::pipe::{ JobReply, PipeJob }` is the decoded request and its reply channel.
/// Why:
///     The worker sends its final reply or a failed observation with this job's channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { JobReply, PipeJob } from './pipe';
/// ```
use crate::win::pipe::{
    JobReply,
    PipeJob,
};
/// What:
///     `crate::win::runtime::{ PendingChange, Runtime, RuntimeEvent }` is the runtime and its change completion event.
/// Why:
///     The worker hands the observed change back to the runtime thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PendingChange, Runtime, RuntimeEvent } from './runtime';
/// ```
use crate::win::runtime::{
    PendingChange,
    Runtime,
    RuntimeEvent,
};
/// What:
///     `crate::win::runtime_files::observe_target_with_progress` observes the asked file.
/// Why:
///     The confirmation path uses the same seen-fact observation as other changing requests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { observe_target_with_progress } from './runtime_files';
/// ```
use crate::win::runtime_files::observe_target_with_progress;
/// What:
///     `std::sync::{ Arc, atomic::{ AtomicBool, AtomicUsize, Ordering }, mpsc::Sender }` share cancellation
///     and channel senders.
/// Why:
///     The worker reports its observation back to the runtime and honours a client that left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared atomic flag, raw handle and channel sender.
/// ```
use std::sync::{
    Arc,
    atomic::{
        AtomicBool,
        AtomicUsize,
        Ordering,
    },
    mpsc::Sender,
};
/// What:
///     `std::thread` runs the confirmation observation off the state thread.
/// Why:
///     Reading the file again must not block other pipe clients.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Worker thread for the slow observation.
/// ```
use std::thread;
/// What:
///     `wfwc_service_messages::{ Reply, Request }` are the request and reply values.
/// Why:
///     The worker matches the pending confirmation request and refuses unreadable files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Reply, Request } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    Reply,
    Request,
};

/// What:
///     `spawn_confirm_observation` checks the pending question's file again on a worker before applying its answer.
/// Why:
///     A permission confirmation observes the file again without blocking the state thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawnConfirmObservation(runtime: Runtime, job: PipeJob): void
/// ```
pub(crate) fn spawn_confirm_observation(
    runtime: &Runtime,
    job: PipeJob,
) {
    let number: u64 = match &job.request {
        Request::ConfirmPendingQuestion {
            number,
        } => *number,
        _ => return,
    };
    let pending = match &runtime.core.pending_permission {
        Some(pending) if pending.number == number => pending.clone(),
        _ => {
            let _ = job.reply.send(JobReply::Final {
                reply: Reply::Refused {
                    reason: "no pop-up question with that number waits for permission".to_string(),
                },
            });
            return;
        }
    };
    let seen = wfwc_service_messages::SeenTarget::Program {
        path: pending.event.program.clone(),
        signer: pending.signer.clone(),
    };
    let mut worker_core = runtime.core.clone();
    let sender: Sender<RuntimeEvent> = runtime.sender.clone();
    let reply_sender: Sender<JobReply> = job.reply.clone();
    let cancelled: Arc<AtomicBool> = job.cancelled.clone();
    let client_handle: Arc<AtomicUsize> = job.client_handle.clone();
    let request: Request = job.request;
    let _worker = thread::spawn(move || {
        let result = observe_target_with_progress(
            &mut worker_core,
            &seen,
            |_found| {},
            &cancelled,
        );
        if cancelled.load(Ordering::SeqCst) {
            return;
        }
        match result {
            Ok((observed, _folder_scan)) => {
                let change = PendingChange {
                    request,
                    observed,
                    folder_scan: None,
                    signature_cache: worker_core.data.signature_cache,
                    reply: reply_sender,
                    cancelled,
                    client_handle,
                };
                let _ = sender.send(RuntimeEvent::ChangeReady {
                    change: Box::new(change),
                });
            }
            Err(reason) => {
                let _ = reply_sender.send(JobReply::Final {
                    reply: Reply::Refused {
                        reason: format!(
                            "cannot check the program for the permission answer: {reason}"
                        ),
                    },
                });
            }
        }
    });
}
