//! What:
//! Reads what Starship 1.28.0's Python module shows:
//! the version from `python --version`,
//! `python3 --version` or `python2 --version`
//! in that order,
//! and the active virtual environment's name from `VIRTUAL_ENV` and its `pyvenv.cfg`.
//! Why:
//! One command cannot give what the Python module shows:
//! the three commands' fallback order and the `python3 --version` fallback
//! are Starship's own (`src/modules/python.rs:95-153` and `src/configs/python.rs:28-57`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type PythonToolVersion = { version?: string; virtualEnvironment?: string };
//! function readPythonToolVersion(workingFolder: string, machine: MachineThePromptRunsOn, commands: ToolCommands): PythonToolVersion;
//! ```

/// Import the file path types.
/// What:
/// `Path` is a borrowed path and `PathBuf` an owned one.
/// Why:
/// The virtual environment path is turned into the folder holding `pyvenv.cfg`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the INI reader Starship uses for `pyvenv.cfg`.
/// What:
/// `rust-ini` is the INI-file library used by Starship under its crate name `ini`;
/// `Ini::load_from_file_noescape` reads a file into sections and properties
/// without interpreting backslashes.
/// Why:
/// Starship calls exactly `Ini::load_from_file_noescape(venv_path.join("pyvenv.cfg"))`
/// and reads the `prompt` key of its general section (`src/modules/python.rs:140-146`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node has no built-in INI parser; a JS INI package fills { general: { prompt: string } }.
/// ```
use ini::Ini;

/// Import the machine view.
/// What:
/// `MachineThePromptRunsOn` holds the environment snapshot whose `VIRTUAL_ENV` names the virtual environment.
/// Why:
/// Starship shows the virtual environment only when `VIRTUAL_ENV` is set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MachineThePromptRunsOn } from '../reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// Import the command runner.
/// What:
/// `ToolCommands` starts each Python command as a child its caller can end.
/// Why:
/// Each of the three commands is a separate child,
/// and a command that fails or was ended gives no output to parse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ToolCommands } from './running_a_tool_command.ts';
/// ```
use crate::reading_the_tool_versions_of_rust_python_and_java::running_a_tool_command::ToolCommands;

/// The environment variable that names the active virtual environment.
const VIRTUAL_ENV_VARIABLE_NAME: &str = "VIRTUAL_ENV";

/// The file inside a virtual environment that holds its prompt name.
const PYVENV_CONFIGURATION_FILE_NAME: &str = "pyvenv.cfg";

/// The key in the general section of `pyvenv.cfg` that names the prompt.
const PYVENV_PROMPT_KEY: &str = "prompt";

/// The argument that asks a Python interpreter for its version.
const PYTHON_VERSION_ARGUMENT: &str = "--version";

/// The default command list from Starship's Python configuration.
/// Each entry is one program and any arguments before `--version`;
/// Starship tries them in this order (`src/configs/python.rs:33-37`).
const PYTHON_COMMAND_ENTRIES: &[&[&str]] = &[&["python"], &["python3"], &["python2"]];

/// What:
/// What Starship's Python module shows for this prompt.
/// Why:
/// The module shows the version and the virtual environment as two values,
/// with each optional because a missing command or unset variable leaves its part out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PythonToolVersion = { version?: string; virtualEnvironment?: string };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PythonToolVersion {
    /// What:
    /// The shown version,
    /// formatted with Starship's default `v${raw}`,
    /// such as `v3.14.10`.
    /// `Option<String>` holds an owned text or nothing;
    /// its sibling `String` alone cannot tell "no version" from an empty one.
    /// Why:
    /// A missing or failing Python command leaves this absent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// version?: string;
    /// ```
    pub version: Option<String>,
    /// What:
    /// The trimmed virtual environment name Starship shows after the version,
    /// such as `my_venv`.
    /// `Option<String>` holds the name or nothing;
    /// its sibling `String` cannot tell an unset `VIRTUAL_ENV` from an empty name.
    /// Why:
    /// Starship shows the name from `pyvenv.cfg`'s `prompt` key or the folder name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// virtualEnvironment?: string;
    /// ```
    pub virtual_environment: Option<String>,
}

