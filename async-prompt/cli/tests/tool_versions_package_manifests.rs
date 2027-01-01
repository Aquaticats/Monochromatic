#![cfg(unix)]

//! What:
//! Tests every package manifest getter Starship 1.28.0's package module reads,
//! the shared package version cleanup,
//! and the ordered manifest try.
//! Why:
//! The package segment answers from the first manifest that gives a version,
//! so each ecosystem's parser,
//! fallback and malformed input needs its own fixture folder.

use monochromatic_empty_home as _;

mod c_gradle_terraform_package_fixtures;

use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::children_the_caller_can_end::ChildCancellation;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::cleaning_a_package_version::clean_a_package_version;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::cleaning_a_package_version::starship_package_version;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_cargo_toml_version::read_the_cargo_toml_version;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_deno_or_jsr_version::read_the_deno_or_jsr_version;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_gradle_manifest_version::read_the_gradle_manifest_version;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_maven_pom_version::read_the_maven_pom_version;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_nimble_version::read_the_nimble_version;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_package_json_version::read_the_package_json_version;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_package_version::read_the_package_version;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_pyproject_toml_version::read_the_pyproject_toml_version;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_setup_cfg_version::read_the_setup_cfg_version;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_small_text_manifest_versions::read_the_julia_project_version;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_small_text_manifest_versions::read_the_meson_build_version;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_small_text_manifest_versions::read_the_mix_version;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_small_text_manifest_versions::read_the_rlang_version;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_small_text_manifest_versions::read_the_sbt_version;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_small_text_manifest_versions::read_the_vmod_version;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_small_text_manifest_versions::read_the_zig_version;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_yaml_manifest_versions::YAML_MANIFEST_FILE_NAMES;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_yaml_manifest_versions::read_yaml_manifest_version;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_versions_from_json_manifests::read_the_composer_version;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_versions_from_json_manifests::read_the_vpkg_version;

use crate::c_gradle_terraform_package_fixtures::ScratchFolder;
use crate::c_gradle_terraform_package_fixtures::fresh_cancellation;
use crate::c_gradle_terraform_package_fixtures::write_file;

/// The shared cleaner removes every double quote,
/// trims whitespace and strips a leading `v`.
#[test]
fn package_version_cleanup_and_formatter_handle_each_shape() {
    assert_eq!(clean_a_package_version("\"v1.2.3\""), "1.2.3");
    assert_eq!(clean_a_package_version(" 1.2.3 "), "1.2.3");
    assert_eq!(starship_package_version("v1.2.3"), "v1.2.3");
    assert_eq!(starship_package_version("\" 1.2.3 \""), "v1.2.3");
}

/// The Cargo getter covers a plain version,
/// both workspace forms and each failure shape.
#[test]
fn cargo_toml_version_shapes() {
    let scratch = ScratchFolder::new();

    let plain: PathBuf = scratch.dir("cargo-plain");
    write_file(
        &plain.join("Cargo.toml"),
        "[package]\nname = \"demo\"\nversion = \"1.2.3\"\n",
    );
    assert_eq!(
        read_the_cargo_toml_version(&plain).as_deref(),
        Some("v1.2.3")
    );

    let current_workspace: PathBuf = scratch.dir("cargo-current-workspace");
    write_file(
        &current_workspace.join("Cargo.toml"),
        "[package]\nname = \"demo\"\nversion.workspace = true\n[workspace.package]\nversion = \"2.0.0\"\n",
    );
    assert_eq!(
        read_the_cargo_toml_version(&current_workspace).as_deref(),
        Some("v2.0.0")
    );

    let cargo_ancestor: PathBuf = scratch.dir("cargo-ancestor");
    write_file(
        &cargo_ancestor.join("Cargo.toml"),
        "[workspace.package]\nversion = \"3.0.0\"\n",
    );
    let member: PathBuf = scratch.dir("cargo-ancestor/member");
    write_file(
        &member.join("Cargo.toml"),
        "[package]\nname = \"member\"\nversion = { workspace = true }\n",
    );
    assert_eq!(
        read_the_cargo_toml_version(&member).as_deref(),
        Some("v3.0.0")
    );

    let workspace_only: PathBuf = scratch.dir("cargo-workspace-only");
    write_file(
        &workspace_only.join("Cargo.toml"),
        "[workspace.package]\nversion = \"4.0.0\"\n",
    );
    assert_eq!(
        read_the_cargo_toml_version(&workspace_only).as_deref(),
        Some("v4.0.0")
    );

    let workspace_false: PathBuf = scratch.dir("cargo-ancestor/workspace-false");
    write_file(
        &workspace_false.join("Cargo.toml"),
        "[package]\nname = \"member\"\nversion.workspace = false\n",
    );
    assert_eq!(read_the_cargo_toml_version(&workspace_false), None);

    let malformed: PathBuf = scratch.dir("cargo-malformed");
    write_file(&malformed.join("Cargo.toml"), "[package\nversion = ");
    assert_eq!(read_the_cargo_toml_version(&malformed), None);

    let malformed_ancestor: PathBuf = scratch.dir("cargo-malformed-ancestor");
    write_file(&malformed_ancestor.join("Cargo.toml"), "[workspace\n");
    let member_under_bad: PathBuf = scratch.dir("cargo-malformed-ancestor/member");
    write_file(
        &member_under_bad.join("Cargo.toml"),
        "[package]\nname = \"member\"\nversion.workspace = true\n",
    );
    assert_eq!(read_the_cargo_toml_version(&member_under_bad), None);

    let no_workspace: PathBuf = scratch.dir("cargo-no-workspace");
    write_file(
        &no_workspace.join("Cargo.toml"),
        "[package]\nname = \"demo\"\nversion.workspace = true\n",
    );
    assert_eq!(read_the_cargo_toml_version(&no_workspace), None);

    assert_eq!(
        read_the_cargo_toml_version(&no_workspace.join("missing")),
        None
    );
}

