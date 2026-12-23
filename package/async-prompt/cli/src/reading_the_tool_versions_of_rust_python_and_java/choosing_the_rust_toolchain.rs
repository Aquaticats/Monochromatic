//! What:
//! Chooses the rustup toolchain Starship selects,
//! in rustup's own precedence order:
//! `RUSTUP_TOOLCHAIN`,
//! a folder override in `settings.toml`,
//! a `rust-toolchain` or `rust-toolchain.toml` file in the working folder or an ancestor,
//! `default_toolchain` in `settings.toml`,
//! and `rustup default`.
//! Why:
//! Starship reads the toolchain before asking rustc,
//! so a prompt never installs one
//! (Starship 1.28.0 `src/modules/rust.rs:60-95`,
//! `:255-324` and `:753-788`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function selectedToolchain(workingFolder: string, machine: MachineThePromptRunsOn, settings: RustupSettings, commands: ToolCommands, rustup?: string): string | undefined;
//! ```

/// Import the file metadata reader.
/// What:
/// `fs` is the standard library's file module;
/// `fs::metadata` reads a path's kind and device number.
/// Why:
/// An ancestor scan stops at a file-system boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statSync } from 'node:fs';
/// ```
use std::fs;

/// Import the Unix metadata methods.
/// What:
/// `MetadataExt` adds `.dev()` to file metadata on Unix.
/// Why:
/// Starship's ancestor scan stops when the device number changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's statSync gives `dev` on Stats directly.
/// ```
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;

/// Import the path types and the path component enum.
/// What:
/// `Path` is a borrowed path and `PathBuf` an owned one;
/// `Component` names one piece of a path,
/// such as a normal name or `..`.
/// Why:
/// A valid rustup toolchain name must be exactly one normal path component.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { basename, normalize } from 'node:path';
/// ```
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// Import the promise of a type that it can be read.
/// What:
/// `serde`'s `Deserialize` lets the TOML library fill the toolchain file's struct.
/// Why:
/// Starship parses `rust-toolchain` and `rust-toolchain.toml` with `toml::from_str`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A JS TOML parser returns a plain object without a decorator.
/// ```
use serde::Deserialize;

/// Import the machine view.
/// What:
/// `MachineThePromptRunsOn` holds the environment snapshot with `RUSTUP_TOOLCHAIN`.
/// Why:
/// The environment variable is the first source of the selected toolchain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MachineThePromptRunsOn } from '../reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// Import the bounded file reader.
/// What:
/// `read_small_file` reads a regular file without blocking and within a size bound.
/// Why:
/// Starship reads toolchain files through its bounded `read_file`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The helper reads a text file with a size check.
/// ```
use crate::reading_the_tool_versions_of_rust_python_and_java::reading_a_small_file::read_small_file;

/// Import the rustup settings parser.
/// What:
/// `RustupSettings` holds the folder overrides and default toolchain,
/// and lends the host triple used to complete a short toolchain name.
/// Why:
/// The settings file supplies two of the five sources and one of the toolchain name formatters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RustupSettings } from './reading_rustup_settings.ts';
/// ```
use crate::reading_the_tool_versions_of_rust_python_and_java::reading_rustup_settings::RustupSettings;

/// Import the command runner.
/// What:
/// `ToolCommands` starts a child process whose caller can end it,
/// and `CommandRun` holds what the child did.
/// Why:
/// The last source of a toolchain runs `rustup default`,
/// and the host aware version of that is a child the worker can end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ToolCommands } from './running_a_tool_command.ts';
/// ```
use crate::reading_the_tool_versions_of_rust_python_and_java::running_a_tool_command::ToolCommands;

/// The variable that names the selected rustup toolchain.
const RUSTUP_TOOLCHAIN_VARIABLE_NAME: &str = "RUSTUP_TOOLCHAIN";

/// The file name rustup reads for a project toolchain in plain or TOML form.
const RUST_TOOLCHAIN_FILE_NAME: &str = "rust-toolchain";

/// The TOML toolchain file name.
const RUST_TOOLCHAIN_TOML_FILE_NAME: &str = "rust-toolchain.toml";

/// The two file names an ancestor scan looks for.
const TOOLCHAIN_FILE_NAMES: &[&str] = &[RUST_TOOLCHAIN_FILE_NAME, RUST_TOOLCHAIN_TOML_FILE_NAME];

