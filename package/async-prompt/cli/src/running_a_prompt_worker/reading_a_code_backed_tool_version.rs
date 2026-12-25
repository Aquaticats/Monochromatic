//! What:
//! Reads the value of one code-backed tool-version segment through the code written for that tool:
//! `rust`,
//! `python`,
//! `c`,
//! `java`,
//! `gradle`,
//! `terraform` and `package`.
//! Why:
//! The design's section "Segments and where their values come from" names these tools as needing
//! code beside their configuration entry because one command cannot give what Starship shows.
//! Each entry's switches decide whether the segment runs,
//! no time limit is chosen because the design's "Not decided" section leaves it open,
//! and every child the code starts stays in the worker's process group so closing the liveness pipe ends it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function isACodeBackedToolVersion(segmentName: string): boolean;
//! function codeBackedEntryIsSwitchedOn(segmentName: string, folder: string, machine: MachineThePromptRunsOn, switches: SegmentSwitches): boolean;
//! function readACodeBackedToolVersionResult(segmentName: string, folder: string, machine: MachineThePromptRunsOn, rewrite: CompiledRewrite | undefined): string | undefined;
//! ```

/// Import the borrowed path type.
/// What:
/// `Path` is a file path lent to a function;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// The reader functions take the working folder by borrowed path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the time span type.
/// What:
/// `Duration` is a length of time held as whole seconds and nanoseconds.
/// Its siblings are `Instant`,
/// a point on the monotonic clock,
/// and `SystemTime`,
/// a point on the wall clock.
/// Why:
/// Two readers take a `Duration` time limit,
/// and this file passes `Duration::MAX` so no chosen limit applies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a duration is milliseconds in TS.
/// ```
use std::time::Duration;

/// Import the compiled rewrite type.
/// What:
/// `CompiledRewrite` is one rewrite whose pattern and template were checked while reading the configuration.
/// Why:
/// A code-backed segment's value still passes through its configured rewrite before it is written as a result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CompiledRewrite } from '../reading_the_configuration/configuration_ready_to_use.ts';
/// ```
use crate::reading_the_configuration::configuration_ready_to_use::CompiledRewrite;

/// Import the switch lists of one segment.
/// What:
/// `SegmentSwitches` holds the file,
/// extension,
/// folder and environment switch lists prepared from the configuration.
/// Why:
/// A code-backed entry is checked with the same switch decision as every other tool-version entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SegmentSwitches } from '../reading_the_configuration/configuration_ready_to_use.ts';
/// ```
use crate::reading_the_configuration::configuration_ready_to_use::SegmentSwitches;

/// Import the Java tool-version reader.
/// What:
/// `read_java_tool_version` chooses `$JAVA_HOME/bin/java` or `java` and reads the version from its output.
/// Why:
/// The built-in `java` segment takes its value from this reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readJavaToolVersion } from '../reading_the_tool_versions_of_rust_python_and_java/reading_the_java_version.ts';
/// ```
use crate::reading_the_tool_versions_of_rust_python_and_java::reading_the_java_version::read_java_tool_version;

/// Import the Python tool-version reader and its answer type.
/// What:
/// `read_python_tool_version` tries `python`,
/// `python3` and `python2` and reads `VIRTUAL_ENV`;
/// `PythonToolVersion` holds the version and virtual-environment texts.
/// Why:
/// The built-in `python` segment takes both of its values from this reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PythonToolVersion, readPythonToolVersion } from '../reading_the_tool_versions_of_rust_python_and_java/reading_the_python_version.ts';
/// ```
use crate::reading_the_tool_versions_of_rust_python_and_java::reading_the_python_version::{
    PythonToolVersion,
    read_python_tool_version,
};

/// Import the Rust tool-version reader.
/// What:
/// `read_rust_tool_version` selects the toolchain rustup would choose and reads the version from its compiler or manual page.
/// Why:
/// The built-in `rust` segment takes its `$version` value from this reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readRustToolVersion } from '../reading_the_tool_versions_of_rust_python_and_java/reading_the_rust_version.ts';
/// ```
use crate::reading_the_tool_versions_of_rust_python_and_java::reading_the_rust_version::read_rust_tool_version;

/// Import the command runner shared by the Rust,
/// Python and Java readers.
/// What:
/// `ToolCommands` starts each tool command with the snapshot environment and keeps it reachable for cancellation.
/// Why:
/// The three readers take one of these around every command they start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ToolCommands } from '../reading_the_tool_versions_of_rust_python_and_java/running_a_tool_command.ts';
/// ```
use crate::reading_the_tool_versions_of_rust_python_and_java::running_a_tool_command::ToolCommands;