/// The Nimble getter runs `nimble dump --json` only when a `.nimble` file is present.
#[test]
fn nimble_version_runs_only_with_nimble_extension() {
    let scratch = ScratchFolder::new();
    let machine = scratch.machine_with_bin();
    let (cancellation, timeout): (ChildCancellation, Duration) = fresh_cancellation(2000);

    let with_nimble: PathBuf = scratch.dir("nimble-present");
    write_file(&with_nimble.join("demo.nimble"), "version = \"1.2.3\"");
    let args_marker: PathBuf = scratch.path().join("nimble-args");
    scratch.write_stand_in(
        "nimble",
        &format!(
            "echo \"$@\" > '{}'\nprintf '%s\\n' '{{\"version\":\"1.2.3\"}}'\n",
            args_marker.display()
        ),
    );
    assert_eq!(
        read_the_nimble_version(&with_nimble, &machine, timeout, &cancellation).as_deref(),
        Some("v1.2.3")
    );
    assert_eq!(
        fs::read_to_string(&args_marker).expect("nimble args marker"),
        "dump --json\n"
    );

    let without_nimble: PathBuf = scratch.dir("nimble-absent");
    write_file(&without_nimble.join("version.txt"), "x");
    fs::remove_file(&args_marker).expect("clear nimble args marker");
    assert_eq!(
        read_the_nimble_version(&without_nimble, &machine, timeout, &cancellation),
        None
    );
    assert!(!args_marker.exists());

    scratch.write_stand_in("nimble", "printf '%s\\n' 'not json'\n");
    assert_eq!(
        read_the_nimble_version(&with_nimble, &machine, timeout, &cancellation),
        None
    );

    scratch.write_stand_in("nimble", "printf '%s\\n' '{\"version\":42}'\n");
    assert_eq!(
        read_the_nimble_version(&with_nimble, &machine, timeout, &cancellation),
        None
    );

    scratch.write_stand_in("nimble", "printf '%s\\n' '{\"other\":\"x\"}'\n");
    assert_eq!(
        read_the_nimble_version(&with_nimble, &machine, timeout, &cancellation),
        None
    );

    scratch.write_stand_in("nimble", "echo failed >&2\nexit 1\n");
    assert_eq!(
        read_the_nimble_version(&with_nimble, &machine, timeout, &cancellation),
        None
    );

    assert_eq!(
        read_the_nimble_version(
            &with_nimble.join("missing"),
            &machine,
            timeout,
            &cancellation
        ),
        None
    );
}

/// `package.json` covers ordinary versions,
/// private packages,
/// the null text and both semantic placeholders.
#[test]
fn package_json_version_rules() {
    let scratch = ScratchFolder::new();

    let ordinary: PathBuf = scratch.dir("node-ordinary");
    write_file(&ordinary.join("package.json"), "{\"version\":\"0.0.12\"}");
    assert_eq!(
        read_the_package_json_version(&ordinary, false).as_deref(),
        Some("v0.0.12")
    );

    let leading_v: PathBuf = scratch.dir("node-leading-v");
    write_file(
        &leading_v.join("package.json"),
        "{\"version\":\" v1.2.3 \"}",
    );
    assert_eq!(
        read_the_package_json_version(&leading_v, false).as_deref(),
        Some("v1.2.3")
    );

    let private: PathBuf = scratch.dir("node-private");
    write_file(
        &private.join("package.json"),
        "{\"private\":true,\"version\":\"1.0.0\"}",
    );
    assert_eq!(read_the_package_json_version(&private, false), None);
    assert_eq!(
        read_the_package_json_version(&private, true).as_deref(),
        Some("v1.0.0")
    );

    let null_text: PathBuf = scratch.dir("node-null");
    write_file(&null_text.join("package.json"), "{\"version\":\"null\"}");
    assert_eq!(read_the_package_json_version(&null_text, false), None);

    let non_string: PathBuf = scratch.dir("node-non-string");
    write_file(&non_string.join("package.json"), "{\"version\":42}");
    assert_eq!(read_the_package_json_version(&non_string, false), None);

    let development: PathBuf = scratch.dir("node-development");
    write_file(
        &development.join("package.json"),
        "{\"version\":\"0.0.0-development\"}",
    );
    assert_eq!(
        read_the_package_json_version(&development, false).as_deref(),
        Some("semantic")
    );

    let semantic: PathBuf = scratch.dir("node-semantic");
    write_file(
        &semantic.join("package.json"),
        "{\"version\":\"v0.0.0-semantic-release\"}",
    );
    assert_eq!(
        read_the_package_json_version(&semantic, false).as_deref(),
        Some("semantic")
    );

    let malformed: PathBuf = scratch.dir("node-malformed");
    write_file(&malformed.join("package.json"), "{not json");
    assert_eq!(read_the_package_json_version(&malformed, false), None);

    let missing: PathBuf = scratch.dir("node-missing");
    assert_eq!(read_the_package_json_version(&missing, false), None);
}

