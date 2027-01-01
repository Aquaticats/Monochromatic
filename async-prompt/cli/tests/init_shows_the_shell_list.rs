#![cfg(unix)]

//! What:
//! `async-prompt init` in a terminal shows the shells of this computer in a list,
//! and a tick taken away keeps that shell's start file without the line.
//! Why:
//! A person ticks shells instead of finding and editing four start files,
//! and no test may read or change the start files of this account.

use monochromatic_empty_home as _;

/// Import the hang limit every test of this repository waits under.
/// What:
/// `monochromatic_waiting_in_tests` is this repository's own library for tests that wait.
/// `A_HANG` is how long a test waits for something that has to come before it says that it never came.
/// Why:
/// The waits here are for real shells and processes,
/// and on a busy computer PowerShell alone took longer than the ten seconds these tests once gave it.
/// A test that passes never waits longer than it has to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { A_HANG } from '../../../waiting-in-tests/core-rust/src/lib.ts';
/// ```
use monochromatic_waiting_in_tests::A_HANG;

/// Import the file functions.
/// What:
/// `fs` writes fake shell programs and reads the start files left behind.
/// Why:
/// The list offers only shells whose program is on `PATH`,
/// and the test checks which files got the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import reading and writing on the pseudo-terminal.
/// What:
/// `Read` and `Write` are the traits for the terminal's bytes.
/// Why:
/// The test reads what the list drew and types the keys that tick a shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Readable, Writable } from 'node:stream';
/// ```
use std::io::{
    Read,
    Write,
};

/// Import the permission bits of Unix files.
/// What:
/// `PermissionsExt` adds numeric file modes to file permissions.
/// Why:
/// Each fake shell must be executable for the program lookup to count it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's `chmodSync` takes the same mode.
/// ```
use std::os::unix::fs::PermissionsExt;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a borrowed path and `PathBuf` owns its text.
/// Why:
/// The fixture names its home folder and each start file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the channel between threads.
/// What:
/// `mpsc` carries the terminal's bytes from the reader thread to the test.
/// Why:
/// Reading a terminal waits,
/// so a thread reads while the test waits and types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MessageChannel } from 'node:worker_threads';
/// ```
use std::sync::mpsc;

/// Import the thread starter.
/// What:
/// `thread` starts the reader beside the test.
/// Why:
/// The printed list must arrive before the test sends its keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;

/// Import the time limits.
/// What:
/// `Duration` is a span of time and `Instant` a moment of a clock.
/// Why:
/// Every wait for the list or the program ending has a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: setTimeout takes milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the description of a program for a pseudo-terminal.
/// What:
/// `CommandBuilder` holds a program,
/// its arguments and its variables.
/// Why:
/// The list needs a terminal to read keys from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node-pty';
/// ```
use portable_pty::CommandBuilder;

/// Import the pseudo-terminal types.
/// What:
/// `native_pty_system` gives the pseudo-terminal system,
/// and `PtySize` is the terminal's rows and columns.
/// Why:
/// The list wraps its lines by the width of the terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn(program, args, { cols: 120, rows: 24 });
/// ```
use portable_pty::{
    PtySize,
    native_pty_system,
};

/// What:
/// The path of the built `async-prompt` program.
/// Why:
/// The test runs this build and not an installed copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BINARY = process.env.CARGO_BIN_EXE_async_prompt!;
/// ```
const BINARY: &str = env!("CARGO_BIN_EXE_async-prompt");

/// What:
/// The four shells every list test covers.
/// Why:
/// All four have a hook and a start file of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHELLS = ['fish', 'bash', 'zsh', 'pwsh'];
/// ```
const SHELLS: [&str; 4] = ["fish", "bash", "zsh", "pwsh"];

/// What:
/// Makes a disposable folder under the package's build output.
/// Why:
/// Rule `ATH` forbids scratch under `/tmp`,
/// and the folder is removed when this value is dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scratch(name: string): TempDir
/// ```
fn scratch(name: &str) -> tempfile::TempDir {
    let root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("test-fixtures");
    fs::create_dir_all(&root).expect("makes the fixture root");
    return tempfile::Builder::new()
        .prefix(name)
        .tempdir_in(&root)
        .expect("makes a folder for this test");
}

/// What:
/// Writes a fake executable for each of the four shells into `home/bin`.
/// Why:
/// `init` offers the shells whose program is on `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fakeShells(home: string): string
/// ```
fn fake_shells(home: &Path) -> String {
    let bin: PathBuf = home.join("bin");
    fs::create_dir_all(&bin).expect("makes the bin folder");
    for name in SHELLS {
        let program: PathBuf = bin.join(name);
        fs::write(&program, "#!/bin/sh\nexit 1\n").expect("writes a fake shell");
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755))
            .expect("makes the fake shell executable");
    }
    return format!("{}:/usr/bin:/bin", bin.display());
}

