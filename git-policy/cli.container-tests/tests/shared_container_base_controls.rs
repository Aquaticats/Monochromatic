//! What:
//!  Rust integration controls completing the port of `native-test-base.unit.test.ts`.
//! Why:
//!  The TypeScript test retired later must keep every meaningful guard proven in Rust:
//!  image naming rules,
//!  test base tag vectors,
//!  Containerfile lock and toolchain checks,
//!  the marker-lock runtime case,
//!  the source sentinels and the fuzz sidecar source guard.

use monochromatic_empty_home as _;

mod shared_container_base_controls_support;

use crate::shared_container_base_controls_support::containerfile_checks::{
    base_argument_base_problem,
    browserslist_lock_problems,
    missing_installed_tools,
    rust_toolchain_problems,
};
use crate::shared_container_base_controls_support::fixture_files::{
    read_fixture_bytes,
    read_fixture_json,
    read_fixture_text,
    read_other_fixture_json,
    read_other_fixture_text,
    scratch_folder,
    string_list,
};
use crate::shared_container_base_controls_support::marker_lock::{
    RecordedInvocation,
    exit_response,
    make_marker_mirror,
    normalize_text,
    scripted_layers,
};
use crate::shared_container_base_controls_support::sidecar_source_guard::{
    materialize_fixture_case,
    read_sidecar_folders,
    sidecar_source_violations,
};
use crate::shared_container_base_controls_support::source_sentinel::source_sentinel_problems;
use git_policy_cli_container_tests::container_image_base_image::{
    TestBaseTagInput,
    test_base_tag,
};
use git_policy_cli_container_tests::container_image_base_image_constants::{
    GATE_REPOSITORY,
    RUST_TOOLCHAIN_BUILD_ARGUMENT_NAME,
    browserslist_data_lock_path,
    end_to_end_containerfile_path,
    gate_containerfile_path,
    repository_root,
};
use git_policy_cli_container_tests::container_image_base_image_names::{
    base_image_instructions,
    base_image_name_problem,
    containerfile_base_problem,
    holds_a_bare_image_id,
};
use git_policy_cli_container_tests::container_image_sha256::sha256_hex;
use git_policy_cli_container_tests::gate_checks_test_base::{
    ensure_test_base,
    locked_rust_toolchain,
};
use git_policy_cli_container_tests::gate_checks_test_base_image::{
    PulledCachyos,
    TestBase,
};
use git_policy_cli_container_tests::gate_checks_test_base_layers::TestBaseError;
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::ContainerLimits;
use serde_json::Value;
use std::fs;

/// Build a tag input from one fixture record.
fn tag_input_from_json(value: &Value) -> TestBaseTagInput<'_> {
    let repository: &str = value["repository"]
        .as_str()
        .expect("repository is a string");
    let cachyos_image_id: &str = value["cachyosImageId"]
        .as_str()
        .expect("image id is a string");
    let containerfile_text: &str = value["containerfileText"]
        .as_str()
        .expect("containerfile text is a string");
    let build_arguments_text: &str = match value.get("buildArgumentsText") {
        Some(field) => field.as_str().expect("build arguments text is a string"),
        None => "",
    };
    return TestBaseTagInput {
        repository,
        cachyos_image_id,
        containerfile_text,
        build_arguments_text,
    };
}

/// Find one named case in a fixture's case list.
fn named_case<'fixture>(
    cases: &'fixture [Value],
    name: &str,
) -> &'fixture Value {
    return cases
        .iter()
        .find(|entry| return entry["name"].as_str() == Some(name))
        .unwrap_or_else(|| panic!("fixture case {name} exists"));
}

/// Read the text of a containerfileBaseProblem fixture case.
fn containerfile_case_text(case: &Value) -> String {
    let input: &Value = &case["input"];
    return match input.get("text") {
        Some(field) => field.as_str().expect("case text is a string").to_owned(),
        None => {
            let source_path: &str = input["textSource"]
                .as_str()
                .expect("case text source is a string");
            return read_fixture_text(source_path);
        }
    };
}

/// Read the Rust toolchain from the captured container-image lock text.
fn locked_rust_toolchain_from_captured_lock() -> String {
    let lock_text: String =
        read_other_fixture_text("container-image/inputs/chromapm.lock.json.fixture");
    return git_policy_cli_container_tests::container_image_base_image::locked_rust_toolchain_from_text(
        lock_text.as_str(),
    )
    .expect("captured lock names a Rust toolchain");
}

