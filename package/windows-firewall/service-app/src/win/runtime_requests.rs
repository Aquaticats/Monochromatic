//! What:
//!     Turning decoded pipe requests into read replies or applied changes on the runtime thread.
//! Why:
//!     Slow folder searches and signature reads run on worker threads with progress,
//!     while every state change still happens on the one runtime thread with rollback.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function handlePipeJob(runtime: Runtime, job: PipeJob): void
//! export function applyReadyChange(runtime: Runtime, change: PendingChange): void
//! ```

/// What:
///     `std::sync::{ atomic::{ AtomicBool, Ordering }, mpsc::Sender }` share the client-left flag
///     and channel senders with observation workers.
/// Why:
///     Observation workers hand changes back and stop when their client left before applying.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared cancellation flag and channel sender.
/// ```
use std::sync::{
    atomic::{
        AtomicBool,
        Ordering,
    },
    mpsc::Sender,
};
/// What:
///     `std::thread` runs slow observations off the state thread.
/// Why:
///     The runtime keeps answering other clients while a folder or signature is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Worker threads for slow observations.
/// ```
use std::thread;

/// What:
///     `wfwc_service_messages::{ Reply, Request }` are the request and reply values.
/// Why:
///     Each request maps to one final plain reply value,
///     with progress replies for slow work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Reply, Request } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::{
    Reply,
    Request,
};

/// What:
///     `wfwc_windows_access::{ apply_firewall_changes, firewall_rules, now_unix_seconds, set_refused_connections_recorded }`
///     read and change the Windows state for requests.
/// Why:
///     The runtime is the only thread that changes Windows firewall rules and recording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::{
    apply_firewall_changes,
    firewall_rules,
    now_unix_seconds,
    set_refused_connections_recorded,
};

/// What:
///     `crate::changes_types::ObservedTarget` is what the runtime saw for a change target.
/// Why:
///     Changing answers and ports compare the seen fact with this observation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ObservedTarget } from '../changes_types';
/// ```
use crate::changes_types::ObservedTarget;
/// What:
///     `crate::win::eventlog` writes plain failure records.
/// Why:
///     Failures reading Windows or turning recording on are logged there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { error } from './eventlog';
/// ```
use crate::win::eventlog;
/// What:
///     `crate::win::pipe::{ ChannelKind, JobReply, PipeJob }` is one decoded request,
///     its channel and reply kind.
/// Why:
///     Read and changing channels serve different request sets with progress and final replies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChannelKind, JobReply, PipeJob } from './pipe';
/// ```
use crate::win::pipe::{
    ChannelKind,
    JobReply,
    PipeJob,
};
/// What:
///     `crate::win::runtime::{ PendingChange, Runtime, RuntimeEvent }` is the runtime and its change completion event.
/// Why:
///     A worker sends its completed observation back to the runtime thread as one event.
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
///     `crate::win::runtime_confirm::spawn_confirm_observation` observes the pending file on a worker.
/// Why:
///     The confirmation request runs its slow file check off the runtime thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn_confirm_observation } from './runtime_confirm';
/// ```
use crate::win::runtime_confirm::spawn_confirm_observation;
/// What:
///     `crate::win::runtime_files::observe_target_with_progress` observes a change target with progress.
/// Why:
///     The worker reads folders and signatures outside the state thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { observeTargetWithProgress } from './runtime_files';
/// ```
use crate::win::runtime_files::observe_target_with_progress;
/// What:
///     `crate::win::runtime_reads::{ empty_lookup_input, handle_read_request }` answer read requests.
/// Why:
///     Read handling lives in a sibling file under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { emptyLookupInput, handleReadRequest } from './runtime_reads';
/// ```
use crate::win::runtime_reads::handle_read_request;

