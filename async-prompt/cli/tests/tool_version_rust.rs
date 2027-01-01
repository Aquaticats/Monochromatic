#![cfg(unix)]

//! What:
//! Tests what the Rust version reader returns against Starship 1.28.0's rules:
//! a direct compiler's verbose report,
//! a rustup proxy's toolchain selection and installed toolchain folder,
//! the manual page version and its fallback,
//! and `rustup run` for an uninstalled toolchain.
//! Why:
//! Every command is a stand-in under a disposable folder,
//! every environment is a snapshot,
//! and the test never reads this machine's own toolchains or home.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/tool_version_rust.test.ts
//! ```

use monochromatic_empty_home as _;

mod tool_version_fixtures;

/// Import the function under test and its answer type.
/// What:
/// `read_rust_tool_version` reads the three Rust format values for one prompt,
/// and `RustToolVersion` holds them.
/// Why:
/// Every test here calls that one function and compares this answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RustToolVersion, readRustToolVersion } from '../src/reading_the_tool_versions_of_rust_python_and_java/reading_the_rust_version.ts';
/// ```
use async_prompt::reading_the_tool_versions_of_rust_python_and_java::reading_the_rust_version::{
    RustToolVersion,
    read_rust_tool_version,
};

/// Import the command runner.
/// What:
/// `ToolCommands` starts every stand-in command as a child its caller can end.
/// Why:
/// The Rust reader takes one of these around its commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ToolCommands } from '../src/reading_the_tool_versions_of_rust_python_and_java/running_a_tool_command.ts';
/// ```
use async_prompt::reading_the_tool_versions_of_rust_python_and_java::running_a_tool_command::ToolCommands;

/// Import the machine view type.
/// What:
/// `MachineThePromptRunsOn` holds the environment snapshot for the reader.
/// Why:
/// Tests build snapshots through the shared fixture helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MachineThePromptRunsOn } from '@monochromatic-dev/async-prompt/reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use async_prompt::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// Import the file functions.
/// What:
/// `fs` creates hard links and checks that a marker file is absent.
/// Why:
/// A proxy test hard-links its manager and compiler and checks the unsafe marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { existsSync, linkSync } from 'node:fs';
/// ```
use std::fs;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a borrowed file path and `PathBuf` an owned one.
/// Why:
/// Fixture helpers return owned paths and the reader takes borrowed ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the shared fixtures.
/// What:
/// The helpers make disposable folders,
/// stand-in programs,
/// environment snapshots and shell-quoted text.
/// Why:
/// Each test uses its own folder and snapshot and never touches this machine's home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scratch, ... } from './tool_version_fixtures/mod.ts';
/// ```
use crate::tool_version_fixtures::{
    DisposableFolder,
    scratch,
    shell_quote,
};

/// The default host triple a fixture's settings file names,
/// so toolchain lookup needs no guess of the real machine.
const FIXTURE_HOST_TRIPLE: &str = "x86_64-unknown-linux-gnu";

/// What:
/// Builds the body of a stand-in `rustc` that refuses to run without Starship's protections.
/// Why:
/// Starship's tests make the stand-in fail if `RUSTUP_AUTO_INSTALL` is not `0`
/// or the toolchain is not a `starship-probe-…` name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function protectedProbeBody(response: string): string { ... }
/// ```
fn protected_probe_body(response: &str) -> String {
    // What:
    // The script tests the toolchain variable's prefix and length, then the auto-install variable.
    // `: > file` creates the unsafe marker when a check fails.
    // Why:
    // A failure records that the compiler ran without Starship's precautions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!probe.startsWith('starship-probe-') || probe.length !== 47) { writeFileSync(marker, ''); exit(1); }
    // if (process.env.RUSTUP_AUTO_INSTALL !== '0') { writeFileSync(marker, ''); exit(1); }
    // ```
    return format!(
        "case \"$RUSTUP_TOOLCHAIN\" in\n  starship-probe-*) ;;\n  *) : > \"$UNSAFE_MARKER\"; exit 1 ;;\nesac\nif [ \"${{#RUSTUP_TOOLCHAIN}}\" -ne 47 ]; then : > \"$UNSAFE_MARKER\"; exit 1; fi\nif [ \"$RUSTUP_AUTO_INSTALL\" != 0 ]; then : > \"$UNSAFE_MARKER\"; exit 1; fi\n{response}"
    );
}

/// What:
/// Writes a stand-in compiler in a fixture's `bin` folder.
/// Why:
/// A direct compiler test needs one executable named `rustc` on the snapshot's `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeCompiler(fixture: DisposableFolder, body: string): PathBuf {
///   return fixture.writeProgram('bin/rustc', body);
/// }
/// ```
fn write_compiler(
    fixture: &DisposableFolder,
    body: &str,
) -> PathBuf {
    return fixture.write_program("bin/rustc", body);
}

