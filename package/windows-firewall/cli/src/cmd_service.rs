//! `wfwc service install|uninstall|start|stop|status`
//!
//! Registering,
//! configuring,
//! and controlling the SCM entry for `wfwc-svc.exe`.

use std::ffi::OsString;
use std::time::Duration;

use wfwc_core::Result;
use wfwc_core::elevation::is_elevated;
use wfwc_core::error::WfwcError;
use windows_service::service::{
    ServiceAccess,
    ServiceAction,
    ServiceActionType,
    ServiceErrorControl,
    ServiceFailureActions,
    ServiceFailureResetPeriod,
    ServiceInfo,
    ServiceStartType,
    ServiceState,
    ServiceType,
};
use windows_service::service_manager::{
    ServiceManager,
    ServiceManagerAccess,
};

use crate::event_source::{
    register_event_source,
    unregister_event_source,
};

pub const SERVICE_NAME: &str = "wfwc";
const DISPLAY_NAME: &str = "wfwc directory firewall";
const DESCRIPTION: &str = "Keeps Windows Firewall rules in sync with the directories \
                           configured by wfwc. Reconciles on a timer and on filesystem changes.";

pub fn manager(access: ServiceManagerAccess) -> Result<ServiceManager> {
    return ServiceManager::local_computer(None::<&str>, access)
        .map_err(|e| return WfwcError::Invalid(format!("cannot open the service manager: {e}")));
}

/// Path to the service binary,
/// derived from the running CLI.
///
/// Both binaries ship together,
/// so `wfwc-svc.exe` sits beside `wfwc.exe`.
/// Deriving it means `service install` works from a build directory without
/// anything being on PATH.
fn service_binary(folder: &std::path::Path) -> Result<std::path::PathBuf> {
    let candidate = folder.join("wfwc-svc.exe");

    if !candidate.exists() {
        return Err(WfwcError::Invalid(format!(
            "{} not found\n\
             hint: wfwc-svc.exe must sit beside wfwc.exe",
            candidate.display()
        )));
    }

    // A LocalSystem service whose binary lives somewhere an unprivileged user
    // can write is a privilege-escalation path: replace the exe, wait for a
    // restart, get SYSTEM. Building inside your own profile — `Documents\wfwc\
    // target\release` — is the overwhelmingly common way to end up here, and it
    // looks completely normal.
    //
    // No flag to override. The remedy is one `copy` command, and a flag here
    // would only exist to let someone talk themselves past a real hole.
    if under_user_profiles(&candidate) {
        return Err(WfwcError::Invalid(format!(
            "refusing to install a LocalSystem service from {}\n\n\
             That directory is under C:\\Users, where an unprivileged account can \
             replace the executable\n\
             and have Windows run it as SYSTEM on the next restart.\n\n\
             hint: copy both binaries somewhere only administrators can write, then \
             install from there:\n\
             \x20 mkdir \"C:\\Program Files\\wfwc\"\n\
             \x20 copy wfwc.exe wfwc-svc.exe \"C:\\Program Files\\wfwc\\\"\n\
             \x20 \"C:\\Program Files\\wfwc\\wfwc.exe\" service install",
            candidate.parent().unwrap_or(&candidate).display()
        )));
    }

    return Ok(candidate);
}

/// Is this path inside the user-profile tree?
///
/// A lexical check,
/// deliberately.
/// A full `AccessCheck` against the binary's DACL
/// would catch more (a world-writable `C:\dev`,
/// say),
/// but it is far more code and
/// this catches the case that actually happens:
/// a build directory in someone's
/// profile.
fn under_user_profiles(path: &std::path::Path) -> bool {
    let key = path.to_string_lossy().to_lowercase();
    let profiles = std::env::var("SystemDrive").unwrap_or_else(|_| return "C:".into());
    return key.starts_with(&format!("{}\\users\\", profiles.to_lowercase()));
}

/// Dispatch the service subcommands.
pub fn run(
    args: &crate::args::ServiceArgs,
    json: bool,
) -> Result<()> {
    use crate::args::ServiceCommand;
    return match args.action.unwrap_or(ServiceCommand::Status) {
        ServiceCommand::Status => crate::cmd_service_status::status(json),
        ServiceCommand::Install => install(),
        ServiceCommand::Uninstall => uninstall(),
        ServiceCommand::Start => start(),
        ServiceCommand::Stop => stop(),
    };
}

