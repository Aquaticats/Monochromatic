//! What:
//! Detects the Rust compiler's version outcome and toolchain name for one prompt.
//! Why:
//! Starship picks the version source by what kind of `rustc` it found,
//! caches one outcome for all format variables,
//! and prefers an installed toolchain's manual page over running its compiler
//! (Starship 1.28.0 `src/modules/rust.rs:25-155`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type CompilerInfo = { version: VersionDetection; toolchain?: string };
//! function detectCompilerInfo(workingFolder: string, machine: MachineThePromptRunsOn, commands: ToolCommands, settings: RustupSettings): CompilerInfo;
//! ```

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a path lent to a function;
/// its sibling `PathBuf` owns its text.
/// Why:
/// The compiler finder returns owned paths,
/// while the readers take borrowed ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the machine view.
/// What:
/// `MachineThePromptRunsOn` holds the environment snapshot the compiler selection reads.
/// Why:
/// Tests pass a snapshot rather than changing this process's variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MachineThePromptRunsOn } from '../reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// Import the command runner.
/// What:
/// `ToolCommands` starts the compiler and manager commands as children the caller can end.
/// Why:
/// Version detection may start a compiler,
/// `rustup default` or `rustup run`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ToolCommands } from './running_a_tool_command.ts';
/// ```
use crate::reading_the_tool_versions_of_rust_python_and_java::running_a_tool_command::ToolCommands;

/// Import the rustup settings reader.
/// What:
/// `RustupSettings` holds the settings file's fields,
/// and `rustup_home` resolves the folder holding installed toolchains.
/// Why:
/// Toolchain selection and the host triple come from settings,
/// and the installed folder lives under the rustup home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RustupSettings, rustupHome } from './reading_rustup_settings.ts';
/// ```
use crate::reading_the_tool_versions_of_rust_python_and_java::reading_rustup_settings::{
    RustupSettings,
    rustup_home,
};

/// Import the compiler finder.
/// What:
/// `RustcSource`,
/// `rustc_source` and `find_rustup` classify the `rustc` on `PATH`.
/// Why:
/// Each compiler kind routes to a different version source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RustcSource, findRustup, rustcSource } from './finding_the_rust_compiler.ts';
/// ```
use crate::reading_the_tool_versions_of_rust_python_and_java::finding_the_rust_compiler::{
    RustcSource,
    find_rustup,
    rustc_source,
};

/// Import the toolchain selection helpers.
/// What:
/// `find_toolchain_dir` finds an installed toolchain folder,
/// `format_toolchain` removes its host-triple suffix,
/// and `selected_toolchain` chooses the toolchain rustup would use.
/// Why:
/// The rustup route needs all three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findToolchainDir, formatToolchain, selectedToolchain } from './choosing_the_rust_toolchain.ts';
/// ```
use crate::reading_the_tool_versions_of_rust_python_and_java::choosing_the_rust_toolchain::{
    find_toolchain_dir,
    format_toolchain,
    selected_toolchain,
};

/// Import the host-triple guesser.
/// What:
/// `guess_host_triple` answers this machine's Rust host triple.
/// Why:
/// The triple completes a short toolchain name and trims the shown toolchain name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guessHostTriple } from './guessing_the_host_triple.ts';
/// ```
use crate::reading_the_tool_versions_of_rust_python_and_java::guessing_the_host_triple::guess_host_triple;

/// Import the manual page reader.
/// What:
/// `get_version_from_toolchain_dir` reads an installed toolchain's `rustc(1)` header.
/// Why:
/// A usable manual page answers the version without starting a compiler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { getVersionFromToolchainDir } from './reading_the_rust_manual_page.ts';
/// ```
use crate::reading_the_tool_versions_of_rust_python_and_java::reading_the_rust_manual_page::get_version_from_toolchain_dir;

/// Import the compiler query helpers.
/// What:
/// `VersionDetection` is the outcome type,
/// `RustcQuery`,
/// `query_rustc` and `run_rustc_from_toolchain` ask the compiler,
/// and `parse_toolchain_version_output` is not used directly here.
/// Why:
/// Every version source among these returns or is wrapped in a `VersionDetection`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RustcQuery, VersionDetection, queryRustc, runRustcFromToolchain } from './asking_the_rust_compiler.ts';
/// ```
use crate::reading_the_tool_versions_of_rust_python_and_java::asking_the_rust_compiler::{
    RustcQuery,
    VersionDetection,
    query_rustc,
    run_rustc_from_toolchain,
};