/// The argument `rustup` is given to print the default toolchain.
const RUSTUP_DEFAULT_COMMAND_ARGUMENT: &str = "default";

/// What:
/// The `[toolchain]` section of a `rust-toolchain` or `rust-toolchain.toml` file.
/// Why:
/// Starship reads only `toolchain.channel` from those files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OverrideFile = { toolchain: { channel?: string } };
/// ```
#[derive(Deserialize)]
struct OverrideFile {
    /// The `[toolchain]` table.
    toolchain: ToolchainSection,
}

/// What:
/// The channel key of a toolchain file's `[toolchain]` table.
/// Why:
/// Starship uses this one field as the selected toolchain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ToolchainSection = { channel?: string };
/// ```
#[derive(Deserialize)]
struct ToolchainSection {
    /// The channel name,
    /// when the file names one.
    channel: Option<String>,
}

/// What:
/// Reads one toolchain file's channel name.
/// Why:
/// `rust-toolchain` may hold either a single channel line or a TOML document,
/// while `rust-toolchain.toml` is read only as TOML;
/// Starship's `read_channel` decides by line count (Starship 1.28.0 `src/modules/rust.rs:291-315`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readChannel(path: string, onlyToml: boolean): string | undefined {
///   let contents;
///   try { contents = readFileSync(path, 'utf8'); } catch { return undefined; }
///   let channel;
///   const lineCount = contents.split(/\r?\n/).filter((_, i, a) => i < a.length - 1 || a[i] !== '').length;
///   if (lineCount === 0) return undefined;
///   if (lineCount === 1 && !onlyToml) channel = contents;
///   else { try { channel = parseToml(contents).toolchain.channel; } catch { return undefined; } }
///   if (channel === undefined || channel.trim() === '') return undefined;
///   const trimmed = channel.trim();
///   return is_valid_toolchain_name(trimmed) ? trimmed : undefined;
/// }
/// ```
fn read_channel(
    path: &Path,
    only_toml: bool,
) -> Option<String> {
    // What:
    // `read_small_file` opens the file without blocking and reads bounded UTF-8 text,
    // and `?` returns no channel when the file is missing, unreadable, or not UTF-8.
    // Why:
    // Starship's `read_file(...).ok()?` ignores an unreadable toolchain file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const contents = tryReadFile(path);
    // if (contents === undefined) return undefined;
    // ```
    let contents: String = read_small_file(path)?;
    // What:
    // `.lines().count()` counts the file's lines the way Rust's `str::lines` does.
    // Why:
    // Starship chooses the single-line form only when the count is exactly one
    // and the file is not the `.toml` name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lineCount = contents.split('\n').length; // adjusted for trailing newline
    // ```
    let line_count: usize = contents.lines().count();
    // What:
    // `Option<String>` holds the candidate channel text;
    // `None` means the file names no usable channel.
    // Why:
    // Each branch below either fills it or ends the function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let channel: string | undefined;
    // ```
    let channel: Option<String> = if line_count == 0 {
        None
    } else if line_count == 1 && !only_toml {
        // What:
        // `Some(contents)` moves the whole file text into the optional channel.
        // Why:
        // A one-line `rust-toolchain` file is the channel itself, including its trailing newline,
        // which the trim below removes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // channel = contents;
        // ```
        Some(contents)
    } else {
        // What:
        // `toml::from_str::<OverrideFile>(&contents)` parses the TOML document.
        // `.ok()?` returns no channel when the text is not the expected TOML shape.
        // Why:
        // Starship falls back to the TOML form for a multi-line file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parsed = tryParseToml(contents);
        // if (parsed === undefined) return undefined;
        // channel = parsed.toolchain.channel;
        // ```
        let parsed: OverrideFile = toml::from_str(&contents).ok()?;
        parsed.toolchain.channel
    };
    // What:
    // `.filter(|channel_text| !channel_text.trim().is_empty())` keeps the text only
    // when it has non-whitespace characters.
    // Why:
    // An empty channel names no toolchain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (channel === undefined || channel.trim() === '') return undefined;
    // ```
    let non_empty_channel: Option<String> = channel.filter(|text| return !text.trim().is_empty());
    // `?` ends the function when the filtered channel is absent.
    let channel_text: String = non_empty_channel?;
    // What:
    // `.trim().to_owned()` removes surrounding whitespace and copies the channel into a `String`.
    // Why:
    // Starship trims the channel before checking its shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = channel.trim();
    // ```
    let trimmed_channel: String = channel_text.trim().to_owned();
    // What:
    // `if !is_valid_toolchain_name(&trimmed_channel)` rejects `.`, `..`, paths and names with separators.
    // Why:
    // Starship ignores an invalid or path-based toolchain name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isValidToolchainName(trimmed)) return undefined;
    // ```
    if !is_valid_toolchain_name(&trimmed_channel) {
        return None;
    }
    // What:
    // `Some(trimmed_channel)` wraps the checked name as the answer.
    // Why:
    // The selected toolchain is an owned text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return trimmed;
    // ```
    return Some(trimmed_channel);
}

