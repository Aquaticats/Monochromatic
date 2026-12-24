//! What:
//! Checks how the configuration is found,
//! merged with the shipped default,
//! compiled and used to mask the Google Cloud account.
//! Why:
//! A wrong configuration must never show the account unmasked,
//! and a person must be able to change only what they name.

/// Import the shared account mask expectation.
/// What:
/// The sibling module holds the mask the shipped default produces for any text.
/// Why:
/// The worker test checks the same shipped mask,
/// so both tests use one expectation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { expectedMask } from './account_mask_fixtures/mod.ts';
/// ```
mod account_mask_fixtures;

/// Import the file functions.
/// What:
/// `fs` is the part of the standard library that reads,
/// writes and lists files.
/// Its functions wait until the work is done and hand back a failure as a value instead of throwing it.
/// Why:
/// Each test makes a disposable home with configuration files in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the operating system's borrowed text.
/// What:
/// `OsStr` is a borrowed text slice in the operating system's own encoding,
/// which need not be valid UTF-8.
/// Its sibling `OsString` owns its bytes;
/// its sibling `str` is always valid UTF-8 and would refuse some folder names.
/// Why:
/// `config_directory_from` borrows its environment values as `OsStr` slices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: environment values are strings in TS.
/// ```
use std::ffi::OsStr;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text.
/// Its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// Tests keep the folder they made and put file paths together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// What:
/// Import the type of a disposable directory.
/// `TempDir` removes its folder when it is dropped.
/// Why:
/// Every test gets its own home and leaves nothing behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync } from 'node:fs';
/// ```
use tempfile::TempDir;

/// What:
/// Import the configured line shape.
/// Why:
/// Tests compare a line a person wrote with the parsed line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LineLayout } from '@monochromatic-dev/async-prompt/reading_the_configuration/configuration_as_written.ts';
/// ```
use async_prompt::reading_the_configuration::configuration_as_written::LineLayout;

/// What:
/// Import the ready configuration types.
/// Why:
/// Tests inspect the compiled segments and the account masking state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   AccountMasking,
///   GCLOUD_ACCOUNT_VALUE,
///   GCLOUD_REGION_VALUE,
///   LoadedConfiguration,
/// } from '@monochromatic-dev/async-prompt/reading_the_configuration/configuration_ready_to_use.ts';
/// ```
use async_prompt::reading_the_configuration::configuration_ready_to_use::{
    AccountMasking,
    GCLOUD_ACCOUNT_VALUE,
    GCLOUD_REGION_VALUE,
    LoadedConfiguration,
};

/// What:
/// Import the rewrite template types and functions.
/// Why:
/// Tests cover every way a template is written and resolved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   ResolvedTemplatePart,
///   TemplatePart,
///   parseTemplate,
///   resolveTemplateParts,
/// } from '@monochromatic-dev/async-prompt/reading_the_configuration/filling_matched_text_into_a_rewrite.ts';
/// ```
use async_prompt::reading_the_configuration::filling_matched_text_into_a_rewrite::{
    ResolvedTemplatePart,
    TemplatePart,
    parse_template,
    resolve_template_parts,
};

/// Import the shared shipped-account mask expectation.
/// What:
/// `expected_mask` builds the mask from an input's characters and ends.
/// Why:
/// Tests assert the exact masked text without copying the regular expression.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { expectedMask } from './account_mask_fixtures/mod.ts';
/// ```
use crate::account_mask_fixtures::expected_mask;

/// What:
/// Import the folder-reading functions.
/// Why:
/// Tests call them directly with a disposable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   configDirectoryFrom,
///   listConfigurationFiles,
///   loadConfigurationFromFolder,
/// } from '@monochromatic-dev/async-prompt/reading_the_configuration/reading_the_configuration_folder.ts';
/// ```
use async_prompt::reading_the_configuration::reading_the_configuration_folder::{
    config_directory_from,
    list_configuration_files,
    load_configuration_from_folder,
};

/// What:
/// Import the operating system choice.
/// Why:
/// Tests pick the Unix rule this machine runs under or the Windows rule the owner chose,
/// without changing the process's own platform.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OperatingSystem } from '@monochromatic-dev/async-prompt/knowing_the_operating_system/operating_system.ts';
/// ```
use async_prompt::knowing_the_operating_system::operating_system::OperatingSystem;

/// The marker a failed account mask repeats.
const MASK_STAR: &str = "*";

/// The account-mask pattern the shipped default holds,
/// the one the owner chose in doc/decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md.
const MASK_PATTERN: &str = "^(?<first>.)(?<middle>.+)(?<last>.)$";

/// The length of the many-character account the mask test uses,
/// the length the planning record measured.
const MANY_CHARACTERS: usize = 33;

/// The folder under the build output where tests keep their disposable folders.
const SCRATCH_FOLDER: &str = "test-scratch";

/// The test account,
/// made for the test and not an address of any person.
const ACCOUNT: &str = "person@example.com";

/// What:
/// One empty folder under the package's build output.
/// Why:
/// Rule `ATH` forbids scratch under `/tmp`,
/// and the folder is removed when the test ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scratch(): TempDir
/// ```
fn scratch() -> TempDir {
    let root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(SCRATCH_FOLDER);
    // What:
    // `create_dir_all` makes the folder and every folder above it that is missing.
    // Why:
    // The build output may not hold the scratch root yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(root, { recursive: true });
    // ```
    fs::create_dir_all(&root).expect("make scratch root");
    // What:
    // `tempdir_in` makes a fresh folder inside the given root and deletes it on drop.
    // Why:
    // The folder must not be under `/tmp`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return mkdtempSync(join(root, 'test-'));
    // ```
    return tempfile::tempdir_in(root).expect("make scratch directory");
}

/// What:
/// Makes a disposable home with a configuration folder and the given files.
/// Why:
/// Every test needs a disposable home with files at known names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function homeWithConfiguration(files: [string, string][]): [TempDir, string]
/// ```
fn home_with_configuration(files: &[(&str, &str)]) -> (TempDir, PathBuf) {
    let home: TempDir = scratch();
    let folder: PathBuf = home
        .path()
        .join("config")
        .join("monochromatic-dev")
        .join("async-prompt");
    // What:
    // `create_dir_all` makes the configuration folder inside the disposable home.
    // Why:
    // The loader lists the folder it is given.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(folder, { recursive: true });
    // ```
    fs::create_dir_all(&folder).expect("make configuration folder");
    for (name, content) in files {
        // What:
        // `fs::write` writes the file and replaces one already there.
        // Why:
        // Each test describes the configuration it needs as text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeFileSync(join(folder, name), content);
        // ```
        fs::write(folder.join(name), content).expect("write configuration file");
    }
    return (home, folder);
}

/// What:
/// Loads a configuration made from the given files in a disposable home.
/// Why:
/// Most tests need the ready configuration and the notices it produced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function load(files: [string, string][]): [TempDir, LoadedConfiguration]
/// ```
fn load(files: &[(&str, &str)]) -> (TempDir, LoadedConfiguration) {
    let (home, folder): (TempDir, PathBuf) = home_with_configuration(files);
    // What:
    // `expect` takes the loaded configuration out or ends the test with the failure.
    // Why:
    // The folder exists and the loader must answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const loaded = loadConfigurationFromFolder(folder);
    // ```
    let loaded: LoadedConfiguration =
        load_configuration_from_folder(&folder).expect("load configuration folder");
    return (home, loaded);
}

