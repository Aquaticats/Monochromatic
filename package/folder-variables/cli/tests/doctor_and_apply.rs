//! What:
//! Runs `folder-variables doctor` and the hidden `apply` as a person or a hook would.
//! Why:
//! Doctor's words,
//! order and exit status,
//! file mistakes with lines,
//! pattern warnings,
//! multiple entries,
//! links and sensitive names are proven at the program boundary.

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

const ALLOWED: &str = r#"{
  "allowed": [
    { "name": ["HCLOUD_LOCATION"], "value": ["[a-z]{3}[0-9]"], "in": ["~/work/.*"] },
    { "name": ["APP_ENV"], "value": ["prod", "abTesting"], "in": ["~/work/live/.*"] },
    { "name": ["APP_ENV"], "value": ["abTesting", "staging"], "in": ["~/work/dev/.*"] }
  ]
}"#;

fn run_doctor(
    world: &World,
    folder: &PathBuf,
    hook_loaded: bool,
    extra_env: &[(&str, &str)],
) -> Output {
    let mut command = Command::new(&world.binary);
    command.arg("doctor");
    command.current_dir(folder);
    command.env_clear();
    command.env("HOME", &world.home);
    command.env("XDG_CONFIG_HOME", world.home.join(".config"));
    command.env("PATH", format!("{}:/usr/bin:/bin", world.bin.display()));
    command.env("LANG", "C.UTF-8");
    if hook_loaded {
        command.env("FOLDER_VARIABLES_HOOK", std::process::id().to_string());
    }
    for (name, value) in extra_env {
        command.env(name, value);
    }
    return command.output().expect("run doctor");
}

fn run_apply(
    world: &World,
    folder: &PathBuf,
    extra_env: &[(&str, &str)],
) -> Output {
    let mut command = Command::new(&world.binary);
    command.arg("apply");
    command.arg("--shell=bash");
    command.arg(format!("--folder={}", folder.display()));
    command.current_dir(folder);
    command.env_clear();
    command.env("HOME", &world.home);
    command.env("XDG_CONFIG_HOME", world.home.join(".config"));
    command.env("PATH", format!("{}:/usr/bin:/bin", world.bin.display()));
    command.env("LANG", "C.UTF-8");
    for (name, value) in extra_env {
        command.env(name, value);
    }
    return command.output().expect("run apply");
}

#[test]
fn doctor_says_the_hook_is_not_loaded_and_ends_one() {
    let world: World = world(Some(ALLOWED));
    let project: PathBuf = folder(&world, "work/proj");
    write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
    let output_1 = run_doctor(&world, &project, false, &[]);
    let text: String = String::from_utf8_lossy(&output_1.stdout).into_owned();
    assert!(
        text.contains("the hook is not loaded in this terminal"),
        "{text}"
    );
    assert_eq!(output_1.status.code(), Some(1), "{text}");
}

#[test]
fn doctor_reports_set_and_not_allowed_without_fault_for_a_value_not_allowed() {
    let world: World = world(Some(ALLOWED));
    common::install_hook_lines(&world);
    let project: PathBuf = folder(&world, "work/proj");
    write_project(
        &project,
        r#"{ "HCLOUD_LOCATION": "nbg1", "NOT_ALLOWED": "x" }"#,
    );
    let output_2 = run_doctor(
        &world,
        &project,
        true,
        &[("SECRET_IN_ENV", "do-not-print-this-value")],
    );
    let text: String = String::from_utf8_lossy(&output_2.stdout).into_owned();
    assert!(
        text.contains("HCLOUD_LOCATION: is set to \"nbg1\" by entry 1"),
        "{text}"
    );
    assert!(text.contains("NOT_ALLOWED: is not set to \"x\""), "{text}");
    assert!(text.contains("entry 1: \"[a-z]{3}[0-9]\""), "{text}");
    assert!(!text.contains("do-not-print-this-value"), "{text}");
    assert_eq!(output_2.status.code(), Some(0), "{text}");
}

