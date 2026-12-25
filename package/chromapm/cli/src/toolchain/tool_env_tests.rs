//! Unit tests of the tool environment declaration:
//! what is written for a lock's `env` blocks,
//! what a removed entry leaves behind,
//! and which values and names are refused or encoded.
//! Every test works in a disposable scope and home.

use std::collections::BTreeMap;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use super::context::Host;
use super::error::ErrorKind;
use super::fakes::Rig;
use super::model::{
    OsFamily,
    Request,
    expand_version,
};
use super::scope::{
    EnvMap,
    global_scope,
};
use super::sync::sync_tools;
use super::tool_env::write_tool_env;

/// Sets the `env` block of the locked tool `id` to `pairs`.
fn set_env(
    rig: &mut Rig,
    id: &str,
    pairs: &[(&str, &str)],
) {
    for tool in &mut rig.lock.tools {
        if tool.declaration.id == id {
            tool.declaration.env = pairs
                .iter()
                .map(|(name, value)| return (name.to_string(), value.to_string()))
                .collect();
        }
    }
}

/// The repository scope's declaration path.
fn declaration_path(rig: &Rig) -> &Path {
    return rig
        .scope
        .tool_env_file
        .as_deref()
        .expect("the repository scope has a declaration");
}

/// The declaration's text.
fn declaration_text(rig: &Rig) -> String {
    return fs::read_to_string(declaration_path(rig)).expect("the declaration exists");
}

/// The declaration's members as strings.
fn declaration_values(rig: &Rig) -> BTreeMap<String, String> {
    return serde_json::from_str(&declaration_text(rig)).expect("the declaration is a JSON object");
}

/// A rig whose rust tool has no environment and whose android tool exports `pairs`.
fn rig_exporting(pairs: &[(&str, &str)]) -> Rig {
    let mut rig = Rig::new();
    set_env(&mut rig, "rust", &[]);
    set_env(&mut rig, "android-sdk", pairs);
    return rig;
}

fn path_text(path: &Path) -> String {
    return path.to_str().expect("utf-8 path").to_string();
}

#[test]
fn the_repository_declaration_sits_in_the_worktrees_cache_folder_and_the_global_scope_has_none() {
    let rig = Rig::new();
    assert_eq!(
        rig.scope.tool_env_file,
        Some(rig.scope.root.join(".cache/chromapm.env.json"))
    );
    let env = EnvMap::from_pairs(&[
        (
            "HOME",
            rig.scope.home.to_str().expect("the fixture home is UTF-8"),
        ),
        ("XDG_CONFIG_HOME", "/config/home"),
    ]);
    let scope = global_scope(&env).expect("a global scope");
    assert_eq!(scope.tool_env_file, None);
}

#[test]
fn a_lock_entry_with_env_writes_absolute_values_under_the_toolchain_root_and_passes_literals_through()
 {
    let mut rig = Rig::new();
    set_env(
        &mut rig,
        "android-sdk",
        &[
            ("ANDROID_HOME", "android-sdk/23.0"),
            ("ANDROID_SDK_ROOT", "android-sdk/23.0"),
        ],
    );
    let outcome = write_tool_env(&rig.context()).expect("the declaration is written");
    let sdk = path_text(&rig.scope.toolchain_root.join("android-sdk/23.0"));
    assert!(Path::new(&sdk).is_absolute(), "{sdk}");
    assert_eq!(outcome.file.as_deref(), Some(declaration_path(&rig)));
    assert_eq!(
        outcome.names,
        vec!["ANDROID_HOME", "ANDROID_SDK_ROOT", "RUSTUP_TOOLCHAIN"]
    );
    let mut expected: BTreeMap<String, String> = BTreeMap::new();
    expected.insert("ANDROID_HOME".to_string(), sdk.clone());
    expected.insert("ANDROID_SDK_ROOT".to_string(), sdk);
    expected.insert(
        "RUSTUP_TOOLCHAIN".to_string(),
        "nightly-2026-10-30".to_string(),
    );
    assert_eq!(declaration_values(&rig), expected);
    assert!(
        declaration_text(&rig).starts_with("{\n  \"ANDROID_HOME\""),
        "the declaration is sorted pretty JSON: {}",
        declaration_text(&rig)
    );
}

#[test]
fn a_plan_value_with_the_version_placeholder_reaches_the_declaration_as_an_absolute_version_expanded_path()
 {
    let mut rig = Rig::new();
    let java_plan = vec![("JAVA_HOME".to_string(), "java/{version}".to_string())];
    let mut declaration = rig.tool("android-sdk").declaration;
    declaration.env = java_plan;
    let expanded = expand_version(&declaration, "21.0.13+9.0.LTS");
    for tool in &mut rig.lock.tools {
        if tool.declaration.id == "android-sdk" {
            tool.declaration.env = expanded.env.clone();
        }
    }
    write_tool_env(&rig.context()).expect("the declaration is written");
    let java = path_text(&rig.scope.toolchain_root.join("java/21.0.13+9.0.LTS"));
    assert_eq!(
        declaration_values(&rig).get("JAVA_HOME"),
        Some(&java),
        "{}",
        declaration_text(&rig)
    );
}

