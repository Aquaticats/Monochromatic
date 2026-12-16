//! What:
//!  The binary test for the watch command,
//! and the wait its lines arrive through.
//! Why:
//! Watch is the one long-running command:
//! it prints a line per event,
//! regenerates on an input change,
//! and warns when a generated file was edited by hand.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe("the watch command", () => { it("...", () => { ... }); });
//! ```

use crate::support::{
    CONFIG,
    Harness,
    notification_recorder,
};

/// What:
///  Wait for a line with the given `code` from a watch child's line channel,
/// within a time limit.
/// Why:
///  Watch output arrives asynchronously after file-system events.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function waitForCode(lines: Channel<object>, code: string, seconds: number): Promise<object>
/// ```
fn wait_for_code(
    lines: &std::sync::mpsc::Receiver<serde_json::Value>,
    code: &str,
    seconds: u64,
) -> serde_json::Value {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(seconds);
    while std::time::Instant::now() < deadline {
        if let Ok(line) = lines.recv_timeout(std::time::Duration::from_millis(200))
            && line["code"] == code
        {
            return line;
        }
    }
    panic!("no line with code {code} within {seconds} seconds");
}

#[test]
fn watch_regenerates_on_input_changes_and_warns_on_hand_edits() {
    use std::io::BufRead;
    let harness = Harness::new();
    harness.write("file-enforcer.config.jsonc", CONFIG);
    harness.write("AGENTS.md", "body\n");
    let mut child = harness
        .command(&["watch"])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("spawn");
    let stdout = child.stdout.take().expect("piped stdout");
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for line in std::io::BufReader::new(stdout)
            .lines()
            .map_while(Result::ok)
        {
            if let Ok(value) = serde_json::from_str(&line) {
                let _ = sender.send(value);
            }
        }
    });
    wait_for_code(&receiver, "watch-started", 15);
    wait_for_code(&receiver, "file-written", 15);
    assert_eq!(harness.read("CLAUDE.md"), "head\nbody\n");
    harness.write("AGENTS.md", "changed\n");
    wait_for_code(&receiver, "file-written", 15);
    assert_eq!(harness.read("CLAUDE.md"), "head\nchanged\n");
    harness.write("CLAUDE.md", "edited by hand\n");
    let warning = wait_for_code(&receiver, "generated-file-edited", 15);
    assert!(
        warning["message"]
            .as_str()
            .unwrap_or_default()
            .contains("CLAUDE.md"),
        "{warning}"
    );
    wait_for_code(&receiver, "file-written", 15);
    assert_eq!(
        harness.read("CLAUDE.md"),
        "head\nchanged\n",
        "the hand edit was regenerated away"
    );
    child.kill().expect("kill the watch client");
    let _ = child.wait();
    assert!(
        harness.servers_gone_within(15),
        "the server notices the client left and exits when idle"
    );
}

/// What:
///  Runs the built watch client under the shared notification recorder,
///  edits a generated file by hand,
///  and reads the notification back from the recorder's stand-in service.
/// Why:
///  The retired TypeScript watcher told the desktop when it reverted a hand-edited managed file;
///  this test proves the Rust watcher sends exactly that message over a private session bus,
///  names the file,
///  and sends none for an ordinary source-driven regeneration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('notifies the desktop when it reverts a hand-edited managed file', () => { ... });
/// ```
#[test]
fn watch_notifies_the_desktop_when_it_reverts_a_hand_edited_managed_file() {
    use std::io::BufRead;
    use std::process::{
        Command,
        Stdio,
    };
    let harness = Harness::new();
    harness.write("file-enforcer.config.jsonc", CONFIG);
    harness.write("AGENTS.md", "body\n");
    let repository = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..");
    let recorder = notification_recorder(&repository);
    let log = harness.runtime.path().join("notifications.log");
    let mut recorder_child = Command::new(&recorder)
        .arg("--log")
        .arg(&log)
        .args(["--notifications", "freedesktop", "--"])
        .arg(env!("CARGO_BIN_EXE_file-enforcer"))
        .arg("watch")
        .current_dir(harness.repo.path())
        .env("XDG_RUNTIME_DIR", harness.runtime.path())
        .env("HOME", harness.home.path())
        .env("XDG_CACHE_HOME", harness.home.path().join(".cache"))
        .env("FILE_ENFORCER_IDLE_SECONDS", "2")
        .env(
            "DBUS_SESSION_BUS_ADDRESS",
            format!(
                "unix:path={}",
                harness.runtime.path().join("no-session-bus").display()
            ),
        )
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn the notification recorder around watch");
    let stdout = recorder_child.stdout.take().expect("piped stdout");
    let (sender, receiver) = std::sync::mpsc::channel();
    let reader = std::thread::spawn(move || {
        for line in std::io::BufReader::new(stdout)
            .lines()
            .map_while(Result::ok)
        {
            if let Ok(value) = serde_json::from_str::<serde_json::Value>(&line) {
                let _ = sender.send(value);
            }
        }
    });
    wait_for_code(&receiver, "watch-started", 15);
    wait_for_code(&receiver, "file-written", 15);
    assert_eq!(harness.read("CLAUDE.md"), "head\nbody\n");
    // The initial write happens before the watcher is armed; one source-driven cycle settles it and must notify nobody.
    harness.write("AGENTS.md", "prepared\n");
    wait_for_code(&receiver, "file-written", 15);
    assert_eq!(harness.read("CLAUDE.md"), "head\nprepared\n");
    harness.write("CLAUDE.md", "edited by hand\n");
    let warning = wait_for_code(&receiver, "generated-file-edited", 15);
    assert!(
        warning["message"]
            .as_str()
            .unwrap_or_default()
            .contains("CLAUDE.md"),
        "{warning}"
    );
    wait_for_code(&receiver, "file-written", 15);
    assert_eq!(harness.read("CLAUDE.md"), "head\nprepared\n");
    // An ordinary source change regenerates the managed file and must not add a second notification;
    // the cycle also joins the notification the hand edit started.
    harness.write("AGENTS.md", "changed\n");
    wait_for_code(&receiver, "file-written", 15);
    assert_eq!(harness.read("CLAUDE.md"), "head\nchanged\n");
    let server_pids = harness.server_pids();
    assert_eq!(server_pids.len(), 1, "watch started one server");
    // SAFETY: `kill` with a positive pid and SIGTERM has no memory-safety preconditions.
    unsafe {
        libc::kill(server_pids[0], libc::SIGTERM);
    }
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let mut status = None;
    while std::time::Instant::now() < deadline {
        if let Some(exit) = recorder_child.try_wait().expect("wait the recorder") {
            status = Some(exit);
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    if status.is_none() {
        let _ = recorder_child.kill();
        let _ = recorder_child.wait();
    }
    let _ = reader.join();
    assert!(
        status.is_some(),
        "the recorder ends after the watch client leaves"
    );
    let text = std::fs::read_to_string(&log).expect("the recorder wrote its notification log");
    assert!(
        text.starts_with("1 "),
        "one notification was recorded: {text}"
    );
    assert_eq!(
        text.matches(" notify ").count(),
        1,
        "only the hand edit notified: {text}"
    );
    assert!(text.contains("app=file-enforcer"), "{text}");
    assert!(text.contains("CLAUDE.md"), "{text}");
    assert!(
        text.contains("summary=file-enforcer%3A%20write%20protected"),
        "{text}"
    );
}