/// What:
/// Joins every notice as one text.
/// Why:
/// A test can search all notices at once for a path and a rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noticesText(loaded: LoadedConfiguration): string
/// ```
fn notices_text(loaded: &LoadedConfiguration) -> String {
    return loaded
        .notices
        .iter()
        .map(|notice| return notice.text())
        .collect::<Vec<String>>()
        .join("\n");
}

/// What:
/// Checks the Unix folder path from the environment values.
/// Why:
/// The standard says an empty `XDG_CONFIG_HOME` counts as unset,
/// and Linux keeps the rule it had before the Windows rule was added.
#[test]
fn config_directory_uses_xdg_then_home_and_refuses_both_unset() {
    let xdg: PathBuf = PathBuf::from("/example/xdg");
    // What:
    // `Some(OsStr::new(...))` wraps a borrowed text as the present case of an optional environment value.
    // Why:
    // The pure helper takes the values the way the environment hands them over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const xdg = '/example/xdg';
    // ```
    let from_xdg: PathBuf = config_directory_from(
        OperatingSystem::Unix,
        Some(OsStr::new("/example/xdg")),
        Some(OsStr::new("/example/home")),
        None,
    )
    .expect("xdg is set");
    assert_eq!(from_xdg, xdg.join("monochromatic-dev").join("async-prompt"));
    let home: PathBuf = PathBuf::from("/example/home");
    let from_home: PathBuf = config_directory_from(
        OperatingSystem::Unix,
        Some(OsStr::new("")),
        Some(OsStr::new("/example/home")),
        None,
    )
    .expect("empty xdg falls back to home");
    assert_eq!(
        from_home,
        home.join(".config")
            .join("monochromatic-dev")
            .join("async-prompt")
    );
    let from_missing: PathBuf = config_directory_from(
        OperatingSystem::Unix,
        None,
        Some(OsStr::new("/example/home")),
        None,
    )
    .expect("home is enough");
    assert_eq!(from_missing, from_home);
    let error: String = config_directory_from(
        OperatingSystem::Unix,
        None,
        None,
        Some(OsStr::new("C:\\ignored")),
    )
    .expect_err("neither variable is set");
    assert!(error.contains("HOME"), "{error}");
    assert!(error.contains("XDG_CONFIG_HOME"), "{error}");
}

/// What:
/// Checks that Unix still lets a relative `XDG_CONFIG_HOME` win.
/// Why:
/// Linux keeps exactly its previous rule,
/// which uses any non-empty XDG value without asking whether it is absolute.
#[test]
fn config_directory_on_unix_keeps_a_relative_xdg_config_home() {
    let from_relative: PathBuf = config_directory_from(
        OperatingSystem::Unix,
        Some(OsStr::new("relative/xdg")),
        Some(OsStr::new("/example/home")),
        None,
    )
    .expect("unix accepts a relative xdg value");
    assert_eq!(
        from_relative,
        PathBuf::from("relative/xdg/monochromatic-dev/async-prompt")
    );
}

/// What:
/// Checks that Windows prefers an absolute `XDG_CONFIG_HOME` over `APPDATA`.
/// Why:
/// The owner chose Windows folders by default,
/// with a set absolute XDG variable winning there as on Linux.
#[test]
fn config_directory_on_windows_uses_an_absolute_xdg_config_home() {
    let expected: PathBuf = PathBuf::from("D:\\shared\\config\\monochromatic-dev\\async-prompt");
    let from_absolute: PathBuf = config_directory_from(
        OperatingSystem::Windows,
        Some(OsStr::new("D:\\shared\\config")),
        Some(OsStr::new("C:\\Users\\example")),
        Some(OsStr::new("C:\\Users\\example\\AppData\\Roaming")),
    )
    .expect("absolute xdg wins on windows");
    assert_eq!(from_absolute, expected);
    // An absolute XDG folder needs neither HOME nor APPDATA.
    let without_appdata: PathBuf = config_directory_from(
        OperatingSystem::Windows,
        Some(OsStr::new("D:\\shared\\config")),
        None,
        None,
    )
    .expect("absolute xdg is enough on windows");
    assert_eq!(without_appdata, expected);
}

/// What:
/// Checks that Windows falls back to `APPDATA` when `XDG_CONFIG_HOME` is relative.
/// Why:
/// Only an absolute XDG variable wins on Windows,
/// so a relative one leaves the Windows folder in place.
#[test]
fn config_directory_on_windows_falls_back_when_xdg_config_home_is_relative() {
    let expected: PathBuf =
        PathBuf::from("C:\\Users\\example\\AppData\\Roaming\\monochromatic-dev\\async-prompt");
    let from_relative: PathBuf = config_directory_from(
        OperatingSystem::Windows,
        Some(OsStr::new("shared\\config")),
        Some(OsStr::new("C:\\Users\\example")),
        Some(OsStr::new("C:\\Users\\example\\AppData\\Roaming")),
    )
    .expect("relative xdg falls back to appdata");
    assert_eq!(from_relative, expected);
    // A drive-relative value such as `C:shared` is relative under Windows rules too.
    let from_drive_relative: PathBuf = config_directory_from(
        OperatingSystem::Windows,
        Some(OsStr::new("C:shared")),
        Some(OsStr::new("C:\\Users\\example")),
        Some(OsStr::new("C:\\Users\\example\\AppData\\Roaming")),
    )
    .expect("drive-relative xdg falls back to appdata");
    assert_eq!(from_drive_relative, expected);
}

/// What:
/// Checks that Windows falls back to `APPDATA` when `XDG_CONFIG_HOME` is empty or unset.
/// Why:
/// An empty variable counts as unset,
/// and the Windows roaming folder is the default there.
#[test]
fn config_directory_on_windows_falls_back_when_xdg_config_home_is_empty_or_unset() {
    let expected: PathBuf =
        PathBuf::from("C:\\Users\\example\\AppData\\Roaming\\monochromatic-dev\\async-prompt");
    let from_empty: PathBuf = config_directory_from(
        OperatingSystem::Windows,
        Some(OsStr::new("")),
        Some(OsStr::new("C:\\Users\\example")),
        Some(OsStr::new("C:\\Users\\example\\AppData\\Roaming")),
    )
    .expect("empty xdg falls back to appdata");
    assert_eq!(from_empty, expected);
    let from_unset: PathBuf = config_directory_from(
        OperatingSystem::Windows,
        None,
        Some(OsStr::new("C:\\Users\\example")),
        Some(OsStr::new("C:\\Users\\example\\AppData\\Roaming")),
    )
    .expect("unset xdg falls back to appdata");
    assert_eq!(from_unset, expected);
}

/// What:
/// Checks that Windows joins `APPDATA` without doubling a trailing separator.
/// Why:
/// A variable ending in a backslash or slash names the same folder.
#[test]
fn config_directory_on_windows_joins_a_trailing_separator_once() {
    let expected: PathBuf =
        PathBuf::from("C:\\Users\\example\\AppData\\Roaming\\monochromatic-dev\\async-prompt");
    let with_backslash: PathBuf = config_directory_from(
        OperatingSystem::Windows,
        None,
        None,
        Some(OsStr::new("C:\\Users\\example\\AppData\\Roaming\\")),
    )
    .expect("appdata with a trailing backslash");
    assert_eq!(with_backslash, expected);
    let with_slash: PathBuf = config_directory_from(
        OperatingSystem::Windows,
        None,
        None,
        Some(OsStr::new("C:\\Users\\example\\AppData\\Roaming/")),
    )
    .expect("appdata with a trailing slash");
    assert_eq!(with_slash, expected);
}