/// Import the cancellation switch the four other readers share.
/// What:
/// `ChildCancellation` is the switch that stops a reader's running children and refuses later commands.
/// Why:
/// The C and package readers each take a switch even though the worker ends their children through its process group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChildCancellation } from '../reading_the_versions_of_c_gradle_terraform_and_package/children_the_caller_can_end.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::children_the_caller_can_end::ChildCancellation;

/// Import the C compiler version reader.
/// What:
/// `read_the_c_compiler_version` tries `cc`,
/// `gcc` and `clang` in order and parses the version and compiler hint.
/// Why:
/// The built-in `c` segment takes its version and compiler suffix from this reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readTheCCompilerVersion } from '../reading_the_versions_of_c_gradle_terraform_and_package/reading_the_c_compiler_version.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_c_compiler_version::read_the_c_compiler_version;

/// Import the Gradle version reader.
/// What:
/// `read_the_gradle_version` reads the wrapper properties file and runs no command.
/// Why:
/// The built-in `gradle` segment takes its version from this file read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readTheGradleVersion } from '../reading_the_versions_of_c_gradle_terraform_and_package/reading_the_gradle_version.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_gradle_version::read_the_gradle_version;

/// Import the package version reader.
/// What:
/// `read_the_package_version` tries every manifest getter in Starship's order.
/// Why:
/// The built-in `package` segment takes its version from this reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readThePackageVersion } from '../reading_the_versions_of_c_gradle_terraform_and_package/reading_the_package_version.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_package_version::read_the_package_version;

/// Import the Terraform workspace reader.
/// What:
/// `read_the_terraform_workspace` reads `TF_WORKSPACE`,
/// `TF_DATA_DIR` and `.terraform/environment` and runs no command.
/// Why:
/// The built-in `terraform` segment's default text is the workspace only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readTheTerraformWorkspace } from '../reading_the_versions_of_c_gradle_terraform_and_package/reading_the_terraform_workspace.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_terraform_workspace::read_the_terraform_workspace;

/// Import the machine view.
/// What:
/// `MachineThePromptRunsOn` holds the environment snapshot and file-tree root the readers inspect.
/// Why:
/// Every reader takes the same machine view the switch decision uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MachineThePromptRunsOn } from '../reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// Import the entry switch decision.
/// What:
/// `entry_is_switched_on` checks a tool-version entry's file,
/// extension,
/// folder and environment switches.
/// Why:
/// A code-backed entry runs only when the configuration switches it on,
/// just as a command-backed entry does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { entryIsSwitchedOn } from '../running_a_tool_version_entry/deciding_whether_an_entry_is_switched_on.ts';
/// ```
use crate::running_a_tool_version_entry::deciding_whether_an_entry_is_switched_on::entry_is_switched_on;

/// Import the rewrite step for a finished segment value.
/// What:
/// `text_after_rewrite` applies a segment's optional compiled rewrite to its text.
/// Why:
/// A code-backed value becomes the same rewritten text a command-backed entry would write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { textAfterRewrite } from './a_segment_result_after_its_rewrites.ts';
/// ```
use crate::running_a_prompt_worker::a_segment_result_after_its_rewrites::text_after_rewrite;

/// Import the function that replaces hidden characters with visible names.
/// What:
/// `visible` returns a copy of a text where control and hidden characters show as names instead.
/// Why:
/// A tool's version text is text nobody vetted and must be safe before the result is written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { visible } from '../making_text_safe_for_a_shell_and_a_terminal/visible_text_for_a_terminal.ts';
/// ```
use crate::making_text_safe_for_a_shell_and_a_terminal::visible_text_for_a_terminal::visible;

/// What:
/// `NO_TIME_LIMIT` is `Duration::MAX`,
/// the largest span a `Duration` can hold.
/// Its sibling `Duration::ZERO` stands for no wait and `Duration::from_millis` for a chosen wait;
/// `Duration::MAX` is used here because it never falls before any elapsed time the reader measures.
/// Why:
/// The design's section "Not decided" leaves the limit after which a segment is given up open,
/// and the liveness pipe ends the worker and every process in its group.
/// Passing this value makes each reader's `checked_sub(elapsed)` check always leave time,
/// so no arbitrary limit is chosen in this program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_TIME_LIMIT = Number.POSITIVE_INFINITY;
/// ```
const NO_TIME_LIMIT: Duration = Duration::MAX;

