//! What:
//! Runs rustc and rustup commands with Starship's precautions
//! and parses their version output.
//! Why:
//! Starship sets `RUSTUP_TOOLCHAIN` and `RUSTUP_AUTO_INSTALL=0` on every compiler query,
//! reads `rustc -Vv` for an unmanaged compiler,
//! and distinguishes an uninstalled rustup toolchain from a broken compiler
//! (Starship 1.28.0 `src/modules/rust.rs:326-420`,
//! `:541-566`,
//! `:696-711`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type VersionDetection =
//!   | { kind: 'standard'; stdout: string }
//!   | { kind: 'verbose'; release: string; host: string }
//!   | { kind: 'not-installed'; name: string }
//!   | { kind: 'unavailable' };
//! type RustcQuery = { kind: 'version'; version: VersionDetection } | { kind: 'rustup-proxy' };
//! function queryRustc(workingFolder: string, commands: ToolCommands, program: string): RustcQuery;
//! ```

/// Import the borrowed path type.
/// What:
/// `Path` is a file path lent to a function;
/// its sibling `PathBuf` owns its text.
/// Why:
/// The compiler and manager paths are borrowed for each run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the time and counter used for the probe toolchain name.
/// What:
/// `SystemTime` and `UNIX_EPOCH` read the wall clock,
/// and `AtomicU64` is a shared 64-bit counter safe to add to from any thread.
/// Why:
/// Every probe needs a unique `starship-probe-…` toolchain name
/// so a rustup proxy's error can be recognised without a random-number crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node gets randomness from crypto.randomUUID().
/// ```
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

/// Import the clock types.
/// What:
/// `SystemTime` is the wall clock and `UNIX_EPOCH` the moment it counts from.
/// Why:
/// The probe mixes the current time with a per-process counter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() counts milliseconds from the epoch.
/// ```
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Import the command runner and its result.
/// What:
/// `ToolCommands` starts a child its caller can end,
/// and `CommandRun` holds the exit status and streams.
/// Why:
/// Every compiler or manager command is a child the worker can end,
/// and a child ended early or failing gives no result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CommandRun, ToolCommands } from './running_a_tool_command.ts';
/// ```
use crate::reading_the_tool_versions_of_rust_python_and_java::running_a_tool_command::{
    CommandRun,
    ToolCommands,
};

/// The variable that tells a rustup proxy which toolchain to use.
const RUSTUP_TOOLCHAIN_VARIABLE_NAME: &str = "RUSTUP_TOOLCHAIN";

/// The variable that stops rustup from installing a toolchain.
const RUSTUP_AUTO_INSTALL_VARIABLE_NAME: &str = "RUSTUP_AUTO_INSTALL";

/// The value that turns automatic installation off.
const RUSTUP_AUTO_INSTALL_OFF: &str = "0";

/// The argument that asks a compiler for its one-line version.
const RUSTC_VERSION_ARGUMENT: &str = "--version";

/// The argument that asks a compiler for its detailed report.
const RUSTC_VERBOSE_VERSION_ARGUMENT: &str = "-Vv";

/// The `rustup` subcommand that runs a command under a named toolchain.
const RUSTUP_RUN_SUBCOMMAND: &str = "run";

/// The separator `rustup run` takes before its toolchain name.
const RUSTUP_ARGUMENT_SEPARATOR: &str = "--";

/// The compiler command `rustup run` invokes.
const RUSTC_PROGRAM_NAME: &str = "rustc";

/// The prefix of the unique probe toolchain name.
const PROBE_TOOLCHAIN_PREFIX: &str = "starship-probe-";

/// The start of rustup's uninstalled-toolchain error.
const TOOLCHAIN_NOT_INSTALLED_PREFIX: &str = "error: toolchain '";

/// The end of rustup's uninstalled-toolchain error.
const TOOLCHAIN_NOT_INSTALLED_SUFFIX: &str = "' is not installed\n";

/// The prefix of a `rustc -Vv` line naming the release version.
const VERBOSE_RELEASE_PREFIX: &str = "release: ";

/// The prefix of a `rustc -Vv` line naming the host triple.
const VERBOSE_HOST_PREFIX: &str = "host: ";

/// The folder inside a toolchain directory that holds its binaries.
const TOOLCHAIN_BINARY_FOLDER_NAME: &str = "bin";