/// What:
/// Checks that Windows has no folder without `APPDATA` or an absolute `XDG_CONFIG_HOME`.
/// Why:
/// No usable variable leaves no configuration folder,
/// and a failed `start` makes the shell hook leave its plain prompt.
#[test]
fn config_directory_on_windows_has_no_folder_without_appdata_or_absolute_xdg() {
    let error: String = config_directory_from(
        OperatingSystem::Windows,
        None,
        Some(OsStr::new("C:\\Users\\example")),
        None,
    )
    .expect_err("appdata is missing and xdg is unset");
    assert!(error.contains("APPDATA"), "{error}");
    assert!(error.contains("XDG_CONFIG_HOME"), "{error}");
    let empty_appdata_error: String = config_directory_from(
        OperatingSystem::Windows,
        Some(OsStr::new("relative\\config")),
        Some(OsStr::new("C:\\Users\\example")),
        Some(OsStr::new("")),
    )
    .expect_err("appdata is empty and xdg is relative");
    assert!(
        empty_appdata_error.contains("APPDATA"),
        "{empty_appdata_error}"
    );
}

/// What:
/// Checks that a missing folder gives the default and a path that is no folder is an error.
/// Why:
/// A first run has no configuration folder,
/// and an unreadable path must not pass silently.
#[test]
fn a_missing_folder_uses_the_default_and_a_file_path_is_an_error() {
    let home: TempDir = scratch();
    let missing: PathBuf = home
        .path()
        .join("config")
        .join("monochromatic-dev")
        .join("async-prompt");
    let listed: Vec<PathBuf> =
        list_configuration_files(&missing).expect("a missing folder lists nothing");
    assert!(listed.is_empty(), "{listed:?}");
    let loaded: LoadedConfiguration =
        load_configuration_from_folder(&missing).expect("a missing folder uses the default");
    assert!(loaded.notices.is_empty(), "{:?}", loaded.notices);
    assert_eq!(
        loaded.configuration.mask_account(ACCOUNT),
        expected_mask(ACCOUNT)
    );
    let not_a_folder: PathBuf = home.path().join("plain-file");
    fs::write(&not_a_folder, "text").expect("write plain file");
    let error: String =
        list_configuration_files(&not_a_folder).expect_err("a file is not a configuration folder");
    assert!(
        error.contains("cannot read configuration folder"),
        "{error}"
    );
    let load_error: String =
        load_configuration_from_folder(&not_a_folder).expect_err("loading a file path fails");
    assert!(
        load_error.contains("cannot read configuration folder"),
        "{load_error}"
    );
}

/// What:
/// Checks that only `.jsonc` files in byte order are read.
/// Why:
/// Hidden files,
/// other extensions and folders named like a configuration file must not take part.
#[test]
fn only_jsonc_files_are_read_in_byte_order() {
    let (home, folder): (TempDir, PathBuf) = home_with_configuration(&[
        ("b.jsonc", r#"{"lines":[{"start":["second"]}]}"#),
        ("a.jsonc", r#"{"lines":[{"start":["first"]}]}"#),
        (".hidden.jsonc", "{not json"),
        ("notes.json", "{not json"),
    ]);
    fs::create_dir(folder.join("folder.jsonc")).expect("make folder named like a file");
    let files: Vec<PathBuf> = list_configuration_files(&folder).expect("list configuration files");
    let names: Vec<String> = files
        .iter()
        .map(|path| {
            return path
                .file_name()
                .expect("a file name")
                .to_string_lossy()
                .to_string();
        })
        .collect();
    assert_eq!(
        names,
        vec![String::from("a.jsonc"), String::from("b.jsonc")]
    );
    let loaded: LoadedConfiguration =
        load_configuration_from_folder(&folder).expect("load both files");
    assert!(loaded.notices.is_empty(), "{:?}", loaded.notices);
    assert_eq!(
        loaded.configuration.lines,
        vec![LineLayout {
            start: vec![String::from("second")],
            end: Vec::new(),
        }]
    );
    drop(home);
}

/// What:
/// Checks a person can replace the account rewrite with one of their own.
/// Why:
/// The design lets a person replace the mask but not remove it silently.
#[test]
fn a_person_can_replace_the_account_rewrite() {
    let config = r#"{
        "segments": {
            "gcloud": {
                "rewrite": {
                    "value": "account",
                    "replace": "^.*$",
                    "with": "hidden"
                }
            }
        }
    }"#;
    let (_home, loaded): (TempDir, LoadedConfiguration) = load(&[("prompt.jsonc", config)]);
    assert!(loaded.notices.is_empty(), "{:?}", loaded.notices);
    assert!(matches!(
        loaded.configuration.account_masking,
        AccountMasking::Rewrite(_)
    ));
    assert_eq!(loaded.configuration.mask_account(ACCOUNT), "hidden");
}

/// What:
/// Checks the shipped default holds the draft's shape,
/// the account mask and every built-in tool entry.
/// Why:
/// A person writes only what they change,
/// so the default must be complete before any file is read.
#[test]
fn shipped_default_has_lines_the_account_mask_and_tool_entries() {
    let (_home, loaded): (TempDir, LoadedConfiguration) = load(&[]);
    assert!(loaded.notices.is_empty(), "{:?}", loaded.notices);
    let lines = &loaded.configuration.lines;
    assert!(!lines.is_empty());
    let first_start = &lines[0].start;
    assert_eq!(
        first_start[..3],
        [
            String::from("username"),
            String::from("hostname"),
            String::from("folder"),
        ]
    );
    assert!(first_start.contains(&String::from("git-branch")));
    assert!(first_start.contains(&String::from("gcloud")));
    assert!(first_start.contains(&String::from("duration")));
    assert_eq!(lines[0].end, vec![String::from("clock")]);
    assert_eq!(
        lines[1].start,
        vec![
            String::from("jobs"),
            String::from("container"),
            String::from("netns"),
            String::from("shell"),
            String::from("character"),
        ]
    );
    let gcloud = loaded
        .configuration
        .segments
        .get("gcloud")
        .expect("gcloud segment");
    let gcloud_rewrite = gcloud.rewrite.as_ref().expect("gcloud rewrite");
    assert_eq!(gcloud_rewrite.value.as_deref(), Some(GCLOUD_ACCOUNT_VALUE));
    assert_eq!(gcloud_rewrite.replace_text, MASK_PATTERN);
    assert_eq!(
        gcloud_rewrite.template,
        vec![
            ResolvedTemplatePart::Group(1),
            ResolvedTemplatePart::Literal(String::from("*(x")),
            ResolvedTemplatePart::GroupLength(2),
            ResolvedTemplatePart::Literal(String::from(")")),
            ResolvedTemplatePart::Group(3),
        ]
    );
    assert!(
        !loaded.configuration.segments.contains_key("git-branch"),
        "the shipped default has no cut setting left on git-branch"
    );
    let nodejs = loaded
        .configuration
        .segments
        .get("nodejs")
        .expect("nodejs segment");
    assert!(nodejs.switches.files.contains(
        &async_prompt::reading_the_configuration::configuration_ready_to_use::SwitchEntry {
            name: String::from("package.json"),
            turns_off: false,
        }
    ));
    assert!(nodejs.switches.files.contains(
        &async_prompt::reading_the_configuration::configuration_ready_to_use::SwitchEntry {
            name: String::from("bunfig.toml"),
            turns_off: true,
        }
    ));
    assert!(
        nodejs
            .switches
            .extensions
            .iter()
            .any(|entry| return entry.name == "ts")
    );
    assert!(
        nodejs
            .switches
            .folders
            .iter()
            .any(|entry| return entry.name == "node_modules")
    );
    let python = loaded
        .configuration
        .segments
        .get("python")
        .expect("python segment");
    assert!(
        python
            .switches
            .environment
            .iter()
            .any(|entry| return entry.name == "VIRTUAL_ENV")
    );
    let bun = loaded
        .configuration
        .segments
        .get("bun")
        .expect("bun segment");
    assert_eq!(
        bun.run.as_deref(),
        Some(&[String::from("bun"), String::from("--version")][..])
    );
    let bun_pattern = bun.output_pattern.as_ref().expect("bun output pattern");
    assert_eq!(bun_pattern.value_in("1.5.0\n").as_deref(), Some("1.5.0"));
    let rust = loaded
        .configuration
        .segments
        .get("rust")
        .expect("rust segment");
    assert!(rust.run.is_none());
    assert!(rust.output_pattern.is_none());
    assert!(
        rust.switches
            .files
            .iter()
            .any(|entry| return entry.name == "Cargo.toml")
    );
    let zig = loaded
        .configuration
        .segments
        .get("zig")
        .expect("zig segment");
    let zig_rewrite = zig.rewrite.as_ref().expect("zig rewrite");
    assert_eq!(zig_rewrite.apply("0.13.0"), "zig 0.13.0");
    let package = loaded
        .configuration
        .segments
        .get("package")
        .expect("package segment");
    assert!(package.run.is_none());
    let terraform = loaded
        .configuration
        .segments
        .get("terraform")
        .expect("terraform segment");
    assert!(terraform.run.is_none());
    for name in [
        "folder",
        "git-status",
        "git-operation",
        "kotlin",
        "c",
        "java",
        "gradle",
        "deno",
        "typst",
        "clock",
        "character",
        "shell",
        "duration",
    ] {
        assert!(
            name == "folder"
                || name == "git-status"
                || name == "git-operation"
                || name == "clock"
                || name == "character"
                || name == "shell"
                || name == "duration"
                || loaded.configuration.segments.contains_key(name),
            "{name} is missing"
        );
    }
}

/// What:
/// Checks the account mask on texts of one,
/// two,
/// three and many characters,
/// including non-ASCII characters.
/// Why:
/// The owner chose the shape `b*(x20)m` for three or more characters,
/// while shorter accounts keep the earlier stars.
#[test]
fn the_account_mask_works_on_texts_of_one_two_three_and_many_characters() {
    let (_home, loaded): (TempDir, LoadedConfiguration) = load(&[]);
    assert_eq!(loaded.configuration.mask_account("a"), MASK_STAR);
    assert_eq!(loaded.configuration.mask_account("ab"), "a*");
    assert_eq!(loaded.configuration.mask_account("abc"), "a*(x1)c");
    let many: String = "a".repeat(MANY_CHARACTERS);
    assert_eq!(
        loaded.configuration.mask_account(&many),
        expected_mask(&many)
    );
    // What:
    // `"é"` is one character in two UTF-8 bytes.
    // Why:
    // The mask counts characters as the pattern's `.` does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unicodeOne = loaded.configuration.maskAccount('é');
    // ```
    let unicode_one: String = loaded.configuration.mask_account("é");
    assert_eq!(unicode_one, MASK_STAR);
    let unicode_two: String = loaded.configuration.mask_account("éà");
    assert_eq!(unicode_two, "é*");
    let unicode_three: String = loaded.configuration.mask_account("éàü");
    assert_eq!(unicode_three, "é*(x1)ü");
    // What:
    // `format!` builds a twelve-character account whose twenty hidden middle characters are all two-byte `é`.
    // Why:
    // The count must count characters rather than UTF-8 bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const twentyMiddle = `b${'é'.repeat(20)}m`;
    // ```
    let twenty_middle: String = format!("b{}m", "é".repeat(20));
    assert_eq!(
        loaded.configuration.mask_account(&twenty_middle),
        "b*(x20)m"
    );
}

/// What:
/// Checks a rewrite replaces every match and expands `$1`,
/// `${name}` and `$$`.
/// Why:
/// The mask and a declared segment's rewrite depend on the same expansion rules.
#[test]
fn rewrite_replaces_every_match_and_expands_groups_and_dollar_signs() {
    let config = r#"{
        "segments": {
            "custom": {
                "rewrite": {
                    "replace": "(?<digits>[0-9]+)",
                    "with": "${digits}-${1}$$"
                }
            }
        }
    }"#;
    let (_home, loaded): (TempDir, LoadedConfiguration) = load(&[("prompt.jsonc", config)]);
    assert!(loaded.notices.is_empty(), "{:?}", loaded.notices);
    let custom = loaded
        .configuration
        .segments
        .get("custom")
        .expect("custom segment");
    let rewrite = custom.rewrite.as_ref().expect("custom rewrite");
    assert_eq!(rewrite.apply("echo 1 2"), "echo 1-1$ 2-2$");
    assert_eq!(rewrite.apply("no digits here"), "no digits here");
}

