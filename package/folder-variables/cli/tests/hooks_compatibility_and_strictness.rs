//! What:
//! Proves the hooks work beside a second hook,
//! under strict bash options and with people's prompts.
//! Why:
//! The design requires either load order,
//! `set -e`,
//! `set -u` and `pipefail`,
//! a person's `PROMPT_COMMAND` and `fish_prompt`,
//! and the last command's exit status.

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
                Shell::Bash => Vec::new(),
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