/// The folder inside the rustup home that holds installed toolchains.
const TOOLCHAINS_FOLDER_NAME: &str = "toolchains";

/// What:
/// The cached detection outcome and toolchain name for one prompt.
/// Why:
/// Starship computes the compiler information once per render
/// and derives all format variables from it
/// (`src/modules/rust.rs:25-62`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CompilerInfo = { version: VersionDetection; toolchain?: string };
/// ```
#[derive(Debug)]
pub(crate) struct CompilerInfo {
    /// The detected version outcome.
    pub(crate) version: VersionDetection,
    /// The toolchain name to show,
    /// when one is known.
    pub(crate) toolchain: Option<String>,
}

/// What:
///  The methods that build one cached compiler information value.
/// Why:
///  The rest of the program reads its two fields instead of asking the compiler again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CompilerInfo { static from(version: VersionDetection, toolchain?: string): CompilerInfo }
/// ```
impl CompilerInfo {
    /// What:
    /// Builds cached compiler information for one outcome.
    /// Why:
    /// A verbose compiler report names its own host triple,
    /// which becomes the toolchain name when no selected toolchain was given.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function compilerInfo(version: VersionDetection, toolchain: string | undefined): CompilerInfo {
    ///   return {
    ///     version,
    ///     toolchain: toolchain ?? (version.kind === 'verbose' ? version.host : undefined),
    ///   };
    /// }
    /// ```
    pub(crate) fn new(
        version: VersionDetection,
        toolchain: Option<String>,
    ) -> CompilerInfo {
        // What:
        // `.or_else(...)` fills the toolchain from a verbose report's host only when none was given.
        // Why:
        // Starship uses the verbose host as the `$toolchain` value for an unmanaged compiler.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const chosen = toolchain ?? (version.kind === 'verbose' ? version.host : undefined);
        // ```
        let chosen_toolchain: Option<String> = toolchain.or_else(|| {
            return match &version {
                // What:
                // The pattern borrows `host` from a verbose outcome.
                // Why:
                // That host is the only outcome carrying its own toolchain name.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // case 'verbose': return version.host;
                // ```
                VersionDetection::VerboseVersion {
                    host,
                    ..
                } => Some(host.clone()),
                // Every other outcome carries no toolchain name.
                _ => None,
            };
        });
        // What:
        // The struct literal holds the outcome and chosen toolchain name.
        // Why:
        // The three format variables read this one value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { version, toolchain: chosen };
        // ```
        return CompilerInfo {
            version,
            toolchain: chosen_toolchain,
        };
    }
}

/// What:
/// Chooses the host triple from the settings file or this machine's guess.
/// Why:
/// Starship's `default_host_triple` reads `default_host_triple` from `settings.toml`
/// and otherwise calls `guess_host_triple()`
/// (`src/modules/rust.rs:48-53`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultHostTriple(settings: RustupSettings): string | undefined {
///   return settings.defaultHostTriple() ?? guessHostTriple();
/// }
/// ```
pub(crate) fn default_host_triple(settings: &RustupSettings) -> Option<String> {
    // What:
    // `.map(str::to_owned)` copies the settings text when present;
    // `.or_else(|| guess_host_triple().map(str::to_owned))` uses the machine guess otherwise.
    // Why:
    // Both sources lend text, while the caller keeps an owned answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return settings.defaultHostTriple() ?? guessHostTriple();
    // ```
    return settings
        .default_host_triple()
        .map(str::to_owned)
        .or_else(|| return guess_host_triple().map(str::to_owned));
}