/// The Deno and JSR getter tries four names in order and parses `.jsonc` names with the JSONC parser.
#[test]
fn deno_and_jsr_manifests_try_each_name_in_order() {
    let scratch = ScratchFolder::new();

    let deno_json: PathBuf = scratch.dir("deno-json");
    write_file(&deno_json.join("deno.json"), "{\"version\":\"1.0.0\"}");
    write_file(&deno_json.join("deno.jsonc"), "{\"version\":\"9.9.9\"}");
    assert_eq!(
        read_the_deno_or_jsr_version(&deno_json).as_deref(),
        Some("v1.0.0")
    );

    let strict_comments: PathBuf = scratch.dir("deno-strict-comments");
    write_file(
        &strict_comments.join("deno.json"),
        "{// comment\n\"version\":\"1.0.0\"}",
    );
    assert_eq!(read_the_deno_or_jsr_version(&strict_comments), None);

    let jsonc: PathBuf = scratch.dir("deno-jsonc");
    write_file(
        &jsonc.join("deno.jsonc"),
        "{// comment\n\"version\":\"1.1.0\",}",
    );
    assert_eq!(
        read_the_deno_or_jsr_version(&jsonc).as_deref(),
        Some("v1.1.0")
    );

    let jsr_json: PathBuf = scratch.dir("jsr-json");
    write_file(&jsr_json.join("jsr.json"), "{\"version\":\"2.0.0\"}");
    assert_eq!(
        read_the_deno_or_jsr_version(&jsr_json).as_deref(),
        Some("v2.0.0")
    );

    let jsr_jsonc: PathBuf = scratch.dir("jsr-jsonc");
    write_file(
        &jsr_jsonc.join("jsr.jsonc"),
        "{/* block */ \"version\": \"3.0.0\"}",
    );
    assert_eq!(
        read_the_deno_or_jsr_version(&jsr_jsonc).as_deref(),
        Some("v3.0.0")
    );

    let first_bad: PathBuf = scratch.dir("deno-first-bad");
    write_file(&first_bad.join("deno.json"), "{broken");
    write_file(&first_bad.join("deno.jsonc"), "{\"version\":\"1.0.0\"}");
    assert_eq!(read_the_deno_or_jsr_version(&first_bad), None);

    let bad_jsonc: PathBuf = scratch.dir("jsr-bad-jsonc");
    write_file(&bad_jsonc.join("jsr.jsonc"), "{broken");
    assert_eq!(read_the_deno_or_jsr_version(&bad_jsonc), None);

    let missing_version: PathBuf = scratch.dir("deno-no-version");
    write_file(&missing_version.join("deno.json"), "{\"name\":\"demo\"}");
    assert_eq!(read_the_deno_or_jsr_version(&missing_version), None);

    let none: PathBuf = scratch.dir("deno-none");
    assert_eq!(read_the_deno_or_jsr_version(&none), None);
}