/// What:
/// The start file of one shell under this home.
/// Why:
/// Each shell keeps its file in a folder of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startFile(home: string, shell: string): string
/// ```
fn start_file(
    home: &Path,
    shell: &str,
) -> PathBuf {
    return match shell {
        "bash" => home.join(".bashrc"),
        "zsh" => home.join(".zshrc"),
        "fish" => home.join(".config").join("fish").join("config.fish"),
        "pwsh" => home
            .join(".config")
            .join("powershell")
            .join("Microsoft.PowerShell_profile.ps1"),
        _ => panic!("unknown shell {shell}"),
    };
}

/// What:
/// Runs `async-prompt init` in a pseudo-terminal and types the given keys once the list appears.
/// Why:
/// The list needs a person at a terminal,
/// which a piped test has not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runList(home: string, pathValue: string, keys: string): [string, boolean]
/// ```
fn run_list(
    home: &Path,
    path_value: &str,
    keys: &[u8],
) -> (String, bool) {
    let pair = native_pty_system()
        .openpty(PtySize {
            rows: 24,
            cols: 120,
            pixel_width: 0,
            pixel_height: 0,
        })
        .expect("opens a pseudo-terminal");
    let mut command = CommandBuilder::new(BINARY);
    command.env_clear();
    command.env("HOME", home.display().to_string());
    command.env(
        "XDG_CONFIG_HOME",
        home.join(".config").display().to_string(),
    );
    command.env("XDG_STATE_HOME", home.join("state").display().to_string());
    command.env("ZDOTDIR", home.display().to_string());
    command.env("PATH", path_value);
    command.env("TERM", "xterm-256color");
    command.env("LANG", "C.UTF-8");
    command.cwd(home);
    command.arg("init");
    let mut child = pair
        .slave
        .spawn_command(command)
        .expect("starts async-prompt in the terminal");
    drop(pair.slave);
    let mut reader = pair
        .master
        .try_clone_reader()
        .expect("clones the terminal reader");
    let mut writer = pair
        .master
        .take_writer()
        .expect("takes the terminal writer");
    let (sender, receiver) = mpsc::channel::<Vec<u8>>();
    thread::spawn(move || {
        let mut buffer: [u8; 4096] = [0; 4096];
        loop {
            match reader.read(&mut buffer) {
                Ok(0) => break,
                Ok(count) => {
                    if sender.send(buffer[..count].to_vec()).is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    });
    let deadline: Instant = Instant::now() + A_HANG;
    let mut output: Vec<u8> = Vec::new();
    let mut sent: bool = false;
    let succeeded: bool = loop {
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            break false;
        }
        if let Ok(chunk) = receiver.recv_timeout(Duration::from_millis(50)) {
            output.extend_from_slice(&chunk);
        }
        if !sent
            && String::from_utf8_lossy(&output).contains("Tick the shells that should have it:")
        {
            writer.write_all(keys).expect("types the keys");
            writer.flush().expect("flushes the keys");
            sent = true;
        }
        if let Ok(Some(status)) = child.try_wait() {
            break status.success();
        }
    };
    while let Ok(chunk) = receiver.try_recv() {
        output.extend_from_slice(&chunk);
    }
    return (String::from_utf8_lossy(&output).into_owned(), succeeded);
}

/// What:
/// `init` lists all four shells and puts the line into every shell left ticked.
/// Why:
/// Taking the first tick away must keep `fish`'s file without the line
/// while the other shells get theirs.
#[test]
fn init_shows_the_four_shells_and_writes_the_ticked_ones() {
    let home = scratch("init-list");
    let path_value: String = fake_shells(home.path());
    let (printed, succeeded): (String, bool) = run_list(home.path(), &path_value, b" \r");
    assert!(succeeded, "{printed}");
    assert!(
        printed.contains("Every new terminal can load the hook of async-prompt."),
        "{printed}"
    );
    for shell in SHELLS {
        assert!(
            printed.contains(shell),
            "{shell} missing from list: {printed}"
        );
    }
    let fish_text: String = fs::read_to_string(start_file(home.path(), "fish")).unwrap_or_default();
    assert!(
        !fish_text.contains("async-prompt init fish"),
        "the unticked fish got a line: {fish_text}"
    );
    for shell in ["bash", "zsh", "pwsh"] {
        let text: String =
            fs::read_to_string(start_file(home.path(), shell)).expect("reads a ticked start file");
        assert!(
            text.contains(&format!("async-prompt init {shell}")),
            "{shell}: {text}"
        );
    }
}