/// What:
/// Installs an executable file and a manual page in one toolchain folder.
/// Why:
/// The manual-page route needs `bin/rustc` to exist and the `.TH RUSTC` header to carry a version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installToolchainWithManPage(
///   fixture: DisposableFolder,
///   rustupHome: string,
///   folderName: string,
///   version: string,
/// ): void {
///   fixture.writeProgram(`${rustupHome}/toolchains/${folderName}/bin/rustc`, 'exit 99\n');
///   fixture.write(`${rustupHome}/toolchains/${folderName}/share/man/man1/rustc.1`,
///     `.TH RUSTC "1" "July 2024" "rustc ${version} (abcdef123 2024-07-01)" "User Commands"\n`);
/// }
/// ```
fn install_toolchain_with_man_page(
    fixture: &DisposableFolder,
    rustup_home_relative: &str,
    folder_name: &str,
    version: &str,
) {
    // What:
    // `format!` builds the relative compiler path inside the fixture's toolchains folder.
    // Why:
    // `fs::is_file` in the reader only needs the file to exist; `exit 99` proves it was not run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rustcPath = `${rustupHome}/toolchains/${folderName}/bin/rustc`;
    // fixture.writeProgram(rustcPath, 'exit 99\n');
    // ```
    let compiler_relative: String =
        format!("{rustup_home_relative}/toolchains/{folder_name}/bin/rustc");
    fixture.write_program(&compiler_relative, "exit 99\n");
    // What:
    // `format!` builds the manual page text with the version in the header's quoted field.
    // Why:
    // The reader scans that header for a version starting with a digit and ending with `)`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const manText = `.TH RUSTC "1" "July 2024" "rustc ${version} (abcdef123 2024-07-01)" "User Commands"\n`;
    // fixture.write(`${rustupHome}/toolchains/${folderName}/share/man/man1/rustc.1`, manText);
    // ```
    let manual_page_text: String = format!(
        ".TH RUSTC \"1\" \"July 2024\" \"rustc {version} (abcdef123 2024-07-01)\" \"User Commands\"\n"
    );
    let manual_page_relative: String =
        format!("{rustup_home_relative}/toolchains/{folder_name}/share/man/man1/rustc.1");
    fixture.write(&manual_page_relative, &manual_page_text);
}

/// What:
/// Writes a manager script and hard-links it as `bin/rustc`,
/// turning `rustc` into a rustup proxy.
/// Why:
/// Starship recognises a proxy by matching file identity between `rustc` and a `rustup` candidate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeProxy(fixture: DisposableFolder, managerBody: string): void {
///   const manager = fixture.writeProgram('bin/rustup', managerBody);
///   linkSync(manager, fixture.path().join('bin', 'rustc'));
/// }
/// ```
fn make_proxy(
    fixture: &DisposableFolder,
    manager_body: &str,
) {
    // What:
    // `write_program` writes the manager script and marks it executable.
    // Why:
    // The manager file is the inode the hard-linked `rustc` shares.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const manager = fixture.writeProgram('bin/rustup', managerBody);
    // ```
    let manager_path: PathBuf = fixture.write_program("bin/rustup", manager_body);
    // What:
    // `fs::hard_link` creates a second directory entry for the same file.
    // Why:
    // The reader compares device and inode numbers, so a hard link is a proxy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // linkSync(manager, fixture.path().join('bin', 'rustc'));
    // ```
    fs::hard_link(&manager_path, fixture.path().join("bin").join("rustc"))
        .expect("hard-link the proxy compiler");
}

/// What:
/// Builds the settings file text a proxy fixture writes.
/// Why:
/// Different selection tests need different default toolchains,
/// overrides and versions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settingsText(version: string, defaultToolchain?: string, hostTriple?: string, overrides?: [string, string][]): string { ... }
/// ```
fn settings_text(
    version: &str,
    default_toolchain: Option<&str>,
    host_triple: Option<&str>,
    overrides: &[(&str, &str)],
) -> String {
    // What:
    // `String::new()` makes an empty growable text, and `push_str` appends each TOML line.
    // Why:
    // The script builds a settings document from optional fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = '';
    // ```
    let mut text: String = String::new();
    // `.push_str` and `format!` add the version line.
    text.push_str(&format!("version = \"{version}\"\n"));
    // `if let Some(toolchain)` appends the default toolchain when one was given.
    if let Some(toolchain) = default_toolchain {
        text.push_str(&format!("default_toolchain = \"{toolchain}\"\n"));
    }
    // The same for the host triple.
    if let Some(triple) = host_triple {
        text.push_str(&format!("default_host_triple = \"{triple}\"\n"));
    }
    text.push_str("[overrides]\n");
    // What:
    // `for (folder, toolchain) in overrides` emits one quoted TOML key per override.
    // Why:
    // Starship reads the overrides table keyed by folder path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [folder, toolchain] of overrides) text += `"${folder}" = "${toolchain}"\n`;
    // ```
    for (folder, toolchain) in overrides {
        text.push_str(&format!("\"{folder}\" = \"{toolchain}\"\n"));
    }
    return text;
}

/// What:
/// Runs `read_rust_tool_version` with a fixture snapshot whose PATH is its `bin` folder.
/// Why:
/// All Rust tests use the same snapshot shape:
/// fixture `PATH`,
/// fixture `HOME`,
/// optional `RUSTUP_HOME`,
/// and optional extra variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readWith(fixture: DisposableFolder, work: string, extra: [string, string][]): RustToolVersion {
///   const machine = fixture.machineWithPath(fixture.path().join('bin'), extra);
///   return readRustToolVersion(work, machine, ToolCommands.fromMachine(machine));
/// }
/// ```
fn read_with(
    fixture: &DisposableFolder,
    work: &Path,
    extra_variables: &[(&str, &str)],
) -> RustToolVersion {
    // What:
    // `.join("bin")` builds the fixture's own stand-in folder.
    // Why:
    // The snapshot's PATH points only there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bin = join(fixture.path(), 'bin');
    // ```
    let bin_folder: PathBuf = fixture.path().join("bin");
    // The machine snapshot holds the fixture PATH and the extra variables.
    let machine: MachineThePromptRunsOn = fixture.machine_with_path(&bin_folder, extra_variables);
    // `ToolCommands::from_machine` copies the snapshot's variables for child starts.
    let commands: ToolCommands = ToolCommands::from_machine(&machine);
    return read_rust_tool_version(work, &machine, &commands);
}

