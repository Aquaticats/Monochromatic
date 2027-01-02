//! What:
//!  A private-bus service whose connection start gets no thread from the system
//!  says why it could not start and gives every caller an error within its bound.
//! Why:
//!  The bus daemon takes the clients,
//!  so the socket check cannot see the refused zruntime helper thread
//!  that keeps a connection answering.
#![cfg(target_os = "linux")]

use monochromatic_empty_home as _;

use anyhow::{
    Context,
    Result,
    bail,
};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{
        Path,
        PathBuf,
    },
    process::{
        Child,
        Command,
        Output,
        Stdio,
    },
    sync::{
        Arc,
        Mutex,
        atomic::{
            AtomicU64,
            Ordering,
        },
    },
    time::{
        Duration,
        Instant,
    },
};

use nested_wayland_session::{
    ColorSchemePreference,
    a11y_service::A11yService,
    appearance_portal::{
        AppearancePortal,
        PortalStart,
    },
    bus_step_bound::BUS_STEP_BOUND,
    bus_test_client::{
        Proxy,
        connect,
    },
    notification_mode::NotificationMode,
    orca_keyboard_monitor::{
        AllowedOrcaRoots,
        MANAGER_NAME,
        MANAGER_PATH,
        OrcaKeyboardMonitor,
    },
    plasma_services::PlasmaServices,
    private_bus::PrivateBus,
};

/// Environment variable that switches the re-executed test into one service child role.
const CHILD_SERVICE: &str = "PRIVATE_BUS_NO_THREAD_SERVICE";
/// Environment variable naming the real `dbus-daemon` the stand-in runs.
const REAL_DAEMON: &str = "MONOCHROMATIC_NO_THREAD_DBUS_REAL";
/// Environment variable naming the directory-name part the stand-in waits for.
const DAEMON_LABEL: &str = "MONOCHROMATIC_NO_THREAD_DBUS_LABEL";
/// The exact libtest name of the child role.
const CHILD_TEST_NAME: &str = "no_thread_service_start_child";
/// The message the shared bus step bound puts around a refused runtime helper thread.
const REFUSED_THREAD: &str = "the system gave the D-Bus connection no thread";
/// How long a wait for the stopped session may take.
const WAIT_BOUND: Duration = Duration::from_secs(30);
/// Pause between looks at a condition.
const LOOK_AGAIN: Duration = Duration::from_millis(20);
/// A sequence keeping test folders apart.
static SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// Finds one program on the caller's PATH.
fn find_program(name: &str) -> Result<PathBuf> {
    let path = std::env::var_os("PATH").context("PATH is not set")?;
    for folder in std::env::split_paths(&path) {
        let candidate = folder.join(name);
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    bail!("{name} is not on PATH");
}

/// Picks the shortest available per-user runtime folder,
///  where the private bus socket fits.
fn short_runtime_base() -> Result<PathBuf> {
    let uid = unsafe { libc::getuid() };
    let desktop_runtime = PathBuf::from(format!("/run/user/{uid}"));
    if desktop_runtime.is_dir() {
        return Ok(desktop_runtime);
    }
    let configured = std::env::var_os("XDG_RUNTIME_DIR").context("XDG_RUNTIME_DIR is not set")?;
    return Ok(PathBuf::from(configured));
}

/// Makes a folder holding an executable copy of the no-thread stand-in named `dbus-daemon`.
fn write_no_thread_daemon(directory: &Path) -> Result<()> {
    fs::create_dir_all(directory).context("making the stand-in folder")?;
    let fixture =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/no_thread_dbus_daemon.py");
    let wrapper = directory.join("dbus-daemon");
    fs::copy(&fixture, &wrapper).context("copying the no-thread dbus-daemon stand-in")?;
    fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o755))
        .context("making the no-thread stand-in executable")?;
    return Ok(());
}

/// Writes an executable stand-in named `name` into `directory`.
///
/// What:
///  The accessibility child's connection start fails before the registry helper runs.
/// Why:
///  `find_registryd` must find a file before that start is reached.
fn write_executable_stub(
    directory: &Path,
    name: &str,
) -> Result<()> {
    let path = directory.join(name);
    fs::write(&path, "#!/bin/sh\nexit 1\n").context("writing the stand-in")?;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755))
        .context("making the stand-in executable")?;
    return Ok(());
}