/// What:
/// Adds the `java` tool to the rig's lock the way the repository's plan declares it:
/// an archive of Adoptium's Temurin JDK whose `env` names its own directory,
/// the plan line `"JAVA_HOME": "java/{version}"` already expanded.
/// Why:
/// The value is the install directory,
/// while the archive unpacks the JDK into the release's own `jdk-<release>` folder inside it,
/// which is the layout `install` left on the machine (`.../java/temurin-21.0.13+9.0.LTS/jdk-21.0.13+9`).
fn add_java_tool(rig: &mut Rig) {
    let mut java = rig.tool("android-sdk");
    java.declaration.id = "java".to_string();
    java.declaration.request = Request::parse("java:temurin@21").expect("parses");
    java.declaration.bins = vec!["java".to_string(), "jar".to_string()];
    java.version = "temurin-21.0.13+9.0.LTS".to_string();
    java.declaration.env = vec![("JAVA_HOME".to_string(), format!("java/{}", java.version))];
    rig.lock.tools.push(java);
}

/// Writes the JDK an Adoptium archive unpacks into the tool's version directory:
/// its programs under `<version>/jdk-<release>/bin`,
/// and returns the JDK's home.
fn install_jdk(
    rig: &Rig,
    version: &str,
    release: &str,
) -> PathBuf {
    let home = rig
        .scope
        .toolchain_root
        .join("java")
        .join(version)
        .join(format!("jdk-{release}"));
    super::fakes::write_executable(&home.join("bin").join("java"));
    super::fakes::write_executable(&home.join("bin").join("jar"));
    return home;
}

/// What:
/// `JAVA_HOME` is exported as the directory the JDK was unpacked into,
/// not as the tool's version directory,
/// which holds nothing but that folder.
/// Why:
/// Gradle checks that `JAVA_HOME` names a directory holding `bin/java`,
/// `lib` and `conf`;
/// the declaration named `.../java/temurin-21.0.13+9.0.LTS`,
/// so `./gradlew --version` stopped with `ERROR: JAVA_HOME is set to an invalid directory`.
#[test]
fn a_tool_directory_that_holds_only_the_unpacked_jdk_exports_the_jdk_directory() {
    let mut rig = Rig::new();
    add_java_tool(&mut rig);
    let home = install_jdk(&rig, "temurin-21.0.13+9.0.LTS", "21.0.13+9");
    write_tool_env(&rig.context()).expect("the declaration is written");
    assert_eq!(
        declaration_values(&rig).get("JAVA_HOME"),
        Some(&path_text(&home)),
        "{}",
        declaration_text(&rig)
    );
}

/// A macOS JDK unpacks as `jdk-<release>/Contents/Home/bin/java`,
/// and `JAVA_HOME` names `Contents/Home`.
/// Why:
/// Gradle on macOS checks that `JAVA_HOME` holds `bin/java`;
/// the outer `jdk-<release>` folder holds
/// only `Contents/Home`,
/// so naming it would fail the same check.
#[test]
fn a_macos_jdk_exports_its_contents_home_directory() {
    let mut rig = Rig::new();
    add_java_tool(&mut rig);
    let home = rig
        .scope
        .toolchain_root
        .join("java")
        .join("temurin-21.0.13+9.0.LTS")
        .join("jdk-21.0.13+9")
        .join("Contents")
        .join("Home");
    super::fakes::write_executable(&home.join("bin").join("java"));
    super::fakes::write_executable(&home.join("bin").join("jar"));
    write_tool_env(&rig.context()).expect("the declaration is written");
    assert_eq!(
        declaration_values(&rig).get("JAVA_HOME"),
        Some(&path_text(&home)),
        "{}",
        declaration_text(&rig)
    );
}

/// The control:
/// a directory that holds no unpacked folder,
/// or several,
/// is exported as it is named.
#[test]
fn a_tool_directory_that_is_the_home_itself_is_exported_as_it_is_named() {
    let mut rig = Rig::new();
    add_java_tool(&mut rig);
    let version_dir = rig
        .scope
        .toolchain_root
        .join("java")
        .join("temurin-21.0.13+9.0.LTS");
    super::fakes::write_executable(&version_dir.join("bin").join("java"));
    super::fakes::write_executable(&version_dir.join("bin").join("jar"));
    write_tool_env(&rig.context()).expect("the declaration is written");
    assert_eq!(
        declaration_values(&rig).get("JAVA_HOME"),
        Some(&path_text(&version_dir)),
        "a JDK unpacked without its own folder stays where it is: {}",
        declaration_text(&rig)
    );
}