/// A direct compiler's verbose report fills all three variables,
/// and the compiler receives the probe toolchain and `RUSTUP_AUTO_INSTALL=0`.
#[test]
fn a_direct_compiler_answers_with_its_verbose_report_and_precautions() {
    let fixture: DisposableFolder = scratch("rust-direct");
    let work: PathBuf = fixture.dir("work");
    let unsafe_marker: PathBuf = fixture.path().join("unsafe");
    let marker_path_text: String = unsafe_marker
        .to_str()
        .expect("unsafe marker path is UTF-8")
        .to_owned();
    let body: String = protected_probe_body(
        "printf 'rustc 1.90.0-nightly\\nbinary: rustc\\nrelease: 1.90.0-nightly\\nhost: x86_64-unknown-linux-gnu\\n'\n",
    );
    write_compiler(&fixture, &body);
    let answer: RustToolVersion = read_with(
        &fixture,
        &work,
        &[
            ("HOME", fixture.home().to_str().expect("home path")),
            ("UNSAFE_MARKER", &marker_path_text),
        ],
    );
    assert_eq!(answer.version, Some(String::from("v1.90.0-nightly")));
    assert_eq!(answer.numeric_version, Some(String::from("v1.90.0")));
    assert_eq!(
        answer.toolchain,
        Some(String::from("x86_64-unknown-linux-gnu"))
    );
    assert!(
        !unsafe_marker.exists(),
        "the probe ran with both precautions"
    );
}

/// A compiler whose query fails with a failing status gives no version or toolchain.
#[test]
fn a_failing_compiler_gives_no_result() {
    let fixture: DisposableFolder = scratch("rust-failing");
    let work: PathBuf = fixture.dir("work");
    let marker_path_text: String = fixture
        .path()
        .join("unsafe")
        .to_str()
        .expect("unsafe marker path is UTF-8")
        .to_owned();
    let body: String = protected_probe_body("printf 'compiler failed\\n' >&2\nexit 1\n");
    write_compiler(&fixture, &body);
    let answer: RustToolVersion = read_with(
        &fixture,
        &work,
        &[
            ("HOME", fixture.home().to_str().expect("home path")),
            ("UNSAFE_MARKER", &marker_path_text),
        ],
    );
    assert_eq!(answer, RustToolVersion::default());
}

/// A verbose report missing `release:` or `host:` gives no version.
#[test]
fn an_incomplete_verbose_report_gives_no_version() {
    let fixture: DisposableFolder = scratch("rust-incomplete-verbose");
    let work: PathBuf = fixture.dir("work");
    let marker_path_text: String = fixture
        .path()
        .join("unsafe")
        .to_str()
        .expect("unsafe marker path is UTF-8")
        .to_owned();
    let body: String = protected_probe_body("printf 'rustc 1.90.0-nightly\\n'\n");
    write_compiler(&fixture, &body);
    let answer: RustToolVersion = read_with(
        &fixture,
        &work,
        &[
            ("HOME", fixture.home().to_str().expect("home path")),
            ("UNSAFE_MARKER", &marker_path_text),
        ],
    );
    assert_eq!(answer.version, None);
    assert_eq!(answer.numeric_version, None);
    assert_eq!(answer.toolchain, None);
}

/// The last `release:` and `host:` lines of a verbose report win.
#[test]
fn the_last_verbose_release_and_host_lines_win() {
    let fixture: DisposableFolder = scratch("rust-last-verbose");
    let work: PathBuf = fixture.dir("work");
    let marker_path_text: String = fixture
        .path()
        .join("unsafe")
        .to_str()
        .expect("unsafe marker path is UTF-8")
        .to_owned();
    let body: String = protected_probe_body(
        "printf 'rustc 1.0.0\\nrelease: 1.0.0\\nrelease: 1.2.3-nightly\\nhost: first-host\\nhost: second-host\\n'\n",
    );
    write_compiler(&fixture, &body);
    let answer: RustToolVersion = read_with(
        &fixture,
        &work,
        &[
            ("HOME", fixture.home().to_str().expect("home path")),
            ("UNSAFE_MARKER", &marker_path_text),
        ],
    );
    assert_eq!(answer.version, Some(String::from("v1.2.3-nightly")));
    assert_eq!(answer.numeric_version, Some(String::from("v1.2.3")));
    assert_eq!(answer.toolchain, Some(String::from("second-host")));
}

/// A rustup proxy's installed toolchain answers from its manual page without running its compiler.
#[test]
fn a_proxy_reads_an_installed_toolchain_manual_page() {
    let fixture: DisposableFolder = scratch("rust-proxy-manpage");
    let work: PathBuf = fixture.dir("work");
    let rustup_home: PathBuf = fixture.dir("rustup-home");
    let unsafe_marker: PathBuf = fixture.path().join("unsafe");
    let marker_script_text: String =
        shell_quote(unsafe_marker.to_str().expect("unsafe marker path is UTF-8"));
    let settings: String = settings_text("12", Some("stable"), Some(FIXTURE_HOST_TRIPLE), &[]);
    fixture.write("rustup-home/settings.toml", &settings);
    install_toolchain_with_man_page(
        &fixture,
        "rustup-home",
        "stable-x86_64-unknown-linux-gnu",
        "1.80.0",
    );
    make_proxy(&fixture, &format!(": > {marker_script_text}\nexit 1\n"));
    let answer: RustToolVersion = read_with(
        &fixture,
        &work,
        &[
            ("HOME", fixture.home().to_str().expect("home path")),
            (
                "RUSTUP_HOME",
                rustup_home.to_str().expect("rustup home path"),
            ),
        ],
    );
    assert_eq!(answer.version, Some(String::from("v1.80.0")));
    assert_eq!(answer.numeric_version, Some(String::from("v1.80.0")));
    assert_eq!(answer.toolchain, Some(String::from("stable")));
    assert!(
        !unsafe_marker.exists(),
        "the manager script was never started"
    );
}

