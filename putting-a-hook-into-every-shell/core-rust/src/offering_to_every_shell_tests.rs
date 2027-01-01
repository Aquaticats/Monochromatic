//! What:
//! The list and the modes without a question.
//! Why:
//! Agents put the hook into every shell without waiting,
//! and a borrowed file still names what it holds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('offering to every shell', () => {});
//! ```

/// What:
/// Text of the system and standard input.
/// Why:
/// The tests hand in their own variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::OsString;

/// What:
/// Files.
/// Why:
/// The tests write fake programs and start files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// Who may start a file on Unix.
/// Why:
/// A fake shell must look like a program in PATH on Unix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// What:
/// The types for paths.
/// Why:
/// The home folder and the folder of fake programs are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// A folder for one test.
/// Why:
/// Nothing of this computer is touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use crate::a_folder_for_one_test::fixture;

/// What:
/// The functions and types under test.
/// Why:
/// Each test exercises one mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { everyShell, noShell, sentenceWhenNoShellHasIt } from './offering_to_every_shell.ts';
/// ```
use super::{
    every_shell,
    no_shell,
    sentence_when_no_shell_has_it,
};
use crate::a_tool_with_a_hook::Tool;
use crate::settings_files_of_shells::SettingsFile;
use crate::the_shells::Shell;

/// What:
/// The shells whose start file lies inside the home folder of a test on this system.
/// Why:
/// On Windows PowerShell reads its profile in the person's Documents folder,
/// which lies outside every test folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHELLS_IN_HOME = ['fish', 'bash', 'zsh', 'pwsh'];
/// ```
#[cfg(not(windows))]
const SHELLS_IN_HOME: [Shell; 4] = Shell::ALL;

/// What:
/// The shells whose start file lies inside the home folder of a test on Windows.
/// Why:
/// PowerShell reads its profile in the person's Documents folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHELLS_IN_HOME = ['fish', 'bash', 'zsh'];
/// ```
#[cfg(windows)]
const SHELLS_IN_HOME: [Shell; 3] = [Shell::Fish, Shell::Bash, Shell::Zsh];

/// A tool of these tests.
fn demo_tool(shells: &[Shell]) -> Tool {
    return Tool::new(
        "demo",
        "# Loads the hook of demo. To change that, type: demo init",
        "demo init",
        shells,
    );
}

/// A folder of fake shell programs.
fn fake_programs(
    home: &Path,
    shells: &[Shell],
) -> PathBuf {
    let bin: PathBuf = home.join("bin");
    fs::create_dir_all(&bin).expect("makes the bin folder");
    for shell in shells {
        // What:
        // Windows finds a program by an ending from `PATHEXT`,
        // and these tests name no `PATHEXT`, so the ending is `.exe`.
        // Why:
        // A fake shell has to be found the way the real one would be.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = process.platform === 'win32' ? `${shell}.exe` : shell;
        // ```
        let name: String = if cfg!(windows) {
            format!("{}.exe", shell.name())
        } else {
            shell.name().to_owned()
        };
        let program: PathBuf = bin.join(name);
        fs::write(&program, "#!/bin/sh\nexit 1\n").expect("writes the fake program");
        #[cfg(unix)]
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755))
            .expect("makes it runnable");
    }
    return bin;
}

/// Every installed shell gets the line without a question,
/// and running it twice leaves the same bytes.
#[test]
fn every_shell_adds_the_line_to_installed_shells() {
    let home = fixture("every-shell");
    let bin: PathBuf = fake_programs(&home, &SHELLS_IN_HOME);
    let tool = demo_tool(&SHELLS_IN_HOME);
    let variables = |name: &str| -> Option<OsString> {
        return match name {
            "PATH" => Some(bin.clone().into_os_string()),
            _ => None,
        };
    };
    assert_eq!(every_shell(&tool, &home, &variables), Ok(0));
    let mut once: Vec<Vec<u8>> = Vec::new();
    for shell in SHELLS_IN_HOME {
        let file = SettingsFile::of(shell, &home, variables).expect("names the start file");
        assert!(file.has_the_line(&tool).expect("reads"), "{shell:?}");
        once.push(fs::read(&file.path).expect("reads"));
    }
    assert_eq!(every_shell(&tool, &home, &variables), Ok(0));
    for (index, shell) in SHELLS_IN_HOME.iter().enumerate() {
        let file = SettingsFile::of(*shell, &home, variables).expect("names the start file");
        assert_eq!(
            fs::read(&file.path).expect("reads"),
            once[index],
            "{shell:?}"
        );
    }
}

/// A shell that is not on this computer is not given a file.
#[test]
fn every_shell_leaves_missing_shells_alone() {
    let home = fixture("every-shell-missing");
    let bin: PathBuf = fake_programs(&home, &[Shell::Fish]);
    let tool = demo_tool(&[Shell::Fish, Shell::Bash]);
    let variables = |name: &str| -> Option<OsString> {
        return match name {
            "PATH" => Some(bin.clone().into_os_string()),
            _ => None,
        };
    };
    assert_eq!(every_shell(&tool, &home, &variables), Ok(0));
    let fish = SettingsFile::of(Shell::Fish, &home, variables).expect("names the start file");
    let bash = SettingsFile::of(Shell::Bash, &home, variables).expect("names the start file");
    assert!(fish.has_the_line(&tool).expect("reads"));
    assert!(!bash.path.exists());
}