/// The first number of the shared probe counter.
const FIRST_PROBE_NUMBER: u64 = 0;

/// What:
/// The shared counter that makes each probe toolchain name different.
/// Why:
/// Two probes in one clock tick would otherwise share a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let nextProbeNumber = 0;
/// ```
static NEXT_PROBE_NUMBER: AtomicU64 = AtomicU64::new(FIRST_PROBE_NUMBER);

/// What:
/// One of the four version outcomes Starship's Rust module distinguishes.
/// Why:
/// A standard version,
/// a verbose release,
/// an uninstalled toolchain name and
/// an unavailable version fill the format variables differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type VersionDetection =
///   | { kind: 'standard'; stdout: string }
///   | { kind: 'verbose'; release: string; host: string }
///   | { kind: 'not-installed'; name: string }
///   | { kind: 'unavailable' };
/// ```
#[derive(Debug, PartialEq)]
pub(crate) enum VersionDetection {
    /// Standard output from a compiler or its manual page.
    StandardVersion(
        /// The compiler's version text,
        /// such as `rustc 1.103.0-nightly (...)`.
        String,
    ),
    /// A verbose compiler report carrying release and host lines.
    VerboseVersion {
        /// The text after `release: `.
        release: String,
        /// The text after `host: `.
        host: String,
    },
    /// A rustup error saying the selected toolchain is not installed.
    ToolchainNotInstalled(
        /// The toolchain name inside the error.
        String,
    ),
    /// No version could be read.
    Unavailable,
}

/// What:
/// What one protected compiler query gave back.
/// Why:
/// Starship either reads a version report or learns the program is a rustup proxy
/// from its error naming the probe toolchain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RustcQuery = { kind: 'version'; version: VersionDetection } | { kind: 'rustup-proxy' };
/// ```
pub(crate) enum RustcQuery {
    /// The compiler answered with one of Starship's version outcomes.
    Version(
        /// The detected outcome.
        VersionDetection,
    ),
    /// The error named the probe toolchain as missing or invalid.
    RustupProxy,
}

/// What:
/// Runs one rust command with the chosen or probe toolchain and the auto-install precaution.
/// Why:
/// Starship's `rust_command` sets `RUSTUP_TOOLCHAIN` and `RUSTUP_AUTO_INSTALL=0`
/// on every compiler query so rustup cannot install a toolchain
/// (`src/modules/rust.rs:394-420`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rustCommand(workingFolder: string, commands: ToolCommands, program: string, args: string[], toolchain: string): CommandRun {
///   return commands.run(program, args, workingFolder, [
///     ['RUSTUP_TOOLCHAIN', toolchain],
///     ['RUSTUP_AUTO_INSTALL', '0'],
///   ]);
/// }
/// ```
fn rust_command(
    working_folder: &Path,
    commands: &ToolCommands,
    program: &Path,
    arguments: &[String],
    toolchain: &str,
) -> CommandRun {
    // What:
    // The slice of borrowed name-and-value pairs holds the two additions.
    // Why:
    // They override any snapshot values for this child alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const additions = [['RUSTUP_TOOLCHAIN', toolchain], ['RUSTUP_AUTO_INSTALL', '0']];
    // ```
    let additions: &[(&str, &str)] = &[
        (RUSTUP_TOOLCHAIN_VARIABLE_NAME, toolchain),
        (RUSTUP_AUTO_INSTALL_VARIABLE_NAME, RUSTUP_AUTO_INSTALL_OFF),
    ];
    // What:
    // `commands.run` starts the child with those additions and returns its run.
    // Why:
    // The caller can end the child and the precautions reach it through its environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return commands.run(program, args, workingFolder, additions);
    // ```
    return commands.run(program, arguments, working_folder, additions);
}

