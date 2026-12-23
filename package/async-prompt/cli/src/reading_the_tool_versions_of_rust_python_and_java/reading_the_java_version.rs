//! What:
//! Reads what Starship 1.28.0's Java module shows:
//! `$JAVA_HOME/bin/java -version` when `JAVA_HOME` is set,
//! otherwise `java -version`,
//! and the version text between the first pair of quotes on a `java version "` or
//! `openjdk version "` line.
//! Why:
//! The command Starship runs depends on `JAVA_HOME`,
//! which one command entry alone cannot express
//! (Starship 1.28.0 `src/modules/java.rs:59-91`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type JavaToolVersion = { version?: string };
//! function readJavaToolVersion(workingFolder: string, machine: MachineThePromptRunsOn, commands: ToolCommands): JavaToolVersion;
//! ```

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a path lent to a function;
/// its sibling `PathBuf` owns its text.
/// Why:
/// The Java command is `$JAVA_HOME/bin/java` built as an owned path,
/// or the bare name `java`.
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
/// `MachineThePromptRunsOn` holds the environment snapshot whose `JAVA_HOME` chooses the Java command.
/// Why:
/// The snapshot keeps tests away from this process's real environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MachineThePromptRunsOn } from '../reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// Import the command runner.
/// What:
/// `ToolCommands` starts the Java command as a child its caller can end.
/// Why:
/// A child ended early or failing gives no version result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ToolCommands } from './running_a_tool_command.ts';
/// ```
use crate::reading_the_tool_versions_of_rust_python_and_java::running_a_tool_command::ToolCommands;

/// The variable that names the Java installation folder.
const JAVA_HOME_VARIABLE_NAME: &str = "JAVA_HOME";

/// The folder inside a Java home that holds its programs.
const JAVA_BINARY_FOLDER_NAME: &str = "bin";

/// The Java launcher program's name.
const JAVA_PROGRAM_NAME: &str = "java";

/// The argument that asks a Java launcher for its version.
const JAVA_VERSION_ARGUMENT: &str = "-version";

/// The prefix of a line Oracle's Java launcher writes its version on.
const JAVA_VERSION_LINE_PREFIX: &str = "java version \"";

/// The prefix of a line an OpenJDK launcher writes its version on.
const OPENJDK_VERSION_LINE_PREFIX: &str = "openjdk version \"";

/// What:
/// What Starship's Java module shows for this prompt.
/// Why:
/// The module shows one optional version text;
/// a missing or failing command leaves it out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JavaToolVersion = { version?: string };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct JavaToolVersion {
    /// What:
    /// The shown version,
    /// formatted with Starship's default `v${raw}`,
    /// such as `v21.0.13.1`.
    /// `Option<String>` holds an owned text or nothing;
    /// its sibling `String` alone cannot tell "no version" from an empty one.
    /// Why:
    /// A missing,
    /// failing or ended Java command leaves this absent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// version?: string;
    /// ```
    pub version: Option<String>,
}

/// What:
/// Reads the Java version Starship shows for one prompt.
/// Why:
/// The worker asks one function for the segment's value,
/// while the command stays a child the caller can end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readJavaToolVersion(workingFolder: string, machine: MachineThePromptRunsOn, commands: ToolCommands): JavaToolVersion {
///   const command = javaCommand(machine);
///   const run = commands.run(command, ['-version'], workingFolder, []);
///   const output = successfulText(run);
///   if (output === undefined) return {};
///   const text = output.stdout.length > 0 ? output.stdout : output.stderr;
///   const raw = parseJavaVersionOutput(text);
///   return raw === undefined ? {} : { version: 'v' + raw };
/// }
/// ```
pub fn read_java_tool_version(
    working_folder: &Path,
    machine: &MachineThePromptRunsOn,
    commands: &ToolCommands,
) -> JavaToolVersion {
    // What:
    // `java_command` builds `$JAVA_HOME/bin/java` or the bare name `java`.
    // Why:
    // Starship chooses the command from `JAVA_HOME` before it starts anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = javaCommand(machine);
    // ```
    let command: PathBuf = java_command(machine);
    // What:
    // `commands.run` starts the Java launcher with `-version` and no extra variables.
    // Why:
    // `java -version` writes its version to standard error and exits zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const run = commands.run(command, ['-version'], workingFolder, []);
    // ```
    let run = commands.run(
        &command,
        &[String::from(JAVA_VERSION_ARGUMENT)],
        working_folder,
        &[],
    );
    // What:
    // `.successful_text()` answers output only for a successful child with UTF-8 streams;
    // `let Some(output) = ... else { return JavaToolVersion::default(); }` returns no value otherwise.
    // Why:
    // A failing, missing or ended Java command gives no result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = successfulText(run);
    // if (output === undefined) return {};
    // ```
    let Some(output) = run.successful_text() else {
        return JavaToolVersion::default();
    };
    // What:
    // `if output.stdout.is_empty()` chooses standard error when standard output is empty.
    // Why:
    // Starship's `get_command_string_output` reads stdout when non-empty, otherwise stderr.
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
    // `parse_java_version_output` finds the first version line and reads the text in quotes.
    // Why:
    // A version line may follow other warnings such as `Picked up JAVA_TOOL_OPTIONS`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const raw = parseJavaVersionOutput(text);
    // ```
    let raw_version: Option<String> = parse_java_version_output(&combined_output);
    // What:
    // `raw_version.map(|version| format!("v{version}"))` formats a found raw version with
    // Starship's default `version_format = "v${raw}"`.
    // Why:
    // Starship shows the Java version with a leading `v`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return raw === undefined ? {} : { version: 'v' + raw };
    // ```
    let version: Option<String> = raw_version.map(|version| return format!("v{version}"));
    // What:
    // The struct literal holds the optional version and returns it.
    // Why:
    // The caller gets the complete Java segment value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { version };
    // ```
    return JavaToolVersion {
        version,
    };
}

