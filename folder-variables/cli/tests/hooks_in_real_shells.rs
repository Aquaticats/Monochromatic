//! What:
//! Types into real bash,
//! zsh,
//! fish and PowerShell with the hook loaded.
//! Why:
//! `cd project && command`,
//! leaving,
//! manual changes,
//! appending and plain text values can only be proven in the shells themselves.

use monochromatic_empty_home as _;

mod common;

use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use common::{
    Session,
    World,
    folder,
    log_starts,
    noop_command,
    print_var_command,
    set_var_command,
    unset_var_command,
    world,
    write_project,
    write_var_to_file_command,
};
use folder_variables::shells::Shell;

const ALLOWED: &str = r#"{
  "allowed": [
    { "name": ["HCLOUD_LOCATION"], "value": ["[a-z]{3}[0-9]"], "in": ["~/work/.*"] },
    { "name": ["APP_ENV"], "value": ["prod", "abTesting"], "in": ["~/work/live/.*"] },
    { "name": ["APP_ENV"], "value": ["abTesting", "staging"], "in": ["~/work/dev/.*"] },
    { "name": ["NODE_OPTIONS"], "value": ["--max-old-space-size=[0-9]+"], "in": ["~/work/.*"] },
    { "name": ["TEST_DATABASE"], "value": ["db_[a-z]+"], "in": ["~/work/.*"] },
    { "name": ["MULTI"], "value": ["line1\\nline2"], "in": ["~/work/.*"] },
    { "name": ["SAFE"], "value": ["(?s).*"], "in": ["~/work/.*"] },
    { "name": ["KUBECONFIG"], "value": ["/.*/kube[.]yaml"], "in": ["~/work/.*"] },
    { "name": ["BASE"], "value": ["added"], "in": ["~/work/.*"] },
    { "name": ["BASE"], "value": ["one"], "in": ["~/work/two"] },
    { "name": ["EMPTYVAR"], "value": ["added"], "in": ["~/work/.*"] }
  ]
}"#;

#[test]
fn cd_project_and_command_sets_and_leaving_restores() {
    for shell in common::shells() {
        let world: World = world(Some(ALLOWED));
        let project: PathBuf = folder(&world, "work/proj");
        write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
        let mut session: Session = Session::start(shell, &world, &[], &[]);
        let answer_1 = session.type_line(&format!(
            "cd {} && {}",
            project.display(),
            print_var_command(shell, "HCLOUD_LOCATION")
        ));
        assert!(
            answer_1.text.contains("VAL=<nbg1>"),
            "{shell:?}: {}",
            answer_1.text
        );
        session.type_line("cd /");
        let answer_2 = session.type_line(&print_var_command(shell, "HCLOUD_LOCATION"));
        assert!(
            !answer_2.text.contains("VAL=<nbg1>"),
            "{shell:?}: {}",
            answer_2.text
        );
    }
}

#[test]
fn a_variable_the_person_changed_stays() {
    for shell in common::shells() {
        let world: World = world(Some(ALLOWED));
        let project: PathBuf = folder(&world, "work/proj");
        write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
        let mut session: Session = Session::start(shell, &world, &[], &[]);
        session.type_line(&set_var_command(shell, "HCLOUD_LOCATION", "before"));
        session.type_line(&format!("cd {}", project.display()));
        let answer_3 = session.type_line(&print_var_command(shell, "HCLOUD_LOCATION"));
        assert!(
            answer_3.text.contains("VAL=<nbg1>"),
            "{shell:?}: {}",
            answer_3.text
        );
        session.type_line(&set_var_command(shell, "HCLOUD_LOCATION", "mine"));
        session.type_line("cd /");
        let answer_4 = session.type_line(&print_var_command(shell, "HCLOUD_LOCATION"));
        assert!(
            answer_4.text.contains("VAL=<mine>"),
            "{shell:?}: {}",
            answer_4.text
        );
    }
}

#[test]
fn values_with_shell_signs_stay_plain_text() {
    // PowerShell takes the typographic quotes for quotes too.
    let value: &str = "a 'b' \"c\" $(touch should-not-run) `touch also-not`\nnext é中\r\nend\u{2019}; New-Item should-not-run; \u{2018}\u{201a}\u{201b}\u{201d}; New-Item should-not-run; \u{201c}";
    for shell in common::shells() {
        let world: World = world(Some(ALLOWED));
        let project: PathBuf = folder(&world, "work/proj");
        let json: String = format!(
            "{{ \"SAFE\": \"{}\" }}",
            value
                .replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('\r', "\\r")
                .replace('\n', "\\n")
        );
        write_project(&project, &json);
        let touched: PathBuf = world.home.join("should-not-run");
        let mut session: Session = Session::start(shell, &world, &[], &[]);
        session.type_line(&format!("cd {}", project.display()));
        let out: PathBuf = world.home.join("value.out");
        let answer_5 = session.type_line(&write_var_to_file_command(shell, "SAFE", &out));
        assert!(!touched.exists(), "{shell:?}: command substitution ran");
        assert!(
            !project.join("should-not-run").exists(),
            "{shell:?}: a part of the value ran in the folder of the project"
        );
        assert_eq!(
            fs::read_to_string(&out).expect("read value file"),
            value,
            "{shell:?}: {}",
            answer_5.text
        );
    }
}