/// What:
/// Checks an optional group that took no part expands to nothing,
/// while its length token writes zero.
/// Why:
/// A rewrite may name a group the pattern can skip.
#[test]
fn rewrite_expands_a_missing_optional_group_to_nothing() {
    let config = r#"{
        "segments": {
            "optional": {
                "rewrite": {
                    "replace": "(a)?b",
                    "with": "<${1}>[${len:1}]"
                }
            }
        }
    }"#;
    let (_home, loaded): (TempDir, LoadedConfiguration) = load(&[("prompt.jsonc", config)]);
    let optional = loaded
        .configuration
        .segments
        .get("optional")
        .expect("optional segment");
    let rewrite = optional.rewrite.as_ref().expect("optional rewrite");
    assert_eq!(rewrite.apply("b"), "<>[0]");
    assert_eq!(rewrite.apply("ab"), "<a>[1]");
}

/// What:
/// Checks the length token writes a named group's count,
/// writes a numbered group's count,
/// and counts multi-byte characters as single characters.
/// Why:
/// The account mask and every segment rewrite use the same token expansion.
#[test]
fn rewrite_expands_named_numbered_and_multibyte_group_lengths() {
    let config = r#"{
        "segments": {
            "named": {
                "rewrite": {
                    "replace": "(?<word>[a-z]+)",
                    "with": "<${len:word}>"
                }
            },
            "numbered": {
                "rewrite": {
                    "replace": "(é+)",
                    "with": "<${len:1}>"
                }
            },
            "multibyte": {
                "rewrite": {
                    "replace": "(?<middle>.+)",
                    "with": "<${len:middle}>"
                }
            }
        }
    }"#;
    let (_home, loaded): (TempDir, LoadedConfiguration) = load(&[("prompt.jsonc", config)]);
    assert!(loaded.notices.is_empty(), "{:?}", loaded.notices);
    let named = loaded
        .configuration
        .segments
        .get("named")
        .expect("named segment");
    let named_rewrite = named.rewrite.as_ref().expect("named rewrite");
    assert_eq!(named_rewrite.apply("abc de"), "<3> <2>");
    let numbered = loaded
        .configuration
        .segments
        .get("numbered")
        .expect("numbered segment");
    let numbered_rewrite = numbered.rewrite.as_ref().expect("numbered rewrite");
    assert_eq!(numbered_rewrite.apply("éé"), "<2>");
    let multibyte = loaded
        .configuration
        .segments
        .get("multibyte")
        .expect("multibyte segment");
    let multibyte_rewrite = multibyte.rewrite.as_ref().expect("multibyte rewrite");
    assert_eq!(multibyte_rewrite.apply("é😀"), "<2>");
}