#[test]
fn fixture_index_digests_match_the_committed_files() {
    let index: Value = read_fixture_json("index.json");
    let fixtures: &Vec<Value> = index["fixtures"]
        .as_array()
        .expect("fixture list is present");
    assert!(!fixtures.is_empty());
    for item in fixtures {
        let path_text: &str = item["path"].as_str().expect("fixture path is a string");
        let expected_sha: &str = item["sha256"].as_str().expect("digest is a string");
        let expected_bytes: u64 = item["bytes"].as_u64().expect("size is a number");
        let content: Vec<u8> = read_fixture_bytes(path_text);
        assert_eq!(
            sha256_hex(content.as_slice()),
            expected_sha,
            "digest of {path_text}"
        );
        assert_eq!(content.len() as u64, expected_bytes, "size of {path_text}");
    }
}

#[test]
fn test_base_tag_names_same_inputs_with_and_without_digest_prefix() {
    let fixture: Value = read_other_fixture_json("container-image/base/tag-vectors.json");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("cases are a list");
    let test_case: &Value = named_case(cases, "digest prefix and bare ID name the same tag");
    let expected: &str = test_case["output"]
        .as_str()
        .expect("expected tag is a string");
    let bare_input: TestBaseTagInput<'_> = tag_input_from_json(&test_case["input"]);
    let prefixed_input: TestBaseTagInput<'_> = tag_input_from_json(&test_case["sameOutputAs"]);
    assert_eq!(test_base_tag(&bare_input), expected);
    assert_eq!(test_base_tag(&prefixed_input), expected);
}

#[test]
fn test_base_tag_starts_with_repository_and_first_image_id_digits() {
    let fixture: Value = read_other_fixture_json("container-image/base/tag-vectors.json");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("cases are a list");
    let test_case: &Value = named_case(cases, "digest prefix and bare ID name the same tag");
    let input_value: &Value = &test_case["input"];
    let repository: &str = input_value["repository"]
        .as_str()
        .expect("repository is a string");
    let image_id: &str = input_value["cachyosImageId"]
        .as_str()
        .expect("image id is a string");
    let tag: String = test_base_tag(&tag_input_from_json(input_value));
    let expected_prefix: String = format!("{repository}:{}", &image_id[..12]);
    assert!(
        tag.starts_with(expected_prefix.as_str()),
        "tag {tag} starts with {expected_prefix}"
    );
}

#[test]
fn test_base_tag_changes_when_pulled_cachyos_image_changes() {
    let fixture: Value = read_other_fixture_json("container-image/base/tag-vectors.json");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("cases are a list");
    let test_case: &Value = named_case(cases, "image ID change changes the tag");
    let expected: &str = test_case["output"]
        .as_str()
        .expect("expected tag is a string");
    let changed: String = test_base_tag(&tag_input_from_json(&test_case["input"]));
    let baseline: String = test_base_tag(&tag_input_from_json(&test_case["differentFrom"]));
    assert_eq!(changed, expected);
    assert_ne!(changed, baseline, "a changed image ID changes the tag");
}

#[test]
fn test_base_tag_changes_when_containerfile_text_changes() {
    let fixture: Value = read_other_fixture_json("container-image/base/tag-vectors.json");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("cases are a list");
    let test_case: &Value = named_case(cases, "Containerfile text change changes the tag");
    let expected: &str = test_case["output"]
        .as_str()
        .expect("expected tag is a string");
    let changed: String = test_base_tag(&tag_input_from_json(&test_case["input"]));
    let baseline: String = test_base_tag(&tag_input_from_json(&test_case["differentFrom"]));
    assert_eq!(changed, expected);
    assert_ne!(
        changed, baseline,
        "changed Containerfile text changes the tag"
    );
}

#[test]
fn test_base_tag_without_arguments_matches_containerfile_only_tag() {
    let fixture: Value = read_other_fixture_json("container-image/base/tag-vectors.json");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("cases are a list");
    let test_case: &Value = named_case(
        cases,
        "empty build arguments keep the Containerfile-only tag",
    );
    let expected: &str = test_case["output"]
        .as_str()
        .expect("expected tag is a string");
    let empty_arguments: String = test_base_tag(&tag_input_from_json(&test_case["input"]));
    let no_arguments: String = test_base_tag(&tag_input_from_json(&test_case["equalsOutputOf"]));
    assert_eq!(empty_arguments, expected);
    assert_eq!(no_arguments, expected);
}