/// What:
///     `handle_pipe_job` answers one pipe request immediately or starts a slow observation.
/// Why:
///     Slow observations do not block the runtime loop or other clients.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handlePipeJob(runtime: Runtime, job: PipeJob): void
/// ```
pub fn handle_pipe_job(
    runtime: &mut Runtime,
    job: PipeJob,
) {
    if !crate::pipe_instance_order::take_request(job.taking.as_ref()) {
        return;
    }
    if job.channel == ChannelKind::Change
        && matches!(
            job.request,
            Request::PutAnswer { .. }
                | Request::PutAnswerOverRules { .. }
                | Request::OpenPort { .. }
                | Request::OpenPortOverRule { .. }
        )
    {
        spawn_change_observation(runtime, job);
        return;
    }
    if job.channel == ChannelKind::Change
        && matches!(job.request, Request::ConfirmPendingQuestion { .. })
    {
        spawn_confirm_observation(runtime, job);
        return;
    }
    let reply: Reply = match job.channel {
        ChannelKind::Read => handle_read_request(runtime, &job.request),
        ChannelKind::Change => handle_change_request(runtime, &job.request),
    };
    let _ = job.reply.send(JobReply::Final {
        reply,
    });
    runtime.sync_popup_with_question();
}

/// What:
///     `spawn_change_observation` observes a change target on a worker thread and reports progress.
/// Why:
///     A slow folder search or signature read keeps the runtime answering and the client informed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawnChangeObservation(runtime: Runtime, job: PipeJob): void
/// ```
fn spawn_change_observation(
    runtime: &Runtime,
    job: PipeJob,
) {
    let seen = match &job.request {
        Request::PutAnswer {
            seen,
            ..
        }
        | Request::PutAnswerOverRules {
            seen,
            ..
        }
        | Request::OpenPort {
            seen,
            ..
        }
        | Request::OpenPortOverRule {
            seen,
            ..
        } => seen.clone(),
        _ => return,
    };
    let mut worker_core = runtime.core.clone();
    let sender: Sender<RuntimeEvent> = runtime.sender.clone();
    let reply_sender: Sender<JobReply> = job.reply.clone();
    let cancelled = job.cancelled.clone();
    let client_handle = job.client_handle.clone();
    let request: Request = job.request;
    let _worker = thread::spawn(move || {
        let result = observe_target_with_progress(
            &mut worker_core,
            &seen,
            |found| {
                let _ = reply_sender.send(JobReply::Progress {
                    reply: Reply::StillSearching {
                        found,
                    },
                });
            },
            &cancelled,
        );
        if cancelled.load(Ordering::SeqCst) {
            return;
        }
        match result {
            Ok((observed, folder_scan)) => {
                let change = PendingChange {
                    request,
                    observed,
                    folder_scan,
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
                        reason: format!("cannot check what you saw: {reason}"),
                    },
                });
            }
        }
    });
}

/// What:
///     `apply_ready_change` applies one observed change on the runtime thread and answers its client.
/// Why:
///     The state change and Windows calls stay on the one owning thread after the slow read finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyReadyChange(runtime: Runtime, change: PendingChange): void
/// ```
pub fn apply_ready_change(
    runtime: &mut Runtime,
    change: PendingChange,
) {
    // What: Stop before applying when the client left or its flag already says so.
    // Why: A person who pressed Ctrl+C before the change was applied expects nothing to change.
    if change.cancelled.load(Ordering::SeqCst)
        || !crate::win::pipe_io::raw_handle_connected(change.client_handle.load(Ordering::SeqCst))
    {
        change.cancelled.store(true, Ordering::SeqCst);
        return;
    }
    for entry in change.signature_cache {
        let known: bool = runtime.core.data.signature_cache.iter().any(|existing| {
            return existing.path == entry.path
                && existing.size == entry.size
                && existing.modified_seconds == entry.modified_seconds;
        });
        if !known {
            runtime.core.data.signature_cache.push(entry);
        }
    }
    let reply: Reply = apply_change_with_observed(
        runtime,
        &change.request,
        &change.observed,
        change.folder_scan,
    );
    let _ = change.reply.send(JobReply::Final {
        reply,
    });
    runtime.sync_popup_with_question();
}

/// What:
///     `handle_change_request` answers immediate changing requests with no slow observation.
/// Why:
///     Delete,
///     change,
///     undo and recording switch need no folder walk or signature read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleChangeRequest(runtime: Runtime, request: Request): Reply
/// ```
fn handle_change_request(
    runtime: &mut Runtime,
    request: &Request,
) -> Reply {
    if matches!(request, Request::SwitchRecordingOn) {
        return switch_recording_on(runtime);
    }
    return apply_change_with_observed(runtime, request, &ObservedTarget::Missing, None);
}

