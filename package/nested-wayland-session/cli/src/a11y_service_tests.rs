//! Unit tests for the private accessibility bus and its supervised registry daemon.

use std::{
    path::{
        Path,
        PathBuf,
    },
    process::{
        Child,
        Command,
        Stdio,
    },
    sync::Arc,
    time::{
        Duration,
        Instant,
    },
};

use anyhow::{
    Context,
    Result,
};
use zbus::OwnedVariant;

use super::{
    A11yService,
    BUS_NAME,
    REGISTRY_NAME,
};
use crate::{
    a11y_tree::read_all_within,
    bus_test_client,
    private_bus::PrivateBus,
    registry_daemon::{
        REGISTRYD_NAME,
        find_registryd,
    },
};

/// Bounds how long a test waits for a killed process to disappear.
const PROCESS_EXIT_BOUND: Duration = Duration::from_secs(5);

/// How often the tests check whether a process has ended.
const PROCESS_POLL_INTERVAL: Duration = Duration::from_millis(10);

/// Bounds how long the parent test waits for its child session process to report its helpers.
const CHILD_START_BOUND: Duration = Duration::from_secs(30);

/// Environment variable that switches the re-executed test into the child session role.
const CHILD_ROLE_VARIABLE: &str = "NWS_A11Y_HELPER_CHILD_ROLE";

/// Environment variable naming the file where the child session role writes its helper pids.
const CHILD_PID_FILE_VARIABLE: &str = "NWS_A11Y_HELPER_CHILD_PID_FILE";

/// Starts a private session bus and the accessibility service on it.
fn start_service() -> Result<(Arc<PrivateBus>, A11yService)> {
    let bus = Arc::new(PrivateBus::start()?);
    let service = A11yService::start(Arc::clone(&bus))?;
    return Ok((bus, service));
}

/// Answers whether a process number names a live,
/// non-zombie process.
///
/// What:
///      `fn process_is_alive(pid: u32) -> bool`.
/// Why:
///       A killed child is reaped by the user manager a moment later;
///  a zombie is already dead and must not count as surviving.
fn process_is_alive(pid: u32) -> bool {
    let path = format!("/proc/{pid}/stat");
    let Ok(content) = std::fs::read_to_string(path) else {
        return false;
    };
    let Some((_name, rest)) = content.rsplit_once(") ") else {
        return false;
    };
    let state = rest.chars().next();
    return !matches!(state, Some('Z') | Some('X'));
}

/// Waits up to `PROCESS_EXIT_BOUND` for every process in `pids` to end and returns survivors.
fn wait_until_gone(pids: &[u32]) -> Vec<u32> {
    let deadline = Instant::now() + PROCESS_EXIT_BOUND;
    loop {
        let survivors: Vec<u32> = pids
            .iter()
            .copied()
            .filter(|pid| return process_is_alive(*pid))
            .collect();
        if survivors.is_empty() || Instant::now() >= deadline {
            return survivors;
        }
        std::thread::sleep(PROCESS_POLL_INTERVAL);
    }
}

/// Sends `SIGKILL` to each live process number in `pids`.
///
/// What:
///      `fn kill_pids(pids: &[u32])`.
/// Why:
///       A failing test must not leave the processes it started behind.
fn kill_pids(pids: &[u32]) {
    for pid in pids {
        if process_is_alive(*pid) {
            // SAFETY: every number here was reported for a helper this test started.
            unsafe {
                libc::kill(*pid as libc::pid_t, libc::SIGKILL);
            }
        }
    }
}

/// The signal numbers kill the helper processes a test started.
fn kill_pid(pid: u32) {
    // SAFETY: the process number was reported for a helper this test started.
    unsafe {
        libc::kill(pid as libc::pid_t, libc::SIGKILL);
    }
}