#[test]
fn test_base_tag_changes_when_build_arguments_change() {
    let fixture: Value = read_other_fixture_json("container-image/base/tag-vectors.json");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("cases are a list");
    let test_case: &Value = named_case(cases, "build argument change changes the tag");
    let expected: &str = test_case["output"]
        .as_str()
        .expect("expected tag is a string");
    let changed: String = test_base_tag(&tag_input_from_json(&test_case["input"]));
    let baseline: String = test_base_tag(&tag_input_from_json(&test_case["differentFrom"]));
    assert_eq!(changed, expected);
    assert_ne!(changed, baseline, "changed build arguments change the tag");
    let captured: &Value = named_case(cases, "captured gate base inputs produce the captured tag");
    let captured_expected: &str = captured["output"]
        .as_str()
        .expect("captured expected tag is a string");
    let containerfile_text: String = read_fixture_text("inputs/native-test-base.Containerfile");
    let lock_text: String = read_fixture_text("inputs/browserslist-data.lock.json");
    let download_text: String = read_fixture_text("inputs/browserslist-data-download.py");
    let toolchain: String = locked_rust_toolchain_from_captured_lock();
    let build_arguments_text: String = format!(
        "BROWSERSLIST_DATA_LOCK={lock_text}\nBROWSERSLIST_DATA_DOWNLOAD={download_text}\nRUST_TOOLCHAIN={toolchain}"
    );
    let captured_input: &Value = &captured["input"];
    let actual_captured: String = test_base_tag(&TestBaseTagInput {
        repository: captured_input["repository"]
            .as_str()
            .expect("captured repository is a string"),
        cachyos_image_id: captured_input["cachyosImageId"]
            .as_str()
            .expect("captured image id is a string"),
        containerfile_text: containerfile_text.as_str(),
        build_arguments_text: build_arguments_text.as_str(),
    });
    assert_eq!(actual_captured, captured_expected);
    assert_eq!(
        captured_input["repository"].as_str(),
        Some(GATE_REPOSITORY),
        "captured repository is the gate repository"
    );
}

#[test]
fn gate_containerfile_reads_browserslist_lock_through_argument_without_typing_values() {
    let text: String =
        fs::read_to_string(gate_containerfile_path()).expect("gate Containerfile is readable");
    let lock_bytes: Vec<u8> =
        fs::read(browserslist_data_lock_path()).expect("browserslist lock is readable");
    let lock: Value =
        serde_json::from_slice(lock_bytes.as_slice()).expect("browserslist lock is valid JSON");
    assert_eq!(
        browserslist_lock_problems(text.as_str(), &lock),
        Vec::<String>::new()
    );
    let first_name: &str = lock
        .as_object()
        .expect("browserslist lock is an object")
        .keys()
        .find(|name| return *name != "lockVersion" && *name != "firefoxEsr")
        .expect("browserslist lock names a package");
    let broken_text: String = format!("{text}\nRUN echo {first_name}\n");
    let problems: Vec<String> = browserslist_lock_problems(broken_text.as_str(), &lock);
    assert!(
        problems
            .iter()
            .any(|problem| return problem.contains(first_name)),
        "the broken copy is refused for naming {first_name}: {problems:?}"
    );
}

#[test]
fn gate_containerfile_compiles_with_locked_rust_toolchain_from_argument() {
    let text: String =
        fs::read_to_string(gate_containerfile_path()).expect("gate Containerfile is readable");
    assert_eq!(rust_toolchain_problems(text.as_str()), Vec::<String>::new());
    let broken_text: String = text.replace("\"rustup\"", "\"rust\"");
    assert_ne!(broken_text, text, "the control replaced the pacman package");
    let problems: Vec<String> = rust_toolchain_problems(broken_text.as_str());
    assert!(
        problems
            .iter()
            .any(|problem| return problem == "the distribution's `rust` is installed"),
        "the broken copy installs distribution rust: {problems:?}"
    );
}