/// Removes a folder made by this test when it ends.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Runs the child role for one service on its own real bus.
fn run_service_child(
    service: &str,
    path: Option<&Path>,
    real_daemon: Option<&Path>,
    label: Option<&str>,
) -> Result<Output> {
    let mut command = Command::new(std::env::current_exe().context("the test binary has a path")?);
    command.args([
        "--exact",
        CHILD_TEST_NAME,
        "--ignored",
        "--nocapture",
        "--test-threads=1",
    ]);
    command.env(CHILD_SERVICE, service);
    if let Some(search) = path {
        command.env("PATH", search);
    }
    if let Some(real) = real_daemon {
        command.env(REAL_DAEMON, real);
    }
    if let Some(word) = label {
        command.env(DAEMON_LABEL, word);
    }
    command
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .env_remove("DBUS_STARTER_ADDRESS")
        .env_remove("DBUS_STARTER_BUS_TYPE");
    return Ok(command.output().context("running the service child")?);
}

/// Fails a parent assertion with the child's own output when the child failed.
fn child_succeeded(
    output: &Output,
    service: &str,
) -> Result<()> {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() {
        bail!(
            "the {service} child failed ({})\nstdout:\n{stdout}\nstderr:\n{stderr}",
            output.status
        );
    }
    return Ok(());
}

/// Lowers this process's soft thread limit to one through `prlimit`.
fn lower_own_thread_limit() -> Result<()> {
    let process_id = std::process::id().to_string();
    let status = Command::new("prlimit")
        .args(["--pid", process_id.as_str(), "--nproc=1"])
        .status()
        .context("running prlimit")?;
    if !status.success() {
        bail!("prlimit could not lower this process's thread limit: {status}");
    }
    return Ok(());
}

/// Checks that starting one service failed with the refused-thread error within the bound.
fn refused_start(
    step: &str,
    outcome: Result<()>,
    started: Instant,
) -> Result<()> {
    let error = match outcome {
        Ok(()) => bail!("the start succeeded although the system gave it no further thread"),
        Err(error) => error,
    };
    let message = format!("{error:#}");
    if !message.contains(REFUSED_THREAD) {
        bail!("the start's error does not name the refused helper thread: {message}");
    }
    if !message.contains(step) {
        bail!("the start's error does not name the step {step}: {message}");
    }
    let elapsed = started.elapsed();
    if elapsed >= BUS_STEP_BOUND {
        bail!("the start answered after {elapsed:?}, past {BUS_STEP_BOUND:?}: {message}");
    }
    println!("ANSWER {message}");
    return Ok(());
}

/// Runs one service start in the child role that has no further thread.
fn run_child_service(service: &str) -> Result<()> {
    match service {
        "portal" => {
            let bus = Arc::new(PrivateBus::start()?);
            lower_own_thread_limit()?;
            let started = Instant::now();
            let outcome = AppearancePortal::serve(PortalStart {
                color_scheme: Some(ColorSchemePreference::Dark),
                accent_color: None,
                bus,
            })
            .map(|_portal| return ());
            return refused_start("starting private XDG Settings portal", outcome, started);
        }
        "plasma" => {
            let bus = Arc::new(PrivateBus::start()?);
            lower_own_thread_limit()?;
            let started = Instant::now();
            let outcome = PlasmaServices::start(NotificationMode::Kde, bus, Instant::now())
                .map(|_services| return ());
            return refused_start(
                "starting the private notification services",
                outcome,
                started,
            );
        }
        "keyboard" => {
            let bus = Arc::new(PrivateBus::start()?);
            lower_own_thread_limit()?;
            let allowed = Arc::new(Mutex::new(AllowedOrcaRoots::new(std::process::id())));
            let started = Instant::now();
            let outcome =
                OrcaKeyboardMonitor::start(bus.address(), allowed).map(|_monitor| return ());
            return refused_start(
                "serving org.freedesktop.a11y.KeyboardMonitor on the private session bus",
                outcome,
                started,
            );
        }
        "a11y" => {
            let bus = Arc::new(PrivateBus::start()?);
            let started = Instant::now();
            let outcome = A11yService::start(bus).map(|_service| return ());
            return refused_start(
                "connecting to the private accessibility bus",
                outcome,
                started,
            );
        }
        other => bail!("unknown child service {other}"),
    }
}

/// The child role that starts one service with no further thread.
#[test]
#[ignore = "runs only as the child of each_service_start_says_why_not_and_each_name_errors_within_the_bound_when_the_system_gives_no_further_thread"]
fn no_thread_service_start_child() {
    let Ok(service) = std::env::var(CHILD_SERVICE) else {
        return;
    };
    let outcome = run_child_service(service.as_str());
    if let Err(error) = outcome {
        panic!("{error:#}");
    }
}