/// A selected toolchain without a manual page runs its own compiler with the precautions.
#[test]
fn a_proxy_runs_an_installed_toolchain_compiler_without_a_manual_page() {
    let fixture: DisposableFolder = scratch("rust-proxy-compiler");
    let work: PathBuf = fixture.dir("work");
    let rustup_home: PathBuf = fixture.dir("rustup-home");
    let unsafe_marker: PathBuf = fixture.path().join("unsafe");
    let marker_script_text: String =
        shell_quote(unsafe_marker.to_str().expect("unsafe marker path is UTF-8"));
    let marker_path_text: String = unsafe_marker
        .to_str()
        .expect("unsafe marker path is UTF-8")
        .to_owned();
    let settings: String = settings_text("12", None, None, &[]);
    fixture.write("rustup-home/settings.toml", &settings);
    fixture.write(
        "rustup-home/toolchains/nightly/bin/rustc",
        "#!/bin/sh\nif [ \"$RUSTUP_TOOLCHAIN\" != nightly ]; then : > \"$UNSAFE_MARKER\"; exit 1; fi\nif [ \"$RUSTUP_AUTO_INSTALL\" != 0 ]; then : > \"$UNSAFE_MARKER\"; exit 1; fi\nif [ \"$1\" != --version ]; then : > \"$UNSAFE_MARKER\"; exit 1; fi\nprintf 'rustc 1.90.0-nightly\\n'\n",
    );
    tool_version_fixtures::make_executable(
        &fixture
            .path()
            .join("rustup-home/toolchains/nightly/bin/rustc"),
    );
    make_proxy(&fixture, &format!(": > {marker_script_text}\nexit 1\n"));
    let answer: RustToolVersion = read_with(
        &fixture,
        &work,
        &[
            ("HOME", fixture.home().to_str().expect("home path")),
            (
                "RUSTUP_HOME",
                rustup_home.to_str().expect("rustup home path"),
            ),
            ("RUSTUP_TOOLCHAIN", "nightly"),
            ("UNSAFE_MARKER", &marker_path_text),
        ],
    );
    assert_eq!(answer.version, Some(String::from("v1.90.0-nightly")));
    assert_eq!(answer.numeric_version, Some(String::from("v1.90.0")));
    assert_eq!(answer.toolchain, Some(String::from("nightly")));
    assert!(!unsafe_marker.exists());
}

/// What:
/// One selection scenario's inputs and expected answer.
/// Why:
/// The precedence test runs several scenarios with the same fixture shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SelectionScenario = { name: string; environmentToolchain?: string; defaultToolchain?: string; overrideForWork?: string; toolchainFile?: string };
/// ```
struct SelectionScenario {
    /// The test folder's name.
    name: &'static str,
    /// The `RUSTUP_TOOLCHAIN` snapshot variable,
    /// when set.
    environment_toolchain: Option<&'static str>,
    /// The settings file's `default_toolchain`,
    /// when set.
    default_toolchain: Option<&'static str>,
    /// The settings override that applies to this working folder,
    /// when set.
    override_for_work: Option<&'static str>,
    /// The `rust-toolchain` file's contents,
    /// when the file is written.
    toolchain_file: Option<&'static str>,
}

/// What:
/// Runs one selection scenario against installed manual-page toolchains of distinct versions.
/// Why:
/// The chosen toolchain shows through its unique version,
/// proving which source won.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runSelectionScenario(scenario: SelectionScenario): RustToolVersion { ... }
/// ```
fn run_selection_scenario(scenario: &SelectionScenario) -> RustToolVersion {
    // What:
    // `scratch(scenario.name)` makes a fresh disposable folder for this scenario.
    // Why:
    // Each scenario changes settings and toolchain files independently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = scratch(scenario.name);
    // ```
    let fixture: DisposableFolder = scratch(scenario.name);
    // The working folder is `<fixture>/project`.
    let work: PathBuf = fixture.dir("project");
    // `rustup-home` is the fixture's own rustup data folder.
    let rustup_home: PathBuf = fixture.dir("rustup-home");
    // What:
    // The five toolchain names each get a distinct manual-page version.
    // Why:
    // The returned version identifies which source Starship selected.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const installed = [['from-environment', '1.1.0'], ['from-directory', '1.2.0'], ['from-file', '1.3.0'], ['from-settings', '1.4.0'], ['from-rustup', '1.5.0']];
    // ```
    let installed: &[(&str, &str)] = &[
        ("from-environment", "1.1.0"),
        ("from-directory", "1.2.0"),
        ("from-file", "1.3.0"),
        ("from-settings", "1.4.0"),
        ("from-rustup", "1.5.0"),
    ];
    // `for (name, version) in installed` installs one toolchain's manual page per name.
    for (name, version) in installed {
        install_toolchain_with_man_page(&fixture, "rustup-home", name, version);
    }
    // What:
    // `work_text` is the working folder's UTF-8 text for the settings override key.
    // Why:
    // The override table is keyed by the folder path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workText = work.toString();
    // ```
    let work_text: &str = work.to_str().expect("work path is UTF-8");
    // What:
    // `override_entries` is empty or holds the one override for this working folder.
    // Why:
    // A scenario without an override tests the next source.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const overrides = scenario.overrideForWork ? [[workText, scenario.overrideForWork]] : [];
    // ```
    let override_pairs: Vec<(&str, &str)> = match scenario.override_for_work {
        Some(name) => vec![(work_text, name)],
        None => Vec::new(),
    };
    // What:
    // `settings_text` builds the settings document from the scenario's fields.
    // Why:
    // Starship reads these fields from `settings.toml`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const settings = settingsText('12', scenario.defaultToolchain, FIXTURE_HOST_TRIPLE, overrides);
    // ```
    let settings: String = settings_text(
        "12",
        scenario.default_toolchain,
        Some(FIXTURE_HOST_TRIPLE),
        &override_pairs,
    );
    fixture.write("rustup-home/settings.toml", &settings);
    // What:
    // `if let Some(contents)` writes the scenario's `rust-toolchain` file when it names one.
    // Why:
    // A scenario without a file tests the settings and rustup-default sources.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (scenario.toolchainFile !== undefined) writeFileSync(join(work, 'rust-toolchain'), scenario.toolchainFile);
    // ```
    if let Some(contents) = scenario.toolchain_file {
        fixture.write("project/rust-toolchain", contents);
    }
    // What:
    // The manager body prints `from-rustup (default)` for the `default` subcommand and fails loudly otherwise.
    // Why:
    // The fifth source runs `rustup default`, and an unexpected manager call marks the unsafe file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const managerBody = `case "$1" in default) printf 'from-rustup (default)\\n';; *) exit 1;; esac`;
    // ```
    let manager_body: &str = "case \"$1\" in\n  default) printf 'from-rustup (default)\\n' ;;\n  *) : > \"$UNSAFE_MARKER\"; exit 1 ;;\nesac\n";
    make_proxy(&fixture, manager_body);
    // What:
    // The extra variable list holds `HOME`, `RUSTUP_HOME` and the optional `RUSTUP_TOOLCHAIN`.
    // Why:
    // The source under test is named only by the scenario.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const extra: [string, string][] = [['HOME', fixture.home()], ['RUSTUP_HOME', rustupHome], ['UNSAFE_MARKER', marker]];
    // if (scenario.environmentToolchain) extra.push(['RUSTUP_TOOLCHAIN', scenario.environmentToolchain]);
    // ```
    let home_text: &str = fixture.home().to_str().expect("home path is UTF-8");
    let rustup_home_text: &str = rustup_home.to_str().expect("rustup home path is UTF-8");
    let marker_path_text: String = fixture
        .path()
        .join("unsafe")
        .to_str()
        .expect("unsafe marker path is UTF-8")
        .to_owned();
    let mut extra_variables: Vec<(&str, &str)> = vec![
        ("HOME", home_text),
        ("RUSTUP_HOME", rustup_home_text),
        ("UNSAFE_MARKER", &marker_path_text),
    ];
    if let Some(toolchain) = scenario.environment_toolchain {
        extra_variables.push(("RUSTUP_TOOLCHAIN", toolchain));
    }
    // The reader runs with this scenario's snapshot.
    let answer: RustToolVersion = read_with(&fixture, &work, &extra_variables);
    assert!(
        !fixture.path().join("unsafe").exists(),
        "scenario {} ran an unprotected command",
        scenario.name
    );
    return answer;
}

