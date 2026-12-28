//! What:
//! What happens when the hook or the command has a mistake.
//! Why:
//! A person's command and prompt must go on working when something in the hook fails.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('mistakes and the person's own shell',
//! () => {});
//! ```

/// Import the file functions.
/// What:
/// `fs` reads result files and removes the stand-in command.
/// Why:
/// Tests check what a command wrote and that an uninstall leaves the terminal ordinary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync,
/// unlinkSync } from 'node:fs';
/// ```
use std::fs;

/// Import the path types.
/// What:
/// `PathBuf` owns a path and `Path` lends one.
/// Why:
/// Result files and markers are paths inside the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// Import the Unix permission bits.
/// What:
/// `PermissionsExt` sets the broken responder executable.
/// Why:
/// The hook runs it as a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;

/// Import the fixture and helpers under test.
/// What:
/// `Fixture` holds the home,
/// profile and stand-in command,
/// and the helpers type lines and read results.
/// Why:
/// These tests use the same fixture as the other pwsh hook tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Fixture,
/// readResult,
/// started,
/// typeLine,
/// writeResultLine } from './settling_into_a_terminal_pwsh_tests.ts';
/// ```
use super::a_fixture_for_a_pwsh_hook_test::Fixture;
use super::{
    read_result,
    started,
    test_script,
    type_line,
    write_result_line,
};

/// What:
/// Lists the process numbers that are still in `group`,
/// read from `/proc`.
/// Why:
/// A test proves that the terminal left no process behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processesInGroup(group: number): number[] { ...
/// }
/// ```
fn processes_in_group(group: i32) -> Vec<i32> {
    let mut pids: Vec<i32> = Vec::new();
    let Ok(entries) = fs::read_dir("/proc") else {
        return pids;
    };
    for entry_result in entries {
        let Ok(entry) = entry_result else {
            continue;
        };
        let name = entry.file_name();
        let Some(name_text) = name.to_str() else {
            continue;
        };
        let Ok(pid) = name_text.parse::<i32>() else {
            continue;
        };
        let Ok(stat) = fs::read_to_string(format!("/proc/{pid}/stat")) else {
            continue;
        };
        let Some(close) = stat.rfind(')') else {
            continue;
        };
        let fields: Vec<&str> = stat[close + 2..].split_whitespace().collect();
        let Some(group_text) = fields.get(2) else {
            continue;
        };
        let Ok(process_group) = group_text.parse::<i32>() else {
            continue;
        };
        if process_group == group {
            pids.push(pid);
        }
    }
    return pids;
}

/// A mistake inside the hook never stops the person's command or prompt.
#[test]
fn a_mistake_in_the_hook_never_stops_a_command() {
    let fixture: Fixture = Fixture::new("pwsh-mistake");
    fixture.install_hook(&test_script());
    let responder: String =
        String::from("#!/bin/sh\nprintf '%s\\n' 'throw \"a mistake in the answer\"'\nexit 3\n");
    fs::write(&fixture.responder, responder).expect("write broken responder");
    fs::set_permissions(&fixture.responder, fs::Permissions::from_mode(0o755))
        .expect("make broken responder executable");
    fixture.touch_rules();
    let mut terminal = started(&fixture, &[]);
    let result: PathBuf = fixture.folder().join("still-ran");
    type_line(
        &mut terminal,
        &write_result_line(&result, "'the command ran'"),
    );
    assert_eq!(read_result(&result), "the command ran");
    let _ = terminal.finish();
}