/// What:
/// Builds the Java launcher path Starship runs.
/// Why:
/// `JAVA_HOME` selects `$JAVA_HOME/bin/java` instead of `java` on `PATH`
/// (`src/modules/java.rs:59-76`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function javaCommand(machine: MachineThePromptRunsOn): string {
///   const javaHome = machine.variableText('JAVA_HOME');
///   if (javaHome === undefined) return 'java';
///   return join(javaHome, 'bin', 'java');
/// }
/// ```
fn java_command(machine: &MachineThePromptRunsOn) -> PathBuf {
    // What:
    // `machine.variable_text(JAVA_HOME_VARIABLE_NAME)` gives `JAVA_HOME`'s UTF-8 text
    // or `None` when the variable is unset or not valid text.
    // Why:
    // Starship's `context.get_env("JAVA_HOME")` behaves the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const javaHome = machine.variableText('JAVA_HOME');
    // ```
    let java_home: Option<&str> = machine.variable_text(JAVA_HOME_VARIABLE_NAME);
    // What:
    // `match java_home` has one arm for a set folder and one for the `java` fallback.
    // Why:
    // Without `JAVA_HOME` the launcher is resolved on `PATH`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (javaHome === undefined) return 'java';
    // ```
    return match java_home {
        Some(java_home_text) => PathBuf::from(java_home_text)
            .join(JAVA_BINARY_FOLDER_NAME)
            .join(JAVA_PROGRAM_NAME),
        None => PathBuf::from(JAVA_PROGRAM_NAME),
    };
}

/// What:
/// Extracts the Java version text from `java -version` output.
/// Why:
/// Starship scans lines for the first that starts with `java version "` or
/// `openjdk version "` and reads between the first quotes (`src/modules/java.rs:78-91`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseJavaVersionOutput(output: string): string | undefined {
///   const line = output.split('\n').find((l) => l.startsWith('java version "') || l.startsWith('openjdk version "'));
///   if (line === undefined) return undefined;
///   const version = line.split('"')[1];
///   return version === undefined || version === '' ? undefined : version;
/// }
/// ```
fn parse_java_version_output(java_version_output: &str) -> Option<String> {
    // What:
    // `.lines()` yields each line without its line ending,
    // and `.find(|line| ...)` takes the first matching line.
    // `starts_with` tests either Java launcher's prefix.
    // Why:
    // Warnings can appear above the version line, and either launcher spelling counts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const versionLine = output.split('\n').find((line) => line.startsWith('java version "') || line.startsWith('openjdk version "'));
    // if (versionLine === undefined) return undefined;
    // ```
    let version_line: &str = java_version_output.lines().find(|line| {
        return line.starts_with(JAVA_VERSION_LINE_PREFIX)
            || line.starts_with(OPENJDK_VERSION_LINE_PREFIX);
    })?;
    // What:
    // `.split('"').nth(1)` takes the text between the first and second quotes;
    // `.filter(|version| !version.is_empty())` rejects an empty version;
    // `.map(ToString::to_string)` owns a copy.
    // Why:
    // Starship reads the version exactly this way and treats empty quotes as no version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const version = versionLine.split('"')[1];
    // if (version === undefined || version === '') return undefined;
    // return version;
    // ```
    return version_line
        .split('"')
        .nth(1)
        .filter(|version| return !version.is_empty())
        .map(std::string::ToString::to_string);
}
