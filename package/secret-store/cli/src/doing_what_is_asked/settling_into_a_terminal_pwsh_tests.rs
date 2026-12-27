//! What:
//! What PowerShell is told when a terminal opens,
//! typed into a real interactive pwsh on a pseudo-terminal.
//! Why:
//! PSReadLine's key handler,
//! the prompt and the environment can only be proven in a real terminal of their own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('settling into a pwsh terminal',
//! () => {});
//! ```

/// Import the pseudo-terminal session.
/// What:
/// `PwshTerminal` starts a real interactive pwsh and reads and writes its terminal.
/// Why:
/// The tests type their lines into a terminal instead of calling pwsh with a script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PwshTerminal } from './a_pwsh_terminal_for_a_test.ts';
/// ```
#[path = "a_pwsh_terminal_for_a_test.rs"]
mod a_pwsh_terminal_for_a_test;

/// Import the fixture with its home,
/// profile and stand-in command.
/// What:
/// `Fixture` owns the disposable files and starts a pwsh in them.
/// Why:
/// The installed service and the account's home are never touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Fixture,
/// TEST_PROMPT } from './a_fixture_for_a_pwsh_hook_test.ts';
/// ```
#[path = "a_fixture_for_a_pwsh_hook_test.rs"]
mod a_fixture_for_a_pwsh_hook_test;

/// Import the file functions.
/// What:
/// `fs` reads the result files a typed command wrote.
/// Why:
/// The echoed command itself holds the expected words,
/// so tests read files instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the path types.
/// What:
/// `Path` borrows a path and `PathBuf` owns one.
/// Why:
/// Tests name the result files they read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the Unix permission bits.
/// What:
/// `PermissionsExt` sets the fixture's responder executable.
/// Why:
/// The hook runs it as a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;

/// Import the shell type and the quoting helper under test.
/// What:
/// `Shell` picks the PowerShell texts,
/// `quoted` builds a value's quoted text and `lines_for` builds the lines of an answer.
/// Why:
/// The tests prove what those helpers produce in a real pwsh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { linesFor,
/// quoted,
/// Shell } from './settling_into_a_terminal.ts';
/// ```
use super::{
    Shell,
    lines_for,
    quoted,
};

/// Import the description of a command.
/// What:
/// `Command` is clap's description of a program and its subcommands.
/// Why:
/// `script_for` needs one to build the script a shell reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from 'commander';
/// ```
use clap::Command;

/// Import the answer types.
/// What:
/// `Answer::Shell` carries the variables,
/// programs and folder flag that the hook turns into lines.
/// Why:
/// The quoting test sends values with signs through a real pwsh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer,
/// Variable } from '../speaking_with_the_service/questions_and_answers.ts';
/// ```
use crate::speaking_with_the_service::questions_and_answers::{
    Answer,
    Variable,
};

/// Import the fixture and its prompt constant.
/// What:
/// `Fixture` makes the private home and stand-in command,
/// and `TEST_PROMPT` is the prompt text.
/// Why:
/// Every test starts from a fresh fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Fixture,
/// TEST_PROMPT } from './a_fixture_for_a_pwsh_hook_test.ts';
/// ```
use a_fixture_for_a_pwsh_hook_test::{
    Fixture,
    TEST_PROMPT,
    quote_for_pwsh,
};

/// Import the tests about mistakes,
/// the person's own prompt and cleanup.
/// What:
/// `problems_tests` holds the controls that a broken hook or an uninstalled command does no harm.
/// Why:
/// They share this module's fixture and helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './settling_into_a_terminal_pwsh_problems_tests.ts';
/// ```
#[path = "settling_into_a_terminal_pwsh_problems_tests.rs"]
mod problems_tests;

/// Import the speed test of the PowerShell hook.
/// What:
/// `speed_tests` compares an unchanged renewal with a control loop in the same pwsh.
/// Why:
/// The hook runs before every command and must start no program while nothing changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './settling_into_a_terminal_pwsh_speed_tests.ts';
/// ```
#[path = "settling_into_a_terminal_pwsh_speed_tests.rs"]
mod speed_tests;

/// What:
/// `names_tests` presses the Tab key and goes into folders with nearly the same name.
/// Why:
/// Both are about names that the hook has to tell apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './settling_into_a_terminal_pwsh_names_tests.ts';
/// ```
#[path = "settling_into_a_terminal_pwsh_names_tests.rs"]
mod names_tests;

