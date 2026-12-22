//! `wfwc service status`.

use wfwc_core::Result;
use wfwc_core::error::WfwcError;
use windows_service::service::{
    ServiceAccess,
    ServiceState,
};
use windows_service::service_manager::ServiceManagerAccess;

use crate::cmd_service::{
    SERVICE_NAME,
    manager,
};

pub fn status(json: bool) -> Result<()> {
    // Querying does not need elevation, so `wfwc service status` works from any
    // shell — which is the point of a status command.
    let manager = manager(ServiceManagerAccess::CONNECT)?;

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

    let status = service
        .query_status()
        .map_err(|e| return WfwcError::Invalid(format!("cannot query the service: {e}")))?;

    let state = format!("{:?}", status.current_state);

    if json {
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
    if let Some(pid) = status.process_id {
        outln!("  pid {pid}");
    }
    outln!("  logs {}", wfwc_core::config_store::log_dir().display());

    // Ask the service itself what it is doing. This is separate from the SCM's
    // view on purpose: the SCM knows the process is alive, not that it is
    // reconciling anything.
    match crate::ipc_client::call(&wfwc_core::ipc::Request::Status) {
        Some(wfwc_core::ipc::Response::Status {
            watches,
            rules,
            last_sweep_secs_ago,
        }) => {
            outln!("  watches  {watches}");
            outln!("  covered  {rules} executable(s) at the last sweep");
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
