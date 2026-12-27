//! What:
//! More rules of the allowed file,
//! project file and value forms at the program boundary.
//! Why:
//! Overlapping entries,
//! PATH,
//! missing or broken files,
//! project mistakes,
//! `$${NAME}`,
//! and the append separators must hold in the built program.

mod common;

use std::fs;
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

fn own_pid() -> String {
    return std::process::id().to_string();
}

fn doctor(
    world: &World,
    folder: &PathBuf,
    extra_env: &[(&str, &str)],
) -> Output {
    return run_program(world, folder, &[String::from("doctor")], extra_env);
}

fn apply(
    world: &World,
    folder: &PathBuf,
    extra_env: &[(&str, &str)],
) -> Output {
    let args: Vec<String> = vec![
        String::from("apply"),
        String::from("--shell=bash"),
        format!("--folder={}", folder.display()),
    ];
    return run_program(world, folder, &args, extra_env);
}

#[test]
fn overlapping_entries_add_up_and_agree_where_their_folders_overlap() {
    let world: World = world(Some(
        r#"{
      "allowed": [
        { "name": ["APP_ENV"], "value": ["prod"], "in": ["~/work/.*"] },
        { "name": ["APP_ENV"], "value": ["staging"], "in": ["~/work/shared"] }
      ]
    }"#,
    ));
    let project: PathBuf = folder(&world, "work/shared");
    write_project(&project, r#"{ "APP_ENV": "prod" }"#);
    let first = apply(&world, &project, &[("FOLDER_VARIABLES_HOOK", &own_pid())]);
    assert!(String::from_utf8_lossy(&first.stdout).contains("export APP_ENV='prod'"));
    write_project(&project, r#"{ "APP_ENV": "staging" }"#);
    let second = apply(&world, &project, &[("FOLDER_VARIABLES_HOOK", &own_pid())]);
    assert!(String::from_utf8_lossy(&second.stdout).contains("export APP_ENV='staging'"));
    write_project(&project, r#"{ "APP_ENV": "dev" }"#);
    let third = apply(&world, &project, &[("FOLDER_VARIABLES_HOOK", &own_pid())]);
    assert!(!String::from_utf8_lossy(&third.stdout).contains("APP_ENV"));
    let report = doctor(&world, &project, &[("FOLDER_VARIABLES_HOOK", &own_pid())]);
    let text: String = String::from_utf8_lossy(&report.stdout).into_owned();
    assert!(
        text.contains("entry 1: \"prod\"; entry 2: \"staging\""),
        "{text}"
    );
}

#[test]
fn path_is_refused_and_says_chromapm_adds_folders() {
    let world: World = world(Some(
        r#"{
      "allowed": [
        { "name": ["PATH"], "value": [".*"], "in": ["~/work/.*"] }
      ]
    }"#,
    ));
    let project: PathBuf = folder(&world, "work/proj");
    write_project(&project, r#"{ "PATH": "/opt/bin" }"#);
    let result = apply(&world, &project, &[]);
    let errors: String = String::from_utf8_lossy(&result.stderr).into_owned();
    let script: String = String::from_utf8_lossy(&result.stdout).into_owned();
    assert!(errors.contains("chromapm adds folders"), "{errors}");
    assert!(!script.contains("PATH"), "{script}");
}

#[test]
fn without_allowed_file_nothing_is_set_and_doctor_says_it_cannot_read() {
    let world: World = world(None);
    let project: PathBuf = folder(&world, "work/proj");
    write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
    let result = apply(&world, &project, &[]);
    let script: String = String::from_utf8_lossy(&result.stdout).into_owned();
    assert!(!script.contains("HCLOUD_LOCATION"), "{script}");
    let report = doctor(&world, &project, &[("FOLDER_VARIABLES_HOOK", &own_pid())]);
    let text: String = String::from_utf8_lossy(&report.stdout).into_owned();
    assert!(text.contains("cannot read"), "{text}");
    assert!(text.contains("no such file"), "{text}");
    assert_eq!(report.status.code(), Some(1), "{text}");
}

#[test]
fn a_mistake_in_either_file_stops_every_setting_and_names_the_line() {
    let world_one: World = world(Some(
        r#"{
      "allowed": [
        { "name": ["HCLOUD_LOCATION"], "value": ["[a-z]{3}[0-9]"], "in": ["~/work/.*"] },
        { "name": ["BAD"], "value": "one", "in": ["~/work/.*"] }
      ]
    }"#,
    ));
    let project: PathBuf = folder(&world_one, "work/proj");
    write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
    let result = apply(&world_one, &project, &[]);
    let errors: String = String::from_utf8_lossy(&result.stderr).into_owned();
    let script: String = String::from_utf8_lossy(&result.stdout).into_owned();
    assert!(!script.contains("HCLOUD_LOCATION"), "{script}");
    assert!(errors.contains("line 4"), "{errors}");
    let report = doctor(&world_one, &project, &[("FOLDER_VARIABLES_HOOK", &own_pid())]);
    let text: String = String::from_utf8_lossy(&report.stdout).into_owned();
    assert!(
        text.contains("nothing is set because the allowed file has a mistake"),
        "{text}"
    );
    assert_eq!(report.status.code(), Some(1), "{text}");
    let world_two: World = world(Some(
        r#"{
      "allowed": [
        { "name": ["HCLOUD_LOCATION"], "value": ["[a-z]{3}[0-9]"], "in": ["~/work/.*"] }
      ]
    }"#,
    ));
    let project_two: PathBuf = folder(&world_two, "work/proj");
    write_project(&project_two, "{ \"HCLOUD_LOCATION\": 12 }");
    let result_two = apply(&world_two, &project_two, &[]);
    let errors_two: String = String::from_utf8_lossy(&result_two.stderr).into_owned();
    let script_two: String = String::from_utf8_lossy(&result_two.stdout).into_owned();
    assert!(!script_two.contains("HCLOUD_LOCATION"), "{script_two}");
    assert!(
        errors_two.contains("line 1") && errors_two.contains("text"),
        "{errors_two}"
    );
}

