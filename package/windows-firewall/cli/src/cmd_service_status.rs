//! What:
//! `wfwc service status` reports whether the background service is installed and what it is doing.
//! Why:
//! a person needs to know whether folder rules are being reconciled before asking for help.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function status(json: boolean): void;
//! ```

/// What:
/// imports `Result`,
/// the crate's success-or-error return type.
/// Why:
/// querying the service or asking it over IPC can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // failures throw.
/// ```
use wfwc_core::Result;

/// What:
/// imports `WfwcError`,
/// the crate's error enum whose `Invalid` variant wraps a user-facing message.
/// Why:
/// a status query failure needs one clear message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WfwcError } from './error';
/// ```
use wfwc_core::error::WfwcError;

/// What:
/// imports `ServiceAccess` and `ServiceState` from `windows-service`;
/// they name the requested permission and the service's lifecycle state.
/// Why:
/// querying needs `QUERY_STATUS` and the state is compared to `Running`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceAccess, ServiceState } from 'windows-service';
/// ```
use windows_service::service::{
    ServiceAccess,
    ServiceState,
};

/// What:
/// imports `ServiceManagerAccess`,
/// the permission bit requested when opening the service manager.
/// Why:
/// connecting to the service manager is enough to ask about one service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceManagerAccess } from 'windows-service';
/// ```
use windows_service::service_manager::ServiceManagerAccess;

/// What:
/// imports `SERVICE_NAME` and `manager` from the sibling service command module.
/// Why:
/// status opens the same named service through the same helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVICE_NAME, manager } from './cmd_service';
/// ```
use crate::cmd_service::{
    SERVICE_NAME,
    manager,
};

/// What:
/// `fn status` prints the service's installed state,
/// SCM state and last reported activity.
/// Why:
/// the person can see whether the service is missing,
/// stopped or serving without opening services.msc.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function status(json: boolean): void;
/// ```
pub fn status(json: bool) -> Result<()> {
    // Querying does not need elevation, so `wfwc service status` works from any
    // shell — which is the point of a status command.
    // `manager(ServiceManagerAccess::CONNECT)?` borrows no values and returns early on failure.
    let manager = manager(ServiceManagerAccess::CONNECT)?;

    // What: `match manager.open_service(SERVICE_NAME, ServiceAccess::QUERY_STATUS)` extracts `Ok(s)` or handles `Err(_)`; `s` is the service handle.
    // Why: a missing service registration is a normal answer, not a command failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const service = tryOpenService(manager, SERVICE_NAME); if (!service) { ... return; }
    // ```
    let service = match manager.open_service(SERVICE_NAME, ServiceAccess::QUERY_STATUS) {
        Ok(s) => s,
        Err(_) => {
            if json {
                outln!(r#"{{"installed":false}}"#);
            } else {
                outln!("the background service is not installed");
                outln!("\n`wfwc setup` installs it");
                outln!("without it, `wfwc sync` still reconciles on demand");
            }
            return Ok(());
        }
    };

    // What: `.query_status().map_err(|e| return WfwcError::Invalid(format!(...)))?` asks the SCM for state and maps any error to our own message; `?` returns early.
    // Why: the rest of the function needs the live status value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = queryStatus(service); // throws Error on failure
    // ```
    let status = service
        .query_status()
        .map_err(|e| return WfwcError::Invalid(format!("cannot query the service: {e}")))?;

    // `format!("{:?}", status.current_state)` renders the enum's debug name as a string for JSON and display.
    let state = format!("{:?}", status.current_state);

    if json {
        // What: `.process_id.map(|p| return p.to_string()).unwrap_or_else(|| return "null".into())` converts an optional pid to JSON text or the word `null`; `.into()` converts the string literal to `String`.
        // Why: JSON needs a number or null, not an omitted field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // outln(`{"installed":true,"state":"${state}","pid":${status.processId ?? 'null'}}`);
        // ```
        outln!(
            r#"{{"installed":true,"state":"{}","pid":{}}}"#,
            state,
            status
                .process_id
                .map(|p| return p.to_string())
                .unwrap_or_else(|| return "null".into())
        );
        return Ok(());
    }

    outln!("service `{SERVICE_NAME}`: {state}");
    // `if let Some(pid) = status.process_id` runs only when the SCM reported a process id.
    if let Some(pid) = status.process_id {
        outln!("  pid {pid}");
    }
    outln!("  logs {}", wfwc_core::config_store::log_dir().display());

    // Ask the service itself what it is doing. This is separate from the SCM's
    // view on purpose: the SCM knows the process is alive, not that it is
    // reconciling anything.
    // What: `match crate::ipc_client::call(&wfwc_core::ipc::Request::Status)` borrows a status request and matches the optional reply; `Some(Response::Status { ... })` destructures the fields.
    // Why: the service's own view reports watch and rule counts that the SCM cannot know.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reply = call({ kind: 'Status' });
    // if (reply?.kind === 'Status') { ... }
    // ```
    match crate::ipc_client::call(&wfwc_core::ipc::Request::Status) {
        Some(wfwc_core::ipc::Response::Status {
            watches,
            rules,
            last_sweep_secs_ago,
        }) => {
            outln!("  watches  {watches}");
            outln!("  covered  {rules} executable(s) at the last sweep");
            // `match last_sweep_secs_ago` prints the age or the not-yet word for `None`.
            match last_sweep_secs_ago {
                Some(age) => outln!("  swept    {age}s ago"),
                None => outln!("  swept    not yet"),
            }
        }
        Some(wfwc_core::ipc::Response::Error {
            message,
        }) => {
            outln!("  (the service reported: {message})");
        }
        _ if status.current_state == ServiceState::Running => {
            // The pipe's DACL admits only LocalSystem and Administrators, so an
            // unelevated caller reaching a running service will land here. That
            // is by design, and worth saying rather than looking like a fault.
            outln!(
                "  (no reply on {} — run elevated for the service's own view)",
                wfwc_core::ipc::PIPE_NAME
            );
        }
        _ => {}
    }

    return Ok(());
}
