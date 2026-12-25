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

/// The watch writes both shell path files again when the declaration they are made from changes.
#[test]
fn watch_keeps_the_shell_path_files_current_when_the_declaration_changes() {
    use std::io::BufRead;
    let harness = Harness::new();
    let config = r#"{"rules": [{"kind": "shell-path", "id": "shell-path",
        "declaration": "package/environment/launcher/repository-declaration.json",
        "directories": ["package/*/*/node_modules/.bin"],
        "bashOutput": ".cache/path.bash",
        "fishOutput": ".cache/path.fish"}]}"#;
    harness.write("file-enforcer.config.jsonc", config);
    harness.write(
        "package/environment/launcher/repository-declaration.json",
        r#"{"pathEntries": [".cache/bin"], "variables": {}}"#,
    );
    harness.write(".cache/bin/tool", "x");
    harness.write(".cache/other/tool", "x");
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
    let initial = harness.read(".cache/path.bash");
    assert!(initial.contains(".cache/bin"), "{initial}");
    assert!(!initial.contains(".cache/other"), "{initial}");
    harness.write(
        "package/environment/launcher/repository-declaration.json",
        r#"{"pathEntries": [".cache/bin", ".cache/other"], "variables": {}}"#,
    );
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
    let mut updated = String::new();
    let mut fish = String::new();
    while std::time::Instant::now() < deadline {
        updated = harness.read(".cache/path.bash");
        fish = harness.read(".cache/path.fish");
        if updated.contains(".cache/other") && fish.contains(".cache/other") {
            break;
        }
        let _ = receiver.recv_timeout(std::time::Duration::from_millis(200));
    }
    assert!(
        updated.contains(".cache/bin") && updated.contains(".cache/other"),
        "{updated}"
    );
    assert!(
        fish.contains(".cache/bin") && fish.contains(".cache/other"),
        "{fish}"
    );
    child.kill().expect("kill the watch client");
    let _ = child.wait();
    assert!(
        harness.servers_gone_within(15),
        "the server notices the client left and exits when idle"
    );
}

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
        .env("XDG_CONFIG_HOME", harness.home.path().join(".config"))
        .env("XDG_DATA_HOME", harness.home.path().join(".local/share"))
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
    let mut exited = false;
    while std::time::Instant::now() < deadline {
        if recorder_child
            .try_wait()
            .expect("check the recorder")
            .is_some()
        {
            exited = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    if !exited {
        let _ = recorder_child.kill();
    }
    let status = recorder_child.wait().expect("reap the recorder");
    let _ = reader.join();
    assert!(
        exited,
        "the recorder ends after the watch client leaves: {status}"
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
    // Built the way `package/nested-wayland-session/cli/src/notification_format.rs:49` writes a call:
    // every byte outside ASCII letters, digits and `-._~` is written as `%XX`.
    // The words are the ones the watcher always sent, urgency 1 is normal, `expire=-1` leaves the stay to the server,
    // and the hint `x-kde-appname` names the channel.
    assert!(
        text.contains(
            "app=file-enforcer icon= summary=file-enforcer%3A%20write%20protected \
             body=%22CLAUDE.md%22%20was%20modified%20externally%20and%20has%20been%20reverted. actions= \
             hints=desktop-entry:s:,urgency:y:1,x-kde-appname:s:monochromatic-generated-file-put-back expire=-1"
        ),
        "{text}"
    );
}

/// What:
///  Runs the watch command with no session bus at the address it is given,
///  edits a generated file by hand,
///  and checks that the warning,
///  the regeneration and the reason no notification was shown all arrive.
/// Why:
///  The notification is an extra message,
///  so a desktop that cannot show it must never fail or hide a watch run's terminal report,
///  and the report says why nobody was told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reports a hand edit and why no notification was shown without a session bus', () => { ... });
/// ```
#[test]
fn watch_reports_a_hand_edit_and_why_no_notification_was_shown_without_a_session_bus() {
    use std::io::BufRead;
    let harness = Harness::new();
    harness.write("file-enforcer.config.jsonc", CONFIG);
    harness.write("AGENTS.md", "body\n");
    // The harness command gives a session bus address that leads nowhere.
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
    let not_shown = wait_for_code(&receiver, "notification-not-shown", 15);
    assert_eq!(not_shown["type"], "warning", "{not_shown}");
    assert_eq!(not_shown["path"], "CLAUDE.md", "{not_shown}");
    assert!(
        not_shown["message"]
            .as_str()
            .unwrap_or_default()
            .contains("no notification service"),
        "{not_shown}"
    );
    child.kill().expect("kill the watch client");
    let _ = child.wait();
    assert!(
        harness.servers_gone_within(15),
        "the server notices the client left and exits when idle"
    );
}