/// Is the service registered with the SCM?
///
/// Needs no elevation,
/// so the readiness gate in `policy set-default` can consult
/// it without changing that command's privilege requirements.
pub fn is_installed() -> bool {
    return manager(ServiceManagerAccess::CONNECT)
        .ok()
        .and_then(|m| {
            return m
                .open_service(SERVICE_NAME, ServiceAccess::QUERY_STATUS)
                .ok();
        })
        .is_some();
}

fn require_elevation(operation: &'static str) -> Result<()> {
    if is_elevated() {
        return Ok(());
    } else {
        return Err(WfwcError::NotElevated(operation));
    }
}

pub(crate) fn install() -> Result<()> {
    let exe = std::env::current_exe()?;
    let folder = exe
        .parent()
        .ok_or_else(|| return WfwcError::Invalid("cannot locate the wfwc executable".into()))?;
    return install_from(folder);
}

/// Register the service program found in `folder`.
pub(crate) fn install_from(folder: &std::path::Path) -> Result<()> {
    require_elevation("installing the wfwc service")?;
    let binary = service_binary(folder)?;

    let manager = manager(ServiceManagerAccess::CONNECT | ServiceManagerAccess::CREATE_SERVICE)?;

    let info = ServiceInfo {
        name: OsString::from(SERVICE_NAME),
        display_name: OsString::from(DISPLAY_NAME),
        service_type: ServiceType::OWN_PROCESS,
        // AutoStart, not DelayedAutoStart: the reconciler should run before a
        // user has had time to launch anything from a watched directory.
        start_type: ServiceStartType::AutoStart,
        // Normal, not Critical: a firewall reconciler failing to start is not a
        // reason to halt the boot.
        error_control: ServiceErrorControl::Normal,
        executable_path: binary.clone(),
        launch_arguments: vec![],
        dependencies: vec![],
        // LocalSystem: modifying firewall rules requires Administrator, and the
        // service must work with no user logged in.
        account_name: None,
        account_password: None,
    };

    let service = manager
        .create_service(&info, ServiceAccess::CHANGE_CONFIG | ServiceAccess::START)
        .map_err(|e| {
            return WfwcError::Invalid(format!(
                "cannot create the service: {e}\n\
                 hint: if it already exists, `wfwc service uninstall` first"
            ));
        })?;

    service
        .set_description(DESCRIPTION)
        .map_err(|e| return WfwcError::Invalid(format!("cannot set the description: {e}")))?;

    // Restart on failure, with a backoff. Without this the SCM does nothing when
    // the process dies, and a service that silently stops reconciling looks
    // exactly like a service with nothing to do.
    let actions = vec![
        ServiceAction {
            action_type: ServiceActionType::Restart,
            delay: Duration::from_secs(5),
        },
        ServiceAction {
            action_type: ServiceActionType::Restart,
            delay: Duration::from_secs(10),
        },
        // Third and subsequent failures back off further: something is
        // persistently wrong and hammering it will not help.
        ServiceAction {
            action_type: ServiceActionType::Restart,
            delay: Duration::from_secs(60),
        },
    ];

    service
        .update_failure_actions(ServiceFailureActions {
            // A clean day resets the counter, so an unrelated failure next month
            // does not start at the 60-second backoff.
            reset_period: ServiceFailureResetPeriod::After(Duration::from_secs(86_400)),
            reboot_msg: None,
            command: None,
            actions: Some(actions),
        })
        .map_err(|e| return WfwcError::Invalid(format!("cannot set failure actions: {e}")))?;

    // Exiting non-zero counts as a failure too, not only a crash. The service
    // exits non-zero when it refuses to start on a bad config-directory ACL, and
    // that is exactly a case worth retrying after an admin repairs it.
    service
        .set_failure_actions_on_non_crash_failures(true)
        .map_err(|e| return WfwcError::Invalid(format!("cannot set failure-action flag: {e}")))?;

    register_event_source()?;

    outln!("installed service `{SERVICE_NAME}`");
    outln!("  binary   {}", binary.display());
    outln!("  account  LocalSystem");
    outln!("  start    automatic");
    outln!("  recovery restart after 5s, 10s, then 60s");
    outln!("\nstart it with `wfwc service start`");
    return Ok(());
}

