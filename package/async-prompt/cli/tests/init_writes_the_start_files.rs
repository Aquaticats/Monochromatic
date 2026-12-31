#![cfg(unix)]

//! What:
//! `async-prompt init --every-shell` and `--no-shell` proven with a home of its own,
//! the hand-written lines the README once told a person to add,
//! and `render` alone at every prompt.
//! Why:
//! A start file belongs to the person,
//! and the hook's commands must never read one or offer a list at a prompt.

use monochromatic_empty_home as _;

/// Import the file functions.
/// What:
/// `fs` reads and writes the fixture's files and sets modes.
/// Why:
/// The tests write start files and check what the built program left there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the permission bits of Unix files.
/// What:
/// `PermissionsExt` adds numeric file modes to the standard library's permissions.
/// Why:
/// A fake shell program must be executable,
/// and an unreadable start file shows that `render` never opens it.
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

/// Import the way to start another program.
/// What:
/// `Command` describes a program and its arguments and collects its answer.
/// Why:
/// Every test runs the built `async-prompt` program the way a person does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};

/// Import the shell enum of the prompt.
/// What:
/// `PromptShell` names the four shells whose hook text exists.
/// Why:
/// The test checks that `init SHELL` prints each shell's fixed hook text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PromptShell } from '@monochromatic-dev/async-prompt/making_text_safe_for_a_shell_and_a_terminal/shell_whose_prompt_receives_text.ts';
/// ```
use async_prompt::making_text_safe_for_a_shell_and_a_terminal::shell_whose_prompt_receives_text::PromptShell;

/// Import the tool description.
/// What:
/// `tool` names the comment and line that `init --every-shell` writes.
/// Why:
/// The tests check the same comment the program writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tool } from '@monochromatic-dev/async-prompt/putting_the_hook_into_every_shell/offering_to_every_shell.ts';
/// ```
use async_prompt::putting_the_hook_into_every_shell::offering_to_every_shell::tool;

/// Import the hook-text chooser.
/// What:
/// `hook_text` returns the fixed hook text of one shell.
/// Why:
/// `init SHELL` must print exactly that text and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hookText } from '@monochromatic-dev/async-prompt/printing_the_hook_for_a_shell/hook_text_for_each_shell.ts';
/// ```
use async_prompt::printing_the_hook_for_a_shell::hook_text_for_each_shell::hook_text;

/// What:
/// The path of the built `async-prompt` program.
/// Why:
/// Every test runs this build and not an installed copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BINARY = process.env.CARGO_BIN_EXE_async_prompt!;
/// ```
const BINARY: &str = env!("CARGO_BIN_EXE_async-prompt");

/// What:
/// The four shells every start-file test covers.
/// Why:
/// All four have a hook and a start file of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHELLS = ['fish', 'bash', 'zsh', 'pwsh'];
/// ```
const SHELLS: [&str; 4] = ["fish", "bash", "zsh", "pwsh"];

/// What:
/// The forms a person once wrote by hand from the old README.
/// Why:
/// Such a line counts as the hook already being there,
/// so `init --every-shell` must leave the file untouched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HAND_WRITTEN = { bash: 'eval "$(async-prompt init bash)"', zsh: 'eval "$(async-prompt init zsh)"', fish: 'async-prompt init fish | source', pwsh: 'Invoke-Expression (async-prompt init pwsh | Out-String)' };
/// ```
const HAND_WRITTEN: [(&str, &str); 4] = [
    ("bash", "eval \"$(async-prompt init bash)\""),
    ("zsh", "eval \"$(async-prompt init zsh)\""),
    ("fish", "async-prompt init fish | source"),
    (
        "pwsh",
        "Invoke-Expression (async-prompt init pwsh | Out-String)",
    ),
];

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
/// `init --every-shell` offers the shells whose program is on `PATH`.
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
/// Runs the built program in a home of its own.
/// Why:
/// No test may read or change the start files of this account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runInHome(home: string, args: string[], pathValue: string): Output
/// ```
fn run_in_home(
    home: &Path,
    arguments: &[&str],
    path_value: &str,
) -> Output {
    return Command::new(BINARY)
        .args(arguments)
        .current_dir(home)
        .env_clear()
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join(".config"))
        .env("XDG_STATE_HOME", home.join("state"))
        .env("ZDOTDIR", home)
        .env("PATH", path_value)
        .env("TERM", "dumb")
        .env("LANG", "C.UTF-8")
        .output()
        .expect("runs async-prompt");
}

