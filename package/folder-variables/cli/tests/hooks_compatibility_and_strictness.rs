//! What:
//! Proves the hooks work beside a second hook,
//! under strict options and with people's prompts.
//! Why:
//! The design requires either load order,
//! `set -e`,
//! `set -u` and `pipefail`,
//! a person's `PROMPT_COMMAND` and `fish_prompt`,
//! and the last command's exit status.

use monochromatic_empty_home as _;

mod common;

use std::path::PathBuf;

use common::{
    Session,
    World,
    folder,
    world,
    write_project,
};
use folder_variables::shells::Shell;

const ALLOWED: &str = r#"{
  "allowed": [
    { "name": ["HCLOUD_LOCATION"], "value": ["[a-z]{3}[0-9]"], "in": ["~/work/.*"] }
  ]
}"#;

fn bash_second_hook_before() -> String {
    return String::from("cd() { builtin cd \"$@\" || return; export SECOND_RAN=1; }");
}

fn bash_second_hook_after() -> String {
    return String::from(
        "__second_previous=$(declare -f cd)\neval \"${__second_previous/#cd ()/__second_previous_cd ()}\"\ncd() { __second_previous_cd \"$@\" || return; export SECOND_RAN=1; }",
    );
}

#[test]
fn two_bash_cd_wrappers_work_in_either_order() {
    for (name, lines) in [
        ("before", vec![bash_second_hook_before()]),
        ("after", vec![bash_second_hook_after()]),
    ] {
        let world: World = world(Some(ALLOWED));
        let project: PathBuf = folder(&world, "work/proj");
        write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
        let mut session: Session = if name == "before" {
            Session::start(Shell::Bash, &world, &lines, &[])
        } else {
            Session::start(Shell::Bash, &world, &[], &lines)
        };
        let answer_1 = session.type_line(&format!(
            "cd {} && printf 'VAL=<%s> SECOND=<%s>\\n' \"$HCLOUD_LOCATION\" \"$SECOND_RAN\"",
            project.display()
        ));
        assert!(
            answer_1.text.contains("VAL=<nbg1> SECOND=<1>"),
            "{name}: {}",
            answer_1.text
        );
    }
}

#[test]
fn bash_strict_options_and_custom_prompt_command_work() {
    let world: World = world(Some(ALLOWED));
    let project: PathBuf = folder(&world, "work/proj");
    write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
    let before: Vec<String> = vec![
        String::from("set -euo pipefail"),
        String::from("PROMPT_COMMAND='echo PROMPT-CUSTOM'"),
    ];
    let mut session: Session = Session::start(Shell::Bash, &world, &before, &[]);
    let answer_2 = session.type_line(&format!(
        "cd {} && printf 'VAL=<%s>\\n' \"$HCLOUD_LOCATION\"",
        project.display()
    ));
    assert!(answer_2.text.contains("VAL=<nbg1>"), "{}", answer_2.text);
    assert!(answer_2.text.contains("PROMPT-CUSTOM"), "{}", answer_2.text);
    let answer_3 = session.type_line("printf 'VAL=<%s>\\n' \"$HCLOUD_LOCATION\"");
    assert!(answer_3.text.contains("VAL=<nbg1>"), "{}", answer_3.text);
}

#[test]
fn bash_last_command_status_stays() {
    let world: World = world(Some(ALLOWED));
    let project: PathBuf = folder(&world, "work/proj");
    write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
    let before: Vec<String> = vec![String::from("set -euo pipefail")];
    let mut session: Session = Session::start(Shell::Bash, &world, &before, &[]);
    session.type_line(&format!("cd {}", project.display()));
    session.type_line("! true");
    let answer_4 = session.type_line("printf 'STATUS=<%s>\\n' \"$?\"");
    assert!(answer_4.text.contains("STATUS=<1>"), "{}", answer_4.text);
    let answer_5 = session.type_line("printf 'VAL=<%s>\\n' \"$HCLOUD_LOCATION\"");
    assert!(answer_5.text.contains("VAL=<nbg1>"), "{}", answer_5.text);
}

#[test]
fn fish_prompt_of_the_person_goes_on_working() {
    let world: World = world(Some(ALLOWED));
    let project: PathBuf = folder(&world, "work/proj");
    write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
    let mut session: Session =
        Session::start_with_prompt(Shell::Fish, &world, &[], &[], "PERSON> ");
    let answer_6 = session.type_line(&format!(
        "cd {} && printf 'VAL=<%s>\\n' \"$HCLOUD_LOCATION\"",
        project.display()
    ));
    assert!(answer_6.text.contains("VAL=<nbg1>"), "{}", answer_6.text);
    assert!(
        session.since(0).contains("PERSON> "),
        "{}",
        session.since(0)
    );
}

