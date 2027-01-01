//! What:
//! `init --every-shell` and `init --no-shell` with the setting of the login that names the bash hook.
//! Why:
//! A wrong setting reaches every program of the next login.

#![cfg(target_os = "linux")]

use monochromatic_empty_home as _;

mod common;

/// What:
/// The functions for files.
/// Why:
/// What `init` wrote is read,
/// and a file that stands in its way is made.
use std::fs;

/// What:
/// Paths.
/// Why:
/// Every test has a home of its own.
use std::path::Path;

/// What:
/// A program to start and what came out of it.
/// Why:
/// The setting is read by a real shell.
use std::process::{
    Command,
    Output,
};

fn init(
    home: &Path,
    option: &str,
) -> Output {
    return common::run_cli_in_home(&["init", option], "", home, &[]);
}

/// Plasma can be made to read the same file as shell code.
#[test]
fn the_setting_names_the_hook_and_a_shell_reads_it_the_same_way() {
    let home = common::scratch();
    let done: Output = init(home.path(), "--every-shell");
    assert_eq!(
        done.status.code(),
        Some(0),
        "{}",
        common::stderr_text(&done)
    );
    assert!(common::stdout_text(&done).contains("from your next login on"));
    let setting = home
        .path()
        .join("config/environment.d/60-monochromatic-before-enter.conf");
    let hook = home
        .path()
        .join("data/monochromatic-dev/before-enter/before-a-command-without-a-prompt.bash");
    let read: Output = Command::new("sh")
        .args(["-c", ". \"$1\"; printf %s \"$BASH_ENV\"", "sh"])
        .arg(&setting)
        .output()
        .expect("start sh");
    assert_eq!(common::stdout_text(&read), hook.display().to_string());
    let printed: Output = common::run_cli(&["init", "bash", "--without-a-prompt"], "", &[], &[]);
    assert_eq!(fs::read(&hook).expect("read the hook"), printed.stdout);
}

/// A second run must not tell the person to log in again.
#[test]
fn a_second_run_changes_nothing_and_no_shell_takes_both_away() {
    let home = common::scratch();
    init(home.path(), "--every-shell");
    let again: Output = init(home.path(), "--every-shell");
    assert!(
        !common::stdout_text(&again).contains("next login"),
        "{}",
        common::stdout_text(&again)
    );
    let gone: Output = init(home.path(), "--no-shell");
    assert_eq!(
        gone.status.code(),
        Some(0),
        "{}",
        common::stderr_text(&gone)
    );
    assert!(
        !home
            .path()
            .join("config/environment.d/60-monochromatic-before-enter.conf")
            .exists()
    );
    assert!(
        !home
            .path()
            .join("data/monochromatic-dev/before-enter/before-a-command-without-a-prompt.bash")
            .exists()
    );
}

/// bash reads one such file,
/// so one of the two would be dead without a word.
#[test]
fn another_file_that_sets_the_variable_is_named_and_left_alone() {
    let home = common::scratch();
    let settings = home.path().join("config/environment.d");
    fs::create_dir_all(&settings).expect("make the folder of settings");
    let other = settings.join("50-mine.conf");
    fs::write(&other, "# BASH_ENV=no\nBASH_ENV=/mine\n").expect("write the other setting");
    let refused: Output = init(home.path(), "--every-shell");
    assert_eq!(refused.status.code(), Some(1));
    assert!(common::stderr_text(&refused).contains("50-mine.conf already sets BASH_ENV"));
    assert!(!settings.join("60-monochromatic-before-enter.conf").exists());
    fs::write(&other, "# BASH_ENV=no\nBASH_ENVIRONMENT=x\n").expect("write another setting");
    assert_eq!(init(home.path(), "--every-shell").status.code(), Some(0));
}

/// A start file holds years of a person's settings,
/// so it comes back exactly as it was.
#[test]
fn the_line_in_the_start_file_comes_once_and_goes_without_a_trace() {
    let home = common::scratch();
    let start_file = home.path().join("kept/bashrc");
    fs::create_dir_all(home.path().join("kept")).expect("make the folder of settings");
    let mine = "# mine\nexport EDITOR=helix\n\n";
    fs::write(&start_file, mine).expect("write a start file");
    std::os::unix::fs::symlink(&start_file, home.path().join(".bashrc")).expect("link to it");
    init(home.path(), "--every-shell");
    init(home.path(), "--every-shell");
    let text: String = fs::read_to_string(&start_file).expect("read the start file");
    assert!(text.starts_with(mine), "{text}");
    assert_eq!(text.matches("BASH_EXECUTION_STRING").count(), 1, "{text}");
    // The line for Enter keeps what Enter did before, so nothing may come after it.
    assert!(
        text.trim_end()
            .lines()
            .last()
            .is_some_and(|line| return line.contains("before-enter init bash")),
        "{text}"
    );
    init(home.path(), "--no-shell");
    assert_eq!(
        fs::read_to_string(&start_file).expect("read the start file"),
        mine
    );
    assert!(home.path().join(".bashrc").is_symlink());
}

/// bash passes over `BASH_ENV` when its input is a socket and no shell is around it.
/// A program on Node that was started from the desktop starts it like that.
#[test]
fn a_command_is_checked_with_a_socket_as_input_and_no_shell_around() {
    let home = common::scratch();
    init(home.path(), "--every-shell");
    let rules = home.path().join("config/monochromatic-dev/before-enter");
    fs::create_dir_all(&rules).expect("make the rule folder");
    fs::write(
        rules.join("r.jsonc"),
        r#"{"rules":[{"name":"held","when":"^echo held","hold":true}]}"#,
    )
    .expect("write a rule");
    let hook = home
        .path()
        .join("data/monochromatic-dev/before-enter/before-a-command-without-a-prompt.bash");
    let binary = Path::new(env!("CARGO_BIN_EXE_before-enter"));
    for (level, line, code) in [
        (None, "echo held", 126),
        (Some("0"), "echo held", 126),
        (Some("1"), "echo held", 126),
        (None, "exit 7", 7),
    ] {
        let (input, _other_end) = std::os::unix::net::UnixStream::pair().expect("make a socket");
        let mut command = Command::new("bash");
        command
            .args(["-c", line])
            .env_clear()
            .env("HOME", home.path())
            .env("XDG_CONFIG_HOME", home.path().join("config"))
            .env("XDG_STATE_HOME", home.path().join("state"))
            .env("XDG_DATA_HOME", home.path().join("data"))
            .env(
                "PATH",
                format!(
                    "{}:/usr/bin:/bin",
                    binary.parent().expect("its folder").display()
                ),
            )
            .env("BASH_ENV", &hook)
            .stdin(std::process::Stdio::from(std::os::fd::OwnedFd::from(input)));
        if let Some(shell_level) = level {
            command.env("SHLVL", shell_level);
        }
        let output: Output = command.output().expect("start bash");
        assert_eq!(
            output.status.code(),
            Some(code),
            "{level:?} {line}: {}{}",
            common::stdout_text(&output),
            common::stderr_text(&output)
        );
    }
}