/// `pyproject.toml` covers static PEP 621,
/// hatchling dynamic paths,
/// Poetry and malformed input.
#[test]
fn pyproject_toml_version_sources() {
    let scratch = ScratchFolder::new();

    let static_version: PathBuf = scratch.dir("pyproject-static");
    write_file(
        &static_version.join("pyproject.toml"),
        "[project]\nname = \"demo\"\nversion = \"1.2.3\"\n",
    );
    assert_eq!(
        read_the_pyproject_toml_version(&static_version).as_deref(),
        Some("v1.2.3")
    );

    let dynamic_dunder: PathBuf = scratch.dir("pyproject-dynamic-dunder");
    write_file(
        &dynamic_dunder.join("pyproject.toml"),
        "[project]\nname = \"demo\"\ndynamic = [\"version\"]\n[tool.hatch.version]\npath = \"src/pkg/_version.py\"\n",
    );
    write_file(
        &dynamic_dunder.join("src/pkg/_version.py"),
        "# comment\n__version__ = \"2.0.0\"\n",
    );
    assert_eq!(
        read_the_pyproject_toml_version(&dynamic_dunder).as_deref(),
        Some("v2.0.0")
    );

    let dynamic_upper: PathBuf = scratch.dir("pyproject-dynamic-upper");
    write_file(
        &dynamic_upper.join("pyproject.toml"),
        "[project]\nname = \"demo\"\ndynamic = [\"version\"]\n[tool.hatch.version]\npath = \"version.py\"\n",
    );
    write_file(&dynamic_upper.join("version.py"), "VERSION = '3.0.0'\n");
    assert_eq!(
        read_the_pyproject_toml_version(&dynamic_upper).as_deref(),
        Some("v3.0.0")
    );

    let dynamic_invalid: PathBuf = scratch.dir("pyproject-dynamic-invalid");
    write_file(
        &dynamic_invalid.join("pyproject.toml"),
        "[project]\nname = \"demo\"\ndynamic = [\"version\"]\n[tool.hatch.version]\npath = \"version.py\"\n",
    );
    write_file(
        &dynamic_invalid.join("version.py"),
        "__version__ = \"not a version\"\n",
    );
    assert_eq!(read_the_pyproject_toml_version(&dynamic_invalid), None);

    let poetry_fallback: PathBuf = scratch.dir("pyproject-poetry-fallback");
    write_file(
        &poetry_fallback.join("pyproject.toml"),
        "[project]\nname = \"demo\"\ndynamic = [\"version\"]\n[tool.poetry]\nversion = \"4.0.0\"\n",
    );
    assert_eq!(
        read_the_pyproject_toml_version(&poetry_fallback).as_deref(),
        Some("v4.0.0")
    );

    let dynamic_other: PathBuf = scratch.dir("pyproject-dynamic-other");
    write_file(
        &dynamic_other.join("pyproject.toml"),
        "[project]\nname = \"demo\"\ndynamic = [\"readme\"]\n[tool.poetry]\nversion = \"4.1.0\"\n",
    );
    assert_eq!(
        read_the_pyproject_toml_version(&dynamic_other).as_deref(),
        Some("v4.1.0")
    );

    let poetry_only: PathBuf = scratch.dir("pyproject-poetry");
    write_file(
        &poetry_only.join("pyproject.toml"),
        "[tool.poetry]\nname = \"demo\"\nversion = \"5.0.0\"\n",
    );
    assert_eq!(
        read_the_pyproject_toml_version(&poetry_only).as_deref(),
        Some("v5.0.0")
    );

    let malformed: PathBuf = scratch.dir("pyproject-malformed");
    write_file(&malformed.join("pyproject.toml"), "[project\nversion = ");
    assert_eq!(read_the_pyproject_toml_version(&malformed), None);

    let missing_file: PathBuf = scratch.dir("pyproject-missing");
    assert_eq!(read_the_pyproject_toml_version(&missing_file), None);
}

/// `setup.cfg` reads `[metadata] version` and ignores the two dynamic-version markers.
#[test]
fn setup_cfg_version_shapes() {
    let scratch = ScratchFolder::new();

    let normal: PathBuf = scratch.dir("setup-normal");
    write_file(
        &normal.join("setup.cfg"),
        "[metadata]\nname = demo\nversion = 1.2.3\n",
    );
    assert_eq!(
        read_the_setup_cfg_version(&normal).as_deref(),
        Some("v1.2.3")
    );

    let attr: PathBuf = scratch.dir("setup-attr");
    write_file(
        &attr.join("setup.cfg"),
        "[metadata]\nversion = attr: demo.__version__\n",
    );
    assert_eq!(read_the_setup_cfg_version(&attr), None);

    let file_value: PathBuf = scratch.dir("setup-file");
    write_file(
        &file_value.join("setup.cfg"),
        "[metadata]\nversion = file: VERSION\n",
    );
    assert_eq!(read_the_setup_cfg_version(&file_value), None);

    let missing_key: PathBuf = scratch.dir("setup-missing-key");
    write_file(&missing_key.join("setup.cfg"), "[metadata]\nname = demo\n");
    assert_eq!(read_the_setup_cfg_version(&missing_key), None);

    let missing_section: PathBuf = scratch.dir("setup-missing-section");
    write_file(
        &missing_section.join("setup.cfg"),
        "[other]\nversion = 1.2.3\n",
    );
    assert_eq!(read_the_setup_cfg_version(&missing_section), None);

    let malformed: PathBuf = scratch.dir("setup-malformed");
    write_file(&malformed.join("setup.cfg"), "[metadata\nversion = ");
    assert_eq!(read_the_setup_cfg_version(&malformed), None);

    assert_eq!(
        read_the_setup_cfg_version(&missing_section.join("absent")),
        None
    );
}