/// What:
/// Classes one run of a toolchain compiler's `--version` or `rustup run`.
/// Why:
/// A successful run is a standard version;
/// a failed run with rustup's exact message shows the toolchain name;
/// every other failure or ended child gives nothing
/// (`src/modules/rust.rs:326-341`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseToolchainVersionOutput(run: CommandRun): VersionDetection {
///   if (run.kind !== 'finished') return { kind: 'unavailable' };
///   if (run.success) {
///     const stdout = decodeUtf8(run.stdout);
///     return stdout === undefined ? { kind: 'unavailable' } : { kind: 'standard', stdout };
///   }
///   const stderr = decodeUtf8(run.stderr);
///   if (stderr === undefined) return { kind: 'unavailable' };
///   if (!stderr.startsWith("error: toolchain '") || !stderr.endsWith("' is not installed\n")) {
///     return { kind: 'unavailable' };
///   }
///   return { kind: 'not-installed', name: stderr.slice(prefix.length, -suffix.length) };
/// }
/// ```
pub(crate) fn parse_toolchain_version_output(run: &CommandRun) -> VersionDetection {
    // What:
    // `match run` separates a finished child with its status from `NoResult`.
    // Why:
    // An ended or unstarted child is never parsed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (run.kind !== 'finished') return { kind: 'unavailable' };
    // ```
    return match run {
        // What:
        // The successful finished arm borrows the stdout byte list.
        // Why:
        // Success with valid UTF-8 stdout is the standard version answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (run.success) { ... }
        // ```
        CommandRun::Finished {
            success: true,
            stdout,
            ..
        } => {
            // What:
            // `String::from_utf8(stdout.clone())` copies and checks the bytes as UTF-8;
            // `match` wraps the text or answers unavailable.
            // Why:
            // Starship's `String::from_utf8(output.stdout)` turns invalid bytes into unavailable.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const text = decodeUtf8(stdout);
            // return text === undefined ? { kind: 'unavailable' } : { kind: 'standard', stdout: text };
            // ```
            match String::from_utf8(stdout.clone()) {
                Ok(text) => VersionDetection::StandardVersion(text),
                Err(_) => VersionDetection::Unavailable,
            }
        }
        // What:
        // The failed finished arm borrows the stderr byte list.
        // Why:
        // Only rustup's exact not-installed message is read from a failing command.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = decodeUtf8(run.stderr);
        // if (text === undefined) return { kind: 'unavailable' };
        // ```
        CommandRun::Finished {
            success: false,
            stderr,
            ..
        } => {
            // What:
            // `String::from_utf8(stderr.clone())` copies and checks stderr as UTF-8.
            // Why:
            // Starship reads stderr only when it is valid UTF-8.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const text = decodeUtf8(stderr);
            // ```
            let stderr_text: String = match String::from_utf8(stderr.clone()) {
                Ok(text) => text,
                Err(_) => return VersionDetection::Unavailable,
            };
            // What:
            // `.strip_prefix(prefix)` removes the fixed start,
            // and `.and_then(|rest| rest.strip_suffix(suffix))` removes the fixed end.
            // `match` wraps the toolchain name or answers unavailable.
            // Why:
            // The name between the fixed words is what Starship shows.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!stderr.startsWith(prefix) || !stderr.endsWith(suffix)) return { kind: 'unavailable' };
            // return { kind: 'not-installed', name: stderr.slice(prefix.length, -suffix.length) };
            // ```
            let captured_name: Option<&str> = stderr_text
                .strip_prefix(TOOLCHAIN_NOT_INSTALLED_PREFIX)
                .and_then(|rest| return rest.strip_suffix(TOOLCHAIN_NOT_INSTALLED_SUFFIX));
            match captured_name {
                Some(name) => VersionDetection::ToolchainNotInstalled(name.to_owned()),
                None => VersionDetection::Unavailable,
            }
        }
        // What:
        // `NoResult` is an ended child or a failed start.
        // Why:
        // A child ended early must not supply a version.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'unavailable' };
        // ```
        CommandRun::NoResult => VersionDetection::Unavailable,
    };
}