/// What:
/// Reads both values the Python module shows for one prompt.
/// Why:
/// The worker asks one function for the segment's values,
/// while the version commands stay children the caller can end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readPythonToolVersion(workingFolder: string, machine: MachineThePromptRunsOn, commands: ToolCommands): PythonToolVersion {
///   return {
///     version: readPythonVersion(workingFolder, commands),
///     virtualEnvironment: readPythonVirtualEnvironment(workingFolder, machine),
///   };
/// }
/// ```
pub fn read_python_tool_version(
    working_folder: &Path,
    machine: &MachineThePromptRunsOn,
    commands: &ToolCommands,
) -> PythonToolVersion {
    // What:
    // `read_python_version` tries the three interpreter commands in order.
    // Why:
    // It is the version part of the answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const version = readPythonVersion(workingFolder, commands);
    // ```
    let version: Option<String> = read_python_version(working_folder, commands);
    // What:
    // `read_python_virtual_environment` reads `VIRTUAL_ENV` and its `pyvenv.cfg`.
    // Why:
    // It is the virtual environment part of the answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const virtualEnvironment = readPythonVirtualEnvironment(workingFolder, machine);
    // ```
    let virtual_environment: Option<String> =
        read_python_virtual_environment(working_folder, machine);
    // What:
    // The struct literal holds both optional values and returns them together.
    // Why:
    // The caller gets the whole segment's values in one answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { version, virtualEnvironment };
    // ```
    return PythonToolVersion {
        version,
        virtual_environment,
    };
}

/// What:
/// Tries each Python interpreter command in Starship's order and parses its version.
/// Why:
/// The first command that succeeds supplies the version;
/// a command that fails,
/// times out,
/// gives invalid UTF-8 or was ended falls through to the next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readPythonVersion(workingFolder: string, commands: ToolCommands): string | undefined {
///   for (const entry of [['python'], ['python3'], ['python2']]) {
///     const [program, ...prefixArgs] = entry;
///     const output = successfulText(commands.run(program, [...prefixArgs, '--version'], workingFolder, []));
///     if (output === undefined) continue;
///     const text = output.stdout.length > 0 ? output.stdout : output.stderr;
///     const raw = text.trim().split(/\s+/)[1];
///     if (raw === undefined) return undefined;
///     return 'v' + raw;
///   }
///   return undefined;
/// }
/// ```
fn read_python_version(
    working_folder: &Path,
    commands: &ToolCommands,
) -> Option<String> {
    // What:
    // `for entry in PYTHON_COMMAND_ENTRIES` walks the three default commands in order.
    // Why:
    // Starship stops at the first command whose start and exit succeed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of PYTHON_COMMAND_ENTRIES) {
    // ```
    for entry in PYTHON_COMMAND_ENTRIES {
        // What:
        // `entry.first()` lends the program name or gives `None` for an empty entry;
        // `let Some(program_name) = ... else { continue; }` skips an empty entry.
        // Why:
        // Every default entry names a program, but the type is a slice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const program = entry[0];
        // if (program === undefined) continue;
        // ```
        let Some(program_name) = entry.first() else {
            continue;
        };
        // What:
        // `.iter().skip(1).map(|argument| argument.to_string()).collect::<Vec<String>>()`
        // copies the entry's arguments after the program name into owned strings.
        // Why:
        // `--version` is appended after any configured arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const args = entry.slice(1).map(String);
        // ```
        let mut arguments: Vec<String> = entry
            .iter()
            .skip(1)
            .map(|argument| return argument.to_string())
            .collect();
        // `.push(String::from("--version"))` appends the version flag.
        arguments.push(String::from(PYTHON_VERSION_ARGUMENT));
        // What:
        // `commands.run` starts the interpreter as a child with no extra variables.
        // Why:
        // The command's output is captured and the child can be ended by the caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const run = commands.run(program, args, workingFolder, []);
        // ```
        let run = commands.run(Path::new(program_name), &arguments, working_folder, &[]);
        // What:
        // `.successful_text()` answers the output only for a successful command with UTF-8 streams.
        // `if let Some(output)` handles the first successful command.
        // Why:
        // A failing status, a spawn failure, or an ended child falls through to the next entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const output = successfulText(run);
        // if (output === undefined) continue;
        // ```
        let Some(output) = run.successful_text() else {
            continue;
        };
        // What:
        // `if output.stdout.is_empty()` picks standard error when standard output is empty;
        // otherwise standard output is used.
        // Why:
        // Starship's `get_command_string_output` chooses stdout when non-empty, otherwise stderr.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = output.stdout.length > 0 ? output.stdout : output.stderr;
        // ```
        let combined_output: String = if output.stdout.is_empty() {
            output.stderr
        } else {
            output.stdout
        };
        // What:
        // `.split_whitespace().nth(1)` takes the second whitespace-separated word,
        // such as `3.14.10` from `Python 3.14.10`.
        // `?` ends this function with no version when the output has fewer than two words.
        // Why:
        // Starship returns no version when a successful command's output cannot be parsed,
        // and does not try the next command after that.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rawVersion = combinedOutput.trim().split(/\s+/)[1];
        // if (rawVersion === undefined) return undefined;
        // ```
        let raw_version: &str = combined_output.split_whitespace().nth(1)?;
        // What:
        // `format!("v{raw_version}")` applies Starship's default `version_format = "v${raw}"`.
        // Why:
        // Starship shows the Python version with a leading `v`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `v${rawVersion}`;
        // ```
        return Some(format!("v{raw_version}"));
    }
    return None;
}