/// The toolchain sources win in Starship's order:
/// environment,
/// folder override,
/// toolchain file,
/// default setting,
/// `rustup default`.
#[test]
fn the_toolchain_sources_are_tried_in_starships_order() {
    // What:
    // `scenarios` lists each source winning when every lower source is also present.
    // Why:
    // The distinct version per source shows which one won.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scenarios = [...];
    // ```
    let scenarios: &[SelectionScenario] = &[
        SelectionScenario {
            name: "rust-select-environment",
            environment_toolchain: Some("from-environment"),
            default_toolchain: Some("from-settings"),
            override_for_work: Some("from-directory"),
            toolchain_file: Some("from-file\n"),
        },
        SelectionScenario {
            name: "rust-select-directory",
            environment_toolchain: None,
            default_toolchain: Some("from-settings"),
            override_for_work: Some("from-directory"),
            toolchain_file: Some("from-file\n"),
        },
        SelectionScenario {
            name: "rust-select-file",
            environment_toolchain: None,
            default_toolchain: Some("from-settings"),
            override_for_work: None,
            toolchain_file: Some("from-file\n"),
        },
        SelectionScenario {
            name: "rust-select-settings",
            environment_toolchain: None,
            default_toolchain: Some("from-settings"),
            override_for_work: None,
            toolchain_file: None,
        },
        SelectionScenario {
            name: "rust-select-rustup",
            environment_toolchain: None,
            default_toolchain: None,
            override_for_work: None,
            toolchain_file: None,
        },
    ];
    // What:
    // `answers` lists the version and toolchain each scenario must show.
    // Why:
    // The order pairs one expected answer with the scenario at the same index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = [['v1.1.0', 'from-environment'], ['v1.2.0', 'from-directory'], ['v1.3.0', 'from-file'], ['v1.4.0', 'from-settings'], ['v1.5.0', 'from-rustup']];
    // ```
    let expected: &[(&str, &str)] = &[
        ("v1.1.0", "from-environment"),
        ("v1.2.0", "from-directory"),
        ("v1.3.0", "from-file"),
        ("v1.4.0", "from-settings"),
        ("v1.5.0", "from-rustup"),
    ];
    // What:
    // `.iter().zip(expected)` walks each scenario beside its expected pair.
    // Why:
    // Every source's winning scenario is checked together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < scenarios.length; i++) { ... }
    // ```
    for (scenario, (expected_version, expected_toolchain)) in scenarios.iter().zip(expected) {
        let answer: RustToolVersion = run_selection_scenario(scenario);
        assert_eq!(
            answer.version.as_deref(),
            Some(*expected_version),
            "scenario {}",
            scenario.name
        );
        assert_eq!(
            answer.toolchain.as_deref(),
            Some(*expected_toolchain),
            "scenario {}",
            scenario.name
        );
    }
}

