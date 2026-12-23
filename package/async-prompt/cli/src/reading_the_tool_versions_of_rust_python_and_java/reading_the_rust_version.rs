//! What:
//! Reads what Starship 1.28.0's Rust module shows:
//! the compiler version for the toolchain rustup would choose,
//! with Starship's format variables `$version`,
//! `$numver` and `$toolchain`.
//! Why:
//! One command cannot give what Starship shows:
//! the module chooses a toolchain,
//! reads a manual page or runs a compiler with
//! `RUSTUP_AUTO_INSTALL=0` so a prompt never installs a toolchain
//! (Starship 1.28.0 `src/modules/rust.rs:60-243`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type RustToolVersion = { version?: string; numericVersion?: string; toolchain?: string };
//! function readRustToolVersion(workingFolder: string, machine: MachineThePromptRunsOn, commands: ToolCommands): RustToolVersion;
//! ```

/// Import the borrowed path type.
/// What:
/// `Path` is a file path lent to a function;
/// its sibling `PathBuf` owns its text.
/// Why:
/// The reader takes the borrowed working folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the machine view.
/// What:
/// `MachineThePromptRunsOn` holds the environment snapshot this reader inspects.
/// Why:
/// Tests supply a snapshot instead of changing this process's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MachineThePromptRunsOn } from '../reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// Import the command runner.
/// What:
/// `ToolCommands` starts every compiler and manager command as a child its caller can end.
/// Why:
/// The Rust version may need several commands,
/// and a child ended early gives no result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ToolCommands } from './running_a_tool_command.ts';
/// ```
use crate::reading_the_tool_versions_of_rust_python_and_java::running_a_tool_command::ToolCommands;

/// Import the rustup settings reader.
/// What:
/// `RustupSettings` holds `settings.toml`'s fields,
/// and `load` reads the file.
/// Why:
/// The settings file supplies toolchain overrides and the default toolchain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RustupSettings } from './reading_rustup_settings.ts';
/// ```
use crate::reading_the_tool_versions_of_rust_python_and_java::reading_rustup_settings::RustupSettings;

/// Import the compiler detector.
/// What:
/// `CompilerInfo` and `detect_compiler_info` read the compiler outcome and toolchain name once.
/// Why:
/// All three format variables come from that one detection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompilerInfo, detectCompilerInfo } from './detecting_the_rust_compiler.ts';
/// ```
use crate::reading_the_tool_versions_of_rust_python_and_java::detecting_the_rust_compiler::{
    CompilerInfo,
    detect_compiler_info,
};

/// Import the version outcome type and its toolchain name source.
/// What:
/// `VersionDetection` is the outcome type,
/// and `CompilerInfo` here is the detector's cached value.
/// Why:
/// The formatting helpers below switch on the outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VersionDetection } from './asking_the_rust_compiler.ts';
/// ```
use crate::reading_the_tool_versions_of_rust_python_and_java::asking_the_rust_compiler::VersionDetection;

/// What:
/// What Starship's Rust module shows for this prompt.
/// Why:
/// The module's three format variables are optional:
/// a missing compiler leaves all three absent,
/// and an uninstalled toolchain name fills `$version` with no numeric version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RustToolVersion = { version?: string; numericVersion?: string; toolchain?: string };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RustToolVersion {
    /// What:
    /// Starship's `$version` value:
    /// the compiler version with Starship's default `v${raw}` format,
    /// or an uninstalled toolchain's name without a `v`.
    /// `Option<String>` holds owned text or nothing;
    /// its sibling `String` alone cannot tell "no version" from an empty one.
    /// Why:
    /// The default format displays this value,
    /// and an uninstalled toolchain prints its name in place of a version.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// version?: string;
    /// ```
    pub version: Option<String>,
    /// What:
    /// Starship's `$numver` value:
    /// the version with any prerelease suffix removed and a leading `v`.
    /// `Option<String>` holds the text or nothing;
    /// its sibling `String` cannot represent an unknown compiler.
    /// Why:
    /// A format that asks for `$numver` shows only the numeric part.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// numericVersion?: string;
    /// ```
    pub numeric_version: Option<String>,
    /// What:
    /// Starship's `$toolchain` value:
    /// the selected toolchain's name with its host triple trimmed,
    /// or the host triple a verbose compiler reported.
    /// `Option<String>` holds the text or nothing;
    /// its sibling `String` cannot represent a compiler outside rustup.
    /// Why:
    /// A format that asks for `$toolchain` shows which toolchain answered.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// toolchain?: string;
    /// ```
    pub toolchain: Option<String>,
}