#[test]
fn rust_toolchain_check_reports_distribution_package_and_untyped_install() {
    let distribution: &str =
        "FROM x\nRUN [\"pacman\", \"--sync\", \"--needed\", \"base-devel\", \"rust\", \"git\"]\n";
    let through_argument: &str = "FROM x\nARG RUST_TOOLCHAIN\nRUN [\"pacman\", \"--sync\", \"--needed\", \"base-devel\", \"rustup\", \"git\"]\nRUN rustup toolchain install \"$RUST_TOOLCHAIN\" --profile minimal --no-self-update\nRUN [\"sh\", \"-c\", \"rustc --version --verbose\"]\n";
    let distribution_problems: Vec<String> = rust_toolchain_problems(distribution);
    assert!(
        distribution_problems
            .iter()
            .any(|problem| return problem == "the distribution's `rust` is installed"),
        "{distribution_problems:?}"
    );
    assert_eq!(
        distribution_problems
            .iter()
            .filter(|problem| return problem.contains("says which toolchain"))
            .count(),
        1
    );
    assert_eq!(
        rust_toolchain_problems(through_argument),
        Vec::<String>::new()
    );
    let broken_argument: String =
        through_argument.replace("RUN [\"sh\", \"-c\", \"rustc --version --verbose\"]\n", "");
    assert_eq!(
        rust_toolchain_problems(broken_argument.as_str()),
        vec![String::from("the build never prints the compiler it got")]
    );
}

#[test]
fn gate_containerfile_installs_tools_the_tests_start() {
    let text: String =
        fs::read_to_string(gate_containerfile_path()).expect("gate Containerfile is readable");
    let tools: [&str; 6] = [
        "git",
        "git-lfs",
        "cargo-nextest",
        "nodejs",
        "pnpm",
        "strace",
    ];
    assert_eq!(
        missing_installed_tools(text.as_str(), &tools),
        Vec::<String>::new()
    );
    let broken_text: String = text.replace("\"strace\"", "\"other\"");
    assert_eq!(
        missing_installed_tools(broken_text.as_str(), &tools),
        vec![String::from("strace")]
    );
}

#[test]
fn gate_base_uses_mirror_marker_lock_version_in_build_arguments() {
    let fixture: Value = read_fixture_json("marker-lock-case.json");
    let marker_version: &str = fixture["markerVersion"]
        .as_str()
        .expect("marker version is a string");
    let marker = make_marker_mirror("marker-lock");
    let selected_toolchain: String = locked_rust_toolchain(&marker.locations)
        .expect("the mirror lock names the marker toolchain");
    assert_eq!(selected_toolchain, marker_version);
    let fixed: &Value = &fixture["fixedValues"];
    let image_id: &str = fixed["imageId"].as_str().expect("image id is a string");
    let cachyos_image: &str = fixed["cachyosImage"]
        .as_str()
        .expect("CachyOS image is a string");
    let cachyos_image_id: &str = fixed["cachyosImageId"]
        .as_str()
        .expect("CachyOS image id is a string");
    let limits = ContainerLimits {
        memory: fixed["defaultLimits"]["memory"]
            .as_str()
            .expect("memory is a string")
            .to_owned(),
        cpus: fixed["defaultLimits"]["cpus"]
            .as_f64()
            .expect("cpus is a number"),
        pids_limit: fixed["defaultLimits"]["pidsLimit"]
            .as_u64()
            .expect("pids limit is a number"),
    };
    let responses = vec![
        exit_response(1, "", "no such image\n"),
        exit_response(0, "pacman\n/usr/local/bin/pacman\n", ""),
        exit_response(0, "", ""),
        exit_response(0, format!("sha256:{image_id}\n").as_str(), ""),
    ];
    let layer = scripted_layers(
        responses,
        marker
            .locations
            .package_directory
            .join("node_modules/.monochromatic"),
    );
    let source = PulledCachyos {
        cachyos_image: cachyos_image.to_owned(),
        cachyos_image_id: cachyos_image_id.to_owned(),
    };
    let mut warnings: Vec<String> = Vec::new();
    let mut warn = |line: &str| {
        warnings.push(line.to_owned());
    };
    let result: Result<TestBase, TestBaseError> =
        ensure_test_base(&limits, Some(&source), &marker.locations, &layer, &mut warn);
    let base: TestBase = match result {
        Ok(value) => value,
        Err(error) => panic!("marker lock ensure_test_base refused: {error}"),
    };
    let expected: &Value = &fixture["outcome"];
    assert_eq!(
        base.id,
        expected["id"].as_str().expect("outcome id is a string")
    );
    assert_eq!(
        base.tag,
        expected["tag"].as_str().expect("outcome tag is a string")
    );
    assert_eq!(
        base.built,
        expected["built"]
            .as_bool()
            .expect("outcome built is a boolean")
    );
    assert_eq!(
        base.cachyos_image,
        expected["cachyosImage"]
            .as_str()
            .expect("outcome image is a string")
    );
    assert_eq!(
        base.cachyos_image_id,
        expected["cachyosImageId"]
            .as_str()
            .expect("outcome image id is a string")
    );
    assert!(
        base.tag
            != fixture["baseline"]["tag"]
                .as_str()
                .expect("baseline tag is a string"),
        "the marker lock produces a different tag from the repository lock"
    );
    assert!(warnings.is_empty(), "no warning expected: {warnings:?}");
    assert!(
        layer.responses_empty(),
        "every scripted response is consumed"
    );
    let expected_invocations: &Vec<Value> = fixture["recordedInvocations"]
        .as_array()
        .expect("recorded invocations are a list");
    let actual_records = layer.records.borrow();
    let context_paths = layer.context_paths.borrow();
    assert_eq!(actual_records.len(), expected_invocations.len());
    let expected_argument: String =
        format!("{RUST_TOOLCHAIN_BUILD_ARGUMENT_NAME}={marker_version}");
    let mut saw_marker_argument: bool = false;
    for (index, expected_invocation) in expected_invocations.iter().enumerate() {
        let actual_invocation: &RecordedInvocation = &actual_records[index];
        assert_eq!(
            actual_invocation.program,
            expected_invocation["program"]
                .as_str()
                .expect("invocation program is a string")
        );
        let actual_args: Vec<String> = actual_invocation
            .args
            .iter()
            .map(|word| {
                return normalize_text(
                    word.as_str(),
                    marker.root.as_str(),
                    context_paths.as_slice(),
                );
            })
            .collect();
        if actual_invocation.program == "podman"
            && actual_args.first().map(String::as_str) == Some("build")
            && actual_args
                .iter()
                .any(|word| return word == &expected_argument)
        {
            saw_marker_argument = true;
        }
        assert_eq!(
            actual_args,
            string_list(&expected_invocation["args"]),
            "invocation {index} args"
        );
        assert_eq!(
            actual_invocation.tmpdir,
            expected_invocation["tmpdir"]
                .as_str()
                .expect("invocation tmpdir is a string"),
            "invocation {index} tmpdir"
        );
    }
    assert!(
        saw_marker_argument,
        "a podman build argument carries {expected_argument}"
    );
}