/// Taking every line out gives back the bytes of each file,
/// also for a shell that is not installed.
#[test]
fn no_shell_takes_every_line_out() {
    let home = fixture("no-shell");
    let bin: PathBuf = fake_programs(&home, &[Shell::Fish]);
    let tool = demo_tool(&SHELLS_IN_HOME);
    let variables = |name: &str| -> Option<OsString> {
        return match name {
            "PATH" => Some(bin.clone().into_os_string()),
            _ => None,
        };
    };
    let mut before: Vec<(Shell, String)> = Vec::new();
    for shell in &tool.shells {
        let file = SettingsFile::of(*shell, &home, variables).expect("names the start file");
        fs::create_dir_all(file.path.parent().expect("is in a folder")).expect("makes");
        let text = format!("one line for {}\n", shell.name());
        fs::write(&file.path, &text).expect("writes");
        file.add_the_line(&tool).expect("adds");
        before.push((*shell, text));
    }
    assert_eq!(no_shell(&tool, &home, &variables), Ok(0));
    for (shell, text) in before {
        let file = SettingsFile::of(shell, &home, variables).expect("names the start file");
        assert_eq!(
            fs::read_to_string(&file.path).expect("reads"),
            text,
            "{shell:?}"
        );
    }
}

/// A shell whose file cannot be changed is counted,
/// and the other shells still get their line.
#[test]
fn a_shell_that_cannot_be_changed_does_not_hold_up_the_others() {
    let home = fixture("every-shell-cannot-write");
    let bin: PathBuf = fake_programs(&home, &[Shell::Fish, Shell::Bash]);
    let tool = demo_tool(&[Shell::Fish, Shell::Bash]);
    let variables = |name: &str| -> Option<OsString> {
        return match name {
            "PATH" => Some(bin.clone().into_os_string()),
            _ => None,
        };
    };
    let bash = SettingsFile::of(Shell::Bash, &home, variables).expect("names the start file");
    fs::create_dir_all(&bash.path).expect("makes a folder in the file's place");
    assert_eq!(every_shell(&tool, &home, &variables), Ok(1));
    let fish = SettingsFile::of(Shell::Fish, &home, variables).expect("names the start file");
    assert!(fish.has_the_line(&tool).expect("reads"));
}

/// What:
/// A line of an earlier command is taken out by `--no-shell` too.
/// Why:
/// An old line would otherwise fail after its command is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(noShell(tool, home, variables)).toBe(0);
/// expect(readFileSync(bashrc, 'utf8')).toBe('one\ntwo\n');
/// ```
#[test]
fn no_shell_takes_an_earlier_command_line_out() {
    let home = fixture("no-shell-earlier-command");
    let bin: PathBuf = fake_programs(&home, &[Shell::Bash]);
    let tool = demo_tool(&[Shell::Bash]).replacing_earlier_start_commands(&["demo hook"]);
    let variables = |name: &str| -> Option<OsString> {
        return match name {
            "PATH" => Some(bin.clone().into_os_string()),
            _ => None,
        };
    };
    let file = SettingsFile::of(Shell::Bash, &home, variables).expect("names the start file");
    fs::write(&file.path, "one\neval \"$(demo hook bash)\"\ntwo\n").expect("writes");
    assert_eq!(no_shell(&tool, &home, &variables), Ok(0));
    assert_eq!(fs::read_to_string(&file.path).expect("reads"), "one\ntwo\n");
}

/// The sentence for an agent names the command that needs no question.
#[test]
fn the_sentence_for_an_agent_names_every_shell() {
    let tool = demo_tool(&[Shell::Fish, Shell::Bash, Shell::Zsh]);
    let sentence = sentence_when_no_shell_has_it(&tool);
    assert_eq!(sentence.lines().count(), 1, "{sentence}");
    assert!(sentence.contains("--every-shell"), "{sentence}");
    assert!(sentence.contains("demo init --every-shell"), "{sentence}");
}

/// What:
/// The shells of this computer whose start file has no current line are listed.
/// Why:
/// A tool's `doctor` names each of them and the command that adds the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(shellsWhoseFileHasNoLine(tool, home, variables).map(f => f.shell)).toEqual([Shell::Fish]);
/// ```
#[test]
fn shells_without_the_line_are_listed() {
    let home = fixture("shells-without-line");
    let bin: PathBuf = fake_programs(&home, &Shell::ALL);
    let tool = demo_tool(&Shell::ALL);
    let variables = |name: &str| -> Option<OsString> {
        return match name {
            "PATH" => Some(bin.clone().into_os_string()),
            _ => None,
        };
    };
    for shell in [Shell::Bash, Shell::Zsh, Shell::Pwsh] {
        let file = SettingsFile::of(shell, &home, variables).expect("names the start file");
        fs::create_dir_all(file.path.parent().expect("is in a folder")).expect("makes");
        file.add_the_line(&tool).expect("adds");
    }
    let missing: Vec<Shell> = super::shells_whose_file_has_no_line(&tool, &home, &variables)
        .expect("reads the start files")
        .iter()
        .map(|file| return file.shell)
        .collect();
    assert_eq!(missing, vec![Shell::Fish]);
}