/// `composer.json` and `vpkg.json` read their string `version` field.
#[test]
fn composer_and_vpkg_versions() {
    let scratch = ScratchFolder::new();

    let composer: PathBuf = scratch.dir("composer");
    write_file(&composer.join("composer.json"), "{\"version\":\"1.2.3\"}");
    assert_eq!(
        read_the_composer_version(&composer).as_deref(),
        Some("v1.2.3")
    );

    let composer_bad: PathBuf = scratch.dir("composer-bad");
    write_file(&composer_bad.join("composer.json"), "{broken");
    assert_eq!(read_the_composer_version(&composer_bad), None);

    let composer_non_string: PathBuf = scratch.dir("composer-non-string");
    write_file(
        &composer_non_string.join("composer.json"),
        "{\"version\":1}",
    );
    assert_eq!(read_the_composer_version(&composer_non_string), None);

    let vpkg: PathBuf = scratch.dir("vpkg");
    write_file(&vpkg.join("vpkg.json"), "{\"version\":\"2.3.4\"}");
    assert_eq!(read_the_vpkg_version(&vpkg).as_deref(), Some("v2.3.4"));

    let vpkg_bad: PathBuf = scratch.dir("vpkg-bad");
    write_file(&vpkg_bad.join("vpkg.json"), "not json");
    assert_eq!(read_the_vpkg_version(&vpkg_bad), None);

    let missing: PathBuf = scratch.dir("json-missing");
    assert_eq!(read_the_composer_version(&missing), None);
    assert_eq!(read_the_vpkg_version(&missing), None);
}

/// Gradle manifests prefer `gradle.properties`,
/// then `build.gradle`,
/// then `build.gradle.kts`.
#[test]
fn gradle_manifest_versions_follow_starship_order() {
    let scratch = ScratchFolder::new();

    let properties: PathBuf = scratch.dir("gradle-properties");
    write_file(
        &properties.join("gradle.properties"),
        "org.gradle.jvmargs=-Xmx1g\n version = 1.2.3\n",
    );
    write_file(&properties.join("build.gradle"), "version = '9.9.9'\n");
    assert_eq!(
        read_the_gradle_manifest_version(&properties).as_deref(),
        Some("v1.2.3")
    );

    let groovy_assignment: PathBuf = scratch.dir("gradle-groovy");
    write_file(
        &groovy_assignment.join("build.gradle"),
        "group = 'demo'\nversion = '2.0.0'\n",
    );
    assert_eq!(
        read_the_gradle_manifest_version(&groovy_assignment).as_deref(),
        Some("v2.0.0")
    );

    let groovy_call: PathBuf = scratch.dir("gradle-groovy-call");
    write_file(&groovy_call.join("build.gradle"), "version \"3.0.0\"\n");
    assert_eq!(
        read_the_gradle_manifest_version(&groovy_call).as_deref(),
        Some("v3.0.0")
    );

    let kotlin: PathBuf = scratch.dir("gradle-kotlin");
    write_file(&kotlin.join("build.gradle.kts"), "version = \"4.0.0\"\n");
    assert_eq!(
        read_the_gradle_manifest_version(&kotlin).as_deref(),
        Some("v4.0.0")
    );

    let unparsed_groovy: PathBuf = scratch.dir("gradle-unparsed-groovy");
    write_file(&unparsed_groovy.join("build.gradle"), "group = 'demo'\n");
    write_file(
        &unparsed_groovy.join("build.gradle.kts"),
        "version = \"5.0.0\"\n",
    );
    assert_eq!(read_the_gradle_manifest_version(&unparsed_groovy), None);

    let malformed_properties: PathBuf = scratch.dir("gradle-malformed-properties");
    write_file(
        &malformed_properties.join("gradle.properties"),
        "other = 1\n",
    );
    write_file(
        &malformed_properties.join("build.gradle"),
        "version = '6.0.0'\n",
    );
    assert_eq!(
        read_the_gradle_manifest_version(&malformed_properties).as_deref(),
        Some("v6.0.0")
    );

    let none: PathBuf = scratch.dir("gradle-none");
    assert_eq!(read_the_gradle_manifest_version(&none), None);
}