#[test]
fn native_test_base_source_reads_lock_without_date_literal() {
    let fixture: Value = read_fixture_json("source-sentinels.json");
    let module_path: &str = fixture["module"]
        .as_str()
        .expect("source sentinel module path is text");
    let source: String = fs::read_to_string(repository_root().join(module_path))
        .expect("native-test-base source is readable");
    let required: Vec<String> = string_list(&fixture["requiredSubstrings"]);
    let forbidden: &str = fixture["forbiddenCodeToken"]
        .as_str()
        .expect("forbidden code token is text");
    assert_eq!(
        source_sentinel_problems(source.as_str(), required.as_slice(), forbidden),
        Vec::<String>::new()
    );
    let broken: &str = fixture["brokenControl"]["text"]
        .as_str()
        .expect("broken control text is text");
    let expected_broken: Vec<String> = string_list(&fixture["brokenControl"]["expectedProblems"]);
    assert_eq!(
        source_sentinel_problems(broken, required.as_slice(), forbidden),
        expected_broken
    );
}

#[test]
fn gate_containerfile_takes_base_from_cachyos_image_argument_on_latest_tag() {
    let text: String =
        fs::read_to_string(gate_containerfile_path()).expect("gate Containerfile is readable");
    assert_eq!(base_argument_base_problem(text.as_str()), None);
    let broken_stage: String = text.replace(
        "FROM ${CACHYOS_IMAGE}",
        "FROM docker.io/cachyos/cachyos:latest",
    );
    assert_ne!(base_argument_base_problem(broken_stage.as_str()), None);
    let broken_digest: String = format!("{text}\n# @sha256:abc\n");
    assert_ne!(base_argument_base_problem(broken_digest.as_str()), None);
}