/// What:
/// A test hook script with no subcommands.
/// Why:
/// The tests that do not test the Tab key need no command list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const testScript = (): string => scriptFor('pwsh',
/// new Command('secret'));
/// ```
fn test_script() -> String {
    return super::script_for(Shell::Pwsh, &Command::new("secret"));
}

/// What:
/// The lines of a shell answer with one variable.
/// Why:
/// `lines_for` is what turns the service's answer into lines that pwsh runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linesWith(name: string,
/// value: string): string[]
/// ```
fn lines_with(
    name: &str,
    value: &str,
) -> Vec<String> {
    let answer = Answer::Shell {
        variables: vec![Variable {
            name: name.to_owned(),
            value: value.to_owned(),
        }],
        for_ssh: None,
        go_between: String::from("127.0.0.1:1"),
        by_folder: false,
        programs: Vec::new(),
    };
    return lines_for(Shell::Pwsh, answer).expect("is for a shell");
}

/// What:
/// Waits for the next prompt after `start`.
/// Why:
/// A command has finished only when PowerShell shows its prompt again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForPrompt(terminal: PwshTerminal,
/// start: number): void
/// ```
fn wait_for_prompt(
    terminal: &mut a_pwsh_terminal_for_a_test::PwshTerminal,
    start: usize,
) {
    terminal.wait_for_after("prompt", start, TEST_PROMPT.as_bytes());
}

/// What:
/// Types one line into the terminal and waits for the next prompt.
/// Why:
/// Every step of a test is one line a person would type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function typeLine(terminal: PwshTerminal,
/// line: string): void
/// ```
fn type_line(
    terminal: &mut a_pwsh_terminal_for_a_test::PwshTerminal,
    line: &str,
) {
    let start: usize = terminal.mark();
    terminal.send_line(line);
    wait_for_prompt(terminal, start);
}

/// What:
/// Reads a small result file that a typed command wrote.
/// Why:
/// The terminal's echo holds the command's words,
/// so the file is the proof of what happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readResult(path: string): string { return readFileSync(path,
/// 'utf8');
/// }
/// ```
fn read_result(path: &Path) -> String {
    return fs::read_to_string(path).expect("read result file");
}

/// What:
/// The line that writes one text expression into a result file from PowerShell.
/// Why:
/// Tests type one line to store a value without checking the echoed command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeResultLine(path: string,
/// expression: string): string
/// ```
fn write_result_line(
    path: &Path,
    expression: &str,
) -> String {
    return format!(
        "[System.IO.File]::WriteAllText({}, {})",
        quote_for_pwsh(&path.to_string_lossy()),
        expression
    );
}

/// What:
/// Starts a pwsh with this fixture's default profile and waits for its prompt.
/// Why:
/// Every test of the hook begins with a loaded hook and a ready prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function started(fixture: Fixture,
/// variables: [string,
/// string][]): PwshTerminal
/// ```
fn started(
    fixture: &Fixture,
    variables: &[(&str, &str)],
) -> a_pwsh_terminal_for_a_test::PwshTerminal {
    let mut terminal = fixture.start(&fixture.default_profile(), variables);
    terminal.wait_for_after("first prompt", 0, TEST_PROMPT.as_bytes());
    return terminal;
}

/// The name of the command stays free for the person's own function.
/// A script that names the installed command by its full path does not take that name.
pub fn the_name_of_the_command_is_free(script: &str) {
    let fixture: Fixture = Fixture::new("pwsh-name-free");
    fixture.install_hook(script);
    let mut terminal = started(&fixture, &[]);
    let result: PathBuf = fixture.folder().join("name-free");
    type_line(
        &mut terminal,
        &write_result_line(
            &result,
            "([string]([bool](Get-Command secret -CommandType Function, Alias -ErrorAction SilentlyContinue)))",
        ),
    );
    assert_eq!(read_result(&result), "False");
    let _ = terminal.finish();
}