/// What:
/// Reads the compiler information for this prompt once.
/// Why:
/// Starship's `compiler_info` picks a route by the kind of `rustc` found
/// and falls back from a direct compiler query to the rustup path when the query
/// shows a proxy (`src/modules/rust.rs:116-141`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function detectCompilerInfo(workingFolder: string, machine: MachineThePromptRunsOn, commands: ToolCommands, settings: RustupSettings): CompilerInfo;
/// ```
pub(crate) fn detect_compiler_info(
    working_folder: &Path,
    machine: &MachineThePromptRunsOn,
    commands: &ToolCommands,
    settings: &RustupSettings,
) -> CompilerInfo {
    // What:
    // `default_host_triple` reads the settings triple or guesses the machine triple.
    // Why:
    // Toolchain folder lookup and `$toolchain` formatting both need it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hostTriple = defaultHostTriple(settings);
    // ```
    let host_triple: Option<String> = default_host_triple(settings);
    // What:
    // `match rustc_source(...)` handles each classified compiler kind.
    // Why:
    // Each kind chooses its own version source in Starship.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (rustcSource(workingFolder, machine).kind) { ... }
    // ```
    return match rustc_source(working_folder, machine) {
        // What:
        // The `Missing` arm answers unavailable with no toolchain.
        // Why:
        // Without a compiler there is nothing to ask.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'missing': return compilerInfo({ kind: 'unavailable' }, undefined);
        // ```
        RustcSource::Missing => CompilerInfo::new(VersionDetection::Unavailable, None),
        // What:
        // The `RustupProxy(rustup)` arm passes the optional manager to the rustup route.
        // Why:
        // The selected toolchain comes from rustup, whose manager runs `rustup default` and `rustup run`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'rustup-proxy': return rustupCompilerInfo(..., rustup);
        // ```
        RustcSource::RustupProxy(rustup) => rustup_compiler_info(
            working_folder,
            machine,
            commands,
            settings,
            rustup.as_deref(),
            &host_triple,
        ),
        // What:
        // The `Toolchain { program, directory, name }` arm destructures the three owned values.
        // Why:
        // An installed toolchain's manual page may answer without a subprocess,
        // and its folder name gives the toolchain name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'toolchain': { ... }
        // ```
        RustcSource::Toolchain {
            program,
            directory,
            name,
        } => {
            // What:
            // `get_version_from_toolchain_dir` reads the manual page;
            // `.map(VersionDetection::StandardVersion)` wraps a hit;
            // `.unwrap_or_else(...)` asks the compiler when the page gave nothing.
            // Why:
            // Starship prefers the installed toolchain's manual page over running its compiler.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const version = tryManPageVersion(directory)
            //   ?? (queryRustcVersion(program) ?? { kind: 'unavailable' });
            // ```
            let version: VersionDetection = get_version_from_toolchain_dir(&directory)
                .map(VersionDetection::StandardVersion)
                .unwrap_or_else(|| {
                    return match query_rustc(working_folder, commands, &program) {
                        // What:
                        // The `Version(detected)` arm keeps the compiler's own outcome.
                        // Why:
                        // Starship uses the direct compiler's report as is.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // case 'version': return detected;
                        // ```
                        RustcQuery::Version(detected) => detected,
                        // What:
                        // The `RustupProxy` arm discards the query result.
                        // Why:
                        // Starship's toolchain arm maps `RustcQuery::RustupProxy` to `Unavailable`.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // case 'proxy': return { kind: 'unavailable' };
                        // ```
                        RustcQuery::RustupProxy => VersionDetection::Unavailable,
                    };
                });
            // What:
            // `format_toolchain(&name, host_triple.as_deref())` trims the host suffix
            // from the folder name, and `Some(...)` wraps the owned name.
            // Why:
            // The `$toolchain` value leaves out the host triple.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return compilerInfo(version, formatToolchain(name, hostTriple));
            // ```
            return CompilerInfo::new(
                version,
                Some(format_toolchain(&name, host_triple.as_deref())),
            );
        }
        // What:
        // The `Other(program)` arm handles a compiler that is neither a proxy nor
        // inside an installed toolchain folder.
        // Why:
        // Starship asks it directly, and only a proxy-looking error sends it to the rustup route.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'other': { ... }
        // ```
        RustcSource::Other(program) => {
            // `query_rustc` asks the compiler for `-Vv`.
            let query: RustcQuery = query_rustc(working_folder, commands, &program);
            // What:
            // `match query` handles the direct version answer and the proxy fallback.
            // Why:
            // A wrapper or proxy may look like another path until its error names the probe toolchain.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (query.kind === 'version') return compilerInfo(query.version, undefined);
            // return rustupCompilerInfo(..., findRustup(program));
            // ```
            match query {
                // What:
                // The `Version(detected)` arm answers with the compiler's own detection
                // and no selected toolchain.
                // Why:
                // Starship's `CompilerInfo::new(version, None)` is used for an unmanaged compiler.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // case 'version': return compilerInfo(detected, undefined);
                // ```
                RustcQuery::Version(detected) => CompilerInfo::new(detected, None),
                // What:
                // The `RustupProxy` arm finds a manager and takes the rustup route with it.
                // Why:
                // A proxy left from an update may not share the manager's file identity.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // case 'proxy': return rustupCompilerInfo(..., findRustup(program));
                // ```
                RustcQuery::RustupProxy => {
                    // `find_rustup` locates the manager beside this compiler or on `PATH`.
                    let manager: Option<PathBuf> = find_rustup(working_folder, machine, &program);
                    // The rustup route uses the optional manager.
                    return rustup_compiler_info(
                        working_folder,
                        machine,
                        commands,
                        settings,
                        manager.as_deref(),
                        &host_triple,
                    );
                }
            }
        }
    };
}