#[test]
fn end_to_end_containerfile_takes_base_from_cachyos_image_argument_on_latest_tag() {
    let text: String = fs::read_to_string(end_to_end_containerfile_path())
        .expect("end-to-end Containerfile is readable");
    assert_eq!(base_argument_base_problem(text.as_str()), None);
    let broken_stage: String = text.replace(
        "FROM ${CACHYOS_IMAGE}",
        "FROM docker.io/cachyos/cachyos:latest",
    );
    assert_ne!(base_argument_base_problem(broken_stage.as_str()), None);
    let broken_digest: String = format!("{text}\n# @sha256:abc\n");
    assert_ne!(base_argument_base_problem(broken_digest.as_str()), None);
}

#[test]
fn base_image_instructions_are_the_arg_and_from_pair() {
    let fixture: Value = read_fixture_json("base-name-validation.json");
    let expected: Vec<String> = string_list(&fixture["baseImageInstructions"]);
    assert_eq!(base_image_instructions(), expected);
}

#[test]
fn holds_a_bare_image_id_finds_copy_and_run_spellings() {
    let fixture: Value = read_fixture_json("base-name-validation.json");
    let cases: &Vec<Value> = fixture["bareImageIdCases"]
        .as_array()
        .expect("bare image id cases are a list");
    let mut saw_copy: bool = false;
    let mut saw_run: bool = false;
    for test_case in cases {
        let op: &str = test_case["op"].as_str().expect("op is a string");
        if op != "holdsABareImageId" {
            continue;
        }
        let input: &str = test_case["input"].as_str().expect("input is a string");
        let expected: bool = test_case["output"].as_bool().expect("output is a boolean");
        assert_eq!(holds_a_bare_image_id(input), expected, "{input}");
        if expected {
            if input.starts_with("COPY ") {
                saw_copy = true;
            }
            if input.starts_with("RUN [") {
                saw_run = true;
            }
        }
    }
    assert!(saw_copy, "fixture has a COPY spelling");
    assert!(saw_run, "fixture has a RUN JSON-array spelling");
}

#[test]
fn holds_a_bare_image_id_refuses_other_lengths_and_touching_words() {
    let fixture: Value = read_fixture_json("base-name-validation.json");
    let cases: &Vec<Value> = fixture["bareImageIdCases"]
        .as_array()
        .expect("bare image id cases are a list");
    let mut saw_short: bool = false;
    let mut saw_long: bool = false;
    let mut saw_prefix: bool = false;
    let mut saw_suffix: bool = false;
    for test_case in cases {
        let op: &str = test_case["op"].as_str().expect("op is a string");
        if op != "holdsABareImageId" {
            continue;
        }
        let input: &str = test_case["input"].as_str().expect("input is a string");
        let expected: bool = test_case["output"].as_bool().expect("output is a boolean");
        assert_eq!(holds_a_bare_image_id(input), expected, "{input}");
        if !expected {
            if input.starts_with('x') {
                saw_prefix = true;
            }
            if input.ends_with('z') {
                saw_suffix = true;
            }
            if input.len() == 63 {
                saw_short = true;
            }
            if input.len() == 65 && input.ends_with('0') {
                saw_long = true;
            }
        }
    }
    assert!(saw_short, "fixture has a one-digit-short run");
    assert!(saw_long, "fixture has a one-digit-long run");
    assert!(saw_prefix, "fixture has a word-prefixed run");
    assert!(saw_suffix, "fixture has a word-suffixed run");
}

#[test]
fn base_image_name_problem_accepts_every_cachyos_reference_on_latest_tag() {
    let fixture: Value = read_fixture_json("base-name-validation.json");
    let cases: &Vec<Value> = fixture["baseImageNameProblem"]
        .as_array()
        .expect("name cases are a list");
    let mut accepted_count: usize = 0;
    for test_case in cases {
        if test_case["outcome"]["accepted"].as_bool() != Some(true) {
            continue;
        }
        accepted_count += 1;
        let input: &str = test_case["input"].as_str().expect("input is a string");
        assert_eq!(base_image_name_problem(input), None, "{input}");
    }
    assert!(
        accepted_count >= 3,
        "every resolver CachyOS reference is accepted"
    );
}

