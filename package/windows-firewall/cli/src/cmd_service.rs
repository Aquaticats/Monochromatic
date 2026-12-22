//! What:
//! `wfwc service install`,
//! `uninstall`,
//! `start`,
//! `stop` and `status` control the background service.
//! Why:
//! the service keeps folder rules reconciled while wfwc is not running.
//!
//! Registering,
//! configuring and controlling the SCM entry for `wfwc-svc.exe`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function install(): void;
//! function uninstall(): void;
//! function start(): void;
//! function stop(): void;
//! ```

/// What:
/// imports `OsString`,
/// an owned platform-native string used for service names,
/// descriptions and paths.
/// Why:
/// `windows-service` accepts `OsString` for the service information fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // strings are converted by the native service layer.
/// ```
use std::ffi::OsString;
/// What:
/// imports `Duration`,
/// an owned span of time used for service waits,
/// failure delays and timeouts.
/// Why:
/// the service registration and wait loops pass durations to the SCM API.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // milliseconds replace Duration.
/// ```
use std::time::Duration;

/// What:
/// imports `Result`,
/// the crate's success-or-error return type.
/// Why:
/// service installation,
/// control and querying can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // failures throw.
/// ```
use wfwc_core::Result;
/// What:
/// imports `is_elevated`,
/// the helper that reports whether the process has Administrator rights.
/// Why:
/// service mutations require elevation and check it before calling the SCM.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isElevated } from './elevation';
/// ```
use wfwc_core::elevation::is_elevated;
/// What:
/// imports `WfwcError`,
/// the crate's error enum whose `Invalid` and `NotElevated` variants carry user-facing failures.
/// Why:
/// service errors and missing elevation are reported with those variants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WfwcError } from './error';
/// ```
use wfwc_core::error::WfwcError;
/// What:
/// imports the service configuration names `ServiceAccess`,
/// `ServiceAction`,
/// `ServiceActionType`,
/// `ServiceErrorControl`,
/// `ServiceFailureActions`,
/// `ServiceFailureResetPeriod`,
/// `ServiceInfo`,
/// `ServiceStartType`,
/// `ServiceState` and `ServiceType`.
/// Why:
/// install builds a service description and failure policy from those types and queries and controls service state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // native service descriptor types would come from an addon.
/// ```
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
/// What:
/// imports `ServiceManager` and `ServiceManagerAccess`,
/// the service manager handle and its permission bit set.
/// Why:
/// every service operation opens the local service manager with the needed access.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceManager, ServiceManagerAccess } from 'windows-service';
/// ```
use windows_service::service_manager::{
    ServiceManager,
    ServiceManagerAccess,
};

/// What:
/// imports `register_event_source` and `unregister_event_source` from the event-source module.
/// Why:
/// service install registers the Event Log source and uninstall removes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { registerEventSource, unregisterEventSource } from './event_source';
/// ```
use crate::event_source::{
    register_event_source,
    unregister_event_source,
};

/// What:
/// `SERVICE_NAME: &str` is the name the SCM stores for the service.
/// Why:
/// install,
/// query,
/// status,
/// stop and uninstall all address the service by this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_NAME = 'wfwc';
/// ```
pub const SERVICE_NAME: &str = "wfwc";
/// What:
/// `DISPLAY_NAME: &str` is the friendly service name shown by Windows.
/// Why:
/// the service manager displays a readable title instead of the short key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DISPLAY_NAME = 'wfwc directory firewall';
/// ```
const DISPLAY_NAME: &str = "wfwc directory firewall";
/// What:
/// `DESCRIPTION: &str` is the SCM description of what the service does.
/// Why:
/// services.msc shows this text to explain the purpose of the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DESCRIPTION = 'Keeps Windows Firewall rules in sync with the directories configured by wfwc. Reconciles on a timer and on filesystem changes.';
/// ```
const DESCRIPTION: &str = "Keeps Windows Firewall rules in sync with the directories \
                           configured by wfwc. Reconciles on a timer and on filesystem changes.";

/// What:
/// `fn manager` opens the local service manager with the requested access rights.
/// Why:
/// every service operation needs a handle from one shared helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function manager(access: ServiceManagerAccess): ServiceManager;
/// ```
pub fn manager(access: ServiceManagerAccess) -> Result<ServiceManager> {
    // What: `ServiceManager::local_computer(None::<&str>, access).map_err(|e| return WfwcError::Invalid(format!(...)))` opens the local SCM or maps a Windows error to our validation error.
    // Why: callers get one crate error type with one readable message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return ServiceManager.localComputer(null, access); } catch (e) { throw new Error(`cannot open the service manager: ${e}`); }
    // ```
    return ServiceManager::local_computer(None::<&str>, access)
        .map_err(|e| return WfwcError::Invalid(format!("cannot open the service manager: {e}")));
}