/// What:
/// Checks a length token naming a group the pattern does not hold becomes a notice.
/// Why:
/// A missing group must be refused when the configuration is read,
/// just as a plain missing group is.
#[test]
fn an_unknown_length_group_is_refused_with_a_notice() {
    let config = r#"{
        "segments": {
            "bad-length": {
                "rewrite": {
                    "replace": "(?<digits>[0-9]+)",
                    "with": "${len:absent}"
                }
            }
        }
    }"#;
    let (_home, loaded): (TempDir, LoadedConfiguration) = load(&[("prompt.jsonc", config)]);
    let bad_length = loaded
        .configuration
        .segments
        .get("bad-length")
        .expect("bad-length segment");
    assert!(bad_length.rewrite.is_none());
    let notices: String = notices_text(&loaded);
    assert!(notices.contains("prompt.jsonc"), "{notices}");
    assert!(notices.contains("bad-length"), "{notices}");
    assert!(notices.contains("absent"), "{notices}");
    assert!(notices.contains("does not exist"), "{notices}");
}

/// What:
/// Checks every branch of template parsing and resolution.
/// Why:
/// A wrong template must become a notice and not reach a prompt.
#[test]
fn template_parsing_and_resolution_cover_each_form_and_mistake() {
    assert_eq!(
        parse_template("a$1-b").expect("parse $1 before a hyphen"),
        vec![
            TemplatePart::Literal(String::from("a")),
            TemplatePart::Group(String::from("1")),
            TemplatePart::Literal(String::from("-b")),
        ]
    );
    assert_eq!(
        parse_template("a$1b").expect("an unbraced name goes on through letters"),
        vec![
            TemplatePart::Literal(String::from("a")),
            TemplatePart::Group(String::from("1b")),
        ]
    );
    assert_eq!(
        parse_template("$$").expect("parse $$"),
        vec![TemplatePart::Literal(String::from("$"))]
    );
    assert_eq!(
        parse_template("$").expect("parse trailing $"),
        vec![TemplatePart::Literal(String::from("$"))]
    );
    assert_eq!(
        parse_template("$!").expect("parse a dollar before punctuation"),
        vec![TemplatePart::Literal(String::from("$!"))]
    );
    assert_eq!(
        parse_template("${name}").expect("parse a braced name"),
        vec![TemplatePart::Group(String::from("name"))]
    );
    assert_eq!(
        parse_template("${len:middle}").expect("parse a named length token"),
        vec![TemplatePart::GroupLength(String::from("middle"))]
    );
    assert_eq!(
        parse_template("${len:1}").expect("parse a numbered length token"),
        vec![TemplatePart::GroupLength(String::from("1"))]
    );
    assert_eq!(
        parse_template("${len}").expect("a braced name without the prefix stays a group"),
        vec![TemplatePart::Group(String::from("len"))]
    );
    assert_eq!(
        parse_template("é$1").expect("parse a multibyte literal"),
        vec![
            TemplatePart::Literal(String::from("é")),
            TemplatePart::Group(String::from("1")),
        ]
    );
    let empty: String = parse_template("${}").expect_err("empty ${} is wrong");
    assert!(empty.contains("empty"), "{empty}");
    let empty_length: String =
        parse_template("${len:}").expect_err("empty length group name is wrong");
    assert!(empty_length.contains("empty"), "{empty_length}");
    let unclosed: String = parse_template("${name").expect_err("unclosed ${ is wrong");
    assert!(unclosed.contains("unclosed"), "{unclosed}");
    let unclosed_length: String =
        parse_template("${len:middle").expect_err("unclosed length ${ is wrong");
    assert!(unclosed_length.contains("unclosed"), "{unclosed_length}");
    let pattern = regex::Regex::new("(?<digits>[0-9]+)").expect("compile a test pattern");
    assert_eq!(
        resolve_template_parts("$1$$", &pattern).expect("resolve $1 and $$"),
        vec![
            ResolvedTemplatePart::Group(1),
            ResolvedTemplatePart::Literal(String::from("$")),
        ]
    );
    let mask_pattern = regex::Regex::new("(?<first>.)(?<middle>.+)(?<last>.)")
        .expect("compile a mask-shaped test pattern");
    assert_eq!(
        resolve_template_parts("${len:middle}", &mask_pattern)
            .expect("resolve a named length token"),
        vec![ResolvedTemplatePart::GroupLength(2)]
    );
    assert_eq!(
        resolve_template_parts("${len:1}", &mask_pattern).expect("resolve a numbered length token"),
        vec![ResolvedTemplatePart::GroupLength(1)]
    );
    assert_eq!(
        resolve_template_parts("${len:0}", &mask_pattern).expect("the whole match has a length"),
        vec![ResolvedTemplatePart::GroupLength(0)]
    );
    let missing: String = resolve_template_parts("${absent}", &pattern).expect_err("unknown group");
    assert!(missing.contains("absent"), "{missing}");
    let missing_length: String =
        resolve_template_parts("${len:absent}", &pattern).expect_err("unknown length group");
    assert!(missing_length.contains("absent"), "{missing_length}");
    let too_big: String = resolve_template_parts("$9", &pattern).expect_err("no group 9");
    assert!(too_big.contains("9"), "{too_big}");
    let huge: String = resolve_template_parts("$999999999999999999999999", &pattern)
        .expect_err("a number too large to be a group");
    assert!(huge.contains("999999999999999999999999"), "{huge}");
    let huge_length: String = resolve_template_parts("${len:999999999999999999999999}", &pattern)
        .expect_err("a length number too large to be a group");
    assert!(
        huge_length.contains("999999999999999999999999"),
        "{huge_length}"
    );
    for hostile in [
        "${len: }",
        "${len:first:extra}",
        "${len:../first}",
        "${len:first\n}",
        "${len:$1}",
    ] {
        let error: String = resolve_template_parts(hostile, &mask_pattern)
            .expect_err("a hostile length group name is refused");
        assert!(error.contains("does not exist"), "{hostile}: {error}");
    }
}

/// What:
/// Checks a wrong account pattern hides the account as stars and names the file and rule.
/// Why:
/// The owner asked for stars of the same length and a notice that never holds the address.
#[test]
fn a_wrong_account_pattern_hides_the_account_and_names_file_and_rule() {
    let config = r#"{
        "segments": {
            "gcloud": {
                "rewrite": {
                    "value": "account",
                    "replace": "(",
                    "with": "${first}"
                }
            }
        }
    }"#;
    let (_home, loaded): (TempDir, LoadedConfiguration) = load(&[("prompt.jsonc", config)]);
    let folder: PathBuf = _home
        .path()
        .join("config")
        .join("monochromatic-dev")
        .join("async-prompt");
    let file_text: String = folder.join("prompt.jsonc").display().to_string();
    assert!(matches!(
        loaded.configuration.account_masking,
        AccountMasking::FailClosed
    ));
    let masked: String = loaded.configuration.mask_account(ACCOUNT);
    assert_eq!(masked, MASK_STAR.repeat(ACCOUNT.chars().count()));
    let notices: String = notices_text(&loaded);
    assert!(notices.contains(&file_text), "{notices}");
    assert!(notices.contains("gcloud"), "{notices}");
    assert!(!notices.contains(ACCOUNT), "{notices}");
}