/// The accuracy of the socket location and the service-free configuration of the accessibility bus.
#[test]
fn the_accessibility_bus_uses_a_private_socket_and_no_service_directories() -> Result<()> {
    let (bus, service) = start_service()?;
    assert_ne!(service.accessibility_address(), bus.address());
    assert_ne!(service.accessibility_bus.directory(), bus.directory());
    let address_rest = service
        .accessibility_address()
        .strip_prefix("unix:path=")
        .context("the accessibility bus address is not a path address")?;
    let socket = address_rest
        .split(',')
        .next()
        .context("the accessibility bus address has no path")?;
    let socket_path = Path::new(socket);
    assert_eq!(
        socket_path.parent(),
        Some(service.accessibility_bus.directory())
    );
    assert!(socket_path.exists(), "{} is missing", socket_path.display());
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").context("XDG_RUNTIME_DIR is not set")?;
    assert_eq!(
        service.accessibility_bus.directory().parent(),
        Some(Path::new(&runtime))
    );
    let config = std::fs::read_to_string(service.accessibility_bus.directory().join("bus.conf"))?;
    assert!(!config.contains("<servicedir"), "{config}");
    assert!(!config.contains("<include"), "{config}");
    assert!(!config.contains("tmp"), "{config}");
    // What:     `starts_with` compares whole folder names from the root on.
    // Why:      The socket stands in the runtime folder, which only its user may enter, and not in the shared temporary
    //           folder. The runtime folder of a test may itself lie below `/tmp`: its empty home stands on a short path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(relative(runtime, socketPath).startsWith('..')).toBe(false);
    // ```
    assert!(socket_path.starts_with(&runtime), "{socket}");
    let connection = bus_test_client::connect(service.accessibility_address())?;
    let driver = bus_test_client::Proxy::new(
        &connection,
        "org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
    )?;
    let activatable: Vec<String> = driver.call("ListActivatableNames", &())?;
    assert_eq!(activatable, vec!["org.freedesktop.DBus".to_owned()]);
    return Ok(());
}

/// `org.a11y.Bus` answers with the accessibility bus,
/// `org.a11y.Status` is true,
/// and the session stub is gone.
#[test]
fn the_session_bus_answers_with_the_accessibility_address_and_status() -> Result<()> {
    let (bus, service) = start_service()?;
    let session_client = bus_test_client::connect(bus.address())?;
    let launcher =
        bus_test_client::Proxy::new(&session_client, BUS_NAME, "/org/a11y/bus", "org.a11y.Bus")?;
    let address: String = launcher.call("GetAddress", &())?;
    assert_eq!(address, service.accessibility_address());
    let properties = bus_test_client::Proxy::new(
        &session_client,
        BUS_NAME,
        "/org/a11y/bus",
        "org.freedesktop.DBus.Properties",
    )?;
    for name in ["IsEnabled", "ScreenReaderEnabled"] {
        let value: OwnedVariant = properties.call("Get", &("org.a11y.Status", name))?;
        assert!(value.downcast_ref::<bool>()?, "{name} must be true");
    }
    let session_driver = bus_test_client::Proxy::new(
        &session_client,
        "org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
    )?;
    let on_session: bool = session_driver.call("NameHasOwner", &(REGISTRY_NAME,))?;
    assert!(
        !on_session,
        "the retired session registry stub must not own {REGISTRY_NAME}"
    );
    let accessibility_client = bus_test_client::connect(service.accessibility_address())?;
    let accessibility_driver = bus_test_client::Proxy::new(
        &accessibility_client,
        "org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
    )?;
    let on_accessibility: bool = accessibility_driver.call("NameHasOwner", &(REGISTRY_NAME,))?;
    assert!(
        on_accessibility,
        "{REGISTRYD_NAME} must own {REGISTRY_NAME} on the accessibility bus"
    );
    return Ok(());
}

/// The system helper is found under its own executable name.
#[test]
fn the_system_registry_helper_is_found() -> Result<()> {
    let program = find_registryd()?;
    assert_eq!(
        program.file_name(),
        Some(std::ffi::OsStr::new(REGISTRYD_NAME))
    );
    return Ok(());
}

/// A missing helper fails startup with an error naming it.
#[test]
fn a_missing_helper_is_an_error_that_names_it() -> Result<()> {
    let bus = Arc::new(PrivateBus::start()?);
    let outcome = A11yService::start_with_registryd(
        Arc::clone(&bus),
        Path::new("/nonexistent/at-spi2-registryd"),
    );
    let error = match outcome {
        Ok(_service) => anyhow::bail!("a missing helper must not start"),
        Err(error) => error,
    };
    let message = format!("{error:#}");
    assert!(message.contains(REGISTRYD_NAME), "{message}");
    return Ok(());
}