/// What:
/// Reads all three values Starship's Rust module shows for one prompt.
/// Why:
/// The worker asks one function for the segment's values,
/// while every compiler and manager command stays a child the caller can end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRustToolVersion(workingFolder: string, machine: MachineThePromptRunsOn, commands: ToolCommands): RustToolVersion {
///   const settings = loadRustupSettings(workingFolder, machine) ?? defaultRustupSettings();
///   const info = detectCompilerInfo(workingFolder, machine, commands, settings);
///   return {
///     version: moduleVersion(info.version),
///     numericVersion: moduleNumericVersion(info.version),
///     toolchain: info.toolchain,
///   };
/// }
/// ```
pub fn read_rust_tool_version(
    working_folder: &Path,
    machine: &MachineThePromptRunsOn,
    commands: &ToolCommands,
) -> RustToolVersion {
    // What:
    // `RustupSettings::load` reads `settings.toml`; `.unwrap_or_default()` gives
    // empty settings when the file is missing or invalid.
    // Why:
    // Starship's `RustupSettings::load(...).unwrap_or_default()` uses the same fallback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const settings = loadRustupSettings(workingFolder, machine) ?? defaultRustupSettings();
    // ```
    let settings: RustupSettings =
        RustupSettings::load(working_folder, machine).unwrap_or_default();
    // What:
    // `detect_compiler_info` detects the compiler once and holds the outcome and toolchain name.
    // Why:
    // All three format variables come from the same detection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const info = detectCompilerInfo(workingFolder, machine, commands, settings);
    // ```
    let info: CompilerInfo = detect_compiler_info(working_folder, machine, commands, &settings);
    // What:
    // `module_version(&info.version)` formats the outcome for `$version`.
    // Why:
    // Starship's default format displays this value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const version = moduleVersion(info.version);
    // ```
    let version: Option<String> = module_version(&info.version);
    // What:
    // `module_numeric_version(&info.version)` formats the outcome for `$numver`.
    // Why:
    // A format that asks for `$numver` shows the numeric part.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const numericVersion = moduleNumericVersion(info.version);
    // ```
    let numeric_version: Option<String> = module_numeric_version(&info.version);
    // What:
    // `info.toolchain` moves the cached toolchain name into the answer.
    // Why:
    // A format that asks for `$toolchain` shows which toolchain answered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const toolchain = info.toolchain;
    // ```
    let toolchain: Option<String> = info.toolchain;
    // What:
    // The struct literal holds all three values and returns them together.
    // Why:
    // The caller gets the whole Rust segment in one answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { version, numericVersion, toolchain };
    // ```
    return RustToolVersion {
        version,
        numeric_version,
        toolchain,
    };
}

/// What:
/// Formats one outcome for Starship's default `$version` variable.
/// Why:
/// Starship's `get_module_version` maps a standard version through `format_rustc_version`,
/// a verbose release through `format_rust_release`,
/// an uninstalled toolchain name as itself,
/// and an unavailable outcome to nothing
/// (`src/modules/rust.rs:206-223`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moduleVersion(outcome: VersionDetection): string | undefined {
///   switch (outcome.kind) {
///     case 'standard': {
///       const version = outcome.stdout.trim().split(/\s+/)[1];
///       return version === undefined ? undefined : `v${version}`;
///     }
///     case 'verbose': return `v${outcome.release}`;
///     case 'not-installed': return outcome.name;
///     case 'unavailable': return undefined;
///   }
/// }
/// ```
fn module_version(outcome: &VersionDetection) -> Option<String> {
    // What:
    // `match outcome` selects the formatting rule for each outcome kind.
    // Why:
    // Each kind formats differently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (outcome.kind) { ... }
    // ```
    return match outcome {
        // What:
        // The `StandardVersion(rustc_version)` pattern borrows the version line.
        // Why:
        // Its second whitespace-separated word is the raw version.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const version = rustcVersion.trim().split(/\s+/)[1];
        // ```
        VersionDetection::StandardVersion(rustc_version) => {
            // What:
            // `.split_whitespace().nth(1)` takes the second word; `?` returns `None` when absent.
            // Why:
            // `rustc 1.34.0 (...)` yields `1.34.0`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const version = rustcVersion.trim().split(/\s+/)[1];
            // if (version === undefined) return undefined;
            // ```
            let version: &str = rustc_version.split_whitespace().nth(1)?;
            // What:
            // `format!("v{version}")` applies Starship's default `v${raw}` version format.
            // Why:
            // Starship shows the Rust version with a leading `v`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return `v${version}`;
            // ```
            Some(format!("v{version}"))
        }
        // What:
        // The `VerboseVersion { release, .. }` pattern borrows the release text.
        // Why:
        // The release line is what a verbose-only compiler reports.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'verbose': return `v${outcome.release}`;
        // ```
        VersionDetection::VerboseVersion {
            release,
            ..
        } => Some(format!("v{release}")),
        // What:
        // The `ToolchainNotInstalled(name)` pattern borrows the toolchain name.
        // Why:
        // Starship prints that name with no `v` added.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'not-installed': return outcome.name;
        // ```
        VersionDetection::ToolchainNotInstalled(name) => Some(name.clone()),
        // What:
        // `Unavailable` has no shown version.
        // Why:
        // No compiler answered, so the variable is absent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'unavailable': return undefined;
        // ```
        VersionDetection::Unavailable => None,
    };
}