/// A `rust-toolchain.toml` file's `[toolchain] channel` selects the toolchain,
/// and a single-line `rust-toolchain.toml` is rejected.
#[test]
fn a_toolchain_toml_channel_is_read_and_a_single_line_toml_is_not() {
    let fixture: DisposableFolder = scratch("rust-toolchain-toml");
    let work: PathBuf = fixture.dir("project");
    let rustup_home: PathBuf = fixture.dir("rustup-home");
    fixture.write(
        "rustup-home/settings.toml",
        &settings_text("12", Some("from-settings"), Some(FIXTURE_HOST_TRIPLE), &[]),
    );
    install_toolchain_with_man_page(&fixture, "rustup-home", "from-toml", "2.1.0");
    install_toolchain_with_man_page(&fixture, "rustup-home", "from-settings", "2.2.0");
    fixture.write(
        "project/rust-toolchain.toml",
        "[toolchain]\nchannel = \"from-toml\"\n",
    );
    make_proxy(&fixture, "exit 1\n");
    let answer: RustToolVersion = read_with(
        &fixture,
        &work,
        &[
            ("HOME", fixture.home().to_str().expect("home path")),
            (
                "RUSTUP_HOME",
                rustup_home.to_str().expect("rustup home path"),
            ),
        ],
    );
    assert_eq!(answer.version, Some(String::from("v2.1.0")));
    assert_eq!(answer.toolchain, Some(String::from("from-toml")));

    // A single-line TOML file is not a TOML document, so the settings default applies.
    fixture.write("project/rust-toolchain.toml", "from-toml\n");
    let second: RustToolVersion = read_with(
        &fixture,
        &work,
        &[
            ("HOME", fixture.home().to_str().expect("home path")),
            (
                "RUSTUP_HOME",
                rustup_home.to_str().expect("rustup home path"),
            ),
        ],
    );
    assert_eq!(second.version, Some(String::from("v2.2.0")));
    assert_eq!(second.toolchain, Some(String::from("from-settings")));
}

/// A path-based toolchain name in `rust-toolchain` is ignored,
/// and the settings default applies instead.
#[test]
fn a_path_based_toolchain_file_name_is_rejected() {
    let fixture: DisposableFolder = scratch("rust-path-toolchain");
    let work: PathBuf = fixture.dir("project");
    let rustup_home: PathBuf = fixture.dir("rustup-home");
    fixture.write(
        "rustup-home/settings.toml",
        &settings_text("12", Some("from-settings"), Some(FIXTURE_HOST_TRIPLE), &[]),
    );
    install_toolchain_with_man_page(&fixture, "rustup-home", "from-settings", "3.1.0");
    fixture.write("project/rust-toolchain", "../malicious\n");
    make_proxy(&fixture, "exit 1\n");
    let answer: RustToolVersion = read_with(
        &fixture,
        &work,
        &[
            ("HOME", fixture.home().to_str().expect("home path")),
            (
                "RUSTUP_HOME",
                rustup_home.to_str().expect("rustup home path"),
            ),
        ],
    );
    assert_eq!(answer.version, Some(String::from("v3.1.0")));
    assert_eq!(answer.toolchain, Some(String::from("from-settings")));
}

/// A toolchain file in an ancestor folder applies to a folder below it.
#[test]
fn an_ancestor_toolchain_file_applies_to_a_child_folder() {
    let fixture: DisposableFolder = scratch("rust-ancestor-toolchain");
    let child: PathBuf = fixture.dir("project/child");
    let rustup_home: PathBuf = fixture.dir("rustup-home");
    fixture.write(
        "rustup-home/settings.toml",
        &settings_text("12", Some("from-settings"), Some(FIXTURE_HOST_TRIPLE), &[]),
    );
    install_toolchain_with_man_page(&fixture, "rustup-home", "ancestor-file", "4.1.0");
    install_toolchain_with_man_page(&fixture, "rustup-home", "from-settings", "4.2.0");
    fixture.write("project/rust-toolchain", "ancestor-file\n");
    make_proxy(&fixture, "exit 1\n");
    let answer: RustToolVersion = read_with(
        &fixture,
        &child,
        &[
            ("HOME", fixture.home().to_str().expect("home path")),
            (
                "RUSTUP_HOME",
                rustup_home.to_str().expect("rustup home path"),
            ),
        ],
    );
    assert_eq!(answer.version, Some(String::from("v4.1.0")));
    assert_eq!(answer.toolchain, Some(String::from("ancestor-file")));
}

/// A folder override picks the longest matching path prefix,
/// not a text prefix.
#[test]
fn the_longest_override_folder_prefix_wins() {
    let fixture: DisposableFolder = scratch("rust-longest-override");
    let working_folder: PathBuf = fixture.dir("work/child/deep");
    let rustup_home: PathBuf = fixture.dir("rustup-home");
    let root_text: String = fixture.dir("work").to_str().expect("work path").to_owned();
    let child_text: String = fixture
        .dir("work/child")
        .to_str()
        .expect("child path")
        .to_owned();
    let sibling_text: String = fixture
        .dir("work/childish")
        .to_str()
        .expect("sibling path")
        .to_owned();
    let overrides: [(&str, &str); 3] = [
        (root_text.as_str(), "parent-override"),
        (child_text.as_str(), "child-override"),
        (sibling_text.as_str(), "sibling-override"),
    ];
    fixture.write(
        "rustup-home/settings.toml",
        &settings_text("12", None, Some(FIXTURE_HOST_TRIPLE), &overrides),
    );
    install_toolchain_with_man_page(&fixture, "rustup-home", "parent-override", "5.1.0");
    install_toolchain_with_man_page(&fixture, "rustup-home", "child-override", "5.2.0");
    install_toolchain_with_man_page(&fixture, "rustup-home", "sibling-override", "5.3.0");
    make_proxy(&fixture, "exit 1\n");
    let answer: RustToolVersion = read_with(
        &fixture,
        &working_folder,
        &[
            ("HOME", fixture.home().to_str().expect("home path")),
            (
                "RUSTUP_HOME",
                rustup_home.to_str().expect("rustup home path"),
            ),
        ],
    );
    assert_eq!(answer.version, Some(String::from("v5.2.0")));
    assert_eq!(answer.toolchain, Some(String::from("child-override")));
}

