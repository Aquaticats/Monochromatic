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
    use std::os::unix::fs::PermissionsExt;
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
    // The stand-in `notify-send` records the arguments the watcher gave it and forwards one Notify call
    // through `dbus-send`, because the host's AppArmor profile for `/usr/bin/notify-send` refuses a private bus path.
    let bin = harness.runtime.path().join("bin");
    std::fs::create_dir_all(&bin).expect("make the stand-in bin folder");
    let standin = bin.join("notify-send");
    std::fs::write(
        &standin,
        r#"#!/usr/bin/env node
const { appendFileSync } = require('node:fs');
const { spawnSync } = require('node:child_process');
const args = process.argv.slice(2);
const appArgument = args.find(function findApp(argument) { return argument.startsWith('--app-name='); });
const app = appArgument === undefined ? '' : appArgument.slice('--app-name='.length);
const positional = args.filter(function notOption(argument) { return !argument.startsWith('--'); });
const [title = '', body = ''] = positional;
if (process.env.FAKE_NOTIFY_ARGUMENTS_LOG) appendFileSync(process.env.FAKE_NOTIFY_ARGUMENTS_LOG, JSON.stringify(args) + '\n');
const result = spawnSync('dbus-send', ['--session', '--print-reply', '--dest=org.freedesktop.Notifications', '/org/freedesktop/Notifications', 'org.freedesktop.Notifications.Notify', 'string:' + app, 'uint32:0', 'string:', 'string:' + title, 'string:' + body, 'array:string:', 'dict:string:variant:', 'int32:5000'], { encoding: 'utf8' });
process.exit(result.status === null ? 1 : result.status);
"#,
    )
    .expect("write the stand-in notify-send");
    std::fs::set_permissions(&standin, std::fs::Permissions::from_mode(0o755))
        .expect("make the stand-in executable");
    let arguments_log = harness.runtime.path().join("notify-arguments.log");
    let host_path = std::env::var("PATH").unwrap_or_default();
    let recorder_path = format!("{}:{host_path}", bin.display());
    let log = harness.runtime.path().join("notifications.log");
    let mut recorder_child = Command::new(&recorder)
        .arg("--log")
        .arg(&log)
        .args(["--notifications", "freedesktop", "--"])
        .arg(env!("CARGO_BIN_EXE_file-enforcer"))
        .arg("watch")
        .current_dir(harness.repo.path())
        .env("PATH", recorder_path)
        .env("FAKE_NOTIFY_ARGUMENTS_LOG", &arguments_log)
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
    assert!(text.contains("app=file-enforcer"), "{text}");
    assert!(text.contains("CLAUDE.md"), "{text}");
    assert!(
        text.contains("summary=file-enforcer%3A%20write%20protected"),
        "{text}"
    );
}

/// What:
///  Runs the watch command with no `notify-send` on its `PATH`,
///  edits a generated file by hand,
///  and checks the warning and regeneration still arrive.
/// Why:
///  The notification is an extra message,
///  so a missing desktop program must never fail or hide a watch run's terminal report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps reporting a hand edit when notify-send is missing', () => { ... });
/// ```
#[test]
fn watch_still_reports_a_hand_edit_when_notify_send_is_missing() {
    use std::io::BufRead;
    let harness = Harness::new();
    harness.write("file-enforcer.config.jsonc", CONFIG);
    harness.write("AGENTS.md", "body\n");
    let empty_bin = harness.runtime.path().join("empty-bin");
    std::fs::create_dir_all(&empty_bin).expect("make an empty bin folder");
    let mut child = harness
        .command(&["watch"])
        .env("PATH", &empty_bin)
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
    child.kill().expect("kill the watch client");
    let _ = child.wait();
    assert!(
        harness.servers_gone_within(15),
        "the server notices the client left and exits when idle"
    );
}
