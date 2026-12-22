//! What:
//!     Turning decoded pipe requests into read replies or applied changes on the runtime thread.
//! Why:
//!     Every request checks what is true now,
//!     saves wanted state before Windows changes,
//!     and rolls stored state back when Windows refuses the change.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function handlePipeJob(runtime: Runtime, job: PipeJob): void
//! ```

/// What:
///     `std::time::{ Duration, Instant }` schedule pop-up wait deadlines.
/// Why:
///     A waiting reader gets a `None` reply after at most ten seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Wall-clock deadlines for waiting readers.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///     `wfwc_rule_core::LookupInput` is the lookup source bundle passed to the read request.
/// Why:
///     Non-word read requests pass empty sources without reading Windows sources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LookupInput } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::LookupInput;
/// What:
///     `wfwc_service_messages::{ MESSAGE_TIME_LIMIT_SECONDS, Reply, Request }` are the request and reply values and wait cap.
/// Why:
///     Each request maps to exactly one plain reply value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MESSAGE_TIME_LIMIT_SECONDS, Reply, Request } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::{
    MESSAGE_TIME_LIMIT_SECONDS,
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
///     `crate::changes::ObservedTarget` is what the runtime saw for a change target.
/// Why:
///     Changing answers and ports compare the seen fact with this observation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ObservedTarget } from '../changes';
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
///     `crate::win::pipe::{ ChannelKind, PipeJob }` is one decoded request and its channel.
/// Why:
///     Read and changing channels serve different request sets and replies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChannelKind, PipeJob } from './pipe';
/// ```
use crate::win::pipe::{
    ChannelKind,
    PipeJob,
};
/// What:
///     `crate::win::runtime::{ Runtime, Waiter }` is the service runtime and one waiting pop-up reader.
/// Why:
///     Request handling mutates the runtime's core,
///     state and waiter list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Runtime, Waiter } from './runtime';
/// ```
use crate::win::runtime::{
    Runtime,
    Waiter,
};
/// What:
///     `crate::win::runtime_files::observe_target` reads the target a change names before changing it.
/// Why:
///     A change acts only when the target still matches what the person saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { observeTarget } from './runtime_files';
/// ```
use crate::win::runtime_files::observe_target;
/// What:
///     `crate::win::runtime_lookup::{ build_lookup_input, enrich_resolved_word }` fill the word lookup sources.
/// Why:
///     Word resolution reads Windows sources and adds signers only to the matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildLookupInput, enrichResolvedWord } from './runtime_lookup';
/// ```
use crate::win::runtime_lookup::{
    build_lookup_input,
    enrich_resolved_word,
};

/// What:
///     `empty_lookup_input` builds lookup sources with every list empty.
/// Why:
///     Non-word read requests never touch Windows program lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function emptyLookupInput(): LookupInput
/// ```
fn empty_lookup_input() -> LookupInput {
    return LookupInput {
        refused: Vec::new(),
        running: Vec::new(),
        app_paths: Vec::new(),
        start_menu: Vec::new(),
        last_shown: Vec::new(),
        existing_paths: Vec::new(),
    };
}

/// What:
///     `handle_pipe_job` answers one pipe request,
///     keeping pop-up waits asynchronous.
/// Why:
///     A waiting reader does not block the runtime loop or other clients.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handlePipeJob(runtime: Runtime, job: PipeJob): void
/// ```
pub fn handle_pipe_job(
    runtime: &mut Runtime,
    job: PipeJob,
) {
    if job.channel == ChannelKind::Read
        && let Request::WaitUndecided {
            timeout_millis,
        } = job.request
    {
        handle_wait_undecided(runtime, timeout_millis, job.reply);
        return;
    }
    let reply: Reply = match job.channel {
        ChannelKind::Read => handle_read_request(runtime, &job.request),
        ChannelKind::Change => handle_change_request(runtime, &job.request),
    };
    let _ = job.reply.send(reply);
}