/// What:
/// Checks an account rewrite that changes nothing or only adds text hides the account as stars
/// and names the file and rule.
/// Why:
/// A configuration cannot remove masking without saying so in a setting of its own,
/// so a rewrite that leaves the whole account readable must fail closed like a broken rewrite.
#[test]
fn an_account_rewrite_that_leaves_the_account_readable_shows_stars_and_names_file_and_rule() {
    // What:
    // The rewrites match the account and put back the text they matched,
    // alone or with other text beside it.
    // Why:
    // Every one would show the whole address without this guard.
    let cases: [(&str, &str); 6] = [
        (
            "spaces added inside",
            r#"{"value":"account","replace":"@","with":" @ "}"#,
        ),
        (
            "text added between all characters",
            r#"{"value":"account","replace":".","with":"$0-"}"#,
        ),
        (
            "a space added in front",
            r#"{"value":"account","replace":"^","with":" "}"#,
        ),
        (
            "text added on both sides",
            r#"{"value":"account","replace":"^.*$","with":"<$0>"}"#,
        ),
        (
            "empty match",
            r#"{"value":"account","replace":"^","with":""}"#,
        ),
        (
            "whole match put back",
            r#"{"value":"account","replace":".*","with":"$0"}"#,
        ),
    ];
    for (label, rewrite) in cases {
        // What:
        // `format!` builds the configuration file text around the case's rewrite.
        // Why:
        // Both cases need the same loader and checks with only the rewrite changed.
        let config: String = format!(r#"{{"segments":{{"gcloud":{{"rewrite":{rewrite}}}}}}}"#);
        // What:
        // `load` makes a disposable home with `prompt.jsonc` and returns the ready configuration.
        // Why:
        // The test reads the prepared masking state and its notices.
        let (home, loaded): (TempDir, LoadedConfiguration) = load(&[("prompt.jsonc", &config)]);
        // What:
        // The notice must name the exact file path the loader read.
        // Why:
        // The person finds the rule by its file and segment.
        let file_text: String = home
            .path()
            .join("config")
            .join("monochromatic-dev")
            .join("async-prompt")
            .join("prompt.jsonc")
            .display()
            .to_string();
        assert!(
            matches!(
                loaded.configuration.account_masking,
                AccountMasking::FailClosed
            ),
            "{label}"
        );
        // What:
        // `mask_account` must show one star for each character of the account.
        // Why:
        // The owner chose stars of the same length when a rewrite cannot mask.
        let masked: String = loaded.configuration.mask_account(ACCOUNT);
        assert_eq!(masked, MASK_STAR.repeat(ACCOUNT.chars().count()), "{label}");
        let notices: String = notices_text(&loaded);
        assert!(notices.contains(&file_text), "{label}: {notices}");
        assert!(notices.contains("gcloud"), "{label}: {notices}");
        assert!(!notices.contains(ACCOUNT), "{label}: {notices}");
    }
}

/// What:
/// Checks an unknown,
/// missing or wrong account rewrite value hides the account and names the file and rule.
/// Why:
/// The account must fail closed whichever part of the rewrite is wrong.
#[test]
fn an_unknown_missing_or_region_value_hides_the_account() {
    let cases: [(&str, &str); 3] = [
        (
            "unknown",
            r#"{"value":"project","replace":"(.)","with":"*"}"#,
        ),
        ("missing", r#"{"replace":"(.)","with":"*"}"#),
        ("region", r#"{"value":"region","replace":"(.)","with":"*"}"#),
    ];
    for (label, rewrite) in cases {
        let config: String = format!(r#"{{"segments":{{"gcloud":{{"rewrite":{rewrite}}}}}}}"#);
        let (_home, loaded): (TempDir, LoadedConfiguration) = load(&[("prompt.jsonc", &config)]);
        assert!(
            matches!(
                loaded.configuration.account_masking,
                AccountMasking::FailClosed
            ),
            "{label}"
        );
        assert_eq!(
            loaded.configuration.mask_account(ACCOUNT),
            MASK_STAR.repeat(ACCOUNT.chars().count()),
            "{label}"
        );
        let notices: String = notices_text(&loaded);
        assert!(notices.contains("prompt.jsonc"), "{label}: {notices}");
        assert!(notices.contains("gcloud"), "{label}: {notices}");
        assert!(!notices.contains(ACCOUNT), "{label}: {notices}");
    }
    let region_config = r#"{
        "segments": {
            "gcloud": {
                "rewrite": {
                    "value": "region",
                    "replace": "(.)",
                    "with": "*"
                }
            }
        }
    }"#;
    let (_home, region_loaded): (TempDir, LoadedConfiguration) =
        load(&[("prompt.jsonc", region_config)]);
    let gcloud = region_loaded
        .configuration
        .segments
        .get("gcloud")
        .expect("gcloud segment");
    let region_rewrite = gcloud.rewrite.as_ref().expect("region rewrite kept");
    assert_eq!(region_rewrite.value.as_deref(), Some(GCLOUD_REGION_VALUE));
}

/// What:
/// Checks a template naming a missing group hides the account and names the file and rule.
/// Why:
/// A template that would fail for every match is a broken mask.
#[test]
fn a_bad_account_template_hides_the_account_and_names_file_and_rule() {
    let config = r#"{
        "segments": {
            "gcloud": {
                "rewrite": {
                    "value": "account",
                    "replace": "(?<first>.)",
                    "with": "${missing}"
                }
            }
        }
    }"#;
    let (home, loaded): (TempDir, LoadedConfiguration) = load(&[("prompt.jsonc", config)]);
    let file_text: String = home
        .path()
        .join("config")
        .join("monochromatic-dev")
        .join("async-prompt")
        .join("prompt.jsonc")
        .display()
        .to_string();
    assert!(matches!(
        loaded.configuration.account_masking,
        AccountMasking::FailClosed
    ));
    assert_eq!(
        loaded.configuration.mask_account(ACCOUNT),
        MASK_STAR.repeat(ACCOUNT.chars().count())
    );
    let notices: String = notices_text(&loaded);
    assert!(notices.contains(&file_text), "{notices}");
    assert!(notices.contains("gcloud"), "{notices}");
    assert!(!notices.contains(ACCOUNT), "{notices}");
    let unclosed = r#"{
        "segments": {
            "gcloud": {
                "rewrite": {
                    "value": "account",
                    "replace": "(?<first>.)",
                    "with": "${first"
                }
            }
        }
    }"#;
    let (_home2, loaded2): (TempDir, LoadedConfiguration) = load(&[("prompt.jsonc", unclosed)]);
    assert_eq!(
        loaded2.configuration.mask_account(ACCOUNT),
        MASK_STAR.repeat(ACCOUNT.chars().count())
    );
    let missing_length = r#"{
        "segments": {
            "gcloud": {
                "rewrite": {
                    "value": "account",
                    "replace": "(?<first>.)",
                    "with": "${len:missing}"
                }
            }
        }
    }"#;
    let (_home3, loaded3): (TempDir, LoadedConfiguration) =
        load(&[("prompt.jsonc", missing_length)]);
    assert!(matches!(
        loaded3.configuration.account_masking,
        AccountMasking::FailClosed
    ));
    assert_eq!(
        loaded3.configuration.mask_account(ACCOUNT),
        MASK_STAR.repeat(ACCOUNT.chars().count())
    );
    let missing_length_notices: String = notices_text(&loaded3);
    assert!(
        missing_length_notices.contains("prompt.jsonc"),
        "{missing_length_notices}"
    );
    assert!(
        missing_length_notices.contains("gcloud"),
        "{missing_length_notices}"
    );
    assert!(
        missing_length_notices.contains("missing"),
        "{missing_length_notices}"
    );
    assert!(
        !missing_length_notices.contains(ACCOUNT),
        "{missing_length_notices}"
    );
}

