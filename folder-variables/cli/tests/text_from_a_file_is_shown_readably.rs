//! What:
//! Puts control characters into both files and reads what the program prints.
//! Why:
//! A downloaded project must not be able to drive the terminal through its file.

use monochromatic_empty_home as _;

mod common;

use std::path::PathBuf;
use std::process::{
    Command,
    Output,
};

use common::{
    World,
    folder,
    world,
    write_project,
};

fn json_escape(character: char) -> String {
    return format!(
        "\\u{:04x}",
        u32::try_from(u32::from(character)).expect("code point fits")
    );
}

fn run_program(
    world: &World,
    folder: &PathBuf,
    arguments: &[String],
    extra_env: &[(&str, &str)],
) -> Output {
    let mut command = Command::new(&world.binary);
    command.args(arguments);
    command.current_dir(folder);
    command.env_clear();
    command.env("HOME", &world.home);
    command.env("XDG_CONFIG_HOME", world.home.join(".config"));
    command.env("PATH", format!("{}:/usr/bin:/bin", world.bin.display()));
    command.env("LANG", "C.UTF-8");
    for (name, value) in extra_env {
        command.env(name, value);
    }
    return command.output().expect("run folder-variables");
}

fn apply(
    world: &World,
    folder: &PathBuf,
) -> Output {
    let args: Vec<String> = vec![
        String::from("apply"),
        String::from("--shell=bash"),
        format!("--folder={}", folder.display()),
    ];
    return run_program(world, folder, &args, &[]);
}

fn doctor(
    world: &World,
    folder: &PathBuf,
) -> Output {
    return run_program(
        world,
        folder,
        &[String::from("doctor")],
        &[("FOLDER_VARIABLES_HOOK", &std::process::id().to_string())],
    );
}

fn assert_shown(
    text: &str,
    character: char,
    shown: &str,
    what: &str,
) {
    assert!(
        text.contains(shown),
        "{what}: expected visible {shown:?} for {character:?}: {text:?}"
    );
    if character == '\n' {
        assert!(
            !text.contains("BAD\nNAME"),
            "{what}: raw line break stayed: {text:?}"
        );
    } else {
        assert!(
            !text.contains(character),
            "{what}: raw {character:?} stayed: {text:?}"
        );
    }
}

#[test]
fn control_characters_from_either_file_reach_the_terminal_visibly() {
    let cases: [(char, &str); 5] = [
        ('\u{1b}', "\\u{1b}"),
        ('\u{7}', "\\u{7}"),
        ('\n', "\\n"),
        ('\u{9b}', "\\u{9b}"),
        ('\u{202e}', "\\u{202e}"),
    ];
    for (character, shown) in cases {
        let escaped: String = json_escape(character);
        let first_world: World = world(Some(
            r#"{
  "allowed": [
    { "name": ["HCLOUD_LOCATION"], "value": ["[a-z]{3}[0-9]"], "in": ["~/work/.*"] }
  ]
}"#,
        ));
        let project: PathBuf = folder(&first_world, "work/proj");
        write_project(&project, &format!("{{ \"BAD{escaped}NAME\": \"x\" }}"));
        let applied = apply(&first_world, &project);
        let stderr: String = String::from_utf8_lossy(&applied.stderr).into_owned();
        assert_shown(
            &stderr,
            character,
            &format!("BAD{shown}NAME"),
            "apply project",
        );
        let reported = doctor(&first_world, &project);
        let stdout: String = String::from_utf8_lossy(&reported.stdout).into_owned();
        assert_shown(
            &stdout,
            character,
            &format!("BAD{shown}NAME"),
            "doctor project",
        );

        let second_world: World = world(Some(&format!(
            "{{ \"allowed\": [ {{ \"name\": [\"BAD{escaped}NAME[\"], \"value\": [\".*\"], \"in\": [\"~/work/.*\"] }} ] }}"
        )));
        let project_two: PathBuf = folder(&second_world, "work/proj");
        write_project(&project_two, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
        let applied_two = apply(&second_world, &project_two);
        let stderr_two: String = String::from_utf8_lossy(&applied_two.stderr).into_owned();
        assert_shown(
            &stderr_two,
            character,
            &format!("BAD{shown}NAME["),
            "apply allowed",
        );
        let reported_two = doctor(&second_world, &project_two);
        let stdout_two: String = String::from_utf8_lossy(&reported_two.stdout).into_owned();
        assert_shown(
            &stdout_two,
            character,
            &format!("BAD{shown}NAME["),
            "doctor allowed",
        );
    }
}