/// What:
/// Says whether a segment name is one of the seven tools whose value is read by code.
/// Why:
/// The worker's segment loop asks this before deciding between code and a `run` list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isACodeBackedToolVersion(segmentName: string): boolean {
///   return ['rust', 'python', 'c', 'java', 'gradle', 'terraform', 'package'].includes(segmentName);
/// }
/// ```
pub fn is_a_code_backed_tool_version(segment_name: &str) -> bool {
    // What:
    // `match` compares the borrowed segment name with the seven fixed names;
    // the `|` patterns list alternatives of the same arm.
    // Why:
    // The seven names are the design's tools whose values need code beside their entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (segmentName) {
    //   case 'rust': case 'python': case 'c': case 'java':
    //   case 'gradle': case 'terraform': case 'package': return true;
    //   default: return false;
    // }
    // ```
    return match segment_name {
        "rust" | "python" | "c" | "java" | "gradle" | "terraform" | "package" => true,
        // What:
        // The `_` pattern matches every other segment name.
        // Why:
        // Every other entry is either handled elsewhere or runs its configured command list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: return false;
        // ```
        _ => false,
    };
}

/// What:
/// Says whether one code-backed entry is switched on by its switch lists.
/// Why:
/// `package` has no detection list in Starship and shows whenever its getter finds a version,
/// while every other code-backed entry follows the same switch decision as any tool-version entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function codeBackedEntryIsSwitchedOn(
///   segmentName: string,
///   folder: string,
///   machine: MachineThePromptRunsOn,
///   switches: SegmentSwitches,
/// ): boolean {
///   if (segmentName === 'package' && switchesAreEmpty(switches)) return true;
///   return entryIsSwitchedOn(folder, machine, switches);
/// }
/// ```
pub fn code_backed_entry_is_switched_on(
    segment_name: &str,
    working_folder: &Path,
    machine: &MachineThePromptRunsOn,
    switches: &SegmentSwitches,
) -> bool {
    // What:
    // `if segment_name == "package" && switches_are_empty(switches)` matches the shipped default's empty package entry.
    // `switches_are_empty` borrows the switch lists, and `switches` itself is lent by the caller.
    // Why:
    // Starship 1.28.0's package module has no detection scan and calls `get_version` every time
    // (`src/modules/package.rs:17-48`), so the empty shipped entry stays switched on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (segmentName === 'package' && switchesAreEmpty(switches)) return true;
    // ```
    if segment_name == "package" && switches_are_empty(switches) {
        // The early `true` answer keeps the default package entry on without a switch name.
        return true;
    }
    // What:
    // `entry_is_switched_on` borrows the folder,
    // machine view and switch lists and answers whether a positive switch matches.
    // Why:
    // A user override that gives `package` switches,
    // and every other code-backed entry,
    // uses exactly the configured switch decision.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return entryIsSwitchedOn(folder, machine, switches);
    // ```
    return entry_is_switched_on(working_folder, machine, switches);
}

/// What:
/// Reads one code-backed segment's value and turns it into its result text.
/// `Option<String>` is either the owned result text or nothing when the reader gave no value;
/// its siblings are `Result<String, Error>` for a failure with a reason and a plain `String` unable to say "no value".
/// Why:
/// The worker only needs the final result text,
/// including the configured rewrite and visible names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readACodeBackedToolVersionResult(
///   segmentName: string,
///   workingFolder: string,
///   machine: MachineThePromptRunsOn,
///   rewrite: CompiledRewrite | undefined,
/// ): string | undefined {
///   const value = readCodeBackedValue(segmentName, workingFolder, machine);
///   if (value === undefined) return undefined;
///   return visible(textAfterRewrite(rewrite, value));
/// }
/// ```
pub fn read_a_code_backed_tool_version_result(
    segment_name: &str,
    working_folder: &Path,
    machine: &MachineThePromptRunsOn,
    rewrite: Option<&CompiledRewrite>,
) -> Option<String> {
    // What:
    // `read_code_backed_value` answers the raw value text or `None`.
    // Why:
    // The rewrite and visible-name step below applies only when there is a value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = readCodeBackedValue(segmentName, workingFolder, machine);
    // ```
    let value: Option<String> =
        read_code_backed_value(segment_name, working_folder, machine);
    // What:
    // `match value` handles a present value and a missing one.
    // Why:
    // The present value gets its rewrite and visible names, while the missing one stays `None`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value === undefined ? undefined : visible(textAfterRewrite(rewrite, value));
    // ```
    let text: Option<String> = match value {
        // What:
        // `Some(version_text)` moves the owned value text out of the option.
        // Why:
        // The text passes into the rewrite step and then becomes the result text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // {
        //   const rewritten = textAfterRewrite(rewrite, versionText);
        //   return visible(rewritten);
        // }
        // ```
        Some(version_text) => {
            // What:
            // `text_after_rewrite(rewrite, version_text)` borrows the optional rewrite, moves the value text, and returns the rewritten owned text.
            // Why:
            // A code-backed segment has the same rewrite behavior as a command-backed one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const rewritten = textAfterRewrite(rewrite, versionText);
            // ```
            let rewritten: String = text_after_rewrite(rewrite, version_text);
            // What:
            // `visible(&rewritten)` borrows the rewritten text and returns an owned copy with hidden characters named;
            // `Some(...)` wraps it as the present case of `Option`.
            // Why:
            // The result folder must hold terminal-safe text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return visible(rewritten);
            // ```
            Some(visible(&rewritten))
        }
        // What:
        // `None` is the absent case of `Option`.
        // Why:
        // A reader with no value gives no result text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        None => None,
    };
    // What:
    // The tail expression returns the optional result text.
    // Why:
    // The worker sends it to the main loop, which writes non-empty text as a result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text;
    // ```
    return text;
}