#[test]
fn second_zsh_and_fish_hooks_work_in_either_order() {
    for shell in [Shell::Zsh, Shell::Fish] {
        for after in [false, true] {
            let world: World = world(Some(ALLOWED));
            let project: PathBuf = folder(&world, "work/proj");
            write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
            let second: Vec<String> = match shell {
                Shell::Zsh => vec![String::from(
                    "autoload -Uz add-zsh-hook\n__second_moved() { export SECOND_RAN=1; }\nadd-zsh-hook chpwd __second_moved",
                )],
                Shell::Fish => vec![String::from(
                    "function __second_moved --on-variable PWD\n  set -gx SECOND_RAN 1\nend",
                )],
                Shell::Bash | Shell::Pwsh => Vec::new(),
            };
            let mut session: Session = if after {
                Session::start(shell, &world, &[], &second)
            } else {
                Session::start(shell, &world, &second, &[])
            };
            let answer_7 = session.type_line(&format!(
                "cd {} && printf 'VAL=<%s> SECOND=<%s>\\n' \"$HCLOUD_LOCATION\" \"$SECOND_RAN\"",
                project.display()
            ));
            assert!(
                answer_7.text.contains("VAL=<nbg1> SECOND=<1>"),
                "{shell:?} after={after}: {}",
                answer_7.text
            );
        }
    }
}

fn bash_pushd_popd_before() -> String {
    return String::from(
        "pushd() { builtin pushd \"$@\" || return; export SECOND_RAN=1; }\npopd() { builtin popd \"$@\" || return; export SECOND_RAN=1; }",
    );
}

fn bash_pushd_popd_after() -> String {
    return String::from(
        "__second_previous_pushd=$(declare -f pushd || true)\nif [[ -n $__second_previous_pushd ]]; then\n  eval \"${__second_previous_pushd/#pushd ()/__second_previous_pushd_real ()}\"\n  pushd() { __second_previous_pushd_real \"$@\" || return; export SECOND_RAN=1; }\nelse\n  pushd() { builtin pushd \"$@\" || return; export SECOND_RAN=1; }\nfi\n__second_previous_popd=$(declare -f popd || true)\nif [[ -n $__second_previous_popd ]]; then\n  eval \"${__second_previous_popd/#popd ()/__second_previous_popd_real ()}\"\n  popd() { __second_previous_popd_real \"$@\" || return; export SECOND_RAN=1; }\nelse\n  popd() { builtin popd \"$@\" || return; export SECOND_RAN=1; }\nfi",
    );
}

#[test]
fn bash_pushd_and_popd_wrappers_work_with_another_hook_in_either_order() {
    for (name, lines, after) in [
        ("before", bash_pushd_popd_before(), false),
        ("after", bash_pushd_popd_after(), true),
    ] {
        let world: World = world(Some(ALLOWED));
        let project: PathBuf = folder(&world, "work/proj");
        write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
        let mut session: Session = if after {
            Session::start(Shell::Bash, &world, &[], &[lines])
        } else {
            Session::start(Shell::Bash, &world, &[lines], &[])
        };
        let answer_1 = session.type_line(&format!(
            "pushd {} && printf 'VAL=<%s> SECOND=<%s>\\n' \"$HCLOUD_LOCATION\" \"$SECOND_RAN\"",
            project.display()
        ));
        assert!(
            answer_1.text.contains("VAL=<nbg1> SECOND=<1>"),
            "{name}: {}",
            answer_1.text
        );
        let answer_2 = session.type_line(
            "popd && printf 'VAL=<%s> SECOND=<%s>\\n' \"$HCLOUD_LOCATION\" \"$SECOND_RAN\"",
        );
        assert!(
            answer_2.text.contains("VAL=<> SECOND=<1>"),
            "{name}: {}",
            answer_2.text
        );
    }
}

fn pwsh_second_hook_before() -> String {
    return String::from(
        "$ExecutionContext.SessionState.InvokeCommand.LocationChangedAction = [System.EventHandler[System.Management.Automation.LocationChangedEventArgs]]{\n  param($sender, $eventArgs)\n  $global:SECOND_RAN = 1\n}",
    );
}

fn pwsh_second_hook_after() -> String {
    return String::from(
        "$global:__second_previous_action = $ExecutionContext.SessionState.InvokeCommand.LocationChangedAction\n$ExecutionContext.SessionState.InvokeCommand.LocationChangedAction = [System.EventHandler[System.Management.Automation.LocationChangedEventArgs]]{\n  param($sender, $eventArgs)\n  if ($null -ne $global:__second_previous_action) { $global:__second_previous_action.Invoke($sender, $eventArgs) }\n  $global:SECOND_RAN = 1\n}",
    );
}

#[test]
fn two_pwsh_location_changed_handlers_work_in_either_order() {
    for (name, lines, after) in [
        ("before", pwsh_second_hook_before(), false),
        ("after", pwsh_second_hook_after(), true),
    ] {
        let world: World = world(Some(ALLOWED));
        let project: PathBuf = folder(&world, "work/proj");
        write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
        let mut session: Session = if after {
            Session::start(Shell::Pwsh, &world, &[], &[lines])
        } else {
            Session::start(Shell::Pwsh, &world, &[lines], &[])
        };
        let answer_1 = session.type_line(&format!(
            "cd {} && Write-Output \"VAL=<$env:HCLOUD_LOCATION> SECOND=<$global:SECOND_RAN>\"",
            project.display()
        ));
        assert!(
            answer_1.text.contains("VAL=<nbg1> SECOND=<1>"),
            "{name}: {}",
            answer_1.text
        );
    }
}