#[test]
fn a_tool_removed_from_the_lock_loses_its_variables_and_a_lock_without_env_removes_the_declaration()
{
    let mut rig = rig_exporting(&[("ANDROID_HOME", "android-sdk/23.0")]);
    write_tool_env(&rig.context()).expect("the declaration is written");
    assert!(declaration_values(&rig).contains_key("ANDROID_HOME"));
    rig.lock
        .tools
        .retain(|tool| return tool.declaration.id != "android-sdk");
    set_env(
        &mut rig,
        "rust",
        &[("RUSTUP_TOOLCHAIN", "nightly-2026-10-30")],
    );
    let outcome = write_tool_env(&rig.context()).expect("the declaration is rewritten");
    assert_eq!(outcome.names, vec!["RUSTUP_TOOLCHAIN"]);
    assert!(
        !declaration_values(&rig).contains_key("ANDROID_HOME"),
        "{}",
        declaration_text(&rig)
    );
    set_env(&mut rig, "rust", &[]);
    let emptied = write_tool_env(&rig.context()).expect("the declaration is removed");
    assert!(emptied.names.is_empty());
    assert!(
        !declaration_path(&rig).exists(),
        "no variables, no declaration"
    );
    write_tool_env(&rig.context()).expect("removing an absent declaration is not an error");
}

#[test]
fn a_tool_that_does_not_apply_to_the_host_family_exports_nothing() {
    let mut rig = rig_exporting(&[("ANDROID_HOME", "android-sdk/23.0")]);
    for tool in &mut rig.lock.tools {
        if tool.declaration.id == "android-sdk" {
            tool.declaration.os = Some(vec![OsFamily::Macos]);
        }
    }
    rig.host = Host {
        platform: "linux-x64".to_string(),
        family: Some(OsFamily::Linux),
        rustup_host: std::cell::RefCell::new(None),
    };
    let outcome = write_tool_env(&rig.context()).expect("nothing to write");
    assert!(outcome.names.is_empty());
    assert!(!declaration_path(&rig).exists());
}

#[test]
fn quotes_and_backslashes_in_a_literal_are_encoded_so_the_json_string_stays_closed() {
    let rig = rig_exporting(&[("NOTE", "say \"hi\" to a\\b")]);
    write_tool_env(&rig.context()).expect("quotes and backslashes are encodable");
    assert_eq!(
        declaration_values(&rig).get("NOTE").map(String::as_str),
        Some("say \"hi\" to a\\b")
    );
    assert!(
        declaration_text(&rig).contains("say \\\"hi\\\" to a\\\\b"),
        "{}",
        declaration_text(&rig)
    );
}

#[test]
fn braces_and_dollars_are_plain_text_in_the_declaration() {
    let rig = rig_exporting(&[("NOTE", "$HOME {{ x }} {% y %} {# z #}")]);
    write_tool_env(&rig.context()).expect("plain JSON carries braces and dollars");
    assert_eq!(
        declaration_values(&rig).get("NOTE").map(String::as_str),
        Some("$HOME {{ x }} {% y %} {# z #}")
    );
}

/// Values that leave the toolchain root or hold a control character:
/// each must be refused by name.
const REFUSED_VALUES: &[&str] = &[
    "android-sdk/../../etc",
    "../outside",
    "/etc/passwd",
    "android-sdk/./23.0",
    "line\nbreak",
    "tab\tin/value",
];

#[test]
fn a_value_that_leaves_the_root_or_holds_a_control_character_is_refused_naming_tool_and_variable() {
    let mut accepted: Vec<&str> = Vec::new();
    for value in REFUSED_VALUES.iter().copied() {
        let rig = rig_exporting(&[("ANDROID_HOME", value)]);
        match write_tool_env(&rig.context()) {
            Ok(_) => accepted.push(value),
            Err(error) => {
                assert_eq!(error.kind, ErrorKind::Failure, "{value}");
                assert!(
                    error.text().contains("android-sdk") && error.text().contains("ANDROID_HOME"),
                    "{value}: {error}"
                );
                assert!(
                    !declaration_path(&rig).exists(),
                    "{value}: nothing may be written"
                );
            }
        }
    }
    assert!(
        accepted.is_empty(),
        "values that were written instead of refused: {accepted:?}"
    );
}

#[test]
fn a_relative_toolchain_root_cannot_make_a_value_absolute_and_is_refused() {
    let mut rig = rig_exporting(&[("ANDROID_HOME", "android-sdk/23.0")]);
    rig.scope.toolchain_root = std::path::PathBuf::from("relative/root");
    let error = write_tool_env(&rig.context()).expect_err("the root is relative");
    assert!(error.text().contains("not an absolute path"), "{error}");
}