/// What:
/// Checks a file that does not parse falls back to the default and hides the account as stars.
/// Why:
/// The account stays masked even when the file cannot be trusted.
#[test]
fn a_file_that_does_not_parse_falls_back_to_the_default_with_a_notice() {
    let (_default_home, default): (TempDir, LoadedConfiguration) = load(&[]);
    for bad in ["{not json", "[]", r#"{"unknown":true}"#] {
        let (home, loaded): (TempDir, LoadedConfiguration) = load(&[("prompt.jsonc", bad)]);
        assert_eq!(loaded.configuration.lines, default.configuration.lines);
        assert_eq!(
            loaded
                .configuration
                .segments
                .keys()
                .cloned()
                .collect::<Vec<String>>(),
            default
                .configuration
                .segments
                .keys()
                .cloned()
                .collect::<Vec<String>>()
        );
        assert!(matches!(
            loaded.configuration.account_masking,
            AccountMasking::FailClosed
        ));
        assert_eq!(
            loaded.configuration.mask_account(ACCOUNT),
            MASK_STAR.repeat(ACCOUNT.chars().count())
        );
        let file_text: String = home
            .path()
            .join("config")
            .join("monochromatic-dev")
            .join("async-prompt")
            .join("prompt.jsonc")
            .display()
            .to_string();
        let notices: String = notices_text(&loaded);
        assert!(notices.contains(&file_text), "{bad}: {notices}");
        assert!(notices.contains("gcloud"), "{bad}: {notices}");
        assert!(!notices.contains(ACCOUNT), "{bad}: {notices}");
    }
}

/// What:
/// Checks a file that is not valid UTF-8 falls back like one that does not parse.
/// Why:
/// A read failure must not stop the prompt or show the account.
#[test]
fn a_file_that_cannot_be_read_falls_back_to_the_default() {
    let (home, folder): (TempDir, PathBuf) = home_with_configuration(&[]);
    fs::write(folder.join("prompt.jsonc"), [0xff_u8, 0xfe_u8]).expect("write invalid UTF-8");
    let loaded: LoadedConfiguration =
        load_configuration_from_folder(&folder).expect("load folder with an unreadable file");
    assert!(matches!(
        loaded.configuration.account_masking,
        AccountMasking::FailClosed
    ));
    assert_eq!(
        loaded.configuration.mask_account(ACCOUNT),
        MASK_STAR.repeat(ACCOUNT.chars().count())
    );
    let notices: String = notices_text(&loaded);
    assert!(notices.contains("prompt.jsonc"), "{notices}");
    assert!(notices.contains("gcloud"), "{notices}");
    assert!(!notices.contains(ACCOUNT), "{notices}");
    drop(home);
}

/// What:
/// Checks a person's file changes only what it names.
/// Why:
/// The default stays in place field by field,
/// while a named field replaces its default.
#[test]
fn a_person_file_changes_only_what_it_names() {
    let config = r#"{
        "segments": {
            "zig": {
                "when-folder-has": ["build.zig", "build.zig.zon"]
            },
            "bun": {
                "cut": "end"
            }
        }
    }"#;
    let (_home, loaded): (TempDir, LoadedConfiguration) = load(&[("prompt.jsonc", config)]);
    assert_eq!(loaded.notices.len(), 1, "{:?}", loaded.notices);
    let notice: String = notices_text(&loaded);
    assert!(notice.contains("prompt.jsonc"), "{notice}");
    assert!(notice.contains("bun"), "{notice}");
    assert!(notice.contains("cut"), "{notice}");
    let zig = loaded
        .configuration
        .segments
        .get("zig")
        .expect("zig segment");
    let names: Vec<&str> = zig
        .switches
        .files
        .iter()
        .map(|entry| return entry.name.as_str())
        .collect();
    assert_eq!(names, vec!["build.zig", "build.zig.zon"]);
    let zig_run = zig.run.as_ref().expect("default zig run kept");
    assert_eq!(zig_run.as_slice(), ["zig", "version"]);
    assert!(zig.rewrite.is_some(), "default zig rewrite kept");
    let bun = loaded
        .configuration
        .segments
        .get("bun")
        .expect("bun segment");
    let bun_run = bun.run.as_ref().expect("bun run kept");
    assert_eq!(bun_run.as_slice(), ["bun", "--version"]);
    assert_eq!(
        loaded.configuration.mask_account(ACCOUNT),
        expected_mask(ACCOUNT)
    );
    let lines_only = r#"{"lines":[{"start":["folder"]}]}"#;
    let (_home2, lines_loaded): (TempDir, LoadedConfiguration) =
        load(&[("prompt.jsonc", lines_only)]);
    assert_eq!(
        lines_loaded.configuration.lines,
        vec![LineLayout {
            start: vec![String::from("folder")],
            end: Vec::new(),
        }]
    );
    assert!(lines_loaded.configuration.segments.contains_key("gcloud"));
}

/// What:
/// Checks all four switch lists and exclusions,
/// plus empty entries becoming notices.
/// Why:
/// The owner chose file names,
/// extensions,
/// folder names,
/// environment variables and names whose presence turns the segment off.
#[test]
fn declared_switches_keep_names_exclusions_and_report_empty_entries() {
    let config = r#"{
        "segments": {
            "tool": {
                "when-folder-has": ["marker", "!blocked"],
                "when-folder-has-extension": ["rs", "!ts"],
                "when-folder-has-folder": ["node_modules"],
                "when-env": ["VIRTUAL_ENV", "!CI"],
                "run": ["tool", "--version"],
                "output-pattern": "^tool\\s+(\\S+)"
            },
            "empty": {
                "when-folder-has": ["", "!", "kept"]
            }
        }
    }"#;
    let (_home, loaded): (TempDir, LoadedConfiguration) = load(&[("prompt.jsonc", config)]);
    let tool = loaded
        .configuration
        .segments
        .get("tool")
        .expect("tool segment");
    let file_switches: Vec<(&str, bool)> = tool
        .switches
        .files
        .iter()
        .map(|entry| return (entry.name.as_str(), entry.turns_off))
        .collect();
    assert_eq!(file_switches, vec![("marker", false), ("blocked", true)]);
    let extension_switches: Vec<(&str, bool)> = tool
        .switches
        .extensions
        .iter()
        .map(|entry| return (entry.name.as_str(), entry.turns_off))
        .collect();
    assert_eq!(extension_switches, vec![("rs", false), ("ts", true)]);
    assert_eq!(tool.switches.folders[0].name, "node_modules");
    let environment_switches: Vec<(&str, bool)> = tool
        .switches
        .environment
        .iter()
        .map(|entry| return (entry.name.as_str(), entry.turns_off))
        .collect();
    assert_eq!(
        environment_switches,
        vec![("VIRTUAL_ENV", false), ("CI", true)]
    );
    let output = tool.output_pattern.as_ref().expect("tool output pattern");
    assert_eq!(output.value_in("tool 4.5.6").as_deref(), Some("4.5.6"));
    assert_eq!(output.value_in("other 4.5.6"), None);
    let empty = loaded
        .configuration
        .segments
        .get("empty")
        .expect("empty segment");
    let kept_switches: Vec<(&str, bool)> = empty
        .switches
        .files
        .iter()
        .map(|entry| return (entry.name.as_str(), entry.turns_off))
        .collect();
    assert_eq!(kept_switches, vec![("kept", false)]);
    let notices: String = notices_text(&loaded);
    assert!(notices.contains("switch entry \"\""), "{notices}");
    assert!(notices.contains("switch entry \"!\""), "{notices}");
    assert!(notices.contains("prompt.jsonc"), "{notices}");
    assert!(notices.contains("empty"), "{notices}");
}