#[test]
fn doctor_says_the_usual_slip_of_another_folder_and_which_entry() {
    let world: World = world(Some(ALLOWED));
    common::install_hook_lines(&world);
    let project: PathBuf = folder(&world, "work/dev/proj");
    write_project(&project, r#"{ "APP_ENV": "prod" }"#);
    let output_3 = run_doctor(&world, &project, true, &[]);
    let text: String = String::from_utf8_lossy(&output_3.stdout).into_owned();
    assert!(
        text.contains("entry 2 allows this value only in other folders"),
        "{text}"
    );
    assert!(
        text.contains("entry 3: \"abTesting\", \"staging\""),
        "{text}"
    );
    assert_eq!(output_3.status.code(), Some(0), "{text}");
}

#[test]
fn doctor_names_mistakes_with_the_line_and_pattern_warnings() {
    let world: World = world(Some(
        r#"{
      "allowed": [
        { "name": ["HCLOUD_LOCATION"], "value": "nbg1", "in": ["~/work/.*"] },
        { "name": ["SAFE"], "value": [".*"], "in": ["~/work/.*"] },
        { "name": ["SITE"], "value": ["api.example.com"], "in": ["~/work/.*"] }
      ]
    }"#,
    ));
    let project: PathBuf = folder(&world, "work/proj");
    write_project(&project, r#"{ "SAFE": "anything" }"#);
    let output_4 = run_doctor(&world, &project, true, &[]);
    let text: String = String::from_utf8_lossy(&output_4.stdout).into_owned();
    assert!(
        text.contains("line 3") && text.contains("\"value\" must be a list of regexes"),
        "{text}"
    );
    assert!(text.contains("fits any text"), "{text}");
    assert!(text.contains("write [.] for a dot"), "{text}");
    assert_eq!(output_4.status.code(), Some(1), "{text}");
}

#[test]
fn a_pattern_warning_does_not_stop_the_pair_from_counting() {
    let world: World = world(Some(
        r#"{
      "allowed": [
        { "name": ["SAFE"], "value": [".*"], "in": ["~/work/.*"] }
      ]
    }"#,
    ));
    let project: PathBuf = folder(&world, "work/proj");
    write_project(&project, r#"{ "SAFE": "anything" }"#);
    let output_5 = run_apply(&world, &project, &[]);
    let script: String = String::from_utf8_lossy(&output_5.stdout).into_owned();
    assert!(script.contains("export SAFE='anything'"), "{script}");
    assert_eq!(output_5.status.code(), Some(0));
}

#[test]
fn apply_for_pwsh_quotes_values_and_writes_powershell_assignments() {
    let value: &str = "a 'b' `c` $d\nnext é中";
    let world: World = world(Some(
        r#"{
      "allowed": [
        { "name": ["SAFE"], "value": ["(?s).*"], "in": ["~/work/.*"] }
      ]
    }"#,
    ));
    let project: PathBuf = folder(&world, "work/proj");
    let json: String = format!(
        "{{ \"SAFE\": \"{}\" }}",
        value
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
    );
    write_project(&project, &json);
    let mut command = Command::new(&world.binary);
    command.arg("apply");
    command.arg("--shell=pwsh");
    command.arg(format!("--folder={}", project.display()));
    command.current_dir(&project);
    command.env_clear();
    command.env("HOME", &world.home);
    command.env("XDG_CONFIG_HOME", world.home.join(".config"));
    command.env("PATH", format!("{}:/usr/bin:/bin", world.bin.display()));
    command.env("LANG", "C.UTF-8");
    let output = command.output().expect("run apply for pwsh");
    let script: String = String::from_utf8_lossy(&output.stdout).into_owned();
    let quoted: String = value.replace('\'', "''");
    assert!(
        script.contains(&format!("$env:SAFE = '{quoted}'\n")),
        "{script}"
    );
    assert!(
        script.contains("$env:FOLDER_VARIABLES_RECORD = '"),
        "{script}"
    );
    assert!(!script.contains("export "), "{script}");
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn a_link_inside_an_allowed_folder_does_not_count() {
    let world: World = world(Some(ALLOWED));
    let real: PathBuf = folder(&world, "other/proj");
    write_project(&real, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
    let allowed_parent: PathBuf = folder(&world, "work");
    let link: PathBuf = allowed_parent.join("link");
    std::os::unix::fs::symlink(&real, &link).expect("make link");
    let output_6 = run_doctor(&world, &link, true, &[]);
    let text: String = String::from_utf8_lossy(&output_6.stdout).into_owned();
    assert!(
        text.contains("HCLOUD_LOCATION: is not set to \"nbg1\""),
        "{text}"
    );
    assert!(text.contains("other") && text.contains("proj"), "{text}");
}

#[test]
fn sensitive_names_need_letter_by_letter_and_wildcards_do_not_open_the_door() {
    let names: [&str; 11] = [
        "LD_PRELOAD",
        "NODE_OPTIONS",
        "NODE_PATH",
        "NODE_TLS_REJECT_UNAUTHORIZED",
        "NODE_EXTRA_CA_CERTS",
        "HTTPS_PROXY",
        "NPM_CONFIG_REGISTRY",
        "PIP_INDEX_URL",
        "CARGO_REGISTRIES_CRATES_IO_INDEX",
        "SSL_CERT_FILE",
        "AWS_ENDPOINT_URL",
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
    for (index, name) in names.iter().enumerate() {
        if index > 0 {
            json.push(',');
        }
        json.push_str(&format!("\"{name}\": \"value\""));
    }
    json.push('}');
    write_project(&project, &json);
    let output_7 = run_apply(&world, &project, &[]);
    let script: String = String::from_utf8_lossy(&output_7.stdout).into_owned();
    let errors: String = String::from_utf8_lossy(&output_7.stderr).into_owned();
    for name in names {
        assert!(
            !script.contains(&format!("'{name}'")),
            "wildcard allowed {name}: {script}"
        );
        assert!(
            errors.contains(name),
            "message did not name {name}: {errors}"
        );
    }
}

#[test]
fn a_literal_sensitive_name_counts_and_a_prepend_is_refused_with_a_way_out() {
    let world: World = world(Some(
        r#"{
      "allowed": [
        { "name": ["LD_PRELOAD"], "value": ["/opt/[^/]+[.]so"], "in": ["~/work/.*"] }
      ]
    }"#,
    ));
    let project: PathBuf = folder(&world, "work/proj");
    write_project(&project, r#"{ "LD_PRELOAD": "/opt/x.so" }"#);
    let output_8 = run_apply(&world, &project, &[]);
    let script: String = String::from_utf8_lossy(&output_8.stdout).into_owned();
    assert!(script.contains("export LD_PRELOAD='/opt/x.so'"), "{script}");
    write_project(&project, r#"{ "LD_PRELOAD": { "prepend": "/opt/x.so" } }"#);
    let output_9 = run_apply(&world, &project, &[]);
    let text: String = String::from_utf8_lossy(&output_9.stderr).into_owned();
    assert!(text.contains("no prepend"), "{text}");
    assert!(text.contains("wins over the person's own"), "{text}");
    assert!(
        text.contains("${configDir}") && text.contains("${NAME}"),
        "{text}"
    );
    assert!(
        text.contains("whole value") && text.contains("part that was there before"),
        "{text}"
    );
}

#[test]
fn config_dir_is_the_folder_and_a_misspelling_is_told_the_right_one() {
    let world: World = world(Some(
        r#"{
      "allowed": [
        { "name": ["KUBECONFIG"], "value": [".*/home/.*/kube[.]yaml"], "in": ["~/work/.*"] }
      ]
    }"#,
    ));
    let project: PathBuf = folder(&world, "work/proj");
    write_project(
        &project,
        r#"{ "KUBECONFIG": "${configDir}/kube.yaml", "OTHER": "${PROJECT}" }"#,
    );
    let output_10 = run_doctor(&world, &project, true, &[("configDir", "/wrong")]);
    let text: String = String::from_utf8_lossy(&output_10.stdout).into_owned();
    assert!(
        text.contains("KUBECONFIG: is set to \"${configDir}/kube.yaml\" by entry 1"),
        "{text}"
    );
    assert!(text.contains("${configDir}"), "{text}");
    assert!(text.contains("PROJECT"), "{text}");
}

#[test]
fn the_suggested_line_copied_does_not_allow_a_usual_value() {
    let first: World = world(Some("{\"allowed\": []}"));
    let project: PathBuf = folder(&first, "work/proj");
    write_project(&project, r#"{ "TEST_DATABASE": "app_${USER}" }"#);
    let output_11 = run_doctor(&first, &project, true, &[("USER", "anna")]);
    let text: String = String::from_utf8_lossy(&output_11.stdout).into_owned();
    assert!(text.contains("<what USER may be>"), "{text}");
    assert!(!text.contains("app_.*"), "{text}");
    let line_start: usize = text
        .find("add: {")
        .expect("suggested line in doctor output_11")
        + 5;
    let line_end: usize = text[line_start..]
        .find('\n')
        .map(|at| return line_start + at)
        .unwrap_or(text.len());
    let line: &str = text[line_start..line_end].trim_end_matches('.');
    let allowed: String = format!("{{ \"allowed\": [ {line} ] }}");
    let second: World = world(Some(&allowed));
    let project2: PathBuf = folder(&second, "work/proj");
    write_project(&project2, r#"{ "TEST_DATABASE": "app_anna" }"#);
    let output_12 = run_apply(&second, &project2, &[("USER", "anna")]);
    let script: String = String::from_utf8_lossy(&output_12.stdout).into_owned();
    assert!(
        !script.contains("TEST_DATABASE"),
        "copied line allowed the value: {script}"
    );
}

#[test]
fn a_risky_name_says_what_it_does_in_every_case_where_it_is_not_set() {
    let allowed_files: [&str; 3] = [
        r#"{
      "allowed": [
        { "name": ["HCLOUD_LOCATION"], "value": ["[a-z]{3}[0-9]"], "in": ["~/work/.*"] }
      ]
    }"#,
        r#"{
      "allowed": [
        { "name": ["LD_PRELOAD"], "value": ["/opt/[^/]+[.]so"], "in": ["~/somewhere"] }
      ]
    }"#,
        r#"{
      "allowed": [
        { "name": ["LD_PRELOAD"], "value": ["/other/[^/]+[.]so"], "in": ["~/work/.*"] }
      ]
    }"#,
    ];
    for allowed in allowed_files {
        let world: World = world(Some(allowed));
        let project: PathBuf = folder(&world, "work/proj");
        write_project(&project, r#"{ "LD_PRELOAD": "/opt/x.so" }"#);
        let output_13 = run_apply(&world, &project, &[]);
        let errors: String = String::from_utf8_lossy(&output_13.stderr).into_owned();
        assert!(errors.contains("makes programs run other code"), "{errors}");
        assert!(
            errors.contains("the dynamic linker reads it and runs code it names"),
            "{errors}"
        );
        assert!(errors.contains("LD_PRELOAD"), "{errors}");
        let output_14 = run_doctor(&world, &project, true, &[]);
        let text: String = String::from_utf8_lossy(&output_14.stdout).into_owned();
        assert!(text.contains("makes programs run other code"), "{text}");
        assert!(
            text.contains("the dynamic linker reads it and runs code it names"),
            "{text}"
        );
    }
}
