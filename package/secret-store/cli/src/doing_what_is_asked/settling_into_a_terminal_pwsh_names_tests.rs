//! What:
//! Names that the PowerShell hook has to tell apart:
//! what the Tab key completes,
//! and folders whose names differ only in upper and lower case.
//! Why:
//! PowerShell itself takes `Work` and `work` for the same text,
//! and Linux does not.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('names in the PowerShell hook', () => {});
//! ```

/// What:
/// The file functions of the standard library.
/// Why:
/// A test makes two folders and writes what the stand-in command answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The type for a path that owns its text.
/// Why:
/// The folders and the file with the result are inside the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;

/// What:
/// The description of a command line.
/// Why:
/// The words that Tab completes come from its commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { command } from '@optique/core/primitives';
/// ```
use clap::Command;

/// What:
/// The home,
/// the profile and the stand-in command of one test,
/// and the function that quotes a text for PowerShell.
/// Why:
/// Nothing of this computer is touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Fixture, quoteForPwsh } from './a_fixture_for_a_pwsh_hook_test.ts';
/// ```
use super::a_fixture_for_a_pwsh_hook_test::{
    Fixture,
    quote_for_pwsh,
};

/// What:
/// The helpers that type a line and read what it wrote.
/// Why:
/// The other tests of the hook use the same ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readResult, started, testScript, typeLine, writeResultLine } from './settling_into_a_terminal_pwsh_tests.ts';
/// ```
use super::{
    read_result,
    started,
    test_script,
    type_line,
    write_result_line,
};

/// What:
/// The function that builds the script and the names of the shells.
/// Why:
/// This test needs a script that knows some commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scriptFor, Shell } from './settling_into_a_terminal.ts';
/// ```
use crate::doing_what_is_asked::settling_into_a_terminal::{
    Shell,
    script_for,
};

/// What:
/// The Tab key completes the commands after `secret`,
/// and the names of the secrets after a command that takes one.
/// `TabExpansion2` is what PowerShell itself calls when the key is pressed.
/// Why:
/// Nobody remembers the exact name of every secret.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(completed('secret show B')).toEqual(['BETA_KEY']);
/// ```
#[test]
fn the_tab_key_completes_commands_and_names() {
    let fixture: Fixture = Fixture::new("pwsh-completion");
    let command: Command = Command::new("secret")
        .subcommand(Command::new("set"))
        .subcommand(Command::new("show"))
        .subcommand(Command::new("status"));
    fixture.install_hook(&script_for(Shell::Pwsh, &command));
    let mut terminal = started(&fixture, &[]);
    type_line(&mut terminal, "Write-Output ready");
    fs::write(
        &fixture.response,
        "ALPHA_KEY  example.com\nBETA_KEY  example.org\n",
    )
    .expect("write the list of secrets");
    let result: PathBuf = fixture.folder().join("completed");
    for (typed, wanted) in [
        ("secret s", "set,show,status"),
        ("secret show ", "ALPHA_KEY,BETA_KEY"),
        ("secret show B", "BETA_KEY"),
        ("secret set A", "ALPHA_KEY"),
    ] {
        type_line(
            &mut terminal,
            &write_result_line(
                &result,
                &format!(
                    "((TabExpansion2 -inputScript {} -cursorColumn {}).CompletionMatches.CompletionText -join ',')",
                    quote_for_pwsh(typed),
                    typed.len()
                ),
            ),
        );
        assert_eq!(read_result(&result), wanted, "{typed}");
    }
    let _ = terminal.finish();
}

/// What:
/// A rule for a folder is asked for again after `cd` from `Work` into `work`.
/// Why:
/// They are two folders on Linux,
/// and the stand-ins of one do not belong into the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(folderAfterCd('Work')).toBe('Work'); expect(folderAfterCd('work')).toBe('work');
/// ```
#[test]
fn folders_that_differ_only_in_case_are_two_folders() {
    let fixture: Fixture = Fixture::new("pwsh-case");
    fixture.install_hook(&test_script());
    fs::write(
        &fixture.responder,
        "#!/bin/sh\nprintf '%s\\n' '$global:__secret_by_folder = 1' \"__secret_put FOLDER '${PWD##*/}'\"\n",
    )
    .expect("write a responder that names its folder");
    let mut terminal = started(&fixture, &[]);
    type_line(&mut terminal, "Write-Output ready");
    let result: PathBuf = fixture.folder().join("folder-of-the-answer");
    for name in ["Work", "work"] {
        let folder: PathBuf = fixture.project.join(name);
        fs::create_dir_all(&folder).expect("make a folder");
        type_line(
            &mut terminal,
            &format!("Set-Location {}", quote_for_pwsh(&folder.to_string_lossy())),
        );
        type_line(
            &mut terminal,
            &write_result_line(&result, "[string]$env:FOLDER"),
        );
        assert_eq!(read_result(&result), name);
    }
    let _ = terminal.finish();
}
