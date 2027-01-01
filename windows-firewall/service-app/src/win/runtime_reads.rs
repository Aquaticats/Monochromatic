//! What:
//!     The read-channel request handling of the runtime.
//! Why:
//!     Read replies live in a sibling file under the repository line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function handleReadRequest(runtime: Runtime, request: Request): Reply
//! ```

/// What:
///     `crate::waiting_program_views::waiting_program_views` keeps only port,
///     program and service for the asked listeners.
/// Why:
///     The reply row carries nothing more than those three things.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitingProgramViews } from '../waiting_program_views';
/// ```
use crate::waiting_program_views::waiting_program_views;
/// What:
///     `crate::win::runtime::Runtime` is the runtime state the read request reads.
/// Why:
///     Reads update the signature cache and stopped pruning in the core.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Runtime } from './runtime';
/// ```
use crate::win::runtime::Runtime;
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
///     `wfwc_service_messages::{ Reply, Request }` are the read request and reply values.
/// Why:
///     Read replies return one plain value.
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
///     `wfwc_windows_access::now_unix_seconds` reads the current clock.
/// Why:
///     Remaining times and expired refusals use the service clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { nowUnixSeconds } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::now_unix_seconds;

/// What:
///     `empty_lookup_input` builds lookup sources with every list empty.
/// Why:
///     Non-word read requests never touch Windows program lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function emptyLookupInput(): LookupInput
/// ```
pub(crate) fn empty_lookup_input() -> LookupInput {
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
///     `windows_lets_programs_out` reads whether Windows lets a program nobody decided about go out on this PC.
/// Why:
///     The undo sentence must say what Windows does on this PC,
///     including when Windows Firewall is off or local rules are overruled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsLetsProgramsOut(): boolean | undefined
/// ```
pub(crate) fn windows_lets_programs_out() -> Option<bool> {
    let state = match wfwc_windows_access::firewall_policy_state() {
        Ok(state) => state,
        Err(error) => {
            crate::win::eventlog::error(&format!(
                "cannot read the firewall state for undo: {error}"
            ));
            return None;
        }
    };
    let firewall_off: bool = (state.active_domain && !state.domain_enabled)
        || (state.active_private && !state.private_enabled)
        || (state.active_public && !state.public_enabled);
    return Some(state.outbound_allows_without_rule || firewall_off);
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
pub(crate) fn handle_read_request(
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
    let windows_lets: Option<bool> = match request {
        Request::ReadState => windows_lets_programs_out(),
        _ => None,
    };
    if let Request::ReadWaitingProgram {
        port,
        protocol,
    } = request
    {
        // `match` turns a failed port read into a refusal naming the error.
        return match wfwc_windows_access::listening_ports() {
            Ok(listeners) => Reply::WaitingProgram {
                listeners: waiting_program_views(listeners.as_slice(), *port, *protocol),
            },
            Err(error) => Reply::Refused {
                reason: format!("cannot read the listening ports: {error}"),
            },
        };
    }
    if let Request::ResolveWord {
        word,
        ..
    } = request
    {
        let input: LookupInput = build_lookup_input(&mut runtime.core, word.as_str());
        let reply: Reply = runtime
            .core
            .read_request(request, input, now, runtime.boot_id, None);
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
    let reply: Reply = runtime.core.read_request(
        request,
        empty_lookup_input(),
        now,
        runtime.boot_id,
        windows_lets,
    );
    if runtime.core.data.stopped.entries.len() != stopped_before {
        runtime.dirty = true;
    }
    return reply;
}