#[test]
fn insertion_checks_the_finished_value_and_names_the_folder() {
    for shell in common::shells() {
        let world: World = world(Some(ALLOWED));
        let project: PathBuf = folder(&world, "work/proj");
        write_project(
            &project,
            r#"{ "TEST_DATABASE": "db_${PART}", "KUBECONFIG": "${configDir}/kube.yaml" }"#,
        );
        let mut session: Session = Session::start(shell, &world, &[], &[]);
        session.type_line(&set_var_command(shell, "PART", "app"));
        session.type_line(&format!("cd {}", project.display()));
        let answer_6 = session.type_line(&print_var_command(shell, "TEST_DATABASE"));
        assert!(
            answer_6.text.contains("VAL=<db_app>"),
            "{shell:?}: {}",
            answer_6.text
        );
        let answer_7 = session.type_line(&print_var_command(shell, "KUBECONFIG"));
        assert!(
            answer_7.text.contains(&format!(
                "VAL=<{}/kube.yaml>",
                fs::canonicalize(&project).expect("real project").display()
            )),
            "{shell:?}: {}",
            answer_7.text
        );
    }
}

#[test]
fn a_key_in_another_variable_does_not_get_through_a_narrow_pattern() {
    for shell in common::shells() {
        let world: World = world(Some(ALLOWED));
        let project: PathBuf = folder(&world, "work/proj");
        write_project(&project, r#"{ "PART": "app", "TEST_DATABASE": "${PART}" }"#);
        let mut session: Session = Session::start(shell, &world, &[], &[]);
        session.type_line(&set_var_command(shell, "PART", "app"));
        let cd_answer = session.type_line(&format!("cd {}", project.display()));
        assert!(
            cd_answer.text.contains("is not set"),
            "{shell:?}: {}",
            cd_answer.text
        );
        let answer_8 = session.type_line(&print_var_command(shell, "TEST_DATABASE"));
        assert!(
            !answer_8.text.contains("VAL=<app>") && !answer_8.text.contains("VAL=<db_"),
            "{shell:?}: {}",
            answer_8.text
        );
    }
}

#[test]
fn missing_inserted_variable_names_it_and_sets_nothing() {
    for shell in common::shells() {
        let world: World = world(Some(ALLOWED));
        let project: PathBuf = folder(&world, "work/proj");
        write_project(&project, r#"{ "TEST_DATABASE": "db_${MISSING_ONE}" }"#);
        let mut session: Session = Session::start(shell, &world, &[], &[]);
        let answer_9 = session.type_line(&format!("cd {}", project.display()));
        assert!(
            answer_9
                .text
                .contains("the variable MISSING_ONE it inserts is not set"),
            "{shell:?}: {}",
            answer_9.text
        );
        let answer_10 = session.type_line(&print_var_command(shell, "TEST_DATABASE"));
        assert!(
            !answer_10.text.contains("VAL=<db_"),
            "{shell:?}: {}",
            answer_10.text
        );
    }
}

#[test]
fn appending_checks_only_the_new_text_and_is_taken_out_once() {
    for shell in common::shells() {
        let world: World = world(Some(ALLOWED));
        let project: PathBuf = folder(&world, "work/proj");
        write_project(
            &project,
            r#"{ "NODE_OPTIONS": { "append": "--max-old-space-size=4096", "separator": " " } }"#,
        );
        let bad: PathBuf = folder(&world, "work/bad");
        write_project(
            &bad,
            r#"{ "NODE_OPTIONS": { "append": "--import=evil.mjs", "separator": " " } }"#,
        );
        let mut session: Session = Session::start(shell, &world, &[], &[]);
        session.type_line(&set_var_command(shell, "NODE_OPTIONS", "--require=old.js"));
        session.type_line(&format!("cd {}", project.display()));
        let answer_11 = session.type_line(&print_var_command(shell, "NODE_OPTIONS"));
        assert!(
            answer_11
                .text
                .contains("VAL=<--require=old.js --max-old-space-size=4096>"),
            "{shell:?}: {}",
            answer_11.text
        );
        session.type_line(&set_var_command(
            shell,
            "NODE_OPTIONS",
            "--require=old.js --trace-warnings",
        ));
        session.type_line("cd /");
        let answer_12 = session.type_line(&print_var_command(shell, "NODE_OPTIONS"));
        assert!(
            answer_12
                .text
                .contains("VAL=<--require=old.js --trace-warnings>"),
            "{shell:?}: {}",
            answer_12.text
        );
        session.type_line(&format!("cd {}", bad.display()));
        let answer_13 = session.type_line(&print_var_command(shell, "NODE_OPTIONS"));
        assert!(
            !answer_13.text.contains("--import"),
            "{shell:?}: {}",
            answer_13.text
        );
    }
}

#[test]
fn append_with_empty_and_person_changes_and_between_projects() {
    for shell in common::shells() {
        let world: World = world(Some(ALLOWED));
        let project: PathBuf = folder(&world, "work/proj");
        write_project(
            &project,
            r#"{ "BASE": { "append": "added", "separator": ":" }, "EMPTYVAR": { "append": "added", "separator": ":" } }"#,
        );
        let second: PathBuf = folder(&world, "work/two");
        write_project(&second, r#"{ "BASE": "one" }"#);
        let mut session: Session = Session::start(shell, &world, &[], &[]);
        session.type_line(&unset_var_command(shell, "EMPTYVAR"));
        session.type_line(&format!("cd {}", project.display()));
        let answer_14 = session.type_line(&print_var_command(shell, "EMPTYVAR"));
        assert!(
            answer_14.text.contains("VAL=<added>"),
            "{shell:?}: {}",
            answer_14.text
        );
        let answer_15 = session.type_line(&print_var_command(shell, "BASE"));
        assert!(
            answer_15.text.contains("VAL=<added>"),
            "{shell:?}: {}",
            answer_15.text
        );
        session.type_line("cd /");
        let answer_16 = session.type_line(&print_var_command(shell, "EMPTYVAR"));
        assert!(
            !answer_16.text.contains("VAL=<added>"),
            "{shell:?}: {}",
            answer_16.text
        );
        session.type_line(&set_var_command(shell, "BASE", "base"));
        session.type_line(&format!("cd {}", project.display()));
        let answer_17 = session.type_line(&print_var_command(shell, "BASE"));
        assert!(
            answer_17.text.contains("VAL=<base:added>"),
            "{shell:?}: {}",
            answer_17.text
        );
        session.type_line(&format!("cd {}", second.display()));
        let answer_18 = session.type_line(&print_var_command(shell, "BASE"));
        assert!(
            answer_18.text.contains("VAL=<one>"),
            "{shell:?}: {}",
            answer_18.text
        );
        session.type_line("cd /");
        let answer_19 = session.type_line(&print_var_command(shell, "BASE"));
        assert!(
            answer_19.text.contains("VAL=<base>"),
            "{shell:?}: {}",
            answer_19.text
        );
    }
}

#[test]
fn pwsh_keeps_variable_case_and_empty_apart_from_unset() {
    let world: World = world(Some(ALLOWED));
    let project: PathBuf = folder(&world, "work/proj");
    write_project(&project, r#"{ "SAFE": "" }"#);
    let mut session: Session = Session::start(Shell::Pwsh, &world, &[], &[]);
    session.type_line("$env:safe = 'lower'");
    session.type_line(&format!("cd {}", project.display()));
    let inside = session.type_line(
        "Write-Output \"UPPER=<$(Test-Path Env:SAFE)> LEN=<$($env:SAFE.Length)> LOWER=<$env:safe>\"",
    );
    assert!(
        inside.text.contains("UPPER=<True> LEN=<0> LOWER=<lower>"),
        "{}",
        inside.text
    );
    session.type_line("cd /");
    let outside =
        session.type_line("Write-Output \"UPPER=<$(Test-Path Env:SAFE)> LOWER=<$env:safe>\"");
    assert!(
        outside.text.contains("UPPER=<False> LOWER=<lower>"),
        "{}",
        outside.text
    );
}

#[test]
fn an_unchanged_prompt_starts_no_program_and_a_changed_file_does() {
    for shell in common::shells() {
        let world: World = world(Some(ALLOWED));
        let project: PathBuf = folder(&world, "work/proj");
        write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
        let log: PathBuf = log_starts(&world);
        let mut session: Session = Session::start(shell, &world, &[], &[]);
        session.type_line(&format!("cd {}", project.display()));
        let before: usize = fs::read_to_string(&log)
            .map(|text| return text.lines().count())
            .unwrap_or(0);
        assert!(
            before > 0,
            "{shell:?}: the first apply did not start the program"
        );
        session.type_line(&noop_command(shell));
        session.type_line("");
        session.type_line(&noop_command(shell));
        session.wait_quiet(Duration::from_millis(200));
        let same: usize = fs::read_to_string(&log)
            .map(|text| return text.lines().count())
            .unwrap_or(0);
        assert_eq!(
            same, before,
            "{shell:?}: a prompt without a change started the program"
        );
        write_project(&project, r#"{ "HCLOUD_LOCATION": "fra1" }"#);
        session.type_line(&noop_command(shell));
        let later: usize = fs::read_to_string(&log)
            .map(|text| return text.lines().count())
            .unwrap_or(0);
        assert!(later > same, "{shell:?}: a changed file started no program");
    }
}