/// What:
/// Reads the virtual environment name Starship shows.
/// Why:
/// The name comes from `VIRTUAL_ENV`'s `pyvenv.cfg` `prompt` key or the folder's own name,
/// and is absent when `VIRTUAL_ENV` is unset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readPythonVirtualEnvironment(workingFolder: string, machine: MachineThePromptRunsOn): string | undefined {
///   const venv = machine.variableText('VIRTUAL_ENV');
///   if (venv === undefined) return undefined;
///   const venvPath = Path(venv);
///   const venvFolder = isAbsolute(venvPath) ? venvPath : join(workingFolder, venvPath);
///   const name = promptFromPyvenvConfig(venvFolder) ?? folderNameOf(venvPath);
///   return name === undefined ? undefined : name.trim();
/// }
/// ```
fn read_python_virtual_environment(
    working_folder: &Path,
    machine: &MachineThePromptRunsOn,
) -> Option<String> {
    // What:
    // `machine.variable_text(VIRTUAL_ENV_VARIABLE_NAME)` gives the UTF-8 variable text or `None`.
    // `?` ends with no virtual environment when the variable is unset or not UTF-8.
    // Why:
    // Starship's `context.get_env("VIRTUAL_ENV")` needs valid UTF-8 and a set value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const venv = machine.variableText('VIRTUAL_ENV');
    // if (venv === undefined) return undefined;
    // ```
    let venv_text: &str = machine.variable_text(VIRTUAL_ENV_VARIABLE_NAME)?;
    // What:
    // `Path::new(venv_text)` borrows the variable's path.
    // Why:
    // Both the `pyvenv.cfg` read and the folder-name fallback use it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const venvPath = Path(venv);
    // ```
    let venv_path: &Path = Path::new(venv_text);
    // What:
    // `venv_path.is_absolute()` decides whether the working folder is joined;
    // a relative `VIRTUAL_ENV` is resolved against the prompt's working folder.
    // Why:
    // The `pyvenv.cfg` file must be read in a place the prompt actually works in,
    // rather than this program's own process folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const venvFolder = isAbsolute(venvPath) ? venvPath : join(workingFolder, venvPath);
    // ```
    let venv_folder: PathBuf = if venv_path.is_absolute() {
        venv_path.to_path_buf()
    } else {
        working_folder.join(venv_path)
    };
    // What:
    // `prompt_from_pyvenv_config` reads the `prompt` key from `pyvenv.cfg` when present;
    // `.or_else(|| venv_folder_name(venv_path))` falls back to the folder's own name.
    // Why:
    // Starship tries the prompt key first and the folder name second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = promptFromPyvenvConfig(venvFolder) ?? folderNameOf(venvPath);
    // ```
    let environment_name: Option<String> =
        prompt_from_pyvenv_config(&venv_folder).or_else(|| return venv_folder_name(venv_path));
    // What:
    // `.map(|name| name.trim().to_owned())` removes surrounding whitespace from the chosen name,
    // as Starship's formatter does with `e.trim()`.
    // Why:
    // Starship's default format displays the trimmed virtual environment name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return name === undefined ? undefined : name.trim();
    // ```
    return environment_name.map(|name| return name.trim().to_owned());
}