#[test]
fn base_image_name_problem_refuses_bare_image_id_and_says_it_is_an_id() {
    let fixture: Value = read_fixture_json("base-name-validation.json");
    let cases: &Vec<Value> = fixture["baseImageNameProblem"]
        .as_array()
        .expect("name cases are a list");
    let test_case: &Value = cases
        .iter()
        .find(|entry| {
            return entry["outcome"]["message"]
                .as_str()
                .is_some_and(|message| return message.contains("is a bare image ID"));
        })
        .expect("bare image ID case exists");
    let input: &str = test_case["input"].as_str().expect("input is a string");
    let problem: String = base_image_name_problem(input).expect("bare image ID is refused");
    assert!(problem.contains("is a bare image ID"));
    assert_eq!(
        Some(problem.as_str()),
        test_case["outcome"]["message"].as_str()
    );
}

#[test]
fn base_image_name_problem_refuses_other_tag_registry_and_digest() {
    let fixture: Value = read_fixture_json("base-name-validation.json");
    let cases: &Vec<Value> = fixture["baseImageNameProblem"]
        .as_array()
        .expect("name cases are a list");
    let mut rejected_count: usize = 0;
    for test_case in cases {
        if test_case["outcome"]["accepted"].as_bool() != Some(false) {
            continue;
        }
        let message: &str = test_case["outcome"]["message"]
            .as_str()
            .expect("rejected message is a string");
        if message.contains("is a bare image ID") {
            continue;
        }
        rejected_count += 1;
        let input: &str = test_case["input"].as_str().expect("input is a string");
        let problem: String = base_image_name_problem(input).expect("invalid reference is refused");
        assert_eq!(problem, message, "{input}");
    }
    assert!(
        rejected_count >= 3,
        "non-latest, foreign and digest cases are refused"
    );
}

#[test]
fn containerfile_base_problem_accepts_argument_only_containerfile() {
    let fixture: Value = read_fixture_json("base-name-validation.json");
    let cases: &Vec<Value> = fixture["containerfileBaseProblem"]
        .as_array()
        .expect("Containerfile cases are a list");
    let mut accepted_count: usize = 0;
    for test_case in cases {
        if test_case["outcome"]["accepted"].as_bool() != Some(true) {
            continue;
        }
        accepted_count += 1;
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let containerfile: &str = test_case["input"]["containerfile"]
            .as_str()
            .expect("Containerfile name is a string");
        let text: String = containerfile_case_text(test_case);
        assert_eq!(
            containerfile_base_problem(containerfile, text.as_str()),
            None,
            "{name}"
        );
    }
    assert!(
        accepted_count >= 2,
        "captured and synthetic accepted cases are checked"
    );
}

#[test]
fn containerfile_base_problem_refuses_pinned_id_as_stage_base() {
    let fixture: Value = read_fixture_json("base-name-validation.json");
    let cases: &Vec<Value> = fixture["containerfileBaseProblem"]
        .as_array()
        .expect("Containerfile cases are a list");
    let test_case: &Value = named_case(cases, "pinned bare image ID as stage base");
    let containerfile: &str = test_case["input"]["containerfile"]
        .as_str()
        .expect("Containerfile name is a string");
    let text: String = containerfile_case_text(test_case);
    let problem: String = containerfile_base_problem(containerfile, text.as_str())
        .expect("pinned stage base is refused");
    assert!(problem.contains("does not name its base with ARG CACHYOS_IMAGE"));
    assert_eq!(
        problem.as_str(),
        test_case["outcome"]["message"]
            .as_str()
            .expect("outcome message is a string")
    );
}

#[test]
fn containerfile_base_problem_refuses_second_stage_written_out() {
    let fixture: Value = read_fixture_json("base-name-validation.json");
    let cases: &Vec<Value> = fixture["containerfileBaseProblem"]
        .as_array()
        .expect("Containerfile cases are a list");
    let test_case: &Value = named_case(cases, "second stage written out");
    let containerfile: &str = test_case["input"]["containerfile"]
        .as_str()
        .expect("Containerfile name is a string");
    let text: String = containerfile_case_text(test_case);
    let problem: String =
        containerfile_base_problem(containerfile, text.as_str()).expect("second stage is refused");
    assert!(problem.contains("base instructions"));
    assert_eq!(
        problem.as_str(),
        test_case["outcome"]["message"]
            .as_str()
            .expect("outcome message is a string")
    );
}