/// `Project.toml` and `mix.exs` read their top-level or assignment version.
#[test]
fn julia_and_elixir_manifest_versions() {
    let scratch = ScratchFolder::new();

    let project: PathBuf = scratch.dir("julia");
    write_file(
        &project.join("Project.toml"),
        "name = \"Demo\"\nversion = \"1.2.3\"\n",
    );
    assert_eq!(
        read_the_julia_project_version(&project).as_deref(),
        Some("v1.2.3")
    );

    let project_bad: PathBuf = scratch.dir("julia-bad");
    write_file(&project_bad.join("Project.toml"), "version = [");
    assert_eq!(read_the_julia_project_version(&project_bad), None);

    let project_non_string: PathBuf = scratch.dir("julia-number");
    write_file(&project_non_string.join("Project.toml"), "version = 12\n");
    assert_eq!(read_the_julia_project_version(&project_non_string), None);

    let mix: PathBuf = scratch.dir("elixir");
    write_file(
        &mix.join("mix.exs"),
        "def project do\n  [version: \"2.0.0\", name: \"demo\"]\nend\n",
    );
    assert_eq!(read_the_mix_version(&mix).as_deref(), Some("v2.0.0"));

    let mix_none: PathBuf = scratch.dir("elixir-none");
    write_file(&mix_none.join("mix.exs"), "def project do\nend\n");
    assert_eq!(read_the_mix_version(&mix_none), None);

    let missing: PathBuf = scratch.dir("julia-elixir-missing");
    assert_eq!(read_the_julia_project_version(&missing), None);
    assert_eq!(read_the_mix_version(&missing), None);
}

/// All five YAML manifests read the first document's string `version`.
#[test]
fn yaml_manifest_versions_share_the_first_document_rule() {
    let scratch = ScratchFolder::new();
    for (index, file_name) in YAML_MANIFEST_FILE_NAMES.iter().enumerate() {
        let folder: PathBuf = scratch.dir(&format!("yaml-{index}"));
        write_file(&folder.join(file_name), "name: demo\nversion: \"1.2.3\"\n");
        assert_eq!(
            read_yaml_manifest_version(&folder, file_name).as_deref(),
            Some("v1.2.3"),
            "{file_name}"
        );
    }

    let malformed: PathBuf = scratch.dir("yaml-malformed");
    write_file(&malformed.join("Chart.yaml"), "version: [unclosed\n");
    assert_eq!(read_yaml_manifest_version(&malformed, "Chart.yaml"), None);

    let empty: PathBuf = scratch.dir("yaml-empty");
    write_file(&empty.join("Chart.yaml"), "");
    assert_eq!(read_yaml_manifest_version(&empty, "Chart.yaml"), None);

    let numeric: PathBuf = scratch.dir("yaml-numeric");
    write_file(&numeric.join("Chart.yaml"), "version: 12\n");
    assert_eq!(read_yaml_manifest_version(&numeric, "Chart.yaml"), None);

    let missing: PathBuf = scratch.dir("yaml-missing");
    assert_eq!(read_yaml_manifest_version(&missing, "Chart.yaml"), None);
}

/// The Maven reader takes only a root-level version text and refuses property references.
#[test]
fn maven_pom_version_shapes() {
    let scratch = ScratchFolder::new();

    let root_version: PathBuf = scratch.dir("maven-root");
    write_file(
        &root_version.join("pom.xml"),
        "<project>\n  <version> 1.2.3 </version>\n</project>\n",
    );
    assert_eq!(
        read_the_maven_pom_version(&root_version).as_deref(),
        Some("v1.2.3")
    );

    let nested_only: PathBuf = scratch.dir("maven-nested");
    write_file(
        &nested_only.join("pom.xml"),
        "<project><dependencies><dependency><version>9.9.9</version></dependency></dependencies></project>",
    );
    assert_eq!(read_the_maven_pom_version(&nested_only), None);

    let property_reference: PathBuf = scratch.dir("maven-property");
    write_file(
        &property_reference.join("pom.xml"),
        "<project><version>${revision}</version></project>",
    );
    assert_eq!(read_the_maven_pom_version(&property_reference), None);

    let malformed: PathBuf = scratch.dir("maven-malformed");
    write_file(
        &malformed.join("pom.xml"),
        "<project><version><<<</version></project>",
    );
    assert_eq!(read_the_maven_pom_version(&malformed), None);

    let empty: PathBuf = scratch.dir("maven-empty");
    write_file(&empty.join("pom.xml"), "");
    assert_eq!(read_the_maven_pom_version(&empty), None);

    let missing: PathBuf = scratch.dir("maven-missing");
    assert_eq!(read_the_maven_pom_version(&missing), None);
}

/// `meson.build` removes whitespace before applying its single-quoted project pattern.
#[test]
fn meson_build_version_shapes() {
    let scratch = ScratchFolder::new();

    let spaced: PathBuf = scratch.dir("meson-spaced");
    write_file(
        &spaced.join("meson.build"),
        "project('demo',\n  version : '1.2.3',\n  license: 'MIT')\n",
    );
    assert_eq!(
        read_the_meson_build_version(&spaced).as_deref(),
        Some("v1.2.3")
    );

    let double_quotes: PathBuf = scratch.dir("meson-double");
    write_file(
        &double_quotes.join("meson.build"),
        "project('demo', version: \"1.2.3\")\n",
    );
    assert_eq!(read_the_meson_build_version(&double_quotes), None);

    let none: PathBuf = scratch.dir("meson-none");
    write_file(&none.join("meson.build"), "project('demo')\n");
    assert_eq!(read_the_meson_build_version(&none), None);

    let missing: PathBuf = scratch.dir("meson-missing");
    assert_eq!(read_the_meson_build_version(&missing), None);
}

