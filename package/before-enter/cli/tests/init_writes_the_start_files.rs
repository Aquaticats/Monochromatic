//! What:
//! `before-enter init --every-shell` and `--no-shell` proven with a home of its own and the four real shells.
//! Why:
//! A line that only looks right in Rust can still fail in the shell that reads it,
//! and a person's start file must come back as it was.

use monochromatic_empty_home as _;

mod common;

/// Import the file functions.
/// What:
/// `fs` is the part of the standard library that reads and writes files.
/// Why:
/// The tests write start files and read back what `init` left there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the link maker.
/// What:
/// `symlink` makes a file that points to another one.
/// Why:
/// The shells of the computer are named in a folder on the test's own path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { symlinkSync } from 'node:fs';
/// ```
use std::os::unix::fs::symlink;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a borrowed file path and `PathBuf` owns its text.
/// Why:
/// The tests name the home of the test and its start files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the way to start another program.
/// What:
/// `Command` describes a program,
/// its arguments and its variables,
/// and then starts it.
/// Why:
/// One test runs `before-enter init --every-shell` for a fresh home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};

/// Import which shell a line belongs to.
/// What:
/// `ALL_SHELLS` names fish,
/// bash,
/// zsh and pwsh.
/// Why:
/// Every one of the four real shells is tested.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from '@monochromatic-dev/before-enter/reading_shell_text/shell_names.ts';
/// ```
use before_enter::reading_shell_text::shell_names::Shell;

/// Import the name of a shell.
/// What:
/// `shell_name` gives the name of a shell as text.
/// Why:
/// The name stands in the start line and in the command that starts the shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellName } from '@monochromatic-dev/before-enter/reading_shell_text/shell_names.ts';
/// ```
use before_enter::reading_shell_text::shell_names::shell_name;

/// Import the real-shell pseudo-terminal session driver.
/// What:
/// `Session` starts a shell with a start file,
/// rules and a history of its own.
/// Why:
/// Whether a written line works can only be seen by typing into a real shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Session } from './common/hooks.ts';
/// ```
use crate::common::hooks::{
    Session,
    shell_path,
};

/// What:
/// The four shells that every test covers.
/// Why:
/// The rule names fish,
/// bash,
/// zsh and pwsh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALL_SHELLS = [Shell.Fish, Shell.Bash, Shell.Zsh, Shell.Pwsh];
/// ```
const ALL_SHELLS: [Shell; 4] = [Shell::Fish, Shell::Bash, Shell::Zsh, Shell::Pwsh];

/// What:
/// A rule in the test home.
/// Why:
/// The file it makes tells whether the hook ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHANGE = '{...}';
/// ```
const CHANGE: &str = r#"{"rules":[{"name":"change","when":"^touch typed","rewrite":{"replace":"typed","with":"changed"}}]}"#;

/// What:
/// The folder that has a file named after each installed shell.
/// Why:
/// `before-enter init --every-shell` looks for each shell on `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shellProgramsIn = (home: string): string => format!('{home}/bin:/usr/bin:/bin');
/// ```
fn shell_programs_in(
    home: &Path,
    case: &str,
) -> Option<String> {
    let bin: PathBuf = home.join("bin");
    fs::create_dir_all(&bin).expect("makes the bin folder");
    let before_enter_program: PathBuf = bin.join("before-enter");
    if !before_enter_program.exists() {
        symlink(common::hooks::before_enter_binary(), before_enter_program)
            .expect("links the before-enter program");
    }
    for shell in ALL_SHELLS {
        let Some(program) = shell_path(shell) else {
            println!("{}", crate::common::hooks::skip_message(shell, case));
            return None;
        };
        let link: PathBuf = bin.join(shell_name(shell));
        if !link.exists() {
            symlink(program, link).expect("links the shell program");
        }
    }
    return Some(format!("{}:/usr/bin:/bin", bin.display()));
}