/// The functions of the script set a variable,
/// let a program be typed as usual,
/// and put everything back afterwards.
pub fn a_shell_gives_everything_back(script: &str) {
    let fixture: Fixture = Fixture::new("pwsh-gives-back");
    fixture.install_hook(script);
    let mut terminal = started(&fixture, &[("KEEP", "it was")]);
    let first: PathBuf = fixture.folder().join("first");
    let second: PathBuf = fixture.folder().join("second");
    let third: PathBuf = fixture.folder().join("third");
    let fourth: PathBuf = fixture.folder().join("fourth");
    type_line(
        &mut terminal,
        &format!("__secret_put KEEP {}", quoted(Shell::Pwsh, "it's new")),
    );
    type_line(&mut terminal, "__secret_put FRESH new");
    type_line(&mut terminal, "__secret_program /usr/bin/printenv");
    type_line(
        &mut terminal,
        &write_result_line(&first, "\"[$env:KEEP][$env:FRESH]\""),
    );
    type_line(&mut terminal, "__secret_take_back");
    type_line(
        &mut terminal,
        &write_result_line(
            &second,
            "\"[$env:KEEP][$(Test-Path Env:FRESH)][$(Test-Path Env:__secret_before_KEEP)][$(Test-Path Env:__secret_names)]\"",
        ),
    );
    type_line(
        &mut terminal,
        &write_result_line(&third, "[string]$env:KEEP"),
    );
    type_line(
        &mut terminal,
        &write_result_line(
            &fourth,
            "([string]([bool](Get-Command printenv -CommandType Function -ErrorAction SilentlyContinue)))",
        ),
    );
    assert_eq!(read_result(&first), "[it's new][new]");
    // An empty variable would still be there,
    // and a program that finds an empty key tries to use it.
    assert_eq!(read_result(&second), "[it was][False][False][False]");
    assert_eq!(read_result(&third), "it was");
    assert_eq!(read_result(&fourth), "False");
    let _ = terminal.finish();
}

/// Every sign in a value reaches PowerShell as text and never as code.
#[test]
fn a_value_with_signs_stays_text_in_pwsh() {
    let fixture: Fixture = Fixture::new("pwsh-signs");
    let script: String = test_script();
    fixture.install_hook(&script);
    let marker: PathBuf = fixture.folder().join("must-not-exist");
    let value: String = format!(
        "it's \"quoted\" `$HOME `back ``tick `$(touch {0}) `$(id)\nline two\r\nend\t\u{e9}\u{4e2d}\u{201d}; New-Item {0}; \u{201c}\u{201e}",
        marker.display()
    );
    let response: Vec<String> = lines_with("VALUE", &value);
    for line in &response {
        assert!(!line.contains('\n') && !line.contains('\r'), "{line}");
    }
    fixture.set_response(&response.join("\n"));
    let mut terminal = started(&fixture, &[]);
    let result: PathBuf = fixture.folder().join("signs-result");
    type_line(&mut terminal, "Write-Output ready");
    type_line(
        &mut terminal,
        &write_result_line(&result, "[string]$env:VALUE"),
    );
    assert_eq!(read_result(&result), value);
    assert!(!marker.exists(), "a value was run as code");
    let _ = terminal.finish();
}

/// The service is asked before a command and not at the prompt.
/// Nothing is asked again while the rules and the folder stay the same.
#[test]
fn the_service_is_asked_before_a_command() {
    let fixture: Fixture = Fixture::new("pwsh-ask-before");
    fixture.install_hook(&test_script());
    let mut terminal = started(&fixture, &[]);
    assert!(fixture.init_calls().is_empty(), "asked at the prompt");
    fixture.set_response(&lines_with("ASKED", "yes").join("\n"));
    let first: PathBuf = fixture.folder().join("asked");
    type_line(
        &mut terminal,
        &write_result_line(&first, "[string]$env:ASKED"),
    );
    assert_eq!(read_result(&first), "yes");
    assert_eq!(fixture.init_calls().len(), 1);
    let second: PathBuf = fixture.folder().join("asked-again");
    type_line(
        &mut terminal,
        &write_result_line(&second, "[string]$env:ASKED"),
    );
    assert_eq!(read_result(&second), "yes");
    assert_eq!(fixture.init_calls().len(), 1);
    fixture.set_response(&lines_with("ASKED", "again").join("\n"));
    let third: PathBuf = fixture.folder().join("asked-third");
    type_line(
        &mut terminal,
        &write_result_line(&third, "[string]$env:ASKED"),
    );
    assert_eq!(read_result(&third), "again");
    assert_eq!(fixture.init_calls().len(), 2);
    let _ = terminal.finish();
}