/// What:
/// Reads the device number of one folder for the ancestor scan's boundary.
/// Why:
/// Starship's `ScanAncestors` stops at a different device number on Unix
/// (`src/context/mod.rs:793-856`,
/// `src/utils/mod.rs:908-934`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deviceId(path: string): number | undefined {
///   try { return statSync(path).dev; } catch { return undefined; }
/// }
/// ```
fn device_id_of(path: &Path) -> Option<u64> {
    // What:
    // `fs::metadata` follows links and returns the path's metadata;
    // `.ok()` turns a failed read into `None`, and `?` passes that absence on.
    // Why:
    // A failed metadata read is no device number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const metadata = tryStat(path);
    // if (metadata === undefined) return undefined;
    // ```
    let metadata: fs::Metadata = fs::metadata(path).ok()?;
    // What:
    // On Unix `.dev()` reads the file-system device number;
    // on Windows every readable folder counts as one device so the scan keeps going.
    // Why:
    // Starship's ancestor scan stops at a new device number on Unix,
    // while Windows has no Unix device number on `Metadata`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const device = process.platform === 'win32' ? 0 : metadata.dev;
    // ```
    #[cfg(unix)]
    let device: u64 = metadata.dev();
    #[cfg(not(unix))]
    let device: u64 = {
        // `metadata` already proved the path exists; Windows treats every folder as one device.
        let _present = metadata;
        0
    };
    // `Some(device)` wraps the number as the answer.
    return Some(device);
}

/// What:
/// Finds the first folder from the working folder upward that holds a rustup
/// toolchain file,
/// without crossing a file-system boundary.
/// Why:
/// Starship scans ancestors for `rust-toolchain` and `rust-toolchain.toml`
/// with `begin_ancestor_scan` (`src/modules/rust.rs:273-324`,
/// `src/context/mod.rs:793-856`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findToolchainFileDirectory(workingFolder: string): string | undefined {
///   const startDevice = deviceId(workingFolder);
///   let current = workingFolder;
///   while (true) {
///     if (startDevice !== deviceId(current)) return undefined;
///     for (const name of ['rust-toolchain', 'rust-toolchain.toml']) {
///       if (isFile(join(current, name))) return current;
///     }
///     const parent = dirname(current);
///     if (parent === current) return undefined;
///     current = parent;
///   }
/// }
/// ```
fn find_toolchain_file_directory(working_folder: &Path) -> Option<PathBuf> {
    // What:
    // `device_id_of(working_folder)` reads the starting device once as `Option<u64>`.
    // Why:
    // Every folder visited must have that same device number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const initialDevice = deviceId(workingFolder);
    // ```
    let initial_device: Option<u64> = device_id_of(working_folder);
    // What:
    // `.to_path_buf()` owns a copy of the working folder in `current_folder`.
    // Why:
    // The loop replaces the folder with its parent each turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let current = workingFolder;
    // ```
    let mut current_folder: PathBuf = working_folder.to_path_buf();
    // What:
    // `loop` repeats the search until a file is found or the root is reached.
    // Why:
    // The scan climbs the folder tree without recursion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { ... }
    // ```
    loop {
        // What:
        // `device_id_of(&current_folder) != initial_device` compares the optional
        // device numbers; `break` leaves the loop with `None` below.
        // Why:
        // A different device number is the file-system boundary the scan stops at.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (deviceId(current) !== initialDevice) break;
        // ```
        if device_id_of(&current_folder) != initial_device {
            break;
        }
        // What:
        // `for file_name in TOOLCHAIN_FILE_NAMES` walks the two file names in order.
        // Why:
        // Either name makes this folder the one whose toolchain files count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const fileName of ['rust-toolchain', 'rust-toolchain.toml']) {
        // ```
        for file_name in TOOLCHAIN_FILE_NAMES {
            // `.join(file_name)` builds the file's path inside this folder.
            let candidate: PathBuf = current_folder.join(file_name);
            // What:
            // `.is_file()` tests whether the candidate is a file.
            // Why:
            // Starship's scan checks `buf.is_file()` for each file name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (isFile(candidate)) return current;
            // ```
            if candidate.is_file() {
                return Some(current_folder);
            }
        }
        // What:
        // `.pop()` removes the last path piece and answers `false` when there is no parent.
        // `if !current_folder.pop() { break; }` ends the walk at the filesystem root.
        // Why:
        // Starship's `buf.pop()` moves to the parent and ends at the root.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parent = dirname(current);
        // if (parent === current) break;
        // current = parent;
        // ```
        if !current_folder.pop() {
            break;
        }
    }
    return None;
}