/// What:
/// Reads the `prompt` key from a virtual environment's `pyvenv.cfg`.
/// Why:
/// Starship uses the `prompt` key,
/// with surrounding parentheses removed,
/// as the virtual environment name when the file names one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function promptFromPyvenvConfig(venvFolder: string): string | undefined {
///   const ini = tryLoadIniNoEscape(join(venvFolder, 'pyvenv.cfg'));
///   if (ini === undefined) return undefined;
///   const prompt = ini.generalSection().get('prompt');
///   if (prompt === undefined) return undefined;
///   return prompt.replace(/^[()]+|[()]+$/g, '');
/// }
/// ```
fn prompt_from_pyvenv_config(venv_folder: &Path) -> Option<String> {
    // What:
    // `Ini::load_from_file_noescape` reads `pyvenv.cfg` without treating backslashes as escapes.
    // `.ok()?` returns no prompt when the file cannot be read or parsed.
    // Why:
    // Starship calls this exact function and drops its error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ini = tryLoadIniNoEscape(join(venvFolder, 'pyvenv.cfg'));
    // if (ini === undefined) return undefined;
    // ```
    let ini: Ini =
        Ini::load_from_file_noescape(venv_folder.join(PYVENV_CONFIGURATION_FILE_NAME)).ok()?;
    // What:
    // `.general_section()` borrows the properties before any `[section]` heading,
    // and `.get(PYVENV_PROMPT_KEY)` lends the `prompt` value when present.
    // Why:
    // A virtual environment's prompt name is in the general section.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prompt = ini.generalSection().get('prompt');
    // ```
    let prompt_text: &str = ini.general_section().get(PYVENV_PROMPT_KEY)?;
    // What:
    // `.trim_matches(&['(', ')'] as &[_])` removes every leading and trailing parenthesis,
    // and `.to_string()` owns the result.
    // Why:
    // Starship removes parentheses that the prompt key may wrap its name in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return prompt.replace(/^[()]+/, '').replace(/[()]+$/, '');
    // ```
    return Some(prompt_text.trim_matches(&['(', ')'] as &[_]).to_string());
}

/// What:
/// Reads the last folder name of `VIRTUAL_ENV` as the fallback virtual environment name.
/// Why:
/// Starship uses the folder name when `pyvenv.cfg` names no prompt
/// (`src/modules/python.rs:148-153`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function venvFolderName(venvPath: string): string | undefined {
///   return basename(venvPath) || undefined;
/// }
/// ```
fn venv_folder_name(venv_path: &Path) -> Option<String> {
    // What:
    // `.file_name()` lends the last path component or gives `None` for an empty path or root;
    // `.to_str()` gives text only for valid UTF-8; `.map(str::to_string)` owns the copy.
    // Why:
    // Starship's `get_venv_from_path` returns the file name as a string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return path.basename(venvPath) || undefined;
    // ```
    return venv_path
        .file_name()?
        .to_str()
        .map(std::string::ToString::to_string);
}
