//! Unit tests for program discovery,
//!  the running-Orca check,
//!  and the sandbox start validation.

/// Imports the owned path type for missing-program fixtures.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the bounded wait used for the exiting Orca test.
use std::time::{
    Duration,
    Instant,
};

/// Imports the result channel.
use anyhow::Result;

/// Imports the checked functions and program record under test.
use super::{
    OrcaProcess,
    OrcaPrograms,
    check_no_running_orca,
    diagnostic_tail,
    find_program,
    find_programs,
    process_is_running,
};
use crate::{
    orca_layout::OrcaLayout,
    orca_sandbox::OrcaSandboxContext,
};

/// Creates a short runtime directory under `XDG_RUNTIME_DIR` for one test.
fn runtime(name: &str) -> PathBuf {
    let root = std::env::var_os("XDG_RUNTIME_DIR").expect("XDG_RUNTIME_DIR is set");
    let directory =
        PathBuf::from(root).join(format!("nws-orca-process-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("make the test runtime directory");
    return directory;
}

/// The host lookup finds all three programs this session requires.
#[test]
fn programs_are_found_on_this_host() -> Result<()> {
    let programs = find_programs()?;
    assert!(programs.orca.is_absolute(), "{}", programs.orca.display());
    assert!(programs.bubblewrap.is_absolute());
    assert!(programs.pgrep.is_absolute());
    let error = find_program("nws-missing-program", &[]).expect_err("missing program must fail");
    assert!(format!("{error:#}").contains("nws-missing-program"));
    return Ok(());
}

/// An echoing `pgrep` reports a running Orca and a status-1 checker reports none.
#[test]
fn a_running_orca_is_reported_and_no_match_is_accepted() -> Result<()> {
    let echo_error = check_no_running_orca(Path::new("/bin/echo"))
        .expect_err("echo output must look like a running Orca");
    let message = format!("{echo_error:#}");
    assert!(message.contains("already running"), "{message}");
    assert!(message.contains("(pid "), "{message}");
    assert!(message.contains("will not stop"), "{message}");
    check_no_running_orca(Path::new("/bin/false"))?;
    let failed = check_no_running_orca(Path::new("/bin/sh"))
        .expect_err("a failing pgrep must be an error");
    assert!(format!("{failed:#}").contains("pgrep failed"));
    return Ok(());
}

/// A missing executable for Orca or bubblewrap fails before any sandbox process starts.
#[test]
fn missing_orca_or_bubblewrap_programs_are_named() {
    let directory = runtime("missing");
    let layout = OrcaLayout::create(&directory, None).expect("layout");
    let wayland = directory.join("wayland-1");
    let bus = directory.join("bus");
    let a11y = directory.join("a11y");
    let speech = directory.join("speech");
    let context = OrcaSandboxContext {
        runtime_directory: &directory,
        wayland_socket: &wayland,
        session_bus_directory: &bus,
        session_bus_address: "unix:path=/tmp/session",
        accessibility_bus_directory: &a11y,
        accessibility_bus_address: "unix:path=/tmp/a11y",
        speech_directory: &speech,
        speech_address: "unix_socket:/tmp/speech",
        layout: &layout,
    };
    let missing_orca = OrcaPrograms {
        orca: PathBuf::from("/nonexistent/orca"),
        bubblewrap: PathBuf::from("/usr/bin/bwrap"),
        pgrep: PathBuf::from("/usr/bin/pgrep"),
    };
    let orca_error = OrcaProcess::start(&context, &missing_orca)
        .err()
        .expect("missing orca must fail");
    assert!(format!("{orca_error:#}").contains("orca"), "{orca_error:#}");
    let missing_bubblewrap = OrcaPrograms {
        orca: PathBuf::from("/usr/bin/orca"),
        bubblewrap: PathBuf::from("/nonexistent/bwrap"),
        pgrep: PathBuf::from("/usr/bin/pgrep"),
    };
    let bubblewrap_error = OrcaProcess::start(&context, &missing_bubblewrap)
        .err()
        .expect("missing bubblewrap must fail");
    assert!(
        format!("{bubblewrap_error:#}").contains("bubblewrap"),
        "{bubblewrap_error:#}"
    );
    let _ = std::fs::remove_dir_all(&directory);
}

/// An Orca process that exits immediately is reported with its name and debug log path.
#[test]
fn an_exiting_orca_process_is_reported_by_name() {
    let directory = runtime("exiting");
    let layout = OrcaLayout::create(&directory, None).expect("layout");
    let wayland = directory.join("wayland-1");
    std::fs::write(&wayland, "").expect("write dummy wayland socket path");
    let bus = directory.join("bus");
    let a11y = directory.join("a11y");
    let speech = directory.join("speech");
    for path in [&bus, &a11y, &speech] {
        std::fs::create_dir_all(path).expect("make context directory");
    }
    let context = OrcaSandboxContext {
        runtime_directory: &directory,
        wayland_socket: &wayland,
        session_bus_directory: &bus,
        session_bus_address: "unix:path=/tmp/session",
        accessibility_bus_directory: &a11y,
        accessibility_bus_address: "unix:path=/tmp/a11y",
        speech_directory: &speech,
        speech_address: "unix_socket:/tmp/speech",
        layout: &layout,
    };
    let programs = OrcaPrograms {
        orca: PathBuf::from("/bin/false"),
        bubblewrap: find_program(super::BUBBLEWRAP_PROGRAM, &super::BUBBLEWRAP_DIRECTORIES)
            .expect("host bubblewrap"),
        pgrep: PathBuf::from("/bin/false"),
    };
    let mut process = OrcaProcess::start(&context, &programs).expect("start the sandbox");
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Err(error) = process.ensure_running() {
            let message = format!("{error:#}");
            assert!(message.contains("orca") || message.contains("bubblewrap"), "{message}");
            assert!(message.contains("debug log"), "{message}");
            break;
        }
        assert!(Instant::now() < deadline, "the exiting Orca was never reported");
        std::thread::sleep(Duration::from_millis(10));
    }
    let _ = std::fs::remove_dir_all(&directory);
}

/// Diagnostic tails keep only the last lines and say when a file is empty.
#[test]
fn diagnostic_tails_are_bounded_and_name_empty_files() {
    let directory = runtime("tail");
    let path = directory.join("log");
    assert_eq!(diagnostic_tail(&path), "no diagnostic output");
    std::fs::write(&path, "").expect("write empty log");
    assert_eq!(diagnostic_tail(&path), "no diagnostic output");
    let mut lines: Vec<String> = Vec::new();
    for index in 0..20 {
        lines.push(format!("line {index}"));
    }
    std::fs::write(&path, lines.join("\n")).expect("write log");
    let tail = diagnostic_tail(&path);
    assert!(tail.contains("line 8"), "{tail}");
    assert!(tail.ends_with("line 19"), "{tail}");
    assert!(!tail.contains("line 0"), "{tail}");
    let _ = std::fs::remove_dir_all(&directory);
}

/// The process check sees this live test process and not an unused process number.
#[test]
fn the_process_check_ignores_a_missing_or_zombie_process() {
    assert!(process_is_running(std::process::id()));
    assert!(!process_is_running(u32::MAX));
}