/// What:
/// Runs a compiler or `rustup run` for an installed or selected toolchain.
/// Why:
/// When no manual page answered,
/// Starship asks the toolchain's compiler,
/// or `rustup run` when no installed folder was found,
/// with `RUSTUP_AUTO_INSTALL=0` so nothing is installed
/// (`src/modules/rust.rs:541-566`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runRustcFromToolchain(
///   workingFolder: string,
///   commands: ToolCommands,
///   toolchain: string,
///   directory: string | undefined,
///   rustup: string | undefined,
/// ): VersionDetection;
/// ```
pub(crate) fn run_rustc_from_toolchain(
    working_folder: &Path,
    commands: &ToolCommands,
    toolchain: &str,
    directory: Option<&Path>,
    rustup: Option<&Path>,
) -> VersionDetection {
    // What:
    // `if let Some(toolchain_directory)` handles the installed-folder route.
    // Why:
    // Starship runs `<toolchain>/bin/rustc --version` when the folder is known.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (directory !== undefined) { ... }
    // ```
    if let Some(toolchain_directory) = directory {
        // What:
        // `join("bin").join("rustc"+suffix)` builds the compiler path inside the folder.
        // Why:
        // The toolchain's own compiler answers its version.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rustc = join(directory, 'bin', 'rustc' + suffix);
        // ```
        let compiler_path = toolchain_directory
            .join(TOOLCHAIN_BINARY_FOLDER_NAME)
            .join(format!(
                "{RUSTC_PROGRAM_NAME}{}",
                std::env::consts::EXE_SUFFIX
            ));
        // What:
        // `rust_command` runs the compiler with `--version` and both rustup variables.
        // Why:
        // The child sees the selected toolchain and cannot install one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const run = rustCommand(workingFolder, commands, rustc, ['--version'], toolchain);
        // ```
        let run: CommandRun = rust_command(
            working_folder,
            commands,
            &compiler_path,
            &[String::from(RUSTC_VERSION_ARGUMENT)],
            toolchain,
        );
        // What:
        // `parse_toolchain_version_output(&run)` turns the run into one outcome.
        // Why:
        // The same parser handles this run and the `rustup run` result.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return parseToolchainVersionOutput(run);
        // ```
        return parse_toolchain_version_output(&run);
    }
    // What:
    // `if let Some(manager)` handles the `rustup run` route when no folder was found.
    // Why:
    // `rustup run` does not install a missing toolchain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (rustup !== undefined) { ... }
    // ```
    if let Some(manager) = rustup {
        // What:
        // `vec![...]` builds the argument list `run -- <toolchain> rustc --version`.
        // Why:
        // That is the command Starship runs when the toolchain has no installed folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const args = ['run', '--', toolchain, 'rustc', '--version'];
        // ```
        let arguments: Vec<String> = vec![
            String::from(RUSTUP_RUN_SUBCOMMAND),
            String::from(RUSTUP_ARGUMENT_SEPARATOR),
            toolchain.to_owned(),
            String::from(RUSTC_PROGRAM_NAME),
            String::from(RUSTC_VERSION_ARGUMENT),
        ];
        // What:
        // `rust_command` runs the manager with those arguments and both rustup variables.
        // Why:
        // The manager and its compiler cannot install a toolchain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const run = rustCommand(workingFolder, commands, rustup, args, toolchain);
        // ```
        let run: CommandRun =
            rust_command(working_folder, commands, manager, &arguments, toolchain);
        // The shared parser turns the run into the detection outcome.
        return parse_toolchain_version_output(&run);
    }
    // What:
    // No folder and no manager leaves no way to run a compiler.
    // Why:
    // Starship answers `Unavailable` in that case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'unavailable' };
    // ```
    return VersionDetection::Unavailable;
}

/// What:
/// Makes a unique toolchain name for one compiler probe.
/// Why:
/// Starship sets a random `starship-probe-…` toolchain so a rustup proxy refuses it
/// and names it,
/// while a real compiler ignores the variable
/// (`src/modules/rust.rs:360-366`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function probeToolchainName(): string {
///   const time = BigInt(Date.now()) * 1_000_000n;
///   const counter = nextProbeNumber++;
///   return `starship-probe-${(time + BigInt(counter)).toString(16).padStart(32, '0')}`;
/// }
/// ```
fn probe_toolchain_name() -> String {
    // What:
    // `SystemTime::now().duration_since(UNIX_EPOCH)` reads the time since the epoch,
    // `.map(|duration| duration.as_nanos())` converts it to nanoseconds,
    // and `.unwrap_or(0)` picks `0` on a clock before the epoch.
    // Why:
    // The changing time makes each probe name differ from earlier ones.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const time = BigInt(Date.now()) * 1_000_000n;
    // ```
    let time_number: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| return duration.as_nanos())
        .unwrap_or(0);
    // What:
    // `NEXT_PROBE_NUMBER.fetch_add(1, Ordering::SeqCst)` returns the old count and adds one.
    // Why:
    // Two probes in one clock tick still get different names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const counter = nextProbeNumber++;
    // ```
    let counter: u64 = NEXT_PROBE_NUMBER.fetch_add(1, Ordering::SeqCst);
    // What:
    // `time_number.wrapping_add(counter as u128)` adds the counter to the time without overflow.
    // Why:
    // The sum is this probe's unique number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const probeNumber = (time + BigInt(counter)) & ((1n << 128n) - 1n);
    // ```
    let probe_number: u128 = time_number.wrapping_add(counter as u128);
    // What:
    // `format!("{PROBE_TOOLCHAIN_PREFIX}{probe_number:032x}")` writes the prefix and
    // the number in 32 lowercase hexadecimal digits.
    // Why:
    // The name is one plain toolchain name that rustup cannot install.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `starship-probe-${probeNumber.toString(16).padStart(32, '0')}`;
    // ```
    return format!("{PROBE_TOOLCHAIN_PREFIX}{probe_number:032x}");
}