#[test]
fn containerfile_base_problem_refuses_digest_and_bare_id_elsewhere() {
    let fixture: Value = read_fixture_json("base-name-validation.json");
    let cases: &Vec<Value> = fixture["containerfileBaseProblem"]
        .as_array()
        .expect("Containerfile cases are a list");
    let digest_case: &Value = named_case(cases, "digest in a later instruction");
    let digest_text: String = containerfile_case_text(digest_case);
    assert!(digest_text.contains("RUN [\"echo\""));
    let digest_problem: String = containerfile_base_problem("Containerfile", digest_text.as_str())
        .expect("digest in a RUN instruction is refused");
    assert_eq!(
        digest_problem.as_str(),
        digest_case["outcome"]["message"]
            .as_str()
            .expect("digest outcome message is a string")
    );
    let bare_case: &Value = named_case(cases, "bare image ID in a later instruction");
    let bare_problem: String =
        containerfile_base_problem("Containerfile", containerfile_case_text(bare_case).as_str())
            .expect("bare image ID in a later instruction is refused");
    assert_eq!(
        bare_problem.as_str(),
        bare_case["outcome"]["message"]
            .as_str()
            .expect("bare outcome message is a string")
    );
    let run_case: &Value = named_case(cases, "bare image ID in a RUN JSON-array instruction");
    let run_text: String = containerfile_case_text(run_case);
    assert!(run_text.contains("RUN [\"echo\""));
    let run_problem: String = containerfile_base_problem("Containerfile", run_text.as_str())
        .expect("bare image ID in a RUN instruction is refused");
    assert_eq!(
        run_problem.as_str(),
        run_case["outcome"]["message"]
            .as_str()
            .expect("RUN outcome message is a string")
    );
}

#[test]
fn fuzz_sidecar_scripts_take_base_from_shared_module_and_pin_none() {
    let fixture: Value = read_fixture_json("sidecar-source-guard.json");
    let shared_import: &str = fixture["sharedModuleImport"]
        .as_str()
        .expect("shared module import is text");
    // The Git wrapper's fuzz scripts are Rust now.
    // `run_fuzz_command` refuses a pinned base in every Containerfile it writes.
    let folder_paths: Vec<String> = string_list(&fixture["sidecarFolders"])
        .into_iter()
        .filter(|path| return path != "package/git-policy/cli.fuzz/bin")
        .collect();
    let folders = read_sidecar_folders(repository_root().as_path(), folder_paths.as_slice());
    assert_eq!(folders.len(), 1);
    for folder in &folders {
        assert!(!folder.scripts.is_empty(), "{} holds scripts", folder.path);
    }
    assert_eq!(
        sidecar_source_violations(folders.as_slice(), shared_import),
        Vec::<String>::new()
    );
}

#[test]
fn fuzz_sidecar_source_guard_rejects_planted_pinned_line_and_other_defects() {
    let fixture: Value = read_fixture_json("sidecar-source-guard.json");
    let shared_import: &str = fixture["sharedModuleImport"]
        .as_str()
        .expect("shared module import is text");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("guard cases are a list");
    let planted_line: &str = fixture["plantedSourceLine"]
        .as_str()
        .expect("planted source line is text");
    let mut saw_planted_case: bool = false;
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is text");
        let root = scratch_folder("sidecar-case");
        materialize_fixture_case(root.path(), &test_case["folders"]);
        let folder_paths: Vec<String> = test_case["folders"]
            .as_array()
            .expect("case folders are a list")
            .iter()
            .map(|folder| {
                return folder["path"]
                    .as_str()
                    .expect("case folder path is text")
                    .to_owned();
            })
            .collect();
        let folders = read_sidecar_folders(root.path(), folder_paths.as_slice());
        let actual: Vec<String> = sidecar_source_violations(folders.as_slice(), shared_import);
        let expected: Vec<String> = string_list(&test_case["expectedViolations"]);
        assert_eq!(actual, expected, "{name}");
        let ts_reference_accepted: bool = test_case["tsReference"]["accepted"]
            .as_bool()
            .expect("case records the TypeScript result");
        assert_eq!(
            ts_reference_accepted,
            expected.is_empty(),
            "{name}: TypeScript and Rust agree on acceptance"
        );
        if name == "rejected planted pinned line" {
            saw_planted_case = true;
            assert!(
                test_case["folders"][0]["scripts"][1]["text"]
                    .as_str()
                    .expect("planted script text is text")
                    .contains(planted_line),
                "the planted fixture holds the pinned line"
            );
            assert!(
                actual
                    .iter()
                    .any(|violation| return violation.contains(planted_line)),
                "the walker names the planted line: {actual:?}"
            );
        }
    }
    assert!(saw_planted_case, "the planted pinned-line case ran");
}