/// A rule that names folders counts inside that folder and is gone outside it.
#[test]
fn folder_named_rules_count_in_pwsh() {
    let fixture: Fixture = Fixture::new("pwsh-folders");
    fixture.install_hook(&test_script());
    let script: String = format!(
        "#!/bin/sh\ncase \"$PWD\" in\n  *{project}) printf '%s\\n' '$global:__secret_by_folder = 1' '__secret_put FOLDER \"inside\"' ;;\n  *) printf '%s\\n' '$global:__secret_by_folder = 1' '__secret_put FOLDER \"outside\"' ;;\nesac\n",
        project = quote_for_shell(&fixture.project.to_string_lossy())
    );
    fs::write(&fixture.responder, script).expect("write folder responder");
    fs::set_permissions(&fixture.responder, fs::Permissions::from_mode(0o755))
        .expect("make folder responder executable");
    let mut terminal = started(&fixture, &[]);
    let outside: PathBuf = fixture.folder().join("outside");
    type_line(
        &mut terminal,
        &write_result_line(&outside, "[string]$env:FOLDER"),
    );
    assert_eq!(read_result(&outside), "outside");
    type_line(
        &mut terminal,
        &format!(
            "Set-Location {}",
            quote_for_pwsh(&fixture.project.to_string_lossy())
        ),
    );
    let inside: PathBuf = fixture.folder().join("inside");
    type_line(
        &mut terminal,
        &write_result_line(&inside, "[string]$env:FOLDER"),
    );
    assert_eq!(read_result(&inside), "inside");
    type_line(
        &mut terminal,
        &format!(
            "Set-Location {}",
            quote_for_pwsh(&fixture.work.to_string_lossy())
        ),
    );
    let back: PathBuf = fixture.folder().join("back");
    type_line(
        &mut terminal,
        &write_result_line(&back, "[string]$env:FOLDER"),
    );
    assert_eq!(read_result(&back), "outside");
    let _ = terminal.finish();
}

/// A program that needs `secret run` can be typed by its name.
/// A function the person wrote for that name stays as it is.
#[test]
fn a_program_is_typed_by_its_name_in_pwsh() {
    let fixture: Fixture = Fixture::new("pwsh-program");
    fixture.install_hook(&test_script());
    let program: PathBuf = fixture.folder().join("needs-runner");
    let response: String = format!(
        "__secret_program {}",
        quoted(Shell::Pwsh, &program.to_string_lossy())
    );
    fixture.set_response(&response);
    let mut terminal = started(&fixture, &[]);
    type_line(&mut terminal, "Write-Output ready");
    type_line(&mut terminal, "needs-runner one 'two three'");
    let calls: Vec<String> = fixture.calls();
    let wanted: String = format!("run {}", program.display());
    assert!(
        calls
            .iter()
            .any(|line| return line.starts_with(&wanted) && line.contains("two three")),
        "{calls:?}"
    );
    let _ = terminal.finish();
}

/// A terminal opened from one with stand-ins puts the person's own values back at once.
#[test]
fn a_child_terminal_takes_inherited_stand_ins_back() {
    let fixture: Fixture = Fixture::new("pwsh-inherited");
    fixture.install_hook(&test_script());
    let result: PathBuf = fixture.folder().join("inherited");
    let mut profile: Vec<String> = fixture.default_profile();
    profile.push(write_result_line(
        &result,
        "\"[$env:KEEP][$(Test-Path Env:__secret_names)][$(Test-Path Env:__secret_before_KEEP)]\"",
    ));
    let mut terminal = fixture.start(
        &profile,
        &[
            ("KEEP", "standin-now"),
            ("__secret_names", "KEEP"),
            ("__secret_before_KEEP", "old"),
        ],
    );
    terminal.wait_for_after("first prompt", 0, TEST_PROMPT.as_bytes());
    assert_eq!(read_result(&result), "[old][False][False]");
    let _ = terminal.finish();
}

/// What:
/// Quotes a path for a POSIX shell in this test's dynamic responder.
/// Why:
/// The responder case pattern must not split the path at a space.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quoteForShell(text: string): string { return `'${text.replaceAll("'", "'\\''")}'`;
/// }
/// ```
fn quote_for_shell(text: &str) -> String {
    return format!("'{}'", text.replace('\'', "'\\''"));
}