/// A settings file of another version is ignored,
/// so `rustup default` chooses the toolchain.
#[test]
fn a_settings_file_of_another_version_is_ignored() {
    let fixture: DisposableFolder = scratch("rust-settings-version");
    let work: PathBuf = fixture.dir("project");
    let rustup_home: PathBuf = fixture.dir("rustup-home");
    fixture.write(
        "rustup-home/settings.toml",
        &settings_text("11", Some("from-settings"), Some(FIXTURE_HOST_TRIPLE), &[]),
    );
    install_toolchain_with_man_page(&fixture, "rustup-home", "from-settings", "6.1.0");
    install_toolchain_with_man_page(&fixture, "rustup-home", "from-rustup", "6.2.0");
    make_proxy(
        &fixture,
        "case \"$1\" in\n  default) printf 'from-rustup (default)\\n' ;;\n  *) exit 1 ;;\nesac\n",
    );
    let answer: RustToolVersion = read_with(
        &fixture,
        &work,
        &[
            ("HOME", fixture.home().to_str().expect("home path")),
            (
                "RUSTUP_HOME",
                rustup_home.to_str().expect("rustup home path"),
            ),
        ],
    );
    assert_eq!(answer.version, Some(String::from("v6.2.0")));
    assert_eq!(answer.toolchain, Some(String::from("from-rustup")));
}

/// A rustup home is found from a relative `RUSTUP_HOME` under the working folder,
/// or from `HOME/.rustup` when `RUSTUP_HOME` is unset.
#[test]
fn the_rustup_home_comes_from_the_relative_variable_or_home() {
    let fixture: DisposableFolder = scratch("rust-home-resolution");
    let work: PathBuf = fixture.dir("project");
    let settings: String = settings_text("12", Some("stable"), Some(FIXTURE_HOST_TRIPLE), &[]);
    fixture.write("project/relative-rustup/settings.toml", &settings);
    install_toolchain_with_man_page(&fixture, "project/relative-rustup", "stable", "7.1.0");
    fixture.write("home/.rustup/settings.toml", &settings);
    install_toolchain_with_man_page(&fixture, "home/.rustup", "stable", "7.2.0");
    make_proxy(&fixture, "exit 1\n");
    let home_text: &str = fixture.home().to_str().expect("home path is UTF-8");
    // First: a relative RUSTUP_HOME resolves against the working folder.
    let with_relative_variable: RustToolVersion = read_with(
        &fixture,
        &work,
        &[("HOME", home_text), ("RUSTUP_HOME", "relative-rustup")],
    );
    assert_eq!(with_relative_variable.version, Some(String::from("v7.1.0")));
    // Second: no RUSTUP_HOME falls back to HOME/.rustup.
    let from_home: RustToolVersion = read_with(&fixture, &work, &[("HOME", home_text)]);
    assert_eq!(from_home.version, Some(String::from("v7.2.0")));
}

/// A rustup error naming an uninstalled toolchain shows that name in place of a version,
/// with no numeric version.
#[test]
fn an_uninstalled_toolchain_name_is_shown_instead_of_a_version() {
    let fixture: DisposableFolder = scratch("rust-not-installed");
    let work: PathBuf = fixture.dir("project");
    let rustup_home: PathBuf = fixture.dir("rustup-home");
    fixture.write(
        "rustup-home/settings.toml",
        &settings_text("12", None, Some(FIXTURE_HOST_TRIPLE), &[]),
    );
    make_proxy(
        &fixture,
        "if [ \"$1\" = run ]; then printf \"error: toolchain 'nightly' is not installed\\n\" >&2; exit 1; fi\nexit 1\n",
    );
    let answer: RustToolVersion = read_with(
        &fixture,
        &work,
        &[
            ("HOME", fixture.home().to_str().expect("home path")),
            (
                "RUSTUP_HOME",
                rustup_home.to_str().expect("rustup home path"),
            ),
            ("RUSTUP_TOOLCHAIN", "nightly"),
        ],
    );
    assert_eq!(answer.version, Some(String::from("nightly")));
    assert_eq!(answer.numeric_version, None);
    assert_eq!(answer.toolchain, Some(String::from("nightly")));
}

/// A failing `rustup run` whose stderr is not the exact not-installed message gives no version.
#[test]
fn another_failing_rustup_run_gives_no_version() {
    let fixture: DisposableFolder = scratch("rust-other-failure");
    let work: PathBuf = fixture.dir("project");
    let rustup_home: PathBuf = fixture.dir("rustup-home");
    fixture.write(
        "rustup-home/settings.toml",
        &settings_text("12", None, Some(FIXTURE_HOST_TRIPLE), &[]),
    );
    make_proxy(
        &fixture,
        "if [ \"$1\" = run ]; then printf 'error: could not execute process\\n' >&2; exit 1; fi\nexit 1\n",
    );
    let answer: RustToolVersion = read_with(
        &fixture,
        &work,
        &[
            ("HOME", fixture.home().to_str().expect("home path")),
            (
                "RUSTUP_HOME",
                rustup_home.to_str().expect("rustup home path"),
            ),
            ("RUSTUP_TOOLCHAIN", "nightly"),
        ],
    );
    assert_eq!(answer.version, None);
    assert_eq!(answer.numeric_version, None);
    assert_eq!(answer.toolchain, Some(String::from("nightly")));
}