/// The V,
/// Scala,
/// R and Zig manifests each match their Starship pattern.
#[test]
fn small_text_manifest_versions_follow_their_patterns() {
    let scratch = ScratchFolder::new();

    let vmod: PathBuf = scratch.dir("vmod");
    write_file(
        &vmod.join("v.mod"),
        "Module {\n\tname: 'demo'\n\tversion: '1.2.3'\n}\n",
    );
    assert_eq!(read_the_vmod_version(&vmod).as_deref(), Some("v1.2.3"));
    let vmod_double: PathBuf = scratch.dir("vmod-double");
    write_file(&vmod_double.join("v.mod"), "version: \"1.2.3\"\n");
    assert_eq!(read_the_vmod_version(&vmod_double), None);

    let sbt: PathBuf = scratch.dir("sbt");
    write_file(
        &sbt.join("build.sbt"),
        "organization := \"demo\"\nversion := \"2.0.0\"\n",
    );
    assert_eq!(read_the_sbt_version(&sbt).as_deref(), Some("v2.0.0"));
    let sbt_prefixed: PathBuf = scratch.dir("sbt-prefixed");
    write_file(
        &sbt_prefixed.join("build.sbt"),
        "ThisBuild / version := \"3.0.0-SNAPSHOT\"\n",
    );
    assert_eq!(
        read_the_sbt_version(&sbt_prefixed).as_deref(),
        Some("v3.0.0")
    );
    let sbt_none: PathBuf = scratch.dir("sbt-none");
    write_file(&sbt_none.join("build.sbt"), "name := \"demo\"\n");
    assert_eq!(read_the_sbt_version(&sbt_none), None);

    let rlang: PathBuf = scratch.dir("rlang");
    write_file(
        &rlang.join("DESCRIPTION"),
        "Package: demo\nVersion: 4.0.0\nLicense: MIT\n",
    );
    assert_eq!(read_the_rlang_version(&rlang).as_deref(), Some("v4.0.0"));
    let rlang_none: PathBuf = scratch.dir("rlang-none");
    write_file(&rlang_none.join("DESCRIPTION"), "Package: demo\n");
    assert_eq!(read_the_rlang_version(&rlang_none), None);

    let zig: PathBuf = scratch.dir("zig");
    write_file(
        &zig.join("build.zig.zon"),
        ".{\n    .name = \"demo\",\n    .version = \"5.0.0\",\n}\n",
    );
    assert_eq!(read_the_zig_version(&zig).as_deref(), Some("v5.0.0"));
    let zig_single: PathBuf = scratch.dir("zig-single");
    write_file(&zig_single.join("build.zig.zon"), ".version = '5.0.0'\n");
    assert_eq!(read_the_zig_version(&zig_single), None);

    let missing: PathBuf = scratch.dir("small-missing");
    assert_eq!(read_the_vmod_version(&missing), None);
    assert_eq!(read_the_sbt_version(&missing), None);
    assert_eq!(read_the_rlang_version(&missing), None);
    assert_eq!(read_the_zig_version(&missing), None);
}

/// Every manifest position wins over all later manifests when it is added to one folder.
#[test]
fn package_walk_covers_every_manifest_position_in_starship_order() {
    let scratch = ScratchFolder::new();
    let machine = scratch.machine_with_bin();
    let (cancellation, timeout): (ChildCancellation, Duration) = fresh_cancellation(2000);
    scratch.write_stand_in("nimble", "printf '%s\\n' '{\"version\":\"2.0.0\"}'\n");
    let folder: PathBuf = scratch.dir("order-walk");
    // Entries are in reverse Starship order: the last manifest is written first,
    // and each earlier manifest added afterwards must win over all later ones present.
    let manifests_latest_first: [(&str, &str, &str); 22] = [
        ("build.zig.zon", ".version = \"22.0.0\"\n", "v22.0.0"),
        ("galaxy.yml", "version: \"21.0.0\"\n", "v21.0.0"),
        ("DESCRIPTION", "Package: demo\nVersion: 20.0.0\n", "v20.0.0"),
        ("pubspec.yaml", "version: \"19.0.0\"\n", "v19.0.0"),
        ("daml.yaml", "version: \"18.0.0\"\n", "v18.0.0"),
        ("build.sbt", "version := \"17.0.0\"\n", "v17.0.0"),
        ("vpkg.json", "{\"version\":\"16.0.0\"}", "v16.0.0"),
        ("v.mod", "version: '15.0.0'\n", "v15.0.0"),
        ("shard.yml", "version: \"14.0.0\"\n", "v14.0.0"),
        (
            "meson.build",
            "project('demo', version: '13.0.0')\n",
            "v13.0.0",
        ),
        (
            "pom.xml",
            "<project><version>12.0.0</version></project>",
            "v12.0.0",
        ),
        ("Chart.yaml", "version: \"11.0.0\"\n", "v11.0.0"),
        ("mix.exs", "version: \"10.0.0\"\n", "v10.0.0"),
        ("Project.toml", "version = \"9.0.0\"\n", "v9.0.0"),
        ("gradle.properties", "version = 8.0.0\n", "v8.0.0"),
        ("composer.json", "{\"version\":\"7.0.0\"}", "v7.0.0"),
        ("setup.cfg", "[metadata]\nversion = 6.0.0\n", "v6.0.0"),
        (
            "pyproject.toml",
            "[project]\nversion = \"5.0.0\"\n",
            "v5.0.0",
        ),
        ("deno.json", "{\"version\":\"4.0.0\"}", "v4.0.0"),
        ("package.json", "{\"version\":\"3.0.0\"}", "v3.0.0"),
        ("demo.nimble", "version = \"2.0.0\"\n", "v2.0.0"),
        ("Cargo.toml", "[package]\nversion = \"1.0.0\"\n", "v1.0.0"),
    ];
    for (file_name, contents, expected) in manifests_latest_first {
        write_file(&folder.join(file_name), contents);
        assert_eq!(
            read_the_package_version(&folder, &machine, false, timeout, &cancellation).as_deref(),
            Some(expected),
            "after adding {file_name}"
        );
    }
}