/// What:
/// `init --every-shell` writes the comment and line into all four start files,
/// a second run changes nothing,
/// and `init --no-shell` gives every file back as it was.
/// Why:
/// A person's start file must survive both modes with its other bytes unchanged.
#[test]
fn every_shell_writes_all_four_and_no_shell_takes_the_lines_out() {
    let home = scratch("init-every-shell");
    let path_value: String = fake_shells(home.path());
    for shell in SHELLS {
        let file: PathBuf = start_file(home.path(), shell);
        if let Some(folder) = file.parent() {
            fs::create_dir_all(folder).expect("makes the start file folder");
        }
        fs::write(&file, "one\n").expect("writes the start file");
    }
    let added: Output = run_in_home(home.path(), &["init", "--every-shell"], &path_value);
    assert!(
        added.status.success(),
        "{}",
        String::from_utf8_lossy(&added.stderr)
    );
    let mut once: Vec<String> = Vec::new();
    for shell in SHELLS {
        let file: PathBuf = start_file(home.path(), shell);
        let text: String = fs::read_to_string(&file).expect("reads the start file");
        assert!(text.starts_with("one\n"), "{shell}: {text}");
        assert!(text.contains(tool().comment.as_str()), "{shell}: {text}");
        assert!(
            text.contains(&format!("async-prompt init {shell}")),
            "{shell}: {text}"
        );
        let condition: &str = match shell {
            "bash" => "[[ $- == *i* ]]",
            "zsh" => "[[ -o interactive ]]",
            "fish" => "status is-interactive",
            "pwsh" => "Get-Command async-prompt",
            _ => unreachable!(),
        };
        assert!(text.contains(condition), "{shell}: {text}");
        once.push(text);
    }
    let again: Output = run_in_home(home.path(), &["init", "--every-shell"], &path_value);
    assert!(again.status.success());
    for (index, shell) in SHELLS.iter().enumerate() {
        let text: String =
            fs::read_to_string(start_file(home.path(), shell)).expect("reads the start file");
        assert_eq!(text, once[index], "{shell}: a second run changed the file");
    }
    let removed: Output = run_in_home(home.path(), &["init", "--no-shell"], &path_value);
    assert!(
        removed.status.success(),
        "{}",
        String::from_utf8_lossy(&removed.stderr)
    );
    for shell in SHELLS {
        let text: String =
            fs::read_to_string(start_file(home.path(), shell)).expect("reads the start file");
        assert_eq!(text, "one\n", "{shell}: {text}");
    }
}

/// What:
/// A line a person wrote by hand counts as the hook already being there,
/// and `--no-shell` takes it out again.
/// Why:
/// The owner still has such a line in a start file,
/// and loading the hook twice would duplicate its work.
#[test]
fn a_hand_written_line_counts_as_there_and_no_shell_removes_it() {
    let home = scratch("init-hand-written");
    let path_value: String = fake_shells(home.path());
    let mut before: Vec<String> = Vec::new();
    for (shell, line) in HAND_WRITTEN {
        let file: PathBuf = start_file(home.path(), shell);
        if let Some(folder) = file.parent() {
            fs::create_dir_all(folder).expect("makes the start file folder");
        }
        let text: String = format!("one\n{line}\ntwo\n");
        fs::write(&file, &text).expect("writes the hand-written start file");
        before.push(text);
    }
    let added: Output = run_in_home(home.path(), &["init", "--every-shell"], &path_value);
    assert!(
        added.status.success(),
        "{}",
        String::from_utf8_lossy(&added.stderr)
    );
    for (index, (shell, _line)) in HAND_WRITTEN.iter().enumerate() {
        let file: PathBuf = start_file(home.path(), shell);
        assert_eq!(
            fs::read_to_string(&file).expect("reads the start file"),
            before[index],
            "{shell}: a hand-written line was changed"
        );
    }
    let removed: Output = run_in_home(home.path(), &["init", "--no-shell"], &path_value);
    assert!(removed.status.success());
    for (shell, _line) in HAND_WRITTEN {
        let file: PathBuf = start_file(home.path(), shell);
        assert_eq!(
            fs::read_to_string(&file).expect("reads the start file"),
            "one\ntwo\n",
            "{shell}"
        );
    }
}

/// What:
/// `init` without a terminal names `--every-shell`,
/// `init SHELL` prints the exact hook,
/// and `render` neither reads a start file nor writes the record of offers.
/// Why:
/// A piped `init SHELL` is what a start file runs,
/// and `render` runs at every prompt where a question or a start-file read is wrong.
#[test]
fn init_without_a_terminal_names_every_shell_and_render_leaves_start_files_alone() {
    let home = scratch("init-no-terminal");
    let path_value: String = fake_shells(home.path());
    let listed: Output = run_in_home(home.path(), &["init"], &path_value);
    assert_eq!(listed.status.code(), Some(1));
    let words: String = String::from_utf8_lossy(&listed.stderr).into_owned();
    assert!(
        words.contains("this list needs a person at a terminal"),
        "{words}"
    );
    assert!(words.contains("async-prompt init --every-shell"), "{words}");
    for (name, shell) in [
        ("bash", PromptShell::Bash),
        ("zsh", PromptShell::Zsh),
        ("fish", PromptShell::Fish),
        ("pwsh", PromptShell::PowerShell),
    ] {
        let printed: Output = run_in_home(home.path(), &["init", name], &path_value);
        assert!(
            printed.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&printed.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&printed.stdout), hook_text(shell));
        assert!(
            printed.stderr.is_empty(),
            "{name}: {}",
            String::from_utf8_lossy(&printed.stderr)
        );
    }
    let bashrc: PathBuf = start_file(home.path(), "bash");
    fs::write(&bashrc, "mine\n").expect("writes the start file");
    fs::set_permissions(&bashrc, fs::Permissions::from_mode(0o000))
        .expect("makes the start file unreadable");
    let rendered: Output = run_in_home(
        home.path(),
        &[
            "render",
            "--shell",
            "bash",
            "--window-width",
            "80",
            "--exit-status",
            "0",
        ],
        &path_value,
    );
    assert!(
        rendered.status.success(),
        "{}",
        String::from_utf8_lossy(&rendered.stderr)
    );
    let errors: String = String::from_utf8_lossy(&rendered.stderr).into_owned();
    assert!(!errors.contains("--every-shell"), "{errors}");
    assert!(!errors.contains("neither HOME"), "{errors}");
    assert!(
        !home
            .path()
            .join("state")
            .join("async-prompt")
            .join("told-about-every-shell")
            .exists(),
        "render wrote the record of offers"
    );
    assert!(
        !home
            .path()
            .join("state")
            .join("async-prompt")
            .join("shells-that-were-offered")
            .exists(),
        "render wrote the record of offers"
    );
}