/// What:
/// Formats one outcome for Starship's `$numver` variable.
/// Why:
/// Starship's `get_module_numeric_version` strips a prerelease suffix and adds `v`
/// (`src/modules/rust.rs:225-243`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moduleNumericVersion(outcome: VersionDetection): string | undefined {
///   switch (outcome.kind) {
///     case 'standard': {
///       const release = outcome.stdout.trim().split(/\s+/)[1] ?? outcome.stdout;
///       return `v${release.split('-')[0]}`;
///     }
///     case 'verbose': return `v${outcome.release.split('-')[0]}`;
///     default: return undefined;
///   }
/// }
/// ```
fn module_numeric_version(outcome: &VersionDetection) -> Option<String> {
    // What:
    // `match outcome` formats a standard or verbose version and gives nothing for other kinds.
    // Why:
    // An uninstalled toolchain name and an unavailable outcome have no numeric version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (outcome.kind) { ... }
    // ```
    return match outcome {
        // What:
        // The `StandardVersion(rustc_version)` arm borrows the version line.
        // Why:
        // Its second word is the release, or the whole line when it has one word.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const release = outcome.stdout.trim().split(/\s+/)[1] ?? outcome.stdout;
        // ```
        VersionDetection::StandardVersion(rustc_version) => {
            // What:
            // `.split_whitespace().nth(1).unwrap_or(rustc_version)` takes the second word
            // or falls back to the whole borrowed line.
            // Why:
            // Starship uses the whole line when it has no second word.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const release = rustcVersion.trim().split(/\s+/)[1] ?? rustcVersion;
            // ```
            let release: &str = rustc_version
                .split_whitespace()
                .nth(1)
                .unwrap_or(rustc_version);
            Some(format_semver(release))
        }
        // What:
        // The `VerboseVersion { release, .. }` arm borrows the release text.
        // Why:
        // The release goes through the same numeric formatting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'verbose': return `v${outcome.release.split('-')[0]}`;
        // ```
        VersionDetection::VerboseVersion {
            release,
            ..
        } => Some(format_semver(release)),
        // What:
        // `ToolchainNotInstalled` and `Unavailable` have no numeric version.
        // Why:
        // No numeric release exists for either.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: return undefined;
        // ```
        _ => None,
    };
}

/// What:
/// Removes any prerelease suffix from one version and prepends `v`.
/// Why:
/// Starship's `format_semver` keeps the part before the first `-`
/// (`src/modules/rust.rs:713-716`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function formatSemver(semver: string): string {
///   const dash = semver.indexOf('-');
///   return `v${dash === -1 ? semver : semver.slice(0, dash)}`;
/// }
/// ```
fn format_semver(semver: &str) -> String {
    // What:
    // `.find('-')` answers the byte offset of the first dash or `None`;
    // `.map_or(semver, |dash_offset| &semver[..dash_offset])` keeps the prefix before it
    // or the whole text when there is no dash.
    // Why:
    // `1.34.0-nightly` becomes `1.34.0`, and `1.34.0` stays itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dash = semver.indexOf('-');
    // const numeric = dash === -1 ? semver : semver.slice(0, dash);
    // ```
    let numeric_part: &str = semver.find('-').map_or(semver, |dash_offset| {
        return &semver[..dash_offset];
    });
    // What:
    // `format!("v{numeric_part}")` adds the leading `v`.
    // Why:
    // The `$numver` value keeps Starship's `v` prefix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `v${numericPart}`;
    // ```
    return format!("v{numeric_part}");
}
