//! Unit tests for the `bubblewrap` argument builder.

/// Imports the owned path type for the short runtime directory.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the argument builder and the context it reads.
use super::{
    OrcaSandboxContext,
    build_bubblewrap_arguments,
};
use crate::orca_layout::OrcaLayout;

/// Creates a short runtime directory under `XDG_RUNTIME_DIR` for one test.
fn runtime(name: &str) -> PathBuf {
    let root = std::env::var_os("XDG_RUNTIME_DIR").expect("XDG_RUNTIME_DIR is set");
    let directory =
        PathBuf::from(root).join(format!("nws-orca-sandbox-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("make the test runtime directory");
    return directory;
}

/// Converts one argument vector into lossy strings for readable assertions.
fn argument_text(arguments: &[std::ffi::OsString]) -> Vec<String> {
    return arguments
        .iter()
        .map(|argument| return argument.to_string_lossy().into_owned())
        .collect();
}

/// The sandbox runs Orca in a fresh process namespace with its own home and no host root bind.
#[test]
fn the_sandbox_isolates_orca_and_binds_only_session_paths() {
    let runtime_directory = runtime("args");
    let layout = OrcaLayout::create(&runtime_directory, None).expect("create layout");
    let wayland_socket = runtime_directory.join("wayland-3");
    let session_bus = runtime_directory.join("bus");
    let accessibility_bus = runtime_directory.join("a11y");
    let speech = runtime_directory.join("speech");
    let context = OrcaSandboxContext {
        runtime_directory: &runtime_directory,
        wayland_socket: &wayland_socket,
        session_bus_directory: &session_bus,
        session_bus_address: "unix:path=/tmp/session",
        accessibility_bus_directory: &accessibility_bus,
        accessibility_bus_address: "unix:path=/tmp/a11y",
        speech_directory: &speech,
        speech_address: "unix_socket:/tmp/speech",
        layout: &layout,
    };
    let arguments = build_bubblewrap_arguments(&context, Path::new("/usr/bin/orca"), true);
    let text = argument_text(&arguments);
    assert!(
        text.iter()
            .any(|value| return value == "--unshare-user"),
        "{text:?}"
    );
    assert!(
        text.iter()
            .any(|value| return value == "--unshare-pid"),
        "{text:?}"
    );
    assert!(
        text.windows(2)
            .any(|pair| return pair[0] == "--proc" && pair[1] == "/proc"),
        "{text:?}"
    );
    assert!(
        text.iter()
            .any(|value| return value == "--clearenv"),
        "{text:?}"
    );
    assert!(
        !text.windows(3).any(|triple| {
            return (triple[0] == "--bind"
                || triple[0] == "--ro-bind"
                || triple[0] == "--dev-bind")
                && triple[1] == "/"
                && triple[2] == "/";
        }),
        "the host root must not be bound: {text:?}"
    );
    let home = layout.home_dir().to_str().expect("utf8");
    assert!(
        text.windows(3).any(|pair| {
            return pair[0] == "--bind" && pair[1] == home && pair[2] == home;
        }),
        "the Orca home must be bound read-write: {text:?}"
    );
    let wayland = wayland_socket.to_str().expect("utf8");
    assert!(
        text.windows(3).any(|pair| {
            return pair[0] == "--bind" && pair[1] == wayland && pair[2] == wayland;
        }),
        "the nested Wayland socket must be bound: {text:?}"
    );
    assert!(
        text.iter()
            .any(|value| return value == "GSETTINGS_BACKEND"),
        "{text:?}"
    );
    assert!(
        text.iter().any(|value| return value == "keyfile"),
        "{text:?}"
    );
    assert!(
        text.iter()
            .any(|value| return value == "AT_SPI_BUS_ADDRESS"),
        "{text:?}"
    );
    assert!(
        text.iter()
            .any(|value| return value == "SPEECHD_ADDRESS"),
        "{text:?}"
    );
    assert!(
        text.iter()
            .any(|value| return value == "/usr/bin/orca"),
        "{text:?}"
    );
    assert!(
        text.iter()
            .any(|value| return value == "--debug-file"),
        "{text:?}"
    );
    let debug_log = layout.debug_log().to_str().expect("utf8");
    assert!(
        text.iter().any(|value| return value == debug_log),
        "{text:?}"
    );
    let without_proc =
        build_bubblewrap_arguments(&context, Path::new("/usr/bin/orca"), false);
    let without_proc_text = argument_text(&without_proc);
    assert!(
        !without_proc_text
            .windows(2)
            .any(|pair| return pair[0] == "--proc" && pair[1] == "/proc"),
        "the fallback must not mount a private /proc: {without_proc_text:?}"
    );
    assert!(
        without_proc_text
            .iter()
            .any(|value| return value == "--unshare-user"),
        "the fallback keeps the user namespace: {without_proc_text:?}"
    );
    assert!(
        without_proc_text
            .iter()
            .any(|value| return value == "--unshare-pid"),
        "the fallback keeps the process namespace: {without_proc_text:?}"
    );
    let _ = std::fs::remove_dir_all(&runtime_directory);
}