/// After an uninstallation the terminal becomes an ordinary one again.
#[test]
fn an_uninstalled_command_leaves_an_ordinary_terminal() {
    let fixture: Fixture = Fixture::new("pwsh-uninstalled");
    fixture.install_hook(&test_script());
    fixture.set_response("__secret_put KEEP \"yes\"");
    let mut terminal = started(&fixture, &[]);
    let first: PathBuf = fixture.folder().join("before-uninstall");
    type_line(
        &mut terminal,
        &write_result_line(&first, "[string]$env:KEEP"),
    );
    assert_eq!(read_result(&first), "yes");
    fs::remove_file(&fixture.command).expect("remove stand-in command");
    let second: PathBuf = fixture.folder().join("after-uninstall");
    type_line(
        &mut terminal,
        &write_result_line(&second, "[string]$env:KEEP"),
    );
    assert_eq!(read_result(&second), "");
    let _ = terminal.finish();
}

/// The person's prompt and another Enter handler work in either order of loading.
#[test]
fn the_person_prompt_and_enter_handler_work_in_either_order() {
    for after in [false, true] {
        let fixture: Fixture = Fixture::new("pwsh-order");
        fixture.install_hook(&test_script());
        fixture.set_response("__secret_put ASKED \"yes\"");
        let marker: PathBuf = fixture.folder().join("second-handler");
        let marker_text: String = marker.to_string_lossy().into_owned();
        let prompt_line: String = String::from("function prompt { 'PERSON> ' }");
        let second_handler: String = if after {
            format!(
                "$global:__test_previous_enter = __secret_previous_enter\nSet-PSReadLineKeyHandler -Key Enter -ScriptBlock {{ param($key, $arg) [System.IO.File]::AppendAllText({}, 'x'); if ($null -ne $global:__test_previous_enter.ScriptBlock) {{ & $global:__test_previous_enter.ScriptBlock $key $arg }} elseif ($global:__test_previous_enter.Brief -eq 'AcceptLine') {{ [Microsoft.PowerShell.PSConsoleReadLine]::AcceptLine($key, $arg) }} else {{ [Microsoft.PowerShell.PSConsoleReadLine]::AcceptLine($key, $arg) }} }}",
                super::quote_for_pwsh(&marker_text)
            )
        } else {
            format!(
                "Set-PSReadLineKeyHandler -Key Enter -ScriptBlock {{ param($key, $arg) [System.IO.File]::AppendAllText({}, 'x'); [Microsoft.PowerShell.PSConsoleReadLine]::AcceptLine($key, $arg) }}",
                super::quote_for_pwsh(&marker_text)
            )
        };
        let profile: Vec<String> = if after {
            vec![fixture.hook_line(), prompt_line, second_handler]
        } else {
            vec![second_handler, prompt_line, fixture.hook_line()]
        };
        let mut terminal = fixture.start(&profile, &[]);
        terminal.wait_for_after("person prompt", 0, b"PERSON> ");
        let result: PathBuf = fixture.folder().join("order-result");
        let start: usize = terminal.mark();
        terminal.send_line(&write_result_line(&result, "[string]$env:ASKED"));
        terminal.wait_for_after("person prompt again", start, b"PERSON> ");
        assert_eq!(read_result(&result), "yes", "after={after}");
        assert_eq!(
            fs::read_to_string(&marker).unwrap_or_default(),
            "x",
            "after={after}"
        );
        let _ = terminal.finish();
    }
}

/// When the terminal ends,
/// nothing of it is left running.
#[test]
fn nothing_is_left_behind_when_the_terminal_ends() {
    let fixture: Fixture = Fixture::new("pwsh-leftover");
    fixture.install_hook(&test_script());
    fixture.set_response("__secret_put KEEP \"yes\"");
    let mut terminal = started(&fixture, &[]);
    let group: i32 = terminal.process_group();
    let result: PathBuf = fixture.folder().join("used");
    type_line(
        &mut terminal,
        &write_result_line(&result, "[string]$env:KEEP"),
    );
    assert_eq!(read_result(&result), "yes");
    let _ = terminal.finish();
    let mut left: Vec<i32> = processes_in_group(group);
    for _ in 0..100 {
        if left.is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        left = processes_in_group(group);
    }
    assert!(left.is_empty(), "processes left: {left:?}");
}