/// What:
/// The start file that a shell reads in the test home.
/// Why:
/// Each shell keeps its start file in a different folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startFile = (shell: Shell, home: string): string => paths[shell];
/// ```
fn start_file(
    shell: Shell,
    home: &Path,
) -> PathBuf {
    return match shell {
        Shell::Bash => home.join(".bashrc"),
        Shell::Zsh => home.join(".zshrc"),
        Shell::Fish => home.join("config").join("fish").join("config.fish"),
        Shell::Pwsh => home
            .join("config")
            .join("powershell")
            .join("Microsoft.PowerShell_profile.ps1"),
    };
}

/// What:
/// Runs one `before-enter` command in a home of its own.
/// Why:
/// The command must not see the real start files of the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runBeforeEnter = (args: string[], home: string): Output => spawnSync(beforeEnter, args, { env: { HOME: home } });
/// ```
fn run_before_enter(
    arguments: &[&str],
    home: &Path,
    path_value: &str,
) -> std::process::Output {
    return Command::new(common::hooks::before_enter_binary())
        .args(arguments)
        .env("HOME", home)
        .env("PATH", path_value)
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_STATE_HOME", home.join("state"))
        .env("XDG_DATA_HOME", home.join("data"))
        .env("ZDOTDIR", home)
        .env("TERM", "xterm-256color")
        .env("LANG", "C.UTF-8")
        .env("DBUS_SESSION_BUS_ADDRESS", home.join("no-session-bus"))
        .env_remove("BEFORE_ENTER")
        .stdin(Stdio::null())
        .output()
        .expect("starts before-enter");
}

/// What:
/// Every installed shell gets the line,
/// and `--no-shell` gives every start file back as it was.
/// Why:
/// The bytes of a person's start file must survive both commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(files[shell]).toBe('one\n'); expect(files[shell]).toContain('before-enter init bash');
/// ```
#[test]
fn every_shell_writes_every_start_file_and_no_shell_takes_the_lines_out() {
    let home: tempfile::TempDir = common::scratch();
    let Some(path_value) = shell_programs_in(
        home.path(),
        "every_shell_writes_every_start_file_and_no_shell_takes_the_lines_out",
    ) else {
        return;
    };
    for shell in ALL_SHELLS {
        let path: PathBuf = start_file(shell, home.path());
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).expect("makes the folder of the start file");
        }
        fs::write(&path, "one\n").expect("writes the start file");
    }
    let added = run_before_enter(&["init", "--every-shell"], home.path(), &path_value);
    assert_eq!(added.status.code(), Some(0));
    for shell in ALL_SHELLS {
        let path: PathBuf = start_file(shell, home.path());
        let text: String = fs::read_to_string(&path).expect("reads the start file");
        assert!(
            text.starts_with("one\n"),
            "{shell:?} lost its first line: {text}"
        );
        assert!(
            text.contains(&format!("before-enter init {}", shell_name(shell))),
            "{shell:?}: {text}"
        );
        let last: &str = text
            .lines()
            .rev()
            .find(|line| return !line.trim().is_empty())
            .unwrap_or("");
        assert!(
            last.contains(&format!("before-enter init {}", shell_name(shell))),
            "{shell:?}: {text}"
        );
    }
    let removed = run_before_enter(&["init", "--no-shell"], home.path(), &path_value);
    assert_eq!(removed.status.code(), Some(0));
    for shell in ALL_SHELLS {
        let path: PathBuf = start_file(shell, home.path());
        assert_eq!(
            fs::read_to_string(&path).expect("reads the start file"),
            "one\n",
            "{shell:?}"
        );
    }
}

