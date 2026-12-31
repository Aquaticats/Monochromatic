//! What:
//! Each line this package writes is loaded by its real shell.
//! Why:
//! A line that only looks right in Rust can still fail in the shell that reads it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/each_written_line_is_loaded_by_its_real_shell.test.ts
//! ```

use monochromatic_empty_home as _;

/// What:
/// The folder,
/// fake program and real shells of these tests.
/// Why:
/// Every test needs a home folder of its own and a real shell that reads its start file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture, fakeProgram, pwshProgram, runShell } from './a_shell_in_a_test_folder/mod.ts';
/// ```
mod a_shell_in_a_test_folder;

/// What:
/// Files.
/// Why:
/// A test makes an empty folder for the search path without the tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The type for an owned path.
/// Its sibling `Path` only borrows one.
/// Why:
/// The home folder and the fake program are paths,
/// and the real PowerShell profile is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;

/// What:
/// The folder,
/// fake program and shells a test starts.
/// Why:
/// Every test keeps its start files out of this computer's own home folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture, fakeProgram, profileThatPwshNames, runShell } from './a_shell_in_a_test_folder/mod.ts';
/// ```
use a_shell_in_a_test_folder::{
    fake_program,
    fixture,
    profile_that_pwsh_names,
};

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// The Windows test reads the profile before the line is added
/// and puts the bytes back however the test ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Error`.
/// ```
#[cfg(windows)]
use std::io;

/// What:
/// The parts under test.
/// Why:
/// The test adds the line and then asks the shell what it did with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SettingsFile, Shell, Tool } from '@monochromatic-dev/putting-a-hook-into-every-shell-core-rust';
/// ```
use monochromatic_putting_a_hook_into_every_shell::{
    a_tool_with_a_hook::Tool,
    settings_files_of_shells::SettingsFile,
    the_shells::Shell,
};

/// The tool of these tests.
fn sample_tool(shells: &[Shell]) -> Tool {
    return Tool::new(
        "sample-tool",
        "# Loads the hook of sample-tool. To change that, type: sample-tool init",
        "sample-tool init",
        shells,
    );
}

/// What:
/// PowerShell's own answer for `$PROFILE` is the file this package writes.
/// Why:
/// PowerShell decides where its profile lies,
/// and the package must name the same file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(Shell.Pwsh.startFile(home, none)).toBe(profileThatPwshNames(home));
/// ```
#[test]
fn powershell_profile_matches_the_real_pwsh() {
    let home = fixture("pwsh-profile");
    let computed: PathBuf = Shell::Pwsh
        .start_file(&home, |_| return None)
        .expect("names the start file");
    let asked: String = profile_that_pwsh_names(&home);
    let computed_shown: String = computed.display().to_string();
    if cfg!(windows) {
        assert_eq!(
            asked.to_lowercase(),
            computed_shown.to_lowercase(),
            "pwsh names its profile as {asked}"
        );
    } else {
        assert_eq!(asked, computed_shown);
    }
}

/// What:
/// The line written for each Unix shell loads the hook of a tool that is there,
/// and does nothing when the tool is gone.
/// Why:
/// The shell itself reads the line,
/// and a missing tool must not stop the shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const shell of Shell.ALL) { expect(runShell(shell, home, bin)).toBe(shell.name()); }
/// ```
#[cfg(unix)]
#[test]
fn each_written_line_is_loaded_by_its_real_shell() {
    for shell in Shell::ALL {
        let home = fixture("shell-loads-line");
        let bin: PathBuf = fake_program(&home);
        let tool = sample_tool(&[shell]);
        let file = SettingsFile::of(shell, &home, |_| return None).expect("names the start file");
        file.add_the_line(&tool).expect("adds the line");
        let loaded: String = a_shell_in_a_test_folder::run_shell(shell.name(), &home, &bin);
        assert_eq!(loaded, shell.name(), "{shell:?}: {loaded}");
        let hidden_bin: PathBuf = home.join("empty-bin");
        fs::create_dir_all(&hidden_bin).expect("makes an empty folder");
        let missing: String = a_shell_in_a_test_folder::run_shell(shell.name(), &home, &hidden_bin);
        assert_eq!(missing, "", "{shell:?} without the tool: {missing}");
    }
}

/// What:
/// The bytes the profile had before a test changed it.
/// Why:
/// The profile belongs to the account the test runs as,
/// and its bytes come back however the test ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ProfileBytes { [Symbol.dispose]() { writeFileSync(path, before); } }
/// ```
#[cfg(windows)]
struct ProfileBytes {
    /// What:
    /// The profile path whose bytes are put back.
    /// Why:
    /// The value that goes away writes to the same file the test changed.
    path: PathBuf,
    /// What:
    /// The bytes the profile had before,
    /// or `None` when it did not exist.
    /// Why:
    /// A test that fails leaves the profile as it found it.
    before: Option<Vec<u8>>,
}

/// What:
/// Puts the profile bytes back when the test ends.
/// Why:
/// A failing assertion must not leave the account with a changed profile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose]() { if (this.before === undefined) unlinkSync(this.path); else writeFileSync(this.path, this.before); }
/// ```
#[cfg(windows)]
impl Drop for ProfileBytes {
    /// What:
    /// Writes the original bytes back,
    /// or removes the profile when it did not exist before.
    /// Why:
    /// The test is the only writer of this profile.
    fn drop(&mut self) {
        let written: io::Result<()> = match &self.before {
            Some(bytes) => fs::write(&self.path, bytes),
            None => match fs::remove_file(&self.path) {
                Err(problem) if problem.kind() == io::ErrorKind::NotFound => Ok(()),
                other => other,
            },
        };
        assert!(
            written.is_ok(),
            "the profile {} must be put back: {:?}",
            self.path.display(),
            written.err()
        );
    }
}