/// What:
/// Asks one compiler program for its verbose version report
/// and tells a rustup proxy's refusal from a real compiler's answer.
/// Why:
/// A proxy left during an update may not share the manager's file identity,
/// so Starship uses an absent custom toolchain probe to see whether the program
/// is rustup
/// (`src/modules/rust.rs:348-392`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function queryRustc(workingFolder: string, commands: ToolCommands, program: string): RustcQuery {
///   const probe = probeToolchainName();
///   const run = rustCommand(workingFolder, commands, program, ['-Vv'], probe);
///   if (run.kind !== 'finished') return { kind: 'version', version: { kind: 'unavailable' } };
///   if (run.success) {
///     const text = decodeUtf8(run.stdout);
///     const version = text === undefined ? undefined : parseRustcVerboseVersion(text);
///     return { kind: 'version', version: version ?? { kind: 'unavailable' } };
///   }
///   const stderr = lossyDecode(run.stderr);
///   if (stderr.includes(probe) && stderr.includes('toolchain')
///     && (stderr.includes('not installed') || stderr.includes('invalid'))) {
///     return { kind: 'rustup-proxy' };
///   }
///   return { kind: 'version', version: { kind: 'unavailable' } };
/// }
/// ```
pub(crate) fn query_rustc(
    working_folder: &Path,
    commands: &ToolCommands,
    program: &Path,
) -> RustcQuery {
    // `probe_toolchain_name` builds this query's unique toolchain name.
    let probe_name: String = probe_toolchain_name();
    // What:
    // `rust_command` runs the program with `-Vv` and the probe toolchain.
    // Why:
    // The probe reaches the child as `RUSTUP_TOOLCHAIN`,
    // and `RUSTUP_AUTO_INSTALL=0` keeps a proxy from installing anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const run = rustCommand(workingFolder, commands, program, ['-Vv'], probe);
    // ```
    let run: CommandRun = rust_command(
        working_folder,
        commands,
        program,
        &[String::from(RUSTC_VERBOSE_VERSION_ARGUMENT)],
        &probe_name,
    );
    // What:
    // `match run` handles success, failure and an ended child.
    // Why:
    // Each outcome either yields a version or classifies the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (run.kind) { ... }
    // ```
    return match run {
        // What:
        // The successful finished arm borrows stdout.
        // Why:
        // A successful verbose report is parsed for its release and host lines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (run.success) { ... }
        // ```
        CommandRun::Finished {
            success: true,
            stdout,
            ..
        } => {
            // What:
            // `String::from_utf8(stdout.clone()).ok()` makes optional UTF-8 text;
            // `.and_then(|text| parse_rustc_verbose_version(&text))` parses it;
            // `.unwrap_or(VersionDetection::Unavailable)` supplies the fallback.
            // Why:
            // Invalid UTF-8 or a report missing either line yields no version.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const text = decodeUtf8(stdout);
            // const version = text === undefined ? undefined : parseVerbose(text);
            // return { kind: 'version', version: version ?? { kind: 'unavailable' } };
            // ```
            let parsed_version: VersionDetection = String::from_utf8(stdout.clone())
                .ok()
                .and_then(|text| return parse_rustc_verbose_version(&text))
                .unwrap_or(VersionDetection::Unavailable);
            RustcQuery::Version(parsed_version)
        }
        // What:
        // The failed finished arm borrows stderr.
        // Why:
        // A rustup proxy's refusal names the probe toolchain and says not installed or invalid.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stderr = lossyDecode(run.stderr);
        // if (stderr.includes(probe) && stderr.includes('toolchain')
        //   && (stderr.includes('not installed') || stderr.includes('invalid'))) return { kind: 'rustup-proxy' };
        // return { kind: 'version', version: { kind: 'unavailable' } };
        // ```
        CommandRun::Finished {
            success: false,
            stderr,
            ..
        } => {
            // What:
            // `String::from_utf8_lossy` decodes stderr with replacement characters for bad bytes
            // and returns `Cow<str>`, which may borrow or own.
            // Why:
            // Starship uses lossy decoding for this comparison.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const stderr = new TextDecoder('utf-8', { fatal: false }).decode(run.stderr);
            // ```
            let stderr_text = String::from_utf8_lossy(&stderr);
            // What:
            // The four `.contains` checks recognise the proxy's error message.
            // Why:
            // A real compiler's failure carrying the probe text is not a proxy.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const isProxy = stderr.includes(probe) && stderr.includes('toolchain')
            //   && (stderr.includes('not installed') || stderr.includes('invalid'));
            // ```
            let is_proxy_answer: bool = stderr_text.contains(&probe_name)
                && stderr_text.contains("toolchain")
                && (stderr_text.contains("not installed") || stderr_text.contains("invalid"));
            if is_proxy_answer {
                // `RustcQuery::RustupProxy` says Starship should take the rustup route.
                return RustcQuery::RustupProxy;
            }
            // Any other failed compiler query gives an unavailable version.
            return RustcQuery::Version(VersionDetection::Unavailable);
        }
        // What:
        // `NoResult` is an ended child or a failed start.
        // Why:
        // Starship maps a refused or unreadable query to an unavailable version.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'version', version: { kind: 'unavailable' } };
        // ```
        CommandRun::NoResult => RustcQuery::Version(VersionDetection::Unavailable),
    };
}

