//! What:
//! Runs `folder-variables init --every-shell` into a home of its own,
//! then starts the four real shells without a prompt and checks what the hook gave.
//! Why:
//! An agent's program reads the start file once without a prompt,
//! and it has to find the project's variables there.

use monochromatic_empty_home as _;

mod common;

/// Import the file functions.
use std::fs;
/// Import the path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder.
use std::process::Command;

/// Import the shared world and program lookup.
use common::{
    World,
    folder,
    hook_line,
    program_on_path,
    pwsh_binary,
    pwsh_quote,
    start_file_of,
    world,
    write_project,
};
/// Import the shell names.
use folder_variables::shells::Shell;

const ALLOWED: &str = r#"{
  "allowed": [
    { "name": ["HCLOUD_LOCATION"], "value": ["[a-z]{3}[0-9]"], "in": ["~/work/.*"] }
  ]
}"#;

/// What:
/// Finds the real program of one shell.
/// Why:
/// The test starts each shell itself and needs its path for `PATH`.
fn real_program(shell: Shell) -> PathBuf {
    return match shell {
        Shell::Pwsh => pwsh_binary(),
        other => program_on_path(other.name()),
    };
}

/// What:
/// The search path that holds the world's binary,
/// the four real shells and the usual tools.
/// Why:
/// `init --every-shell` offers the shells it finds there.
fn search_path(world: &World) -> String {
    let mut folders: Vec<PathBuf> = vec![world.bin.clone()];
    for shell in common::shells() {
        let program: PathBuf = real_program(shell);
        if let Some(parent) = program.parent() {
            folders.push(parent.to_path_buf());
        }
    }
    folders.push(PathBuf::from("/usr/bin"));
    folders.push(PathBuf::from("/bin"));
    return std::env::join_paths(folders)
        .expect("join the search path")
        .into_string()
        .expect("the search path is text");
}

/// What:
/// Starts one real shell without a prompt,
/// with its start file read and a cd into the project.
/// Why:
/// This is what an agent's program does.
fn run_without_a_prompt(
    shell: Shell,
    world: &World,
    project: &Path,
    path_value: &str,
) -> String {
    let project_text: String = project.display().to_string();
    let mut command: Command = match shell {
        Shell::Bash => {
            let mut command = Command::new(real_program(shell));
            command.args([
                "--noprofile",
                "--norc",
                "-c",
                &format!(
                    ". \"$HOME/.bashrc\"; cd {} && printf 'VAL=<%s>' \"$HCLOUD_LOCATION\"",
                    project.display()
                ),
            ]);
            command
        }
        Shell::Zsh => {
            let mut command = Command::new(real_program(shell));
            command.args([
                "-f",
                "-c",
                &format!(
                    ". \"$HOME/.zshrc\"; cd {} && printf 'VAL=<%s>' \"$HCLOUD_LOCATION\"",
                    project.display()
                ),
            ]);
            command
        }
        Shell::Fish => {
            let mut command = Command::new(real_program(shell));
            command.args([
                "-c",
                &format!(
                    "cd {}; printf 'VAL=<%s>' \"$HCLOUD_LOCATION\"",
                    project.display()
                ),
            ]);
            command
        }
        Shell::Pwsh => {
            let mut command = Command::new(real_program(shell));
            command.args([
                "-NoLogo",
                "-Command",
                &format!(
                    "Set-Location {}; Write-Output (\"VAL=<{{0}}>\" -f $env:HCLOUD_LOCATION)",
                    pwsh_quote(&project_text)
                ),
            ]);
            command
        }
    };
    command.env_clear();
    command.env("HOME", &world.home);
    command.env("XDG_CONFIG_HOME", world.home.join(".config"));
    command.env("XDG_STATE_HOME", world.home.join("state"));
    command.env("ZDOTDIR", &world.home);
    command.env("PATH", path_value);
    command.env("TERM", "dumb");
    command.env("LANG", "C.UTF-8");
    command.env("POWERSHELL_TELEMETRY_OPTOUT", "1");
    command.env("POWERSHELL_UPDATECHECK", "Off");
    let output = command.output().expect("start the real shell");
    assert!(
        output.status.success(),
        "{shell:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    return String::from_utf8_lossy(&output.stdout).into_owned();
}

/// `init --every-shell` writes a line into each shell's start file,
/// and bash,
/// zsh,
/// fish and pwsh load it and set the project's variable without a prompt.
#[test]
fn init_every_shell_writes_lines_the_four_real_shells_load_without_a_prompt() {
    let world: World = world(Some(ALLOWED));
    let project: PathBuf = folder(&world, "work/proj");
    write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
    let path_value: String = search_path(&world);
    let output = Command::new(&world.binary)
        .args(["init", "--every-shell"])
        .current_dir(&world.home)
        .env_clear()
        .env("HOME", &world.home)
        .env("XDG_CONFIG_HOME", world.home.join(".config"))
        .env("XDG_STATE_HOME", world.home.join("state"))
        .env("ZDOTDIR", &world.home)
        .env("PATH", &path_value)
        .env("LANG", "C.UTF-8")
        .output()
        .expect("run init");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for shell in common::shells() {
        let text: String = fs::read_to_string(start_file_of(&world, shell))
            .expect("read the start file init wrote");
        assert!(text.contains(&hook_line(shell)), "{shell:?}: {text}");
    }
    for shell in common::shells() {
        let printed: String = run_without_a_prompt(shell, &world, &project, &path_value);
        assert!(
            printed.contains("VAL=<nbg1>"),
            "{shell:?} without a prompt printed {printed:?}"
        );
    }
}