/// A helper that exits at startup fails with an error naming it.
#[test]
fn an_exiting_helper_is_an_error_that_names_it() -> Result<()> {
    let bus = Arc::new(PrivateBus::start()?);
    let outcome = A11yService::start_with_registryd(Arc::clone(&bus), Path::new("/bin/false"));
    let error = match outcome {
        Ok(_service) => anyhow::bail!("an exiting helper must not start"),
        Err(error) => error,
    };
    let message = format!("{error:#}");
    assert!(message.contains(REGISTRYD_NAME), "{message}");
    assert!(message.contains("exited"), "{message}");
    return Ok(());
}

/// A helper that exits while the session runs makes the tree read fail naming it.
#[test]
fn an_exited_helper_makes_the_tree_read_error_name_it() -> Result<()> {
    let (_bus, mut service) = start_service()?;
    let pid = service.registryd.registryd_process_id();
    kill_pid(pid);
    let deadline = Instant::now() + PROCESS_EXIT_BOUND;
    loop {
        if !process_is_alive(pid) && service.check_helpers().is_err() {
            break;
        }
        if Instant::now() >= deadline {
            anyhow::bail!("{REGISTRYD_NAME} did not appear exited within the bound");
        }
        std::thread::sleep(PROCESS_POLL_INTERVAL);
    }
    let error = read_all_within(&mut service, PROCESS_EXIT_BOUND)
        .expect_err("an exited helper must fail the tree read");
    let message = format!("{error:#}");
    assert!(message.contains(REGISTRYD_NAME), "{message}");
    return Ok(());
}

/// An accessibility daemon that exits is reported by its own name.
#[test]
fn an_exited_accessibility_daemon_makes_the_service_error_name_dbus_daemon() -> Result<()> {
    let (_bus, mut service) = start_service()?;
    let pid = service.accessibility_bus.process_id();
    kill_pid(pid);
    let deadline = Instant::now() + PROCESS_EXIT_BOUND;
    loop {
        if let Err(error) = service.check_helpers() {
            let message = format!("{error:#}");
            assert!(message.contains("dbus-daemon"), "{message}");
            return Ok(());
        }
        if Instant::now() >= deadline {
            anyhow::bail!("the accessibility dbus-daemon did not appear exited within the bound");
        }
        std::thread::sleep(PROCESS_POLL_INTERVAL);
    }
}

/// Dropping the service stops its helper and both accessibility processes,
/// and dropping the bus stops its daemon.
#[test]
fn dropping_the_service_stops_the_registryd_and_both_daemons() -> Result<()> {
    let (bus, service) = start_service()?;
    let session_daemon = bus.process_id();
    let accessibility_processes = [
        service.accessibility_bus.process_id(),
        service.registryd.registryd_process_id(),
        service.registryd.supervisor_process_id(),
    ];
    assert!(
        accessibility_processes
            .iter()
            .all(|pid| return process_is_alive(*pid))
    );
    drop(service);
    let service_survivors = wait_until_gone(&accessibility_processes);
    if !service_survivors.is_empty() {
        kill_pids(&service_survivors);
        anyhow::bail!("helper processes outlived the dropped service: {service_survivors:?}");
    }
    let session_pid = bus.process_id();
    assert!(session_pid == session_daemon);
    assert!(process_is_alive(session_pid));
    drop(bus);
    let session_survivors = wait_until_gone(&[session_pid]);
    if !session_survivors.is_empty() {
        kill_pids(&session_survivors);
        anyhow::bail!("the session daemon outlived its bus: {session_survivors:?}");
    }
    return Ok(());
}

/// A child session process that must not survive a failed test.
struct KillOnDrop(Child);

/// Kills and reaps the child when the test ends before doing so itself.
impl Drop for KillOnDrop {
    /// Stops a still-running child so no helper outlives the test.
    fn drop(&mut self) {
        if let Ok(Some(_status)) = self.0.try_wait() {
            return;
        }
        if let Err(error) = self.0.kill() {
            tracing::warn!(%error, "failed to kill the helper child test process");
        }
        if let Err(error) = self.0.wait() {
            tracing::warn!(%error, "failed to reap the helper child test process");
        }
    }
}