/// What:
///     `apply_change_with_observed` applies one change with rollback of both state and Windows rules.
/// Why:
///     A failed save after Windows changed is taken back so the next start cannot return or lose it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyChangeWithObserved(runtime: Runtime, request: Request, observed: ObservedTarget, folderScan: PresentFile[] | null): Reply
/// ```
fn apply_change_with_observed(
    runtime: &mut Runtime,
    request: &Request,
    observed: &ObservedTarget,
    folder_scan: Option<Vec<wfwc_rule_core::PresentFile>>,
) -> Reply {
    let now: i64 = match now_unix_seconds() {
        Ok(now) => now,
        Err(error) => {
            return Reply::Refused {
                reason: format!("cannot read the clock: {error}"),
            };
        }
    };
    let existing = match firewall_rules() {
        Ok(existing) => existing,
        Err(error) => {
            let message: String = format!("cannot read the Windows firewall rules: {error}");
            eventlog::error(&message);
            return Reply::Refused {
                reason: message,
            };
        }
    };
    if let Request::ConfirmPendingQuestion {
        number,
    } = request
    {
        return runtime.confirm_permission(*number, observed, existing.as_slice(), now);
    }
    let snapshot = runtime.core.data.clone();
    let outcome = runtime.core.apply_change(
        request,
        observed,
        folder_scan,
        existing.as_slice(),
        now,
        runtime.boot_id,
    );
    let Some(plan) = outcome.plan else {
        if runtime.core.data != snapshot {
            runtime.dirty = true;
            if let Err(error) = runtime.save_state_now() {
                eventlog::error(&error);
            }
        }
        return outcome.reply;
    };
    if plan.additions.is_empty() && plan.removals.is_empty() {
        runtime.core.finish_plan(&plan);
        runtime.dirty = true;
        if let Err(error) = runtime.save_state_now() {
            runtime.core.data = snapshot;
            eventlog::error(&error);
            return Reply::Refused {
                reason: format!("nothing was changed: cannot save the service state: {error}"),
            };
        }
        runtime.ensure_watcher();
        return outcome.reply;
    }
    runtime.core.prepare_plan(&plan);
    runtime.dirty = true;
    if let Err(error) = runtime.save_state_now() {
        runtime.core.data = snapshot;
        eventlog::error(&error);
        return Reply::Refused {
            reason: format!("nothing was changed: cannot save the service state: {error}"),
        };
    }
    if let Err(error) = apply_firewall_changes(&plan.additions, &plan.removals) {
        runtime.core.data = snapshot;
        runtime.dirty = true;
        if let Err(save_error) = runtime.save_state_now() {
            eventlog::error(&save_error);
        }
        return Reply::Refused {
            reason: format!("nothing was changed: Windows refused the change: {error}"),
        };
    }
    runtime.core.finish_plan(&plan);
    runtime.dirty = true;
    if let Err(error) = runtime.save_state_now() {
        runtime.core.data = snapshot;
        runtime.dirty = true;
        if let Err(rollback_error) = apply_firewall_changes(&plan.removals, &plan.additions) {
            eventlog::error(&format!(
                "taking the change back after a state save failure failed: {rollback_error}"
            ));
        }
        if let Err(restore_error) = runtime.save_state_now() {
            eventlog::error(&restore_error);
        }
        return Reply::Refused {
            reason: format!("nothing was changed: cannot save the service state: {error}"),
        };
    }
    runtime.ensure_watcher();
    return outcome.reply;
}

/// What:
///     `switch_recording_on` turns on Windows' refused-connection recording and saves the state flag.
/// Why:
///     Reading refusals only works when Windows records them,
///     and the person asked for this one switch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function switchRecordingOn(runtime: Runtime): Reply
/// ```
fn switch_recording_on(runtime: &mut Runtime) -> Reply {
    if let Err(error) = set_refused_connections_recorded(true) {
        let message: String =
            format!("cannot turn on Windows' refused-connection recording: {error}");
        return Reply::Refused {
            reason: message,
        };
    }
    runtime.core.set_recording(true);
    runtime.dirty = true;
    if let Err(error) = runtime.save_state_now() {
        runtime.core.set_recording(false);
        eventlog::error(&error);
        return Reply::Refused {
            reason: format!("recording could not be saved: {error}"),
        };
    }
    let now: i64 = now_unix_seconds().unwrap_or(0);
    let windows_lets: Option<bool> = crate::win::runtime_reads::windows_lets_programs_out();
    return Reply::ServiceState {
        state: runtime.core.state_view(now, runtime.boot_id, windows_lets),
    };
}