pub(crate) fn uninstall() -> Result<()> {
    require_elevation("uninstalling the wfwc service")?;
    let manager = manager(ServiceManagerAccess::CONNECT)?;

    let service = manager
        .open_service(
            SERVICE_NAME,
            ServiceAccess::QUERY_STATUS | ServiceAccess::STOP | ServiceAccess::DELETE,
        )
        .map_err(|e| {
            return WfwcError::Invalid(format!("service `{SERVICE_NAME}` not found: {e}"));
        })?;

    // Stop first if it is running; deleting a running service only marks it for
    // deletion, and it lingers until the process exits — which looks to the user
    // like the uninstall silently failed.
    let status = service
        .query_status()
        .map_err(|e| return WfwcError::Invalid(format!("cannot query the service: {e}")))?;
    if status.current_state != ServiceState::Stopped {
        outln!("stopping the service first...");
        let _ = service.stop();
        wait_for_state(&service, ServiceState::Stopped, Duration::from_secs(30));
    }

    service
        .delete()
        .map_err(|e| return WfwcError::Invalid(format!("cannot delete the service: {e}")))?;

    unregister_event_source();

    outln!("uninstalled service `{SERVICE_NAME}`");
    outln!(
        "\nthe watch list and any rules it created are untouched;\n\
         `wfwc rules` still shows them and `wfwc sync` still applies them"
    );
    return Ok(());
}

pub(crate) fn start() -> Result<()> {
    require_elevation("starting the wfwc service")?;
    let manager = manager(ServiceManagerAccess::CONNECT)?;
    let service = manager
        .open_service(
            SERVICE_NAME,
            ServiceAccess::START | ServiceAccess::QUERY_STATUS,
        )
        .map_err(|e| {
            return WfwcError::Invalid(format!(
                "service `{SERVICE_NAME}` not found: {e}\n\
                 hint: `wfwc service install` first"
            ));
        })?;

    service
        .start::<&str>(&[])
        .map_err(|e| return WfwcError::Invalid(format!("cannot start the service: {e}")))?;

    if wait_for_state(&service, ServiceState::Running, Duration::from_secs(60)) {
        outln!("service started");
        // Running is the SCM's view: the process is alive and reported Running.
        // Whether it is actually serving is a different question, and the pipe
        // is the only thing that answers it.
        if crate::ipc_client::wait_for_ready(Duration::from_secs(10)) {
            outln!("and is responding on {}", wfwc_core::ipc::PIPE_NAME);
        } else {
            outln!(
                "note: no reply on {} yet — it may still be doing its first sweep,\n\
                 or this shell is not elevated (the pipe admits Administrators only)",
                wfwc_core::ipc::PIPE_NAME
            );
        }
    } else {
        outln!(
            "service did not reach Running within 60s\n\
             hint: check {}\\wfwc-svc.log",
            wfwc_core::config_store::log_dir().display()
        );
    }
    return Ok(());
}

fn stop() -> Result<()> {
    require_elevation("stopping the wfwc service")?;
    let manager = manager(ServiceManagerAccess::CONNECT)?;
    let service = manager
        .open_service(
            SERVICE_NAME,
            ServiceAccess::STOP | ServiceAccess::QUERY_STATUS,
        )
        .map_err(|e| {
            return WfwcError::Invalid(format!("service `{SERVICE_NAME}` not found: {e}"));
        })?;

    service
        .stop()
        .map_err(|e| return WfwcError::Invalid(format!("cannot stop the service: {e}")))?;

    if wait_for_state(&service, ServiceState::Stopped, Duration::from_secs(30)) {
        outln!("service stopped");
    } else {
        outln!("service did not stop within 30s");
    }
    return Ok(());
}
/// Poll until the service reaches `want`,
/// or the deadline passes.
///
/// The SCM's state transitions are asynchronous:
/// `start()` returns as soon as the
/// request is accepted,
/// not when the service is up.
/// Reporting success at that
/// point would be a lie whenever startup fails.
fn wait_for_state(
    service: &windows_service::service::Service,
    want: ServiceState,
    timeout: Duration,
) -> bool {
    let deadline = std::time::Instant::now() + timeout;
    while std::time::Instant::now() < deadline {
        match service.query_status() {
            Ok(s) if s.current_state == want => return true,
            Ok(_) => {}
            Err(_) => return false,
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    return false;
}