/// What:
/// Reads the raw value of one code-backed tool-version segment through its reader.
/// Why:
/// Each tool needs its own inputs and Starship default settings,
/// and all seven are dispatched from one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readCodeBackedValue(segmentName: string, workingFolder: string, machine: MachineThePromptRunsOn): string | undefined
/// ```
fn read_code_backed_value(
    segment_name: &str,
    working_folder: &Path,
    machine: &MachineThePromptRunsOn,
) -> Option<String> {
    // What:
    // `ToolCommands::from_machine(machine)` copies the snapshot's variables into a runner for the Rust, Python and Java readers.
    // `machine` is borrowed so the readers still use the same machine view.
    // Why:
    // Each command runs with the prompt's environment rather than this process's real one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const commands = ToolCommands.fromMachine(machine);
    // ```
    let commands: ToolCommands = ToolCommands::from_machine(machine);
    // What:
    // `ChildCancellation::new()` makes an unended switch for the C and package readers.
    // Why:
    // The readers take a switch, and the worker's process group ends their children when the liveness pipe closes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cancellation = new ChildCancellation();
    // ```
    let cancellation: ChildCancellation = ChildCancellation::new();
    // What:
    // `match segment_name` chooses the reader for one of the seven tool names.
    // Why:
    // Each tool has its own inputs and Starship rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (segmentName) { ... }
    // ```
    return match segment_name {
        // What:
        // The `"rust"` arm reads the Rust answer and takes its `$version` value.
        // Why:
        // Starship's default Rust format shows `$version`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'rust': return readRustToolVersion(workingFolder, machine, commands).version;
        // ```
        "rust" => read_rust_tool_version(working_folder, machine, &commands).version,
        // What:
        // The `"python"` arm reads the Python answer and combines its version and virtual-environment name.
        // Why:
        // Starship's default Python format shows both when they exist.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'python': return pythonToolVersionText(readPythonToolVersion(workingFolder, machine, commands));
        // ```
        "python" => python_tool_version_text(read_python_tool_version(
            working_folder,
            machine,
            &commands,
        )),
        // What:
        // The `"c"` arm reads the compiler answer with `NO_TIME_LIMIT` and builds Starship's version text.
        // Why:
        // Starship's default C format shows the version and the compiler suffix.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'c': {
        //   const compiler = readTheCCompilerVersion(workingFolder, machine, NO_TIME_LIMIT, cancellation);
        //   return compiler === undefined ? undefined : compiler.starshipText();
        // }
        // ```
        // What:
        // `.map(|compiler| compiler.starship_text())` keeps a present compiler answer and converts it to Starship's shown text;
        // the closure `|compiler|` borrows the answer and `.starship_text()` builds the owned text.
        // Why:
        // The C segment shows `v<version>` plus an optional `-gcc` or `-clang` suffix,
        // and no answering compiler gives none.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'c': return readTheCCompilerVersion(...)?.starshipText();
        // ```
        "c" => read_the_c_compiler_version(
            working_folder,
            machine,
            NO_TIME_LIMIT,
            &cancellation,
        )
        .map(|compiler| return compiler.starship_text()),
        // What:
        // The `"java"` arm reads the Java answer and takes its `$version` value.
        // Why:
        // Starship's default Java format shows `$version`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'java': return readJavaToolVersion(workingFolder, machine, commands).version;
        // ```
        "java" => read_java_tool_version(working_folder, machine, &commands).version,
        // What:
        // The `"gradle"` arm reads the wrapper properties with recursion off.
        // Why:
        // Starship 1.28.0's default `recursive` setting is `false`
        // (`src/configs/gradle.rs:22-35`), and the configuration has no key for it yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'gradle': return readTheGradleVersion(workingFolder, false);
        // ```
        "gradle" => read_the_gradle_version(working_folder, false),
        // What:
        // The `"terraform"` arm reads the workspace only and runs no command.
        // Why:
        // Starship's default Terraform format does not contain `$version`,
        // so `terraform` and `tofu` never run for the default text, as the design says.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'terraform': return readTheTerraformWorkspace(workingFolder, machine);
        // ```
        "terraform" => read_the_terraform_workspace(working_folder, machine),
        // What:
        // The `"package"` arm reads the manifests with `display_private` off and `NO_TIME_LIMIT`.
        // Why:
        // Starship 1.28.0's default `display_private` setting is `false`
        // (`src/configs/package.rs:25-26`), and the configuration has no key for it yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'package': return readThePackageVersion(workingFolder, machine, false, NO_TIME_LIMIT, cancellation);
        // ```
        "package" => read_the_package_version(
            working_folder,
            machine,
            false,
            NO_TIME_LIMIT,
            &cancellation,
        ),
        // What:
        // Every other segment name has no code-backed value.
        // Why:
        // The worker calls this only for names `is_a_code_backed_tool_version` accepted,
        // so an unexpected name gives no value instead of panicking.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: return undefined;
        // ```
        _ => None,
    };
}