/// What:
/// On Windows the line is added to the profile that PowerShell 7 names in `$PROFILE`,
/// found there and removed again,
/// leaving the bytes the file had.
/// Why:
/// That is what a person's own PowerShell start file must survive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const file = SettingsFile.of(Shell.Pwsh, home, none);
/// expect(file.path.toLowerCase()).toBe(profileThatPwshNames(home).toLowerCase());
/// file.addTheLine(tool); expect(file.hasTheLine(tool)).toBe(true); file.removeTheLine(tool); expect(read(file.path)).toEqual(before);
/// ```
#[cfg(windows)]
#[test]
fn the_profile_that_pwsh_names_gets_the_line_and_loses_it_again() {
    let home = fixture("pwsh-real-profile");
    let file = SettingsFile::of(Shell::Pwsh, &home, |_| return None).expect("names the start file");
    let named: String = profile_that_pwsh_names(&home);
    assert_eq!(
        file.path.display().to_string().to_lowercase(),
        named.to_lowercase(),
        "pwsh names its profile as {named}"
    );
    let before: Option<Vec<u8>> = match fs::read(&file.path) {
        Ok(bytes) => Some(bytes),
        Err(problem) if problem.kind() == io::ErrorKind::NotFound => None,
        Err(problem) => panic!("cannot read {}: {problem}", file.path.display()),
    };
    let _restored = ProfileBytes {
        path: file.path.clone(),
        before: before.clone(),
    };
    let tool = sample_tool(&[Shell::Pwsh]);
    if let Some(folder) = file.path.parent() {
        fs::create_dir_all(folder).expect("makes the profile folder");
    }
    file.add_the_line(&tool).expect("adds the line");
    assert!(file.has_the_line(&tool).expect("reads"));
    file.remove_the_line(&tool).expect("removes the line");
    assert!(!file.has_the_line(&tool).expect("reads"));
    let expected: Vec<u8> = before.clone().unwrap_or_default();
    assert_eq!(
        fs::read(&file.path).expect("reads the profile"),
        expected,
        "the profile must hold the bytes it had"
    );
}

/// What:
/// On Windows the written PowerShell line loads the hook from a profile of a test folder,
/// and does nothing when the tool is gone.
/// Why:
/// The real profile of the account must not be read or changed,
/// and PowerShell loads its profile only from the start it is given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runPwshLoading(profile, bin)).toBe('pwsh'); expect(runPwshLoading(profile, empty)).toBe('');
/// ```
#[cfg(windows)]
#[test]
fn the_powershell_profile_of_a_test_folder_is_loaded_by_the_real_pwsh() {
    let home = fixture("pwsh-profile-loads-the-line");
    let bin: PathBuf = fake_program(&home);
    let tool = sample_tool(&[Shell::Pwsh]);
    let file = SettingsFile {
        shell: Shell::Pwsh,
        path: home.join("Microsoft.PowerShell_profile.ps1"),
    };
    file.add_the_line(&tool).expect("adds the line");
    let loaded: String = a_shell_in_a_test_folder::run_pwsh_loading(&file.path, &bin);
    assert_eq!(loaded, "pwsh");
    let hidden_bin: PathBuf = home.join("empty-bin");
    fs::create_dir_all(&hidden_bin).expect("makes an empty folder");
    let missing: String = a_shell_in_a_test_folder::run_pwsh_loading(&file.path, &hidden_bin);
    assert_eq!(missing, "");
    file.remove_the_line(&tool).expect("removes the line");
    assert_eq!(fs::read_to_string(&file.path).expect("reads"), "");
}

/// What:
/// Without a prompt a hook is loaded only when its tool says that it counts there too.
/// Why:
/// A prompt that an agent's shell draws helps nobody,
/// and an agent without the folders of the project does not find its tools.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(loadedWith(tool)).toBe(''); expect(loadedWith(inShellsWithoutAPromptToo(tool))).toBe(shell);
/// ```
#[cfg(unix)]
#[test]
fn only_a_tool_that_says_so_counts_without_a_prompt() {
    for shell in [Shell::Fish, Shell::Bash, Shell::Zsh] {
        for (tool, wanted) in [
            (sample_tool(&[shell]), ""),
            (
                sample_tool(&[shell]).in_shells_without_a_prompt_too(),
                shell.name(),
            ),
        ] {
            let home = fixture("shell-without-a-prompt");
            let bin: PathBuf = fake_program(&home);
            let file =
                SettingsFile::of(shell, &home, |_| return None).expect("names the start file");
            file.add_the_line(&tool).expect("adds the line");
            assert_eq!(
                a_shell_in_a_test_folder::loaded_without_a_prompt(shell.name(), &home, &bin),
                wanted,
                "{shell:?}: {}",
                file.line(&tool)
            );
            assert_eq!(
                a_shell_in_a_test_folder::run_shell(shell.name(), &home, &bin),
                shell.name(),
                "{shell:?} with a prompt: {}",
                file.line(&tool)
            );
        }
    }
}