/// What:
/// Reads the toolchain channel from a toolchain file in the working folder or an ancestor.
/// Why:
/// This is Starship's third source of the selected toolchain,
/// with `rust-toolchain` tried before `rust-toolchain.toml` in the found folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findRustToolchainFile(workingFolder: string): string | undefined {
///   const directory = findToolchainFileDirectory(workingFolder);
///   if (directory === undefined) return undefined;
///   return readChannel(join(directory, 'rust-toolchain'), false)
///     ?? readChannel(join(directory, 'rust-toolchain.toml'), true);
/// }
/// ```
pub(crate) fn find_rust_toolchain_file(working_folder: &Path) -> Option<String> {
    // What:
    // `find_toolchain_file_directory` answers the folder holding one of the files,
    // and `?` ends with `None` when no folder holds either.
    // Why:
    // Without such a folder no toolchain file applies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = findToolchainFileDirectory(workingFolder);
    // if (directory === undefined) return undefined;
    // ```
    let directory: PathBuf = find_toolchain_file_directory(working_folder)?;
    // What:
    // `read_channel(&directory.join(RUST_TOOLCHAIN_FILE_NAME), false)` tries the plain file,
    // and `.or_else(|| read_channel(..., true))` tries the TOML file only when the first gave none.
    // Why:
    // Starship tries `rust-toolchain` first and falls back to `rust-toolchain.toml`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plain = readChannel(join(directory, 'rust-toolchain'), false);
    // if (plain !== undefined) return plain;
    // return readChannel(join(directory, 'rust-toolchain.toml'), true);
    // ```
    let plain_file_channel: Option<String> =
        read_channel(&directory.join(RUST_TOOLCHAIN_FILE_NAME), false);
    return plain_file_channel.or_else(|| {
        return read_channel(&directory.join(RUST_TOOLCHAIN_TOML_FILE_NAME), true);
    });
}

/// What:
/// Says whether a name is one plain path component,
/// which rustup accepts as a toolchain name.
/// Why:
/// Starship rejects `.`,
/// `..`,
/// absolute paths,
/// trailing separators and drive prefixes
/// (`src/modules/rust.rs:568-577`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isValidToolchainName(name: string): boolean {
///   if (name === '' || name === '.' || name === '..' || name.includes('/')) return false;
///   return basename(name) === name;
/// }
/// ```
pub(crate) fn is_valid_toolchain_name(name: &str) -> bool {
    // What:
    // `Path::new(name).components()` walks the path's pieces;
    // the two `.next()` calls take the first and second piece.
    // Why:
    // A valid name has exactly one piece, which must be a normal name equal to the input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = normalizePath(name).split('/');
    // ```
    let mut components = Path::new(name).components();
    // What:
    // `components.next()` borrows the first optional piece;
    // `components.next()` again borrows the second optional piece.
    // Why:
    // The pattern below needs to see both the first piece and that there is no second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = parts[0];
    // const second = parts[1];
    // ```
    let first_component: Option<Component<'_>> = components.next();
    let second_component: Option<Component<'_>> = components.next();
    // What:
    // `matches!((first, second), ...)` tests only one normal component whose text equals the whole name.
    // Why:
    // A single `Normal` piece equal to the input is the exact test Starship makes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return first !== undefined && second === undefined && first === name;
    // ```
    return matches!(
        (first_component, second_component),
        (Some(Component::Normal(part)), None) if part == name
    );
}