/// Writes the process numbers and directories of this child session's helpers to the requested file,
/// then waits.
fn run_helper_child() -> Result<()> {
    let file = std::env::var_os(CHILD_PID_FILE_VARIABLE)
        .context("the helper child role needs a process-number file")?;
    let (bus, service) = start_service()?;
    let mut text = String::new();
    for pid in [
        bus.process_id(),
        service.accessibility_bus.process_id(),
        service.registryd.registryd_process_id(),
        service.registryd.supervisor_process_id(),
    ] {
        text.push_str(&format!("pid {pid}\n"));
    }
    text.push_str(&format!("dir {}\n", bus.directory().display()));
    text.push_str(&format!(
        "dir {}\n",
        service.accessibility_bus.directory().display()
    ));
    std::fs::write(&file, text)?;
    loop {
        std::thread::sleep(Duration::from_secs(1));
    }
}

/// Killing the session process with `SIGKILL` leaves no daemon,
/// helper,
/// or supervisor behind.
#[test]
fn helpers_do_not_outlive_the_session_process_when_it_is_killed() -> Result<()> {
    if std::env::var_os(CHILD_ROLE_VARIABLE).is_some() {
        return run_helper_child();
    }
    let scratch = crate::test_scratch::scratch_root()
        .join(format!("a11y-helper-kill-{}", std::process::id()));
    if let Err(error) = std::fs::remove_dir_all(&scratch)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        return Err(error).context("clearing the helper child scratch directory");
    }
    std::fs::create_dir_all(&scratch)?;
    let pid_file = scratch.join("processes.txt");
    let (_crate_name, module) = module_path!()
        .split_once("::")
        .context("a module path below the crate name")?;
    let test_name =
        format!("{module}::helpers_do_not_outlive_the_session_process_when_it_is_killed");
    let executable = std::env::current_exe().context("locating this test binary")?;
    let child = Command::new(executable)
        .arg("--exact")
        .arg(&test_name)
        .arg("--nocapture")
        .env(CHILD_ROLE_VARIABLE, "1")
        .env(CHILD_PID_FILE_VARIABLE, &pid_file)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("starting the child session test process")?;
    let mut guard = KillOnDrop(child);
    let deadline = Instant::now() + CHILD_START_BOUND;
    let mut contents = String::new();
    while Instant::now() < deadline {
        if let Ok(text) = std::fs::read_to_string(&pid_file)
            && !text.trim().is_empty()
        {
            contents = text;
            break;
        }
        if let Ok(Some(status)) = guard.0.try_wait() {
            anyhow::bail!(
                "the child session process exited before reporting its helpers: {status}"
            );
        }
        std::thread::sleep(PROCESS_POLL_INTERVAL);
    }
    if contents.is_empty() {
        anyhow::bail!("the child session process reported no helpers in time");
    }
    let mut pids: Vec<u32> = Vec::new();
    let mut directories: Vec<PathBuf> = Vec::new();
    for line in contents.lines() {
        if let Some(pid) = line.strip_prefix("pid ") {
            pids.push(pid.parse::<u32>()?);
        } else if let Some(directory) = line.strip_prefix("dir ") {
            directories.push(PathBuf::from(directory));
        }
    }
    assert_eq!(
        pids.len(),
        4,
        "expected both daemons, the registry daemon, and its supervisor: {contents}"
    );
    assert!(
        pids.iter().all(|pid| return process_is_alive(*pid)),
        "every helper must be alive before the session is killed: {contents}"
    );
    guard
        .0
        .kill()
        .context("killing the child session process")?;
    guard
        .0
        .wait()
        .context("reaping the killed child session process")?;
    let survivors = wait_until_gone(&pids);
    if !survivors.is_empty() {
        kill_pids(&survivors);
    }
    for directory in &directories {
        if let Err(error) = std::fs::remove_dir_all(directory)
            && error.kind() != std::io::ErrorKind::NotFound
        {
            return Err(error).context(format!("removing {}", directory.display()));
        }
    }
    if let Err(error) = std::fs::remove_dir_all(&scratch) {
        tracing::warn!(%error, "failed to remove the helper child scratch directory");
    }
    if !survivors.is_empty() {
        anyhow::bail!("helpers outlived the killed session process: {survivors:?}");
    }
    return Ok(());
}