/// What:
/// Reads compiler information through the rustup toolchain route.
/// Why:
/// For a rustup proxy Starship first selects a toolchain without installing one,
/// then reads that toolchain's folder or runs its compiler
/// (`src/modules/rust.rs:133-155`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rustupCompilerInfo(
///   workingFolder: string,
///   machine: MachineThePromptRunsOn,
///   commands: ToolCommands,
///   settings: RustupSettings,
///   rustup: string | undefined,
///   hostTriple: string | undefined,
/// ): CompilerInfo;
/// ```
fn rustup_compiler_info(
    working_folder: &Path,
    machine: &MachineThePromptRunsOn,
    commands: &ToolCommands,
    settings: &RustupSettings,
    rustup: Option<&Path>,
    host_triple: &Option<String>,
) -> CompilerInfo {
    // What:
    // `selected_toolchain` chooses the toolchain from the five sources in order.
    // `let Some(toolchain) = ... else { return ...; }` answers unavailable when none is selected.
    // Why:
    // Without a selected toolchain Starship skips running the proxy, which prevents a download.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const toolchain = selectedToolchain(workingFolder, machine, settings, commands, rustup);
    // if (toolchain === undefined) return compilerInfo({ kind: 'unavailable' }, undefined);
    // ```
    let Some(toolchain) = selected_toolchain(working_folder, machine, settings, commands, rustup)
    else {
        return CompilerInfo::new(VersionDetection::Unavailable, None);
    };
    // What:
    // `rustup_home(...).and_then(|home| find_toolchain_dir(...))` resolves the installed
    // toolchain folder under `<rustup home>/toolchains`.
    // Why:
    // An installed folder may give its version from its manual page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = rustupHome(workingFolder, machine);
    // const directory = home === undefined
    //   ? undefined
    //   : findToolchainDir(toolchain, hostTriple, join(home, 'toolchains'));
    // ```
    let directory: Option<PathBuf> =
        rustup_home(working_folder, machine).and_then(|home: PathBuf| {
            return find_toolchain_dir(
                &toolchain,
                host_triple.as_deref(),
                &home.join(TOOLCHAINS_FOLDER_NAME),
            );
        });
    // What:
    // `.and_then(get_version_from_toolchain_dir)` tries the found folder's manual page;
    // `.map(VersionDetection::StandardVersion)` wraps a hit;
    // `.unwrap_or_else(...)` runs the toolchain's compiler or `rustup run` otherwise.
    // Why:
    // Starship prefers the manual page and falls back to a command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const version = (directory !== undefined ? tryManPageVersion(directory) : undefined)
    //   ?? runRustcFromToolchain(toolchain, directory, rustup, ...);
    // ```
    let version: VersionDetection = directory
        .as_deref()
        .and_then(get_version_from_toolchain_dir)
        .map(VersionDetection::StandardVersion)
        .unwrap_or_else(|| {
            return run_rustc_from_toolchain(
                working_folder,
                commands,
                &toolchain,
                directory.as_deref(),
                rustup,
            );
        });
    // What:
    // `format_toolchain` trims the host triple from the selected toolchain name,
    // and the struct stores it beside the version outcome.
    // Why:
    // `$toolchain` shows the short name and `$version` the version outcome.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return compilerInfo(version, formatToolchain(toolchain, hostTriple));
    // ```
    return CompilerInfo::new(
        version,
        Some(format_toolchain(&toolchain, host_triple.as_deref())),
    );
}