#[test]
fn pwsh_strict_options_and_a_custom_prompt_work() {
    let world: World = world(Some(ALLOWED));
    let project: PathBuf = folder(&world, "work/proj");
    write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
    let before: Vec<String> = vec![
        String::from("Set-StrictMode -Version Latest"),
        String::from("$ErrorActionPreference = 'Stop'"),
    ];
    let mut session: Session =
        Session::start_with_prompt(Shell::Pwsh, &world, &before, &[], "PERSON> ");
    let answer_2 = session.type_line(&format!(
        "cd {} && Write-Output \"VAL=<$env:HCLOUD_LOCATION>\"",
        project.display()
    ));
    assert!(answer_2.text.contains("VAL=<nbg1>"), "{}", answer_2.text);
    assert!(
        session.since(0).contains("PERSON> "),
        "{}",
        session.since(0)
    );
}

#[test]
fn pwsh_last_command_status_stays() {
    let world: World = world(Some(ALLOWED));
    let project: PathBuf = folder(&world, "work/proj");
    write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
    let mut session: Session = Session::start(Shell::Pwsh, &world, &[], &[]);
    session.type_line(&format!("cd {}", project.display()));
    session.type_line("sh -c 'exit 3'");
    let answer_3 = session.type_line("Write-Output \"STATUS=<$? LAST=<$LASTEXITCODE>\"");
    assert!(
        answer_3.text.contains("STATUS=<False LAST=<3>"),
        "{}",
        answer_3.text
    );
    let answer_4 = session.type_line("Write-Output \"VAL=<$env:HCLOUD_LOCATION>\"");
    assert!(answer_4.text.contains("VAL=<nbg1>"), "{}", answer_4.text);
}

#[test]
fn pwsh_prompt_of_the_person_works_in_either_order() {
    let after_prompt: String =
        String::from("function global:prompt { return \"`e]99;ready`aPERSON> \" }");
    for (name, after) in [("before", false), ("after", true)] {
        let world: World = world(Some(ALLOWED));
        let project: PathBuf = folder(&world, "work/proj");
        write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
        let lines: Vec<String> = vec![after_prompt.clone()];
        let mut session: Session = if after {
            Session::start_with_prompt(Shell::Pwsh, &world, &[], &lines, "PERSON> ")
        } else {
            Session::start_with_prompt(Shell::Pwsh, &world, &[], &[], "PERSON> ")
        };
        let answer_5 = session.type_line(&format!(
            "cd {} && Write-Output \"VAL=<$env:HCLOUD_LOCATION>\"",
            project.display()
        ));
        assert!(
            answer_5.text.contains("VAL=<nbg1>"),
            "{name}: {}",
            answer_5.text
        );
        assert!(
            session.since(0).contains("PERSON> "),
            "{name}: {}",
            session.since(0)
        );
    }
}

#[test]
fn pwsh_hook_mistake_never_stops_the_command_or_prompt() {
    let world: World = world(Some(ALLOWED));
    let project: PathBuf = folder(&world, "work/proj");
    write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
    let after: Vec<String> = vec![String::from(
        "function global:__folder_variables_ask { throw 'hook mistake' }",
    )];
    let mut session: Session = Session::start(Shell::Pwsh, &world, &[], &after);
    let answer_7 = session.type_line(&format!(
        "cd {} && Write-Output \"ALIVE=<yes>\"",
        project.display()
    ));
    assert!(answer_7.text.contains("ALIVE=<yes>"), "{}", answer_7.text);
    assert!(!answer_7.text.contains("hook mistake"), "{}", answer_7.text);
    let answer_8 = session.type_line("Write-Output \"NEXT=<ok>\"");
    assert!(answer_8.text.contains("NEXT=<ok>"), "{}", answer_8.text);
    assert!(!answer_8.text.contains("hook mistake"), "{}", answer_8.text);
}

#[test]
fn pwsh_key_bindings_of_the_person_keep_working_in_either_order() {
    for after in [false, true] {
        let world: World = world(Some(ALLOWED));
        let binding: String = String::from(
            "Import-Module PSReadLine\nSet-PSReadLineKeyHandler -Key F2 -ScriptBlock { $global:PERSON_KEY = 1 }",
        );
        let lines: Vec<String> = vec![binding];
        let mut session: Session = if after {
            Session::start(Shell::Pwsh, &world, &[], &lines)
        } else {
            Session::start(Shell::Pwsh, &world, &lines, &[])
        };
        let answer_6 = session.type_line(
            "$handler = Get-PSReadLineKeyHandler -Key F2; Write-Output \"KEY=<$($handler.Description)> GROUP=<$($handler.Group)>\"",
        );
        assert!(
            answer_6
                .text
                .contains("KEY=<User defined action> GROUP=<Custom>"),
            "after={after}: {}",
            answer_6.text
        );
    }
}
