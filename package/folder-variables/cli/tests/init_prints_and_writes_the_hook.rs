//! What:
//! `folder-variables init` prints the hook,
//! changes the start files in a home of its own,
//! shows the list,
//! replaces an old `hook` line,
//! and `doctor` names a shell that lacks the line.
//! Why:
//! Nobody pastes a line by hand any more,
//! and the old verb is gone.

mod common;

/// Import the file functions.
use std::fs;
/// Import reading the pseudo-terminal and writing keys.
use std::io::{
    Read,
    Write,
};
/// Import who may start a fake shell program.
use std::os::unix::fs::PermissionsExt;
/// Import the path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder and its answer.
use std::process::{
    Command,
    Output,
};
/// Import the channel from the terminal reader thread.
use std::sync::mpsc::{
    self,
    RecvTimeoutError,
};
/// Import the thread that reads the pseudo-terminal.
use std::thread;
/// Import the time limits.
use std::time::{
    Duration,
    Instant,
};

/// Import the shared world and start-file helpers.
use common::{
    World,
    folder,
    hook_line,
    start_file_of,
    world,
    write_project,
};
/// Import the shell names.
use folder_variables::shells::Shell;
/// Import the hook texts the old command printed.
use folder_variables::shells::hook_text;
/// Import the description of the tool for its comment.
use folder_variables::doing_what_is_asked::offering_to_every_shell::tool;
/// Import the pseudo-terminal types.
use portable_pty::{
    CommandBuilder,
    PtySize,
    native_pty_system,
};

const ALLOWED: &str = r#"{
  "allowed": [
    { "name": ["HCLOUD_LOCATION"], "value": ["[a-z]{3}[0-9]"], "in": ["~/work/.*"] }
  ]
}"#;

/// What:
/// Runs the built program in a world with a home of its own.
/// Why:
/// Every test checks one answer or one file it changed.
fn run_program(
    world: &World,
    folder: &Path,
    arguments: &[&str],
    extra_env: &[(&str, &str)],
) -> Output {
    let mut command = Command::new(&world.binary);
    command.args(arguments);
    command.current_dir(folder);
    command.env_clear();
    command.env("HOME", &world.home);
    command.env("XDG_CONFIG_HOME", world.home.join(".config"));
    command.env("XDG_STATE_HOME", world.home.join("state"));
    command.env("ZDOTDIR", &world.home);
    command.env("PATH", format!("{}:/usr/bin:/bin", world.bin.display()));
    command.env("LANG", "C.UTF-8");
    for (name, value) in extra_env {
        command.env(name, value);
    }
    return command.output().expect("run folder-variables");
}

/// What:
/// Makes a fake shell program in the world's bin folder.
/// Why:
/// `init` offers only shells that are programs on `PATH`.
fn fake_shell(
    world: &World,
    name: &str,
) {
    let place: PathBuf = world.bin.join(name);
    fs::write(&place, "#!/bin/sh\nexit 1\n").expect("write fake shell");
    let mut permissions = fs::metadata(&place).expect("stat fake shell").permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&place, permissions).expect("make fake shell runnable");
}