/// What:
/// Resolves a toolchain name to its installed folder under the rustup toolchains folder.
/// Why:
/// Starship checks the exact name,
/// then the name completed with the host triple,
/// and leaves an unresolved name to `rustup run`
/// (`src/modules/rust.rs:589-619`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findToolchainDir(toolchain: string, hostTriple: string | undefined, toolchainsDir: string): string | undefined {
///   if (!isValidToolchainName(toolchain)) return undefined;
///   const exact = join(toolchainsDir, toolchain);
///   if (isDirectory(exact)) return exact;
///   if (hostTriple !== undefined) {
///     const qualified = join(toolchainsDir, `${toolchain}-${hostTriple}`);
///     if (isDirectory(qualified)) return qualified;
///   }
///   return undefined;
/// }
/// ```
pub(crate) fn find_toolchain_dir(
    toolchain: &str,
    host_triple: Option<&str>,
    toolchains_folder: &Path,
) -> Option<PathBuf> {
    if !is_valid_toolchain_name(toolchain) {
        return None;
    }
    // What:
    // `.join(toolchain)` builds the exact installed folder's path.
    // Why:
    // A fully qualified toolchain name names its folder exactly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const exact = join(toolchainsDir, toolchain);
    // ```
    let exact_folder: PathBuf = toolchains_folder.join(toolchain);
    // What:
    // `.is_dir()` tests whether the exact folder exists.
    // Why:
    // An existing exact folder is the installed toolchain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isDirectory(exact)) return exact;
    // ```
    if exact_folder.is_dir() {
        return Some(exact_folder);
    }
    // What:
    // `let Some(triple)` unwraps the host triple;
    // `format!("{toolchain}-{triple}")` builds the qualified name.
    // Why:
    // A short channel like `stable` is installed under `<channel>-<host triple>`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (hostTriple !== undefined) { const qualified = join(toolchainsDir, `${toolchain}-${hostTriple}`); ... }
    // ```
    if let Some(triple) = host_triple {
        let qualified_name: String = format!("{toolchain}-{triple}");
        let qualified_folder: PathBuf = toolchains_folder.join(qualified_name);
        if qualified_folder.is_dir() {
            return Some(qualified_folder);
        }
    }
    return None;
}

/// What:
/// Shortens a toolchain name by removing its default host triple suffix.
/// Why:
/// Starship's `$toolchain` value trims the host triple so `stable-x86_64-unknown-linux-gnu`
/// shows as `stable` (`src/modules/rust.rs:688-694`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function formatToolchain(toolchain: string, defaultHostTriple: string | undefined): string {
///   if (defaultHostTriple === undefined) return toolchain;
///   const suffix = '-' + defaultHostTriple;
///   return toolchain.endsWith(suffix) ? toolchain.slice(0, -suffix.length) : toolchain;
/// }
/// ```
pub(crate) fn format_toolchain(
    toolchain: &str,
    default_host_triple: Option<&str>,
) -> String {
    // What:
    // `match default_host_triple` selects the triple branch or keeps the name as written.
    // Why:
    // Without a triple there is no suffix to remove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (defaultHostTriple === undefined) return toolchain;
    // ```
    return match default_host_triple {
        Some(triple) => {
            // `format!("-{triple}")` builds the suffix Starship trims.
            let suffix: String = format!("-{triple}");
            // What:
            // `.trim_end_matches(suffix.as_str())` removes the suffix when present.
            // Why:
            // The displayed toolchain name leaves out the host triple.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return toolchain.replace(new RegExp(suffix + '$'), '');
            // ```
            toolchain.trim_end_matches(suffix.as_str()).to_owned()
        }
        None => toolchain.to_owned(),
    };
}

/// What:
/// Reads `RUSTUP_TOOLCHAIN` from the snapshot and trims it.
/// Why:
/// It is the first and strongest toolchain override,
/// and Starship trims surrounding whitespace (`src/modules/rust.rs:255-259`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function envRustupToolchain(machine: MachineThePromptRunsOn): string | undefined {
///   const value = machine.variableText('RUSTUP_TOOLCHAIN');
///   return value === undefined ? undefined : value.trim();
/// }
/// ```
fn env_rustup_toolchain(machine: &MachineThePromptRunsOn) -> Option<String> {
    // What:
    // `machine.variable_text` answers UTF-8 text only,
    // and `?` ends with no environment toolchain when the variable is unset or not UTF-8.
    // Why:
    // Starship's `get_env` uses `env::var`, which refuses non-UTF-8 values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = machine.variable('RUSTUP_TOOLCHAIN');
    // if (value === undefined) return undefined;
    // ```
    let value: &str = machine.variable_text(RUSTUP_TOOLCHAIN_VARIABLE_NAME)?;
    // What:
    // `.trim().to_owned()` removes surrounding whitespace and owns the result.
    // Why:
    // Starship trims the variable's text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value.trim();
    // ```
    return Some(value.trim().to_owned());
}