/// The package entry point tries manifests in Starship's order and returns the first version found.
#[test]
fn package_version_tries_each_manifest_in_starship_order() {
    let scratch = ScratchFolder::new();
    let machine = scratch.machine_with_bin();
    let (cancellation, timeout): (ChildCancellation, Duration) = fresh_cancellation(2000);
    scratch.write_stand_in("nimble", "printf '%s\\n' '{\"version\":\"2.0.0\"}'\n");

    let cargo_wins: PathBuf = scratch.dir("order-cargo");
    write_file(
        &cargo_wins.join("Cargo.toml"),
        "[package]\nname = \"demo\"\nversion = \"1.0.0\"\n",
    );
    write_file(&cargo_wins.join("package.json"), "{\"version\":\"9.0.0\"}");
    assert_eq!(
        read_the_package_version(&cargo_wins, &machine, false, timeout, &cancellation).as_deref(),
        Some("v1.0.0")
    );

    let nimble_wins: PathBuf = scratch.dir("order-nimble");
    write_file(&nimble_wins.join("demo.nimble"), "version = \"1.0.0\"");
    write_file(&nimble_wins.join("package.json"), "{\"version\":\"9.0.0\"}");
    assert_eq!(
        read_the_package_version(&nimble_wins, &machine, false, timeout, &cancellation).as_deref(),
        Some("v2.0.0")
    );

    let deno_wins: PathBuf = scratch.dir("order-deno");
    write_file(&deno_wins.join("deno.json"), "{\"version\":\"3.0.0\"}");
    write_file(
        &deno_wins.join("pyproject.toml"),
        "[project]\nversion = \"9.0.0\"\n",
    );
    assert_eq!(
        read_the_package_version(&deno_wins, &machine, false, timeout, &cancellation).as_deref(),
        Some("v3.0.0")
    );

    let chart_wins: PathBuf = scratch.dir("order-chart");
    write_file(&chart_wins.join("Chart.yaml"), "version: \"4.0.0\"\n");
    write_file(
        &chart_wins.join("pom.xml"),
        "<project><version>9.0.0</version></project>",
    );
    assert_eq!(
        read_the_package_version(&chart_wins, &machine, false, timeout, &cancellation).as_deref(),
        Some("v4.0.0")
    );

    let pubspec_wins: PathBuf = scratch.dir("order-pubspec");
    write_file(&pubspec_wins.join("pubspec.yaml"), "version: \"5.0.0\"\n");
    write_file(&pubspec_wins.join("galaxy.yml"), "version: \"9.0.0\"\n");
    assert_eq!(
        read_the_package_version(&pubspec_wins, &machine, false, timeout, &cancellation).as_deref(),
        Some("v5.0.0")
    );

    let private_only: PathBuf = scratch.dir("order-private");
    write_file(
        &private_only.join("package.json"),
        "{\"private\":true,\"version\":\"6.0.0\"}",
    );
    assert_eq!(
        read_the_package_version(&private_only, &machine, false, timeout, &cancellation),
        None
    );
    assert_eq!(
        read_the_package_version(&private_only, &machine, true, timeout, &cancellation).as_deref(),
        Some("v6.0.0")
    );

    let empty: PathBuf = scratch.dir("order-empty");
    assert_eq!(
        read_the_package_version(&empty, &machine, false, timeout, &cancellation),
        None
    );
    assert_eq!(
        read_the_package_version(
            &empty.join("missing"),
            &machine,
            false,
            timeout,
            &cancellation,
        ),
        None
    );
}