#[test]
fn dollar_dollar_is_plain_text_and_config_dir_ignores_a_variable_of_that_name() {
    let world: World = world(Some(
        r#"{
      "allowed": [
        { "name": ["LITERAL"], "value": ["\\$\\{USER\\}"], "in": ["~/work/.*"] },
        { "name": ["KUBECONFIG"], "value": [".*/kube[.]yaml"], "in": ["~/work/.*"] }
      ]
    }"#,
    ));
    let project: PathBuf = folder(&world, "work/proj");
    write_project(
        &project,
        r#"{ "LITERAL": "$${USER}", "KUBECONFIG": "${configDir}/kube.yaml" }"#,
    );
    let result = apply(
        &world,
        &project,
        &[("USER", "anna"), ("configDir", "/wrong")],
    );
    let script: String = String::from_utf8_lossy(&result.stdout).into_owned();
    let real: String = fs::canonicalize(&project)
        .expect("real project")
        .display()
        .to_string();
    assert!(
        script.contains("export LITERAL='${USER}'"),
        "{script}"
    );
    assert!(
        script.contains(&format!(
            "export KUBECONFIG='{real}/kube.yaml'"
        )),
        "{script}"
    );
    assert!(!script.contains("/wrong"), "{script}");
}

#[test]
fn append_needs_a_separator_of_the_four_signs() {
    let world: World = world(Some(
        r#"{
      "allowed": [
        { "name": ["NODE_OPTIONS"], "value": ["--max-old-space-size=[0-9]+"], "in": ["~/work/.*"] }
      ]
    }"#,
    ));
    let project: PathBuf = folder(&world, "work/proj");
    write_project(
        &project,
        r#"{ "NODE_OPTIONS": { "append": "--max-old-space-size=4096", "separator": "|" } }"#,
    );
    let result = apply(&world, &project, &[]);
    let errors: String = String::from_utf8_lossy(&result.stderr).into_owned();
    assert!(
        errors.contains("separator") && errors.contains("space, colon, comma or semicolon"),
        "{errors}"
    );
    write_project(
        &project,
        r#"{ "NODE_OPTIONS": { "append": "--max-old-space-size=4096" } }"#,
    );
    let result_two = apply(&world, &project, &[]);
    let errors_two: String = String::from_utf8_lossy(&result_two.stderr).into_owned();
    assert!(errors_two.contains("needs a \"separator\""), "{errors_two}");
}