/// What:
/// Runs `rustup default` and reads the first word of its output.
/// Why:
/// It is the last source Starship consults,
/// and `rustup default` prints `stable-x86_64-... (default)`
/// (`src/modules/rust.rs:261-271`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function executeRustupDefault(commands: ToolCommands, rustup: string, workingFolder: string): string | undefined {
///   const run = commands.run(rustup, ['default'], workingFolder, []);
///   const text = successfulText(run);
///   if (text === undefined) return undefined;
///   return text.stdout.trim().split(/\s+/)[0];
/// }
/// ```
fn execute_rustup_default(
    commands: &ToolCommands,
    rustup: &Path,
    working_folder: &Path,
) -> Option<String> {
    // What:
    // `commands.run` starts `rustup default` as a child with no extra variables.
    // Why:
    // The last toolchain source is a command that may be ended with the prompt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const run = commands.run(rustup, ['default'], workingFolder, []);
    // ```
    let run = commands.run(
        rustup,
        &[String::from(RUSTUP_DEFAULT_COMMAND_ARGUMENT)],
        working_folder,
        &[],
    );
    // What:
    // `.successful_text()` answers the output only for a successful child with UTF-8 streams.
    // `?` returns no toolchain when the run failed, was ended, or was not UTF-8.
    // Why:
    // Starship's `exec_cmd` accepts only a successful command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = successfulText(run);
    // if (text === undefined) return undefined;
    // ```
    let text = run.successful_text()?;
    // What:
    // `.split_whitespace().next()` takes the first whitespace-separated word of stdout,
    // and `.map(str::to_owned)` owns a copy.
    // Why:
    // `rustup default` prints the toolchain name followed by `(default)`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text.stdout.trim().split(/\s+/)[0];
    // ```
    return text.stdout.split_whitespace().next().map(str::to_owned);
}

/// What:
/// Chooses the toolchain rustup would use for this prompt.
/// Why:
/// The toolchain decides which installed compiler's version Starship shows,
/// and the selection is the part of the rust module that prevents a toolchain download.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function selectedToolchain(
///   workingFolder: string,
///   machine: MachineThePromptRunsOn,
///   settings: RustupSettings,
///   commands: ToolCommands,
///   rustup: string | undefined,
/// ): string | undefined {
///   return envRustupToolchain(machine)
///     ?? settings.lookupOverride(workingFolder)
///     ?? findRustToolchainFile(workingFolder)
///     ?? settings.defaultToolchain()
///     ?? (rustup === undefined ? undefined : executeRustupDefault(commands, rustup, workingFolder));
/// }
/// ```
pub(crate) fn selected_toolchain(
    working_folder: &Path,
    machine: &MachineThePromptRunsOn,
    settings: &RustupSettings,
    commands: &ToolCommands,
    rustup: Option<&Path>,
) -> Option<String> {
    // What:
    // `env_rustup_toolchain` answers the environment source first.
    // Why:
    // Starship's precedence puts `RUSTUP_TOOLCHAIN` above every file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fromEnvironment = envRustupToolchain(machine);
    // ```
    let from_environment: Option<String> = env_rustup_toolchain(machine);
    // What:
    // `.or_else(...)` tries the next source only when the earlier one answered `None`.
    // `settings.lookup_override(working_folder)` reads the longest matching folder override.
    // Why:
    // Starship tries overrides, toolchain files, the default toolchain and `rustup default` in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = fromEnvironment
    //   ?? settings.lookupOverride(workingFolder)
    //   ?? findRustToolchainFile(workingFolder)
    //   ?? settings.defaultToolchain()
    //   ?? (rustup ? executeRustupDefault(...) : undefined);
    // ```
    return from_environment
        .or_else(|| return settings.lookup_override(working_folder))
        .or_else(|| return find_rust_toolchain_file(working_folder))
        .or_else(|| return settings.default_toolchain().map(str::to_owned))
        .or_else(|| {
            return rustup.and_then(|manager| {
                return execute_rustup_default(commands, manager, working_folder);
            });
        });
}