/// What:
/// A start file that a person already put a before-enter line into with the old command is cleaned up.
/// Why:
/// The old line would fail after the next update.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(text).not.toContain('before-enter hook'); expect(text.trimEnd().endsWith('before-enter init bash')).toBe(true);
/// ```
#[test]
fn the_old_hook_command_line_is_replaced_at_the_end() {
    let home: tempfile::TempDir = common::scratch();
    let Some(path_value) = shell_programs_in(
        home.path(),
        "the_old_hook_command_line_is_replaced_at_the_end",
    ) else {
        return;
    };
    let path: PathBuf = home.path().join(".bashrc");
    let line: &str = "if [[ $- == *i* ]] && command -v before-enter >/dev/null 2>&1; then eval \"$(before-enter init bash)\"; fi";
    fs::write(&path, "one\neval \"$(before-enter hook bash)\"\ntwo\n")
        .expect("writes the start file");
    let output = run_before_enter(&["init", "--every-shell"], home.path(), &path_value);
    assert_eq!(output.status.code(), Some(0));
    let text: String = fs::read_to_string(&path).expect("reads the start file");
    assert!(!text.contains("before-enter hook"), "{text}");
    assert!(text.starts_with("one\ntwo\n"), "{text}");
    assert!(text.trim_end().ends_with(line), "{text}");
}

/// What:
/// A before-enter line in the middle of a start file is moved after the lines that came after it.
/// Why:
/// Before-enter has to stay after everything else that changes what Enter does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(text.startsWith('one\ntwo\n')).toBe(true); expect(text.trimEnd().endsWith('before-enter init bash')).toBe(true);
/// ```
#[test]
fn a_before_enter_line_in_the_middle_is_moved_to_the_end() {
    let home: tempfile::TempDir = common::scratch();
    let Some(path_value) = shell_programs_in(
        home.path(),
        "a_before_enter_line_in_the_middle_is_moved_to_the_end",
    ) else {
        return;
    };
    let path: PathBuf = home.path().join(".bashrc");
    let line: &str = "if [[ $- == *i* ]] && command -v before-enter >/dev/null 2>&1; then eval \"$(before-enter init bash)\"; fi";
    fs::write(
        &path,
        format!(
            "one\n# Checks typed lines before they run. To change that, type: before-enter init\n{line}\ntwo\n"
        ),
    )
    .expect("writes the start file");
    let output = run_before_enter(&["init", "--every-shell"], home.path(), &path_value);
    assert_eq!(output.status.code(), Some(0));
    let text: String = fs::read_to_string(&path).expect("reads the start file");
    assert!(text.starts_with("one\ntwo\n"), "{text}");
    assert!(text.trim_end().ends_with(line), "{text}");
    assert_eq!(text.matches(line).count(), 1, "{text}");
}

/// What:
/// A shell without a person does not load the hook of before-enter.
/// Why:
/// Its hook is for a person who types a line,
/// and an agent's shell has no prompt and no line editor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(shellWithoutAPrompt('bash')).toBe('absent');
/// ```
#[test]
fn bash_zsh_and_fish_without_a_prompt_do_not_load_the_hook() {
    let case: &str = "bash_zsh_and_fish_without_a_prompt_do_not_load_the_hook";
    for shell in [Shell::Bash, Shell::Zsh, Shell::Fish] {
        if shell_path(shell).is_none() {
            println!("{}", crate::common::hooks::skip_message(shell, case));
            continue;
        }
        let home: tempfile::TempDir = common::scratch();
        let path_value: String =
            shell_programs_in(home.path(), case).expect("the shell is installed");
        let output = run_before_enter(&["init", "--every-shell"], home.path(), &path_value);
        assert_eq!(output.status.code(), Some(0));
        let (program, arguments) = match shell {
            Shell::Bash => (
                shell_path(shell).expect("the shell is installed"),
                vec![
                    String::from("-c"),
                    String::from(
                        ". \"$HOME/.bashrc\"; if type -t __before_enter_load > /dev/null; then echo loaded; else echo absent; fi",
                    ),
                ],
            ),
            Shell::Zsh => (
                shell_path(shell).expect("the shell is installed"),
                vec![
                    String::from("-c"),
                    String::from(
                        ". \"$HOME/.zshrc\"; if whence -w __before_enter_load > /dev/null; then echo loaded; else echo absent; fi",
                    ),
                ],
            ),
            Shell::Fish => (
                shell_path(shell).expect("the shell is installed"),
                vec![
                    String::from("-c"),
                    String::from(
                        "if functions -q __before_enter_load; echo loaded; else; echo absent; end",
                    ),
                ],
            ),
            Shell::Pwsh => unreachable!("PowerShell is not part of this test"),
        };
        let showed = Command::new(program)
            .args(arguments)
            .env("HOME", home.path())
            .env("PATH", &path_value)
            .env("XDG_CONFIG_HOME", home.path().join("config"))
            .env("ZDOTDIR", home.path())
            .env("TERM", "dumb")
            .stdin(Stdio::null())
            .output()
            .expect("starts the shell without a prompt");
        assert!(
            showed.status.success(),
            "{shell:?}: {}",
            String::from_utf8_lossy(&showed.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&showed.stdout).trim(),
            "absent",
            "{shell:?}"
        );
    }
}