/// What:
/// Checks the output pattern keeps its first group or its whole match,
/// and that invalid commands and patterns become notices.
/// Why:
/// A declared segment must keep a program name and a pattern that compiles.
#[test]
fn declared_run_and_output_pattern_are_checked() {
    let valid = r#"{
        "segments": {
            "whole": {
                "run": ["whole"],
                "output-pattern": "tool"
            }
        }
    }"#;
    let (_home, loaded): (TempDir, LoadedConfiguration) = load(&[("prompt.jsonc", valid)]);
    let whole = loaded
        .configuration
        .segments
        .get("whole")
        .expect("whole segment");
    let pattern = whole.output_pattern.as_ref().expect("whole pattern");
    assert_eq!(pattern.value_in("tool x").as_deref(), Some("tool"));
    let invalid = r#"{
        "segments": {
            "empty-run": { "run": [] },
            "empty-program": { "run": [""] },
            "bad-output": { "output-pattern": "(" }
        }
    }"#;
    let (_home2, loaded2): (TempDir, LoadedConfiguration) = load(&[("prompt.jsonc", invalid)]);
    let empty_run = loaded2
        .configuration
        .segments
        .get("empty-run")
        .expect("empty-run segment");
    assert!(empty_run.run.is_none());
    let empty_program = loaded2
        .configuration
        .segments
        .get("empty-program")
        .expect("empty-program segment");
    assert!(empty_program.run.is_none());
    let bad_output = loaded2
        .configuration
        .segments
        .get("bad-output")
        .expect("bad-output segment");
    assert!(bad_output.output_pattern.is_none());
    let notices: String = notices_text(&loaded2);
    assert!(notices.contains("run needs a program name"), "{notices}");
    assert!(notices.contains("does not compile"), "{notices}");
    assert!(notices.contains("empty-run"), "{notices}");
    assert!(notices.contains("empty-program"), "{notices}");
    assert!(notices.contains("bad-output"), "{notices}");
}

/// What:
/// Checks an invalid rewrite on another segment becomes a notice and leaves it without a rewrite.
/// Why:
/// A declared segment must not keep a pattern that cannot run,
/// while the account masking stays intact.
#[test]
fn bad_rewrites_on_other_segments_become_notices() {
    let config = r#"{
        "segments": {
            "bad-pattern": {
                "rewrite": { "replace": "(", "with": "x" }
            },
            "bad-value": {
                "rewrite": { "value": "part", "replace": "(.)", "with": "x" }
            }
        }
    }"#;
    let (_home, loaded): (TempDir, LoadedConfiguration) = load(&[("prompt.jsonc", config)]);
    let bad_pattern = loaded
        .configuration
        .segments
        .get("bad-pattern")
        .expect("bad-pattern segment");
    assert!(bad_pattern.rewrite.is_none());
    let bad_value = loaded
        .configuration
        .segments
        .get("bad-value")
        .expect("bad-value segment");
    assert!(bad_value.rewrite.is_none());
    let notices: String = notices_text(&loaded);
    assert!(notices.contains("does not compile"), "{notices}");
    assert!(notices.contains("has one value"), "{notices}");
    assert!(notices.contains("prompt.jsonc"), "{notices}");
    assert!(!notices.contains(ACCOUNT), "{notices}");
    assert_eq!(
        loaded.configuration.mask_account(ACCOUNT),
        expected_mask(ACCOUNT)
    );
}

/// What:
/// Checks the explicit unmask setting shows the account,
/// while false keeps the mask and another segment is told it does not belong there.
/// Why:
/// Masking may be removed only by saying so in a setting of its own.
#[test]
fn unmask_account_setting_is_explicit_and_belongs_to_gcloud() {
    let unmask = r#"{"segments":{"gcloud":{"unmask-account":true}}}"#;
    let (home, loaded): (TempDir, LoadedConfiguration) = load(&[("prompt.jsonc", unmask)]);
    assert!(matches!(
        loaded.configuration.account_masking,
        AccountMasking::Unmasked
    ));
    assert_eq!(loaded.configuration.mask_account(ACCOUNT), ACCOUNT);
    let file_text: String = home
        .path()
        .join("config")
        .join("monochromatic-dev")
        .join("async-prompt")
        .join("prompt.jsonc")
        .display()
        .to_string();
    let notices: String = notices_text(&loaded);
    assert!(!notices.contains(&file_text), "{notices}");
    let keep_mask = r#"{"segments":{"gcloud":{"unmask-account":false}}}"#;
    let (_home2, kept): (TempDir, LoadedConfiguration) = load(&[("prompt.jsonc", keep_mask)]);
    assert!(matches!(
        kept.configuration.account_masking,
        AccountMasking::Rewrite(_)
    ));
    assert_eq!(
        kept.configuration.mask_account(ACCOUNT),
        expected_mask(ACCOUNT)
    );
    let wrong_segment = r#"{"segments":{"zig":{"unmask-account":false}}}"#;
    let (_home3, wrong): (TempDir, LoadedConfiguration) = load(&[("prompt.jsonc", wrong_segment)]);
    let wrong_notices: String = notices_text(&wrong);
    assert!(wrong_notices.contains("zig"), "{wrong_notices}");
    assert!(wrong_notices.contains("unmask-account"), "{wrong_notices}");
    assert_eq!(
        wrong.configuration.mask_account(ACCOUNT),
        expected_mask(ACCOUNT)
    );
}

/// What:
/// Checks that a notice with and without a rule words its line.
/// Why:
/// Both kinds appear when a file fails and when a segment setting fails.
#[test]
fn notices_name_the_file_and_rule_when_there_is_one() {
    let with_rule = async_prompt::reading_the_configuration::configuration_mistakes::Notice {
        path: PathBuf::from("/example/prompt.jsonc"),
        rule: Some(String::from("segment \"gcloud\"")),
        message: String::from("something is wrong"),
    };
    assert_eq!(
        with_rule.text(),
        "/example/prompt.jsonc: segment \"gcloud\": something is wrong"
    );
    let without_rule = async_prompt::reading_the_configuration::configuration_mistakes::Notice {
        path: PathBuf::from("/example/prompt.jsonc"),
        rule: None,
        message: String::from("not valid .jsonc"),
    };
    assert_eq!(
        without_rule.text(),
        "/example/prompt.jsonc: not valid .jsonc"
    );
}

/// What:
/// A configuration that still names `cut` gets a notice and is otherwise read.
/// Why:
/// The setting was removed because segments wrap,
/// while old files keep working with one notice.
#[test]
fn a_configuration_naming_cut_gets_a_notice_and_is_otherwise_read() {
    let config = r#"{
        "lines": [{"start": ["folder"], "end": []}],
        "segments": {
            "git-branch": {"cut": "start"}
        }
    }"#;
    let (_home, loaded): (TempDir, LoadedConfiguration) = load(&[("prompt.jsonc", config)]);
    let notice: String = notices_text(&loaded);
    assert!(notice.contains("prompt.jsonc"), "{notice}");
    assert!(notice.contains("git-branch"), "{notice}");
    assert!(notice.contains("cut"), "{notice}");
    assert_eq!(
        loaded.configuration.lines,
        vec![LineLayout {
            start: vec![String::from("folder")],
            end: Vec::new(),
        }]
    );
    assert!(loaded.configuration.segments.contains_key("gcloud"));
}