#[test]
fn the_new_families_and_missing_names_need_letter_by_letter() {
    let cases: [(&str, &str); 34] = [
        ("RUSTFLAGS", "linker"),
        ("CARGO_ENCODED_RUSTFLAGS", "rustc"),
        ("RUSTDOCFLAGS", "rustdoc"),
        ("CFLAGS", "plugin"),
        ("CXXFLAGS", "plugin"),
        ("CPPFLAGS", "preprocessor"),
        ("LDFLAGS", "plugin"),
        ("RIPGREP_CONFIG_PATH", "ripgrep"),
        ("FZF_DEFAULT_COMMAND", "fzf"),
        ("FZF_DEFAULT_OPTS", "fzf"),
        ("LESS", "less"),
        ("BROWSER", "browser"),
        ("VIMINIT", "Vim"),
        ("EXINIT", "vi"),
        ("INPUTRC", "readline"),
        ("IFS", "splits"),
        ("CDPATH", "cd"),
        ("HOME", "configuration"),
        ("DOTNET_STARTUP_HOOKS", ".NET"),
        ("PYTHONWARNINGS", "Python"),
        ("npm_config_registry", "registry"),
        ("CMAKE_C_COMPILER_LAUNCHER", "CMake"),
        ("CMAKE_TOOLCHAIN_FILE", "CMake"),
        ("GIT_DIR", "git"),
        ("GIT_WORK_TREE", "git"),
        ("ANTHROPIC_BASE_URL", "requests"),
        ("OPENAI_API_URL", "requests"),
        ("MY_HOST", "host"),
        ("GH_HOST", "GitHub"),
        ("FOLDER_VARIABLES_RECORD", "this program"),
        ("CHROMAPM_FOLDERS_ON_PATH", "chromapm"),
        ("SECRET_SHELL", "secret"),
        ("MY_PAGER", "pager"),
        ("MY_EDITOR", "editor"),
    ];
    let world: World = world(Some(
        r#"{
      "allowed": [
        { "name": [".*"], "value": ["(?s).*"], "in": ["~/work/.*"] }
      ]
    }"#,
    ));
    let project: PathBuf = folder(&world, "work/proj");
    let mut json: String = String::from("{");
    for (index, (name, _what)) in cases.iter().enumerate() {
        if index > 0 {
            json.push(',');
        }
        json.push_str(&format!("\"{name}\": \"value\""));
    }
    json.push('}');
    write_project(&project, &json);
    let result = apply(&world, &project, &[]);
    let script: String = String::from_utf8_lossy(&result.stdout).into_owned();
    let errors: String = String::from_utf8_lossy(&result.stderr).into_owned();
    for (name, what) in cases {
        assert!(
            !script.contains(&format!("export {name}=")),
            "wildcard allowed {name}: {script}"
        );
        let line: &str = errors
            .lines()
            .find(|line| return line.contains(&format!("\"{name}\"")))
            .unwrap_or_else(|| return panic!("no message for {name}: {errors}"));
        assert!(
            line.contains("letter by letter"),
            "{name}: {line}"
        );
        assert!(
            line.contains(what),
            "{name} message does not say {what:?}: {line}"
        );
    }
}