/// Checks the error a client gets from each served name on a bus where none of them started.
fn each_name_refuses_within_the_bound(address: &str) -> Result<()> {
    let client = connect(address)?;
    // The seven names this package serves on the private bus.
    let portal_started = Instant::now();
    let portal = Proxy::new(
        &client,
        "org.freedesktop.portal.Desktop",
        "/org/freedesktop/portal/desktop",
        "org.freedesktop.portal.Settings",
    )?;
    let portal_result: zbus::Result<zbus::OwnedVariant> =
        portal.call("ReadOne", &("org.freedesktop.appearance", "color-scheme"));
    check_service_unknown(
        "org.freedesktop.portal.Settings",
        portal_result.err(),
        portal_started,
    )?;

    let notifications_started = Instant::now();
    let notifications = Proxy::new(
        &client,
        "org.freedesktop.Notifications",
        "/org/freedesktop/Notifications",
        "org.freedesktop.Notifications",
    )?;
    let notifications_result: zbus::Result<Vec<String>> =
        notifications.call("GetCapabilities", &());
    check_service_unknown(
        "org.freedesktop.Notifications",
        notifications_result.err(),
        notifications_started,
    )?;

    let job_view_started = Instant::now();
    let job_view = Proxy::new(
        &client,
        "org.kde.JobViewServer",
        "/JobViewServer",
        "org.kde.JobViewServer",
    )?;
    let job_view_result: zbus::Result<zbus::OwnedObjectPath> = job_view.call(
        "requestView",
        &("app".to_string(), "icon".to_string(), 1_i32),
    );
    check_service_unknown(
        "org.kde.JobViewServer",
        job_view_result.err(),
        job_view_started,
    )?;

    let kuiserver_started = Instant::now();
    let kuiserver = Proxy::new(
        &client,
        "org.kde.kuiserver",
        "/JobViewServer",
        "org.kde.kuiserver",
    )?;
    let kuiserver_result: zbus::Result<bool> = kuiserver.call("requiresJobTracker", &());
    check_service_unknown(
        "org.kde.kuiserver",
        kuiserver_result.err(),
        kuiserver_started,
    )?;

    let a11y_bus_started = Instant::now();
    let a11y_bus = Proxy::new(&client, "org.a11y.Bus", "/org/a11y/bus", "org.a11y.Bus")?;
    let a11y_bus_result: zbus::Result<String> = a11y_bus.call("GetAddress", &());
    check_service_unknown("org.a11y.Bus", a11y_bus_result.err(), a11y_bus_started)?;

    let a11y_status_started = Instant::now();
    let a11y_status = Proxy::new(
        &client,
        "org.a11y.Status",
        "/org/a11y/bus",
        "org.freedesktop.DBus.Properties",
    )?;
    let a11y_status_result: zbus::Result<zbus::OwnedVariant> = a11y_status.call(
        "Get",
        &("org.a11y.Status".to_string(), "IsEnabled".to_string()),
    );
    check_service_unknown(
        "org.a11y.Status",
        a11y_status_result.err(),
        a11y_status_started,
    )?;

    let keyboard_started = Instant::now();
    let keyboard = Proxy::new(
        &client,
        MANAGER_NAME,
        MANAGER_PATH,
        "org.freedesktop.a11y.KeyboardMonitor",
    )?;
    let keyboard_result: zbus::Result<()> = keyboard.call("WatchKeyboard", &());
    check_service_unknown(MANAGER_NAME, keyboard_result.err(), keyboard_started)?;
    return Ok(());
}

/// Checks that a caller met the daemon's unknown-name error within the method bound.
fn check_service_unknown(
    name: &str,
    outcome: Option<zbus::Error>,
    started: Instant,
) -> Result<()> {
    let error = outcome.context(format!("a call to {name} unexpectedly succeeded"))?;
    let unknown = match &error {
        zbus::Error::MethodError(error_name, _, _) => {
            error_name.to_string() == "org.freedesktop.DBus.Error.ServiceUnknown"
        }
        zbus::Error::FDO(reply) => {
            zbus::DBusError::name(&**reply) == "org.freedesktop.DBus.Error.ServiceUnknown"
        }
        _other => false,
    };
    if !unknown {
        bail!("a call to {name} gave an error other than ServiceUnknown: {error}");
    }
    let elapsed = started.elapsed();
    if elapsed >= BUS_STEP_BOUND {
        bail!("the error from {name} arrived after {elapsed:?}, past {BUS_STEP_BOUND:?}");
    }
    return Ok(());
}