/// What:
/// Parses the `release: ` and `host: ` lines from a verbose compiler report.
/// Why:
/// Starship requires both lines and keeps the last occurrence of each
/// (`src/modules/rust.rs:696-711`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseRustcVerboseVersion(stdout: string): VersionDetection | undefined {
///   let release: string | undefined;
///   let host: string | undefined;
///   for (const line of stdout.split('\n')) {
///     if (line.startsWith('release: ')) release = line.replace(/^release: /, '');
///     if (line.startsWith('host: ')) host = line.replace(/^host: /, '');
///   }
///   if (release === undefined || host === undefined) return undefined;
///   return { kind: 'verbose', release, host };
/// }
/// ```
fn parse_rustc_verbose_version(stdout: &str) -> Option<VersionDetection> {
    // What:
    // `Option<&str>` holds each borrowed line value while the loop reads the report.
    // Why:
    // Either line might be missing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let release: string | undefined;
    // let host: string | undefined;
    // ```
    let mut release: Option<&str> = None;
    let mut host: Option<&str> = None;
    // What:
    // `for line in stdout.lines()` walks each line without its ending.
    // Why:
    // The `<field>: <value>` lines are found line by line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of stdout.split('\n')) { ... }
    // ```
    for line in stdout.lines() {
        // `.starts_with` tests the `release: ` prefix.
        if line.starts_with(VERBOSE_RELEASE_PREFIX) {
            // What:
            // `.trim_start_matches(prefix)` removes the prefix from the borrowed line.
            // Why:
            // Only the release text after the prefix is kept.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // release = line.replace(/^release: /, '');
            // ```
            release = Some(line.trim_start_matches(VERBOSE_RELEASE_PREFIX));
        }
        // The same check for the `host: ` prefix.
        if line.starts_with(VERBOSE_HOST_PREFIX) {
            // `.trim_start_matches` removes the host prefix.
            host = Some(line.trim_start_matches(VERBOSE_HOST_PREFIX));
        }
    }
    // What:
    // `release?` and `host?` take both borrowed texts out or return `None` when either is missing.
    // Why:
    // A verbose report without both lines is not usable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (release === undefined || host === undefined) return undefined;
    // ```
    let release_text: &str = release?;
    let host_text: &str = host?;
    // What:
    // The struct literal copies both texts with `.to_owned()` and wraps the outcome in `Some`.
    // Why:
    // The returned value must outlive the borrowed report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'verbose', release, host };
    // ```
    return Some(VersionDetection::VerboseVersion {
        release: release_text.to_owned(),
        host: host_text.to_owned(),
    });
}