/// `rustup run` answers when the toolchain has no installed folder.
#[test]
fn rustup_run_answers_when_no_toolchain_folder_exists() {
    let fixture: DisposableFolder = scratch("rust-rustup-run");
    let work: PathBuf = fixture.dir("project");
    let rustup_home: PathBuf = fixture.dir("rustup-home");
    fixture.write(
        "rustup-home/settings.toml",
        &settings_text("12", None, Some(FIXTURE_HOST_TRIPLE), &[]),
    );
    make_proxy(
        &fixture,
        "if [ \"$1\" = run ]; then if [ \"$RUSTUP_TOOLCHAIN\" = remote-one ] && [ \"$RUSTUP_AUTO_INSTALL\" = 0 ]; then printf 'rustc 1.88.0\\n'; exit 0; fi; exit 1; fi\nexit 1\n",
    );
    let answer: RustToolVersion = read_with(
        &fixture,
        &work,
        &[
            ("HOME", fixture.home().to_str().expect("home path")),
            (
                "RUSTUP_HOME",
                rustup_home.to_str().expect("rustup home path"),
            ),
            ("RUSTUP_TOOLCHAIN", "remote-one"),
        ],
    );
    assert_eq!(answer.version, Some(String::from("v1.88.0")));
    assert_eq!(answer.numeric_version, Some(String::from("v1.88.0")));
    assert_eq!(answer.toolchain, Some(String::from("remote-one")));
}

/// A placeholder manual page falls through to running the installed compiler.
#[test]
fn a_placeholder_manual_page_falls_back_to_the_compiler() {
    let fixture: DisposableFolder = scratch("rust-placeholder-manpage");
    let work: PathBuf = fixture.dir("project");
    let rustup_home: PathBuf = fixture.dir("rustup-home");
    let unsafe_marker: PathBuf = fixture.path().join("unsafe");
    let marker_path_text: String = unsafe_marker
        .to_str()
        .expect("unsafe marker path is UTF-8")
        .to_owned();
    fixture.write(
        "rustup-home/settings.toml",
        &settings_text("12", Some("stable"), Some(FIXTURE_HOST_TRIPLE), &[]),
    );
    fixture.write_program(
        "rustup-home/toolchains/stable/bin/rustc",
        "if [ \"$RUSTUP_TOOLCHAIN\" != stable ]; then : > \"$UNSAFE_MARKER\"; exit 1; fi\nif [ \"$RUSTUP_AUTO_INSTALL\" != 0 ]; then : > \"$UNSAFE_MARKER\"; exit 1; fi\nprintf 'rustc 1.81.0\\n'\n",
    );
    fixture.write(
        "rustup-home/toolchains/stable/share/man/man1/rustc.1",
        ".TH RUSTC \"1\" \"April 2019\" \"rustc <INSERT VERSION HERE>\" \"User Commands\"\n",
    );
    make_proxy(&fixture, "exit 1\n");
    let answer: RustToolVersion = read_with(
        &fixture,
        &work,
        &[
            ("HOME", fixture.home().to_str().expect("home path")),
            (
                "RUSTUP_HOME",
                rustup_home.to_str().expect("rustup home path"),
            ),
            ("UNSAFE_MARKER", &marker_path_text),
        ],
    );
    assert_eq!(answer.version, Some(String::from("v1.81.0")));
    assert_eq!(answer.toolchain, Some(String::from("stable")));
    assert!(!unsafe_marker.exists());
}

/// A multicall proxy hard-linked to `cargo` without a `rustup` neighbour is still a proxy.
#[test]
fn a_multicall_proxy_without_a_rustup_neighbour_is_recognised() {
    let fixture: DisposableFolder = scratch("rust-multicall");
    let work: PathBuf = fixture.dir("project");
    let rustup_home: PathBuf = fixture.dir("rustup-home");
    fixture.write(
        "rustup-home/settings.toml",
        &settings_text("12", None, Some(FIXTURE_HOST_TRIPLE), &[]),
    );
    install_toolchain_with_man_page(&fixture, "rustup-home", "multicall-toolchain", "8.1.0");
    // The script never answers as a compiler; running it would fail the test through the version.
    let compiler_path: PathBuf =
        fixture.write_program("bin/rustc", "printf 'not this route\\n' >&2\nexit 1\n");
    fs::hard_link(&compiler_path, fixture.path().join("bin").join("cargo"))
        .expect("hard-link cargo to the multicall proxy");
    let answer: RustToolVersion = read_with(
        &fixture,
        &work,
        &[
            ("HOME", fixture.home().to_str().expect("home path")),
            (
                "RUSTUP_HOME",
                rustup_home.to_str().expect("rustup home path"),
            ),
            ("RUSTUP_TOOLCHAIN", "multicall-toolchain"),
        ],
    );
    assert_eq!(answer.version, Some(String::from("v8.1.0")));
    assert_eq!(answer.toolchain, Some(String::from("multicall-toolchain")));
}

/// An unrelated `rustup` file beside a real compiler does not turn that compiler into a proxy.
#[test]
fn an_unrelated_neighbour_rustup_does_not_turn_a_compiler_into_a_proxy() {
    let fixture: DisposableFolder = scratch("rust-unrelated-rustup");
    let work: PathBuf = fixture.dir("project");
    let unsafe_marker: PathBuf = fixture.path().join("unsafe");
    let marker_path_text: String = unsafe_marker
        .to_str()
        .expect("unsafe marker path is UTF-8")
        .to_owned();
    let body: String = protected_probe_body(
        "printf 'rustc 1.42.0\\nrelease: 1.42.0\\nhost: x86_64-unknown-linux-gnu\\n'\n",
    );
    write_compiler(&fixture, &body);
    fixture.write_program("bin/rustup", "printf ran > \"$UNSAFE_MARKER\"\nexit 1\n");
    let answer: RustToolVersion = read_with(
        &fixture,
        &work,
        &[
            ("HOME", fixture.home().to_str().expect("home path")),
            ("UNSAFE_MARKER", &marker_path_text),
        ],
    );
    assert_eq!(answer.version, Some(String::from("v1.42.0")));
    assert_eq!(
        answer.toolchain,
        Some(String::from("x86_64-unknown-linux-gnu"))
    );
    assert!(!unsafe_marker.exists(), "the unrelated manager never ran");
}