/// What:
/// Each real shell loads the line that `before-enter init --every-shell` wrote.
/// Why:
/// The line must do its job in fish,
/// bash,
/// zsh and pwsh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const shell of shells) { const session = Session.startAfterInit(shell, CHANGE); ...; expect(changed).toBe(true); }
/// ```
#[test]
fn each_real_shell_loads_the_line_that_every_shell_wrote() {
    let case: &str = "each_real_shell_loads_the_line_that_every_shell_wrote";
    for shell in ALL_SHELLS {
        if shell_path(shell).is_none() {
            println!("{}", crate::common::hooks::skip_message(shell, case));
            continue;
        }
        let mut session = Session::start_after_preparing_the_start_file(
            shell,
            &[("r.jsonc", CHANGE)],
            &[],
            |home| {
                let path_value: String =
                    shell_programs_in(home, case).expect("the shell is installed");
                let output = run_before_enter(&["init", "--every-shell"], home, &path_value);
                assert_eq!(
                    output.status.code(),
                    Some(0),
                    "{shell:?}: {}",
                    common::stderr_text(&output)
                );
            },
        );
        let changed: PathBuf = session.home().join("changed");
        session
            .type_line_until_file("touch typed", &changed)
            .unwrap_or_else(|failure| panic!("{shell:?}: {failure}"));
        assert!(!session.home().join("typed").exists(), "{shell:?}");
    }
}

/// What:
/// Each real shell does not load a line that `--no-shell` took out.
/// Why:
/// Taking the line away must switch the hook off in every shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const shell of shells) { const session = Session.startAfterRemove(shell); ...; expect(typed).toBe(true); expect(changed).toBe(false); }
/// ```
#[test]
fn no_real_shell_loads_a_line_that_no_shell_took_out() {
    let case: &str = "no_real_shell_loads_a_line_that_no_shell_took_out";
    for shell in ALL_SHELLS {
        if shell_path(shell).is_none() {
            println!("{}", crate::common::hooks::skip_message(shell, case));
            continue;
        }
        let mut session = Session::start_after_preparing_the_start_file(
            shell,
            &[("r.jsonc", CHANGE)],
            &[],
            |home| {
                let path_value: String =
                    shell_programs_in(home, case).expect("the shell is installed");
                for command in [&["init", "--every-shell"][..], &["init", "--no-shell"][..]] {
                    let output = run_before_enter(command, home, &path_value);
                    assert_eq!(
                        output.status.code(),
                        Some(0),
                        "{shell:?}: {}",
                        common::stderr_text(&output)
                    );
                }
            },
        );
        let typed: PathBuf = session.home().join("typed");
        session
            .type_line_until_file("touch typed", &typed)
            .unwrap_or_else(|failure| panic!("{shell:?}: {failure}"));
        assert!(
            !session.home().join("changed").exists(),
            "{shell:?} still loaded a hook"
        );
    }
}