/// What:
///     `handle_wait_undecided` answers at once with a queued event or adds a waiter with a deadline.
/// Why:
///     The pop-up reader waits for an undecided refusal without holding a runtime thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleWaitUndecided(runtime: Runtime, timeoutMillis: number, reply: Sender<Reply>): void
/// ```
fn handle_wait_undecided(
    runtime: &mut Runtime,
    timeout_millis: u64,
    reply: std::sync::mpsc::Sender<Reply>,
) {
    if let Some(event) = runtime.core.take_undecided() {
        let _ = reply.send(Reply::Undecided {
            event: Some(event),
        });
        return;
    }
    if timeout_millis == 0 {
        let _ = reply.send(Reply::Undecided {
            event: None,
        });
        return;
    }
    let cap_millis: u64 = MESSAGE_TIME_LIMIT_SECONDS * 1000;
    let wait_millis: u64 = std::cmp::min(timeout_millis, cap_millis);
    runtime.waiters.push(Waiter {
        deadline: Instant::now() + Duration::from_millis(wait_millis),
        reply,
    });
}

/// What:
///     `handle_read_request` answers state,
///     stopped,
///     answers and word-resolution requests.
/// Why:
///     Reads never change Windows rules and return plain reply values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleReadRequest(runtime: Runtime, request: Request): Reply
/// ```
fn handle_read_request(
    runtime: &mut Runtime,
    request: &Request,
) -> Reply {
    let now: i64 = match now_unix_seconds() {
        Ok(now) => now,
        Err(error) => {
            return Reply::Refused {
                reason: format!("cannot read the clock: {error}"),
            };
        }
    };
    if let Request::ResolveWord {
        word,
        ..
    } = request
    {
        let input: LookupInput = build_lookup_input(&mut runtime.core, word.as_str());
        let reply: Reply = runtime
            .core
            .read_request(request, input, now, runtime.boot_id);
        if let Reply::Resolved {
            resolved,
        } = reply
        {
            let enriched = enrich_resolved_word(&mut runtime.core, resolved);
            runtime.dirty = true;
            return Reply::Resolved {
                resolved: enriched,
            };
        }
        return reply;
    }
    let stopped_before: usize = runtime.core.data.stopped.entries.len();
    let reply: Reply =
        runtime
            .core
            .read_request(request, empty_lookup_input(), now, runtime.boot_id);
    if runtime.core.data.stopped.entries.len() != stopped_before {
        runtime.dirty = true;
    }
    return reply;
}

/// What:
///     `handle_change_request` checks recording switches and applies every other change with rollback.
/// Why:
///     A failed or stale change leaves stored state and Windows rules exactly as they were.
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
    let now: i64 = match now_unix_seconds() {
        Ok(now) => now,
        Err(error) => {
            return Reply::Refused {
                reason: format!("cannot read the clock: {error}"),
            };
        }
    };
    let (observed, folder_scan) = match request {
        Request::PutAnswer {
            seen,
            ..
        }
        | Request::OpenPort {
            seen,
            ..
        } => match observe_target(&mut runtime.core, seen) {
            Ok(observed) => observed,
            Err(error) => {
                return Reply::Refused {
                    reason: format!("cannot check what you saw: {error}"),
                };
            }
        },
        _ => (ObservedTarget::Missing, None),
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
    let snapshot = runtime.core.data.clone();
    let outcome = runtime.core.apply_change(
        request,
        &observed,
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
        eventlog::error(&error);
        return Reply::Refused {
            reason: format!(
                "the change was made but the service state could not be saved: {error}"
            ),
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
        eventlog::error(&error);
        return Reply::Refused {
            reason: format!(
                "recording was turned on but the service state could not be saved: {error}"
            ),
        };
    }
    let now: i64 = now_unix_seconds().unwrap_or(0);
    return Reply::ServiceState {
        state: runtime.core.state_view(now, runtime.boot_id),
    };
}