/// What:
/// Builds one segment text from Python's version and virtual-environment values.
/// `Option<String>` is the joined text or nothing when both values are absent;
/// its sibling `String` alone cannot say "no Python value".
/// Why:
/// The design leaves the text between a segment's values undecided,
/// so this follows Starship 1.28.0's default Python format,
/// which puts the virtual-environment name in parentheses after the version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pythonToolVersionText(answer: PythonToolVersion): string | undefined {
///   const version = answer.version;
///   const environment = answer.virtualEnvironment;
///   if (version !== undefined && environment !== undefined) return `${version} (${environment})`;
///   if (version !== undefined) return version;
///   if (environment !== undefined) return `(${environment})`;
///   return undefined;
/// }
/// ```
fn python_tool_version_text(answer: PythonToolVersion) -> Option<String> {
    // What:
    // The tuple pattern borrows both optional fields by moving the owned answer's fields into the match.
    // Why:
    // Each combination of the version and the virtual-environment name becomes one text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [version, environment] = [answer.version, answer.virtualEnvironment];
    // ```
    return match (answer.version, answer.virtual_environment) {
        // What:
        // `(Some(version), Some(environment))` is the case where both values exist.
        // `format!` builds the owned text with a space and parentheses around the environment name.
        // Why:
        // Starship's default format shows `${version} (${virtualenv})`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `${version} (${environment})`;
        // ```
        (Some(version), Some(environment)) => Some(format!("{version} ({environment})")),
        // What:
        // `(Some(version), None)` is the case where only the interpreter version exists.
        // Why:
        // The version is the whole shown value then.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return version;
        // ```
        (Some(version), None) => Some(version),
        // What:
        // `(None, Some(environment))` is the case where only the virtual environment exists.
        // Why:
        // Starship's default format still shows the environment in parentheses without a version.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `(${environment})`;
        // ```
        (None, Some(environment)) => Some(format!("({environment})")),
        // What:
        // `(None, None)` is the case where neither value exists.
        // Why:
        // The Python segment then has no value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        (None, None) => None,
    };
}

/// What:
/// Says whether all four switch lists of a segment are empty.
/// Why:
/// The shipped default's `package` entry has no switches,
/// and Starship's package module has no detection list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function switchesAreEmpty(switches: SegmentSwitches): boolean {
///   return switches.files.length === 0
///     && switches.extensions.length === 0
///     && switches.folders.length === 0
///     && switches.environment.length === 0;
/// }
/// ```
fn switches_are_empty(switches: &SegmentSwitches) -> bool {
    // What:
    // The boolean expression checks that each of the four lists has length zero.
    // Why:
    // An entry with no switch name has no configured condition to turn it on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return switches.files.length === 0 && switches.extensions.length === 0
    //   && switches.folders.length === 0 && switches.environment.length === 0;
    // ```
    return switches.files.is_empty()
        && switches.extensions.is_empty()
        && switches.folders.is_empty()
        && switches.environment.is_empty();
}