/// Each service start says why the session could not start it,
///  and each name's caller gets an error within the bound.
#[test]
fn each_service_start_says_why_not_and_each_name_errors_within_the_bound_when_the_system_gives_no_further_thread()
-> Result<()> {
    for service in ["portal", "plasma", "keyboard"] {
        let child_output = run_service_child(service, None, None, None)?;
        child_succeeded(&child_output, service)?;
    }
    let real_daemon = find_program("dbus-daemon")?;
    let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let wrapper_root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "nws-no-thread-wrapper-{}-{sequence}",
        std::process::id()
    ));
    let scratch = Scratch(wrapper_root.clone());
    let wrapper_directory = wrapper_root.join("bin");
    write_no_thread_daemon(&wrapper_directory)?;
    write_executable_stub(&wrapper_directory, "at-spi2-registryd")?;
    let original_path = std::env::var_os("PATH").context("PATH is not set")?;
    let mut search_path = std::ffi::OsString::from(format!("{}:", wrapper_directory.display()));
    search_path.push(original_path);
    let a11y_output = run_service_child(
        "a11y",
        Some(Path::new(&search_path)),
        Some(&real_daemon),
        Some("-a11y-"),
    )?;
    child_succeeded(&a11y_output, "a11y")?;
    drop(scratch);

    let bus = PrivateBus::start()?;
    each_name_refuses_within_the_bound(bus.address())?;
    return Ok(());
}

/// Kills and reaps a session process when the test ends before it exits.
struct ChildGuard(Child);

impl Drop for ChildGuard {
    fn drop(&mut self) {
        if let Ok(Some(_status)) = self.0.try_wait() {
            return;
        }
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Waits for the session to exit within the bound,
///  or kills it.
fn wait_for_exit(child: &mut Child) -> Result<Option<std::process::ExitStatus>> {
    let deadline = Instant::now() + WAIT_BOUND;
    loop {
        if let Some(status) = child.try_wait().context("checking the session process")? {
            return Ok(Some(status));
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Ok(None);
        }
        std::thread::sleep(LOOK_AGAIN);
    }
}

/// The built session says why it could not start when the system gives it no further thread.
#[test]
fn the_session_says_why_it_cannot_start_when_the_system_gives_no_further_thread() -> Result<()> {
    let real_daemon = find_program("dbus-daemon")?;
    let runtime_base = short_runtime_base()?;
    let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let runtime = runtime_base.join(format!("nws-nt{sequence}"));
    let _ = fs::remove_dir_all(&runtime);
    fs::create_dir_all(&runtime).context("making the test runtime directory")?;
    let scratch = Scratch(runtime.clone());
    let wrapper_directory = runtime.join("bin");
    write_no_thread_daemon(&wrapper_directory)?;
    let home = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "nws-no-thread-home-{}-{sequence}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&home);
    for sub in ["home", "config", "data", "cache"] {
        fs::create_dir_all(home.join(sub)).context("making the test home")?;
    }
    let scratch_home = Scratch(home.clone());
    let log_path = runtime.join("session.log");
    let log = fs::File::create(&log_path).context("creating the session log")?;
    let original_path = std::env::var_os("PATH").context("PATH is not set")?;
    let mut search_path = std::ffi::OsString::from(format!("{}:", wrapper_directory.display()));
    search_path.push(original_path);
    let mut command = Command::new(env!("CARGO_BIN_EXE_monochromatic-nested-wayland-session"));
    command
        .args([
            "--headless",
            "--gpu",
            "software",
            "--size",
            "400x300",
            "--color-scheme",
            "dark",
            "--",
            "/bin/sleep",
            "60",
        ])
        .env("PATH", search_path)
        .env("XDG_RUNTIME_DIR", &runtime)
        .env("HOME", home.join("home"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_CACHE_HOME", home.join("cache"))
        .env(REAL_DAEMON, real_daemon.as_os_str())
        .env_remove(DAEMON_LABEL)
        .env_remove("DISPLAY")
        .env_remove("XAUTHORITY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .env_remove("DBUS_STARTER_ADDRESS")
        .env_remove("DBUS_STARTER_BUS_TYPE")
        .stdin(Stdio::null())
        .stdout(Stdio::from(
            log.try_clone().context("duplicating the session log")?,
        ))
        .stderr(log)
        .spawn()
        .context("starting the compositor")?;
    let spawned = command.spawn().context("starting the compositor")?;
    let mut guard = ChildGuard(spawned);
    let status = wait_for_exit(&mut guard.0)?;
    let log_text = fs::read_to_string(&log_path).unwrap_or_default();
    let Some(status) = status else {
        bail!("the session did not exit within {WAIT_BOUND:?}; log:\n{log_text}");
    };
    assert_eq!(
        status.code(),
        Some(1),
        "the session should report an error, not panic ({status}); log:\n{log_text}"
    );
    assert!(
        log_text.contains(REFUSED_THREAD),
        "the session error does not name the refused helper thread:\n{log_text}"
    );
    assert!(
        log_text.contains("starting private XDG Settings portal"),
        "the session error does not name the portal start:\n{log_text}"
    );
    drop(scratch_home);
    drop(scratch);
    return Ok(());
}