/// What:
/// Runs `folder-variables init` in a pseudo-terminal and types keys into it.
/// Why:
/// The list needs a person at a terminal,
/// which a piped test has not.
fn run_init_in_pty(
    world: &World,
    path_value: &str,
    typed_keys: &[u8],
) -> String {
    let pair = native_pty_system()
        .openpty(PtySize {
            rows: 24,
            cols: 160,
            pixel_width: 0,
            pixel_height: 0,
        })
        .expect("open pseudo-terminal");
    let mut command = CommandBuilder::new(world.binary.display().to_string());
    command.env_clear();
    command.env("HOME", world.home.display().to_string());
    command.env(
        "XDG_CONFIG_HOME",
        world.home.join(".config").display().to_string(),
    );
    command.env(
        "XDG_STATE_HOME",
        world.home.join("state").display().to_string(),
    );
    command.env("ZDOTDIR", world.home.display().to_string());
    command.env("PATH", path_value);
    command.env("TERM", "xterm-256color");
    command.env("LANG", "C.UTF-8");
    command.cwd(&world.home);
    command.arg("init");
    let mut child = pair.slave.spawn_command(command).expect("start init");
    let mut reader = pair.master.try_clone_reader().expect("clone reader");
    let mut writer = pair.master.take_writer().expect("take writer");
    drop(pair.slave);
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
    let mut all: Vec<u8> = Vec::new();
    let started: Instant = Instant::now();
    while !String::from_utf8_lossy(&all).contains("Tick the shells that should have it:") {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the list did not appear: {}",
            String::from_utf8_lossy(&all)
        );
        match receiver.recv_timeout(Duration::from_millis(50)) {
            Ok(chunk) => all.extend_from_slice(&chunk),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    writer.write_all(typed_keys).expect("type keys");
    writer.flush().expect("flush keys");
    let deadline: Instant = Instant::now() + Duration::from_secs(10);
    loop {
        match receiver.recv_timeout(Duration::from_millis(50)) {
            Ok(chunk) => all.extend_from_slice(&chunk),
            Err(RecvTimeoutError::Timeout) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    panic!("init did not end: {}", String::from_utf8_lossy(&all));
                }
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    let _ = child.wait();
    return String::from_utf8_lossy(&all).into_owned();
}

/// `init SHELL` prints exactly the hook the old `hook SHELL` printed,
/// and the `hook` verb is refused.
#[test]
fn init_for_each_shell_prints_the_hook_and_the_hook_verb_is_gone() {
    let world: World = world(None);
    for shell in common::shells() {
        let output = run_program(
            &world,
            &world.home,
            &["init", shell.name()],
            &[],
        );
        assert!(
            output.status.success(),
            "{shell:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            hook_text(shell),
            "{shell:?}"
        );
    }
    let gone = run_program(&world, &world.home, &["hook", "bash"], &[]);
    assert!(!gone.status.success(), "the hook verb still works");
    let unknown = run_program(&world, &world.home, &["init", "nonsense"], &[]);
    assert!(!unknown.status.success(), "an unknown shell was taken");
}

/// `init --every-shell` writes the comment and line into all four shells,
/// and `init --no-shell` takes them out again.
#[test]
fn init_every_shell_and_no_shell_change_the_start_files() {
    let world: World = world(None);
    for shell in common::shells() {
        fake_shell(&world, shell.name());
    }
    let path_value: String = world.bin.display().to_string();
    let installed = run_program(
        &world,
        &world.home,
        &["init", "--every-shell"],
        &[("PATH", &path_value)],
    );
    assert!(
        installed.status.success(),
        "{}",
        String::from_utf8_lossy(&installed.stderr)
    );
    for shell in common::shells() {
        let file: PathBuf = start_file_of(&world, shell);
        let text: String = fs::read_to_string(&file).expect("read start file");
        assert!(text.contains(tool().comment.as_str()), "{shell:?}: {text}");
        assert!(text.contains(&hook_line(shell)), "{shell:?}: {text}");
    }
    let removed = run_program(
        &world,
        &world.home,
        &["init", "--no-shell"],
        &[("PATH", &path_value)],
    );
    assert!(
        removed.status.success(),
        "{}",
        String::from_utf8_lossy(&removed.stderr)
    );
    for shell in common::shells() {
        let file: PathBuf = start_file_of(&world, shell);
        let text: String = fs::read_to_string(&file).expect("read start file");
        assert!(!text.contains(&hook_line(shell)), "{shell:?}: {text}");
        assert!(!text.contains(tool().comment.as_str()), "{shell:?}: {text}");
    }
}

/// An old hand-written `hook` line is replaced by the new line,
/// and before-enter stays the last line.
#[test]
fn init_replaces_an_old_hook_line_and_keeps_before_enter_last() {
    let world: World = world(None);
    for shell in common::shells() {
        fake_shell(&world, shell.name());
    }
    let before_enter: &str = "eval \"$(before-enter init bash)\"";
    let bashrc: PathBuf = world.home.join(".bashrc");
    fs::write(
        &bashrc,
        format!(
            "one\n\neval \"$(folder-variables hook bash)\"\n\n# Checks typed lines before they run. To change that, type: before-enter init\n{before_enter}\n"
        ),
    )
    .expect("write bashrc");
    let path_value: String = world.bin.display().to_string();
    let installed = run_program(
        &world,
        &world.home,
        &["init", "--every-shell"],
        &[("PATH", &path_value)],
    );
    assert!(
        installed.status.success(),
        "{}",
        String::from_utf8_lossy(&installed.stderr)
    );
    let text: String = fs::read_to_string(&bashrc).expect("read bashrc");
    assert!(!text.contains("folder-variables hook bash"), "{text}");
    assert!(text.contains(&hook_line(Shell::Bash)), "{text}");
    assert!(text.trim_end().ends_with(before_enter), "{text}");
}

/// `init` shows the shells of this computer in a list,
/// and a tick taken away keeps that shell's file without the line.
#[test]
fn init_shows_the_list_and_a_taken_tick_keeps_the_line_out() {
    let world: World = world(None);
    fake_shell(&world, "fish");
    fake_shell(&world, "bash");
    let path_value: String = world.bin.display().to_string();
    let printed: String = run_init_in_pty(&world, &path_value, b" \r");
    assert!(
        printed.contains("Every new terminal can load the hook of folder-variables."),
        "{printed}"
    );
    assert!(printed.contains("fish") && printed.contains("bash"), "{printed}");
    let bash_text: String = fs::read_to_string(start_file_of(&world, Shell::Bash))
        .expect("read bashrc");
    assert!(bash_text.contains(&hook_line(Shell::Bash)), "{bash_text}");
    let fish_file: PathBuf = start_file_of(&world, Shell::Fish);
    let fish_text: String = fs::read_to_string(&fish_file).unwrap_or_default();
    assert!(!fish_text.contains(&hook_line(Shell::Fish)), "{fish_text}");
}

/// `apply`,
/// which the hook calls,
/// never offers the list and never writes a start file.
#[test]
fn apply_never_offers_and_leaves_start_files_alone() {
    let world: World = world(Some(ALLOWED));
    let project: PathBuf = folder(&world, "work/proj");
    write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
    let bashrc: PathBuf = world.home.join(".bashrc");
    fs::write(&bashrc, "mine\n").expect("write bashrc");
    let path_value: String = world.bin.display().to_string();
    let output = run_program(
        &world,
        &project,
        &[
            "apply",
            "--shell=bash",
            &format!("--folder={}", project.display()),
        ],
        &[("PATH", &path_value)],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let errors: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(!errors.contains("--every-shell"), "{errors}");
    assert!(!errors.contains("no shell has its hook"), "{errors}");
    assert_eq!(fs::read_to_string(&bashrc).expect("read bashrc"), "mine\n");
    assert!(
        !world.home.join("state").join("folder-variables").exists(),
        "apply wrote the record of offers"
    );
}

/// `doctor` names a shell of this computer that lacks the line and what to type,
/// and stops saying so once the line is there.
#[test]
fn doctor_names_a_shell_without_the_line_and_the_command_to_add_it() {
    let world: World = world(Some(ALLOWED));
    let project: PathBuf = folder(&world, "work/proj");
    write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
    fake_shell(&world, "bash");
    let path_value: String = world.bin.display().to_string();
    let own_pid: String = std::process::id().to_string();
    let missing = run_program(
        &world,
        &project,
        &["doctor"],
        &[
            ("PATH", &path_value),
            ("FOLDER_VARIABLES_HOOK", &own_pid),
        ],
    );
    let text: String = String::from_utf8_lossy(&missing.stdout).into_owned();
    assert!(
        text.contains("bash")
            && text.contains("~/.bashrc")
            && text.contains("folder-variables init"),
        "{text}"
    );
    assert_eq!(missing.status.code(), Some(1), "{text}");
    let installed = run_program(
        &world,
        &world.home,
        &["init", "--every-shell"],
        &[("PATH", &path_value)],
    );
    assert!(
        installed.status.success(),
        "{}",
        String::from_utf8_lossy(&installed.stderr)
    );
    let whole = run_program(
        &world,
        &project,
        &["doctor"],
        &[
            ("PATH", &path_value),
            ("FOLDER_VARIABLES_HOOK", &own_pid),
        ],
    );
    let whole_text: String = String::from_utf8_lossy(&whole.stdout).into_owned();
    assert!(
        !whole_text.contains("has no line that loads folder-variables"),
        "{whole_text}"
    );
    assert_eq!(whole.status.code(), Some(0), "{whole_text}");
}
