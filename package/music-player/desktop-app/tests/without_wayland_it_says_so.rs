//! On Linux a start with no Wayland display says so in plain words and fails.
//! The test offers an X11 display at `DISPLAY` and checks that the player does not connect to it.

#![cfg(target_os = "linux")]

use std::fs::File;
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{
    Command,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// Longest a start with no Wayland display may take to end.
const START_LIMIT: Duration = Duration::from_secs(10);
/// Pause between two checks whether the offered X11 server was connected to.
const POLL_INTERVAL: Duration = Duration::from_millis(10);
/// The port an X11 display number counts from:
/// display `:N` listens on TCP port `6000 + N`.
const X11_TCP_PORT_BASE: u16 = 6000;

/// A folder this test owns under the test runner's temporary folder.
fn test_folder() -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("without-wayland-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("make the test's folder");
    return folder;
}

/// Binds a TCP port that is also a valid X11 display number's port,
/// and answers the listener and `DISPLAY` text.
fn offer_x11_server() -> (TcpListener, String) {
    loop {
        let listener = TcpListener::bind(("127.0.0.1", 0))
            .expect("bind a TCP port for the offered X11 server");
        let port = listener
            .local_addr()
            .expect("read the offered X11 port")
            .port();
        let Some(display_number) = port.checked_sub(X11_TCP_PORT_BASE) else {
            continue;
        };
        let display = format!("127.0.0.1:{display_number}");
        return (listener, display);
    }
}

#[test]
fn without_wayland_it_says_so_and_does_not_connect_to_the_offered_x11_server() {
    let folder = test_folder();
    let home = folder.join("home");
    let runtime = folder.join("runtime");
    let config = folder.join("config");
    let cache = folder.join("cache");
    let data = folder.join("data");
    let state = folder.join("state");
    for path in [&home, &runtime, &config, &cache, &data, &state] {
        std::fs::create_dir_all(path).expect("make a session folder");
    }
    let (listener, display) = offer_x11_server();
    listener
        .set_nonblocking(true)
        .expect("poll the offered X11 server");
    let stderr_path = folder.join("stderr.txt");
    let stderr = File::create(&stderr_path).expect("make the player's error log");
    let mut child = Command::new(env!("CARGO_BIN_EXE_music-player"))
        .env_clear()
        .env(
            "PATH",
            std::env::var_os("PATH").expect("the test runner has PATH"),
        )
        .env("HOME", &home)
        .env("XDG_RUNTIME_DIR", &runtime)
        .env("XDG_CONFIG_HOME", &config)
        .env("XDG_CACHE_HOME", &cache)
        .env("XDG_DATA_HOME", &data)
        .env("XDG_STATE_HOME", &state)
        .env("LANG", "C.UTF-8")
        .env("DISPLAY", &display)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(stderr))
        .spawn()
        .expect("start the music player");
    let began = Instant::now();
    loop {
        match listener.accept() {
            Ok(_) => {
                let _ = child.kill();
                let _ = child.wait();
                panic!(
                    "the player connected to the offered X11 server at DISPLAY={display} instead of saying it needs Wayland"
                );
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(error) => panic!("poll the offered X11 server: {error}"),
        }
        if let Some(status) = child.try_wait().expect("ask whether the player ended") {
            assert!(!status.success(), "a start without Wayland must fail");
            let message = std::fs::read_to_string(&stderr_path).unwrap_or_default();
            assert!(
                message.contains("needs a Wayland desktop"),
                "the failure does not say that it needs a Wayland desktop; it said:\n{message}"
            );
            return;
        }
        assert!(
            began.elapsed() < START_LIMIT,
            "the player did not end within {START_LIMIT:?} without a Wayland display"
        );
        std::thread::sleep(POLL_INTERVAL);
    }
}
