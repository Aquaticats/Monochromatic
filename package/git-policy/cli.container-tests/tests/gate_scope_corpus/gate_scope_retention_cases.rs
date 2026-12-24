//! Captured image retention and replaced image cases for the gate scope port.

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::gate_scope_fixture_support::{
    NormalizeContext,
    case_name,
    fixture_cases,
    fixture_environment,
    install_stand_in,
    normalize_value,
    prepare_base,
    read_fixture,
    read_json_lines,
    scratch_dir,
};
use crate::gate_scope_json_support::{
    object,
    text,
};

use git_policy_cli_container_tests::gate_scope_image_retention::{
    ImageName,
    ImageStoreRunner,
    SharedPodmanRunner,
    image_names,
    images_to_remove,
    is_unnamed_image,
};
use git_policy_cli_container_tests::gate_scope_replaced_image::remove_replaced_image_with;
use git_policy_cli_container_tests::gate_scope_run::GateCommandOutcome;
use serde_json::Value;

fn image_names_json(names: &[ImageName]) -> Value {
    return Value::Array(
        names
            .iter()
            .map(|entry| {
                return object(vec![
                    ("id", text(entry.id.as_str())),
                    ("repository", text(entry.repository.as_str())),
                    ("tag", text(entry.tag.as_str())),
                ]);
            })
            .collect(),
    );
}

#[derive(Debug, Clone)]
struct FakePodman {
    after_output: String,
    removal: GateCommandOutcome,
    calls: Vec<Vec<String>>,
}

impl ImageStoreRunner for FakePodman {
    fn run(
        &mut self,
        args: &[String],
    ) -> GateCommandOutcome {
        self.calls.push(args.to_vec());
        if args.first().map(String::as_str) == Some("images") {
            return GateCommandOutcome {
                status: 0,
                stdout: self.after_output.clone(),
                stderr: String::new(),
                timed_out: false,
                problem: None,
            };
        }
        return self.removal.clone();
    }
}

#[test]
fn retention_fixture_cases_match() {
    let fixture: Value = read_fixture("retention.json");
    for case in fixture_cases(&fixture) {
        let name: &str = case_name(case);
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        match case["operation"].as_str().expect("operation is text") {
            "image-names" => {
                let names = image_names(input["output"].as_str().expect("output"));
                let actual = object(vec![("names", image_names_json(names.as_slice()))]);
                assert_eq!(expected, &actual, "{name}");
            }
            "is-unnamed-image" => {
                let names = image_names(input["output"].as_str().expect("output"));
                let unnamed: bool =
                    is_unnamed_image(names.as_slice(), input["id"].as_str().expect("id"));
                assert_eq!(expected["unnamed"], Value::Bool(unnamed), "{name}");
            }
            "images-to-remove" => {
                let before = image_names(input["beforeOutput"].as_str().expect("beforeOutput"));
                let after = image_names(input["afterOutput"].as_str().expect("afterOutput"));
                let ids: Vec<String> = images_to_remove(
                    before.as_slice(),
                    after.as_slice(),
                    input["name"].as_str().expect("name"),
                );
                assert_eq!(
                    expected["ids"],
                    Value::Array(ids.iter().map(|id| return text(id.as_str())).collect()),
                    "{name}"
                );
            }
            "remove-replaced-image" => {
                let before = image_names(input["beforeOutput"].as_str().expect("beforeOutput"));
                let removal = &input["removal"];
                let mut runner = FakePodman {
                    after_output: input["afterOutput"]
                        .as_str()
                        .expect("afterOutput")
                        .to_string(),
                    removal: GateCommandOutcome {
                        status: i32::try_from(removal["status"].as_i64().expect("status"))
                            .expect("status fits i32"),
                        stdout: String::new(),
                        stderr: removal["stderr"].as_str().expect("stderr").to_string(),
                        timed_out: false,
                        problem: None,
                    },
                    calls: Vec::new(),
                };
                let mut printed: Vec<String> = Vec::new();
                let mut print = |line: &str| {
                    printed.push(line.to_string());
                };
                remove_replaced_image_with(
                    &mut runner,
                    before.as_slice(),
                    input["name"].as_str().expect("name"),
                    &mut print,
                );
                let printed_text: String = if printed.is_empty() {
                    String::new()
                } else {
                    format!("{}\n", printed.join("\n"))
                };
                let actual = object(vec![
                    ("printed", text(printed_text.as_str())),
                    (
                        "calls",
                        serde_json::to_value(runner.calls.as_slice()).expect("calls serialize"),
                    ),
                ]);
                let context = NormalizeContext::root(std::path::Path::new("/unused-root"));
                assert_eq!(expected, &normalize_value(&actual, &context), "{name}");
            }
            other => panic!("retention fixture operation {other} is unknown"),
        }
    }
}

#[test]
fn production_podman_runner_reads_the_native_stand_in() {
    let scratch = scratch_dir("retention-native");
    prepare_base(scratch.path());
    let fake_bin: PathBuf = scratch.path().join("fake-bin");
    let _installed: PathBuf = install_stand_in(fake_bin.as_path(), "podman");
    let record_directory: PathBuf = scratch.path().join("record");
    let mut environment: BTreeMap<String, String> =
        fixture_environment(scratch.path(), fake_bin.to_string_lossy().as_ref());
    environment.insert(
        String::from("GATE_SCOPE_PODMAN_DIR"),
        record_directory.to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("GATE_SCOPE_PODMAN_IMAGES"),
        String::from("b2c3d4e5f6a1 localhost/git-policy-native-test:development\n0f0f0f0f0f0f <none>:<none>\n"),
    );
    environment.insert(
        String::from("GATE_SCOPE_PODMAN_RM_STATUS"),
        String::from("0"),
    );
    let mut runner = SharedPodmanRunner {
        program: String::from("podman"),
        deadline_milliseconds: 5_000,
        environment: Some(environment),
    };
    let before = image_names("0f0f0f0f0f0f localhost/git-policy-native-test:development\n");
    let mut printed: Vec<String> = Vec::new();
    let mut print = |line: &str| {
        printed.push(line.to_string());
    };
    remove_replaced_image_with(
        &mut runner,
        before.as_slice(),
        "localhost/git-policy-native-test:development",
        &mut print,
    );
    assert_eq!(
        printed,
        vec![String::from(
            "Removed the gate image this build replaced: 0f0f0f0f0f0f"
        )]
    );
    let calls: Vec<Value> = read_json_lines(record_directory.join("podman.jsonl").as_path());
    assert_eq!(calls.len(), 2);
    assert_eq!(
        calls[1],
        Value::Array(vec![text("image"), text("rm"), text("0f0f0f0f0f0f")])
    );
}

#[test]
fn image_names_json_keeps_the_recorded_shape() {
    let names = image_names("a1b2c3d4e5f6 localhost/x:development\n");
    assert_eq!(
        image_names_json(names.as_slice()),
        Value::Array(vec![object(vec![
            ("id", text("a1b2c3d4e5f6")),
            ("repository", text("localhost/x")),
            ("tag", text("development")),
        ])])
    );
}