/// What:
/// `fn service_binary` returns the service binary path derived from the running CLI's folder.
/// Why:
/// both binaries ship together,
/// so `wfwc-svc.exe` sits beside `wfwc.exe`,
/// and deriving it means `service install` works from a build directory without anything being on PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceBinary(folder: Path): Path;
/// ```
fn service_binary(folder: &std::path::Path) -> Result<std::path::PathBuf> {
    // `folder.join("wfwc-svc.exe")` builds the expected sibling executable path.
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
    // `if under_user_profiles(&candidate)` borrows the path and refuses a binary under the user-profile tree.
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

/// What:
/// `fn under_user_profiles` checks lexically whether a path is inside the user-profile tree.
/// Why:
/// it catches the common dangerous case of installing from a build folder under a user profile.
///
/// A full `AccessCheck` against the binary's DACL would catch more (a world-writable `C:\dev`,
/// say),
/// but it is far more code and this catches the case that actually happens:
/// a build directory in someone's profile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function underUserProfiles(path: Path): boolean;
/// ```
fn under_user_profiles(path: &std::path::Path) -> bool {
    // `path.to_string_lossy().to_lowercase()` borrows the path text and copies it in lowercase.
    let key = path.to_string_lossy().to_lowercase();
    // `std::env::var("SystemDrive").unwrap_or_else(|_| return "C:".into())` reads the drive letter or falls back to `C:`.
    let profiles = std::env::var("SystemDrive").unwrap_or_else(|_| return "C:".into());
    // `key.starts_with(&format!("{}\\users\\", profiles.to_lowercase()))` tests the lowercased path against the user folder prefix.
    return key.starts_with(&format!("{}\\users\\", profiles.to_lowercase()));
}

/// What:
/// `fn run` dispatches the service subcommands.
/// Why:
/// the CLI enters one handler for install,
/// uninstall,
/// start,
/// stop and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(args: ServiceArgs, json: boolean): void;
/// ```
pub fn run(
    args: &crate::args::ServiceArgs,
    json: bool,
) -> Result<()> {
    /// What:
    /// `use crate::args::ServiceCommand` imports the service subcommand enum for matching.
    /// Why:
    /// `run` dispatches on its variants.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import type { ServiceCommand } from './args';
    /// ```
    use crate::args::ServiceCommand;
    // What: `args.action.unwrap_or(ServiceCommand::Status)` copies the optional subcommand or defaults to status; `match` dispatches each variant.
    // Why: `wfwc service` with no action shows status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (args.action ?? ServiceCommand.Status) { ... }
    // ```
    return match args.action.unwrap_or(ServiceCommand::Status) {
        ServiceCommand::Status => crate::cmd_service_status::status(json),
        ServiceCommand::Install => install(),
        ServiceCommand::Uninstall => uninstall(),
        ServiceCommand::Start => start(),
        ServiceCommand::Stop => stop(),
    };
}

/// What:
/// `fn is_installed` reports whether the service is registered with the SCM.
/// Why:
/// it needs no elevation,
/// so the readiness gate in `wfwc default` can consult it without changing that command's privilege requirements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isInstalled(): boolean;
/// ```
pub fn is_installed() -> bool {
    // What: `manager(...).ok().and_then(|m| { return m.open_service(...).ok(); }).is_some()` converts both failures to `None` and tests whether a service handle was opened.
    // Why: a missing service or inaccessible manager simply means not installed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return tryOpenServiceManager()?.openService(SERVICE_NAME, QUERY_STATUS) != null;
    // ```
    return manager(ServiceManagerAccess::CONNECT)
        .ok()
        .and_then(|m| {
            return m
                .open_service(SERVICE_NAME, ServiceAccess::QUERY_STATUS)
                .ok();
        })
        .is_some();
}

/// What:
/// `fn require_elevation` returns success when elevated or the `NotElevated` error naming `operation` otherwise.
/// Why:
/// service mutations must fail with the same elevation handoff as other admin commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requireElevation(operation: string): void;
/// ```
fn require_elevation(operation: &'static str) -> Result<()> {
    if is_elevated() {
        return Ok(());
    } else {
        // `Err(WfwcError::NotElevated(operation))` propagates the operation text to main's elevation path.
        return Err(WfwcError::NotElevated(operation));
    }
}

/// What:
/// `fn install` installs the service using the folder beside the running executable.
/// Why:
/// `wfwc service install` works from wherever the CLI was launched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function install(): void;
/// ```
pub(crate) fn install() -> Result<()> {
    // `std::env::current_exe()?` gets the running CLI path; `.parent().ok_or_else(|| return WfwcError::Invalid(...into()))?` borrows its folder or errors.
    let exe = std::env::current_exe()?;
    let folder = exe
        .parent()
        .ok_or_else(|| return WfwcError::Invalid("cannot locate the wfwc executable".into()))?;
    return install_from(folder);
}

/// What:
/// `fn install_from` registers the service program found in `folder`.
/// Why:
/// setup copies both binaries first and then installs from the copied folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installFrom(folder: Path): void;
/// ```
pub(crate) fn install_from(folder: &std::path::Path) -> Result<()> {
    require_elevation("installing the wfwc service")?;
    // `service_binary(folder)?` checks that the sibling service binary exists and is in a safe folder.
    let binary = service_binary(folder)?;

    // `manager(ServiceManagerAccess::CONNECT | ServiceManagerAccess::CREATE_SERVICE)?` opens the SCM with both needed permissions.
    let manager = manager(ServiceManagerAccess::CONNECT | ServiceManagerAccess::CREATE_SERVICE)?;

    // What: `ServiceInfo { ... }` fills the service descriptor; `OsString::from(...)` owns the name strings, `ServiceInfo` fields specify start and error behavior, and `binary.clone()` copies the path into the descriptor.
    // Why: the SCM needs a complete descriptor before it can register the service.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const info = { name: SERVICE_NAME, displayName: DISPLAY_NAME, serviceType: OWN_PROCESS, startType: AutoStart, errorControl: Normal, executablePath: binary, launchArguments: [], dependencies: [], accountName: null, accountPassword: null };
    // ```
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

    // What: `manager.create_service(&info, ServiceAccess::CHANGE_CONFIG | ServiceAccess::START).map_err(|e| { return WfwcError::Invalid(format!(...)); })?` borrows the descriptor and maps an existing-service failure to a helpful error.
    // Why: the new handle is needed to set description, failure actions and the non-crash flag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const service = manager.createService(info, CHANGE_CONFIG | START);
    // ```
    let service = manager
        .create_service(&info, ServiceAccess::CHANGE_CONFIG | ServiceAccess::START)
        .map_err(|e| {
            return WfwcError::Invalid(format!(
                "cannot create the service: {e}\n\
                 hint: if it already exists, `wfwc service uninstall` first"
            ));
        })?;

    // `.set_description(DESCRIPTION).map_err(|e| return WfwcError::Invalid(format!(...)))?` sets the SCM description or wraps the failure.
    service
        .set_description(DESCRIPTION)
        .map_err(|e| return WfwcError::Invalid(format!("cannot set the description: {e}")))?;

    // Restart on failure, with a backoff. Without this the SCM does nothing when
    // the process dies, and a service that silently stops reconciling looks
    // exactly like a service with nothing to do.
    // `vec![ServiceAction { action_type: Restart, delay: ... }, ...]` builds three restart actions with increasing delays.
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

    // What: `.update_failure_actions(ServiceFailureActions { ... }).map_err(...)` writes the failure policy; `ServiceFailureResetPeriod::After(Duration::from_secs(86_400))` resets the counter after a clean day and `Some(actions)` moves the action list in.
    // Why: the SCM restarts the reconciler after failures with backoff.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // service.updateFailureActions({ resetPeriod: After(86400_000), rebootMsg: null, command: null, actions });
    // ```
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
    // `.set_failure_actions_on_non_crash_failures(true).map_err(...)?` enables retry on non-crash exits.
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

/// What:
/// `fn uninstall` stops and deletes the service and unregisters its Event Log source.
/// Why:
/// removing the service should not leave a running process or a stale event registration behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uninstall(): void;
/// ```
pub(crate) fn uninstall() -> Result<()> {
    require_elevation("uninstalling the wfwc service")?;
    // `manager(ServiceManagerAccess::CONNECT)?` opens the SCM with query, stop and delete access on the service below.
    let manager = manager(ServiceManagerAccess::CONNECT)?;

    // What: `manager.open_service(SERVICE_NAME, ServiceAccess::QUERY_STATUS | ServiceAccess::STOP | ServiceAccess::DELETE).map_err(|e| { return WfwcError::Invalid(format!(...)); })?` opens the service with all needed rights or reports it missing.
    // Why: uninstall needs to query, stop and delete the service.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const service = manager.openService(SERVICE_NAME, QUERY_STATUS | STOP | DELETE);
    // ```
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
    // `.query_status().map_err(...)?` reads the current state or wraps the error.
    let status = service
        .query_status()
        .map_err(|e| return WfwcError::Invalid(format!("cannot query the service: {e}")))?;
    if status.current_state != ServiceState::Stopped {
        outln!("stopping the service first...");
        // `let _ = service.stop();` asks the SCM to stop and ignores a stop error because the wait and delete below still run.
        let _ = service.stop();
        // `wait_for_state(&service, ServiceState::Stopped, Duration::from_secs(30))` waits for the stop with a bounded timeout.
        wait_for_state(&service, ServiceState::Stopped, Duration::from_secs(30));
    }

    // `.delete().map_err(|e| return WfwcError::Invalid(format!(...)))?` removes the service registration or wraps the failure.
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

/// What:
/// `fn start` starts the service and reports whether its pipe answered.
/// Why:
/// starting the SCM process and serving requests are different states,
/// so the command checks both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function start(): void;
/// ```
pub(crate) fn start() -> Result<()> {
    require_elevation("starting the wfwc service")?;
    // `manager(ServiceManagerAccess::CONNECT)?` opens the SCM and `open_service(SERVICE_NAME, START | QUERY_STATUS)` obtains the service handle.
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

    // `service.start::<&str>(&[]).map_err(|e| return WfwcError::Invalid(format!(...)))?` starts the service with no arguments or wraps the error.
    service
        .start::<&str>(&[])
        .map_err(|e| return WfwcError::Invalid(format!("cannot start the service: {e}")))?;

    if wait_for_state(&service, ServiceState::Running, Duration::from_secs(60)) {
        outln!("service started");
        // Running is the SCM's view: the process is alive and reported Running.
        // Whether it is actually serving is a different question, and the pipe
        // is the only thing that answers it.
        // `if crate::ipc_client::wait_for_ready(Duration::from_secs(10))` polls the service pipe and prints either the ready line or a note.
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

/// What:
/// `fn stop` stops the service and waits for the SCM to report it stopped.
/// Why:
/// stopping is asynchronous,
/// so the command should not report success before it settles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stop(): void;
/// ```
fn stop() -> Result<()> {
    require_elevation("stopping the wfwc service")?;
    // `manager(ServiceManagerAccess::CONNECT)?` opens the SCM and `open_service(...)` obtains the service with stop and query rights.
    let manager = manager(ServiceManagerAccess::CONNECT)?;
    let service = manager
        .open_service(
            SERVICE_NAME,
            ServiceAccess::STOP | ServiceAccess::QUERY_STATUS,
        )
        .map_err(|e| {
            return WfwcError::Invalid(format!("service `{SERVICE_NAME}` not found: {e}"));
        })?;

    // `service.stop().map_err(|e| return WfwcError::Invalid(format!(...)))?` asks the SCM to stop the service or wraps the failure.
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
/// What:
/// `fn wait_for_state` polls until the service reaches `want` or the deadline passes.
/// Why:
/// the SCM's state transitions are asynchronous,
/// so `start()` returns as soon as the request is accepted,
/// not when the service is up,
/// and reporting success at that point would be a lie whenever startup fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForState(service: Service, want: ServiceState, timeout: Duration): boolean;
/// ```
fn wait_for_state(
    service: &windows_service::service::Service,
    want: ServiceState,
    timeout: Duration,
) -> bool {
    // `std::time::Instant::now() + timeout` computes the deadline for polling.
    let deadline = std::time::Instant::now() + timeout;
    while std::time::Instant::now() < deadline {
        // `match service.query_status()` returns true on the wanted state, keeps waiting on another state and stops on query failure.
        match service.query_status() {
            Ok(s) if s.current_state == want => return true,
            Ok(_) => {}
            Err(_) => return false,
        }
        // `std::thread::sleep(Duration::from_millis(250))` pauses between probes.
        std::thread::sleep(Duration::from_millis(250));
    }
    return false;
}