#[test]
fn a_refused_value_leaves_the_declaration_of_the_last_good_run_in_place() {
    let mut rig = rig_exporting(&[("ANDROID_HOME", "android-sdk/23.0")]);
    write_tool_env(&rig.context()).expect("the declaration is written");
    let before = declaration_text(&rig);
    set_env(&mut rig, "android-sdk", &[("ANDROID_HOME", "line\nbreak")]);
    write_tool_env(&rig.context()).expect_err("the value is refused");
    assert_eq!(declaration_text(&rig), before);
}

/// Names that are not a plain environment variable name:
/// each must be refused,
/// because an environment variable name has that shape.
const REFUSED_NAMES: &[&str] = &["", "1ST", "A B", "A=B", "A.B", "A\"B", "A\nB = \"x\""];

#[test]
fn a_variable_name_that_is_not_a_plain_identifier_is_refused() {
    let mut accepted: Vec<&str> = Vec::new();
    for name in REFUSED_NAMES.iter().copied() {
        let rig = rig_exporting(&[(name, "value")]);
        match write_tool_env(&rig.context()) {
            Ok(_) => accepted.push(name),
            Err(error) => {
                assert!(error.text().contains("android-sdk"), "{name:?}: {error}");
                assert!(
                    !declaration_path(&rig).exists(),
                    "{name:?}: nothing may be written"
                );
            }
        }
    }
    assert!(
        accepted.is_empty(),
        "names that were written instead of refused: {accepted:?}"
    );
}

#[test]
fn two_tools_that_export_one_name_with_different_values_are_refused_and_equal_values_are_fine() {
    let mut rig = Rig::new();
    set_env(
        &mut rig,
        "android-sdk",
        &[("RUSTUP_TOOLCHAIN", "other-channel")],
    );
    let error = write_tool_env(&rig.context()).expect_err("the two tools disagree");
    assert!(
        error.text().contains("rust") && error.text().contains("android-sdk"),
        "{error}"
    );
    set_env(
        &mut rig,
        "android-sdk",
        &[("RUSTUP_TOOLCHAIN", "nightly-2026-10-30")],
    );
    let outcome = write_tool_env(&rig.context()).expect("equal values agree");
    assert_eq!(outcome.names, vec!["RUSTUP_TOOLCHAIN"]);
}

#[test]
fn install_writes_the_declaration_from_the_whole_lock_and_a_partial_sync_leaves_it_alone() {
    let mut rig = Rig::new();
    set_env(
        &mut rig,
        "android-sdk",
        &[("ANDROID_HOME", "android-sdk/23.0")],
    );
    let report = sync_tools(&rig.context(), Some(&["node".to_string()]));
    assert!(
        report
            .failed
            .iter()
            .all(|(id, _)| return id != "tool environment"),
        "{:?}",
        report.failed
    );
    assert!(
        !declaration_path(&rig).exists(),
        "update's partial sync must not touch the declaration"
    );
    sync_tools(&rig.context(), None);
    assert!(
        declaration_values(&rig).contains_key("ANDROID_HOME"),
        "{}",
        declaration_text(&rig)
    );
    assert!(
        declaration_values(&rig).contains_key("RUSTUP_TOOLCHAIN"),
        "{}",
        declaration_text(&rig)
    );
}

#[test]
fn install_reports_a_refused_value_as_a_failure_of_the_tool_environment() {
    let mut rig = Rig::new();
    set_env(&mut rig, "android-sdk", &[("ANDROID_HOME", "line\nbreak")]);
    let report = sync_tools(&rig.context(), None);
    let failure = report
        .failed
        .iter()
        .find(|(id, _)| return id == "tool environment")
        .expect("the refusal is reported");
    assert!(failure.1.contains("ANDROID_HOME"), "{}", failure.1);
}

#[test]
fn a_global_install_writes_no_tool_environment_declaration_because_tool_variables_are_for_the_repository_only()
 {
    let mut rig = Rig::new();
    set_env(
        &mut rig,
        "android-sdk",
        &[("ANDROID_HOME", "android-sdk/23.0")],
    );
    rig.scope = global_scope(&rig.env).expect("a global scope");
    let config_home = rig.scope.home.join(".config");
    sync_tools(&rig.context(), None);
    let outcome = write_tool_env(&rig.context()).expect("a global scope has nothing to write");
    assert!(outcome.names.is_empty(), "{outcome:?}");
    assert!(
        !config_home
            .join("monochromatic-dev")
            .join("toolchain")
            .join(".cache")
            .join("chromapm.env.json")
            .exists(),
        "no machine-wide declaration"
    );
    assert!(
        !config_home.join("mise").exists(),
        "no legacy tool config directory is created"
    );
}
