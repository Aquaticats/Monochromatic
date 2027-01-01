//! What:
//! Reads the C compiler version and compiler name the way Starship 1.28.0's C module does:
//! trying `cc --version`,
//! then `gcc --version`,
//! then `clang --version`,
//! taking the first successful output,
//! picking the first whitespace-separated word that parses as a semantic version,
//! and naming the compiler from hints in that output.
//! Why:
//! The design asks for "three compilers tried in turn,
//! and which one answered",
//! and the evidence record records the same order and output rules from Starship.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type CCompilerName = 'clang' | 'gcc';
//! type CCompilerVersion = { version: string; compiler?: CCompilerName };
//! function readTheCCompilerVersion(folder: string, machine: MachineThePromptRunsOn, timeoutMs: number, cancellation: ChildCancellation): CCompilerVersion | undefined;
//! ```

/// Import the borrowed path type.
/// What:
/// `Path` is a file path that belongs to someone else.
/// Its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Every compiler command runs in the working folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the time span type.
/// What:
/// `Duration` is a length of time held as seconds and nanoseconds.
/// Its siblings are `Instant`,
/// a monotonic clock point,
/// and `SystemTime`,
/// a wall-clock point.
/// Why:
/// The caller decides how long each compiler attempt may take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a duration is milliseconds in TS.
/// ```
use std::time::Duration;

/// Import the semantic version parser.
/// What:
/// `semver` is the Rust project's library for the Semantic Versioning grammar,
/// and `Version::parse` accepts only a well-formed semantic version.
/// Why:
/// Starship v1.28.0 `src/modules/cc.rs:65-77` finds the compiler's version by testing each output word with this parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import semver from 'semver';
/// // semver.parse(word) !== null
/// ```
use semver::Version;

/// Import the caller's end switch.
/// What:
/// `ChildCancellation` is the switch that ends running children.
/// Why:
/// A cancelled reading ends the compiler child and tries no later compiler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChildCancellation } from './children_the_caller_can_end.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::children_the_caller_can_end::ChildCancellation;

/// Import the ordered command runner.
/// What:
/// `try_tool_commands_in_order` runs each command in list order and returns the first successful output.
/// Why:
/// The three compilers are one such list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tryToolCommandsInOrder } from './trying_tool_commands_in_order.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::trying_tool_commands_in_order::try_tool_commands_in_order;

/// Import the machine view.
/// What:
/// `MachineThePromptRunsOn` holds the environment snapshot and search path.
/// Why:
/// Each compiler is looked up and started from the snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MachineThePromptRunsOn } from '../reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// What:
/// The three compiler commands in Starship's order,
/// from Starship v1.28.0 `src/configs/c.rs:27-34`.
/// Why:
/// The first command that succeeds answers,
/// and the later commands run only when it failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const C_COMPILER_COMMANDS = [
///   ['cc', '--version'],
///   ['gcc', '--version'],
///   ['clang', '--version'],
/// ];
/// ```
const C_COMPILER_COMMANDS: [&[&str]; 3] = [
    &["cc", "--version"],
    &["gcc", "--version"],
    &["clang", "--version"],
];

/// What:
/// The text Starship's C module looks for to name the compiler `clang`,
/// from Starship v1.28.0 `src/modules/cc.rs:116`.
/// Why:
/// A compiler output holding `clang` names the compiler `clang`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLANG_OUTPUT_HINT = 'clang';
/// ```
const CLANG_OUTPUT_HINT: &str = "clang";

/// What:
/// The text Starship's C module looks for to name the compiler `gcc`,
/// from Starship v1.28.0 `src/modules/cc.rs:116`.
/// Why:
/// An output holding the Free Software Foundation notice names the compiler `gcc`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GCC_OUTPUT_HINT = 'Free Software Foundation';
/// ```
const GCC_OUTPUT_HINT: &str = "Free Software Foundation";

/// What:
/// The compiler name Starship puts after the version as `-clang` or `-gcc`.
/// Why:
/// It has exactly two values,
/// and a string would allow a mistyped name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CCompilerName = 'clang' | 'gcc';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CCompilerName {
    /// What:
    /// The output named `clang`.
    /// Why:
    /// The module shows `-clang` after the version.
    Clang,
    /// What:
    /// The output carried the Free Software Foundation notice.
    /// Why:
    /// The module shows `-gcc` after the version.
    Gcc,
}

/// What:
/// The methods a compiler name needs for display.
/// Why:
/// The name enum stands apart from the text Starship shows for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compilerNameText(name: CCompilerName): string;
/// ```
impl CCompilerName {
    /// What:
    /// Returns the text Starship prints after the version:
    /// `clang` or `gcc`.
    /// Why:
    /// The display layer needs Starship's exact lowercase word without duplicating the match.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return name;
    /// ```
    pub fn starship_text(&self) -> &str {
        // What:
        // `match` on `&self` chooses the borrowed text of each variant.
        // Why:
        // Both variants map directly to the literal Starship prints.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return self === 'Clang' ? 'clang' : 'gcc';
        // ```
        return match self {
            // What: `CCompilerName::Clang` is the variant for output holding `clang`.
            // Why: Its shown suffix is `clang`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'clang';
            // ```
            CCompilerName::Clang => "clang",
            // What: `CCompilerName::Gcc` is the variant for the Free Software Foundation output.
            // Why: Its shown suffix is `gcc`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'gcc';
            // ```
            CCompilerName::Gcc => "gcc",
        };
    }
}

/// What:
/// The version and optional compiler name Starship's C module shows.
/// Why:
/// The version is required and the name may be absent when neither hint appears.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CCompilerVersion = { version: string; compiler: CCompilerName | undefined };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CCompilerVersion {
    /// What:
    /// The first output word that parsed as a semantic version,
    /// without a leading `v`.
    /// Why:
    /// `starship_text` applies Starship's default `v${raw}` format to this word.
    pub version: String,
    /// What:
    /// The compiler name its output hinted,
    /// or `None` when neither hint appeared.
    /// Why:
    /// The default format omits the `-name` part when no hint matches.
    pub compiler: Option<CCompilerName>,
}

/// What:
/// The methods that build the text Starship's default C format shows.
/// Why:
/// Starship's default format prints `$version`,
/// then `-$name` when the compiler name is known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function starshipText(c: CCompilerVersion): string;
/// ```
impl CCompilerVersion {
    /// What:
    /// Builds the version text with Starship's default `v${raw}` version format and its optional `-name` suffix.
    /// Why:
    /// The `c` segment needs the whole shown value `v16.2.1-gcc` without repeating the format rule.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return `v${version}` + (compiler === undefined ? '' : `-${compilerNameText(compiler)}`);
    /// ```
    pub fn starship_text(&self) -> String {
        // What:
        // `format!("v{}", self.version)` builds the version text with Starship's default leading `v`.
        // Why:
        // Starship's default `version_format` is `v${raw}`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let text = `v${self.version}`;
        // ```
        let mut text: String = format!("v{}", self.version);
        // What:
        // `if let Some(compiler) = &self.compiler` borrows the optional compiler name when present.
        // Why:
        // The default format includes `-$name` only when a hint matched.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (self.compiler !== undefined) text += `-${compilerNameText(self.compiler)}`;
        // ```
        if let Some(compiler) = &self.compiler {
            text.push('-');
            text.push_str(compiler.starship_text());
        }
        return text;
    }
}

/// What:
/// Reads one compiler output's version word and compiler name.
/// `Option<CCompilerVersion>` is either both values or nothing;
/// its siblings are `Result<CCompilerVersion, Error>` for a failure with a reason,
/// and a plain value that cannot say "no version word".
/// Why:
/// The parser is separate so a test can cover an output with no version word and an output with each hint.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseCCompilerOutput(stdout: string): CCompilerVersion | undefined
/// ```
pub fn parse_c_compiler_output(stdout: &str) -> Option<CCompilerVersion> {
    // What:
    // `stdout.split_whitespace()` yields every whitespace-separated word without allocating a list.
    // Why:
    // Starship searches those words for the first one that parses as a semantic version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const word of stdout.split(/\s+/)) {
    // ```
    let found_word: Option<&str> = stdout
        .split_whitespace()
        .find(|word| return Version::parse(word).is_ok());
    // What:
    // `?` returns `None` when no word parsed as a semantic version.
    // Why:
    // Without a version word the default format shows no version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (foundWord === undefined) return undefined;
    // ```
    let version_word: &str = found_word?;
    // What:
    // `.to_string()` copies the borrowed version word into an owned `String`.
    // Why:
    // The answer keeps the word after the output text is dropped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const version = versionWord;
    // ```
    let version: String = version_word.to_string();
    // What:
    // `.contains(CLANG_OUTPUT_HINT)` asks whether the whole output holds `clang`.
    // Why:
    // Starship checks the clang hint before the Free Software Foundation hint.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const compiler = stdout.includes(CLANG_OUTPUT_HINT) ? 'Clang' : stdout.includes(GCC_OUTPUT_HINT) ? 'Gcc' : undefined;
    // ```
    let compiler: Option<CCompilerName> = if stdout.contains(CLANG_OUTPUT_HINT) {
        Some(CCompilerName::Clang)
    } else if stdout.contains(GCC_OUTPUT_HINT) {
        Some(CCompilerName::Gcc)
    } else {
        None
    };
    // What:
    // `Some(CCompilerVersion { ... })` wraps the two parsed values as the answer.
    // Why:
    // The caller gets the version and name together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { version, compiler };
    // ```
    return Some(CCompilerVersion {
        version,
        compiler,
    });
}

/// What:
/// Reads the C compiler version in the Starship order and returns the parsed value.
/// Why:
/// This is the one function a worker calls for the `c` segment,
/// and it starts a child only when a matching project switched the segment on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheCCompilerVersion(folder: string, machine: MachineThePromptRunsOn, timeout: number, cancellation: ChildCancellation): CCompilerVersion | undefined
/// ```
pub fn read_the_c_compiler_version(
    working_folder: &Path,
    machine: &MachineThePromptRunsOn,
    timeout: Duration,
    cancellation: &ChildCancellation,
) -> Option<CCompilerVersion> {
    // What:
    // `try_tool_commands_in_order` returns the first successful compiler's output as `Option`,
    // and `?` ends with `None` when all three failed.
    // Why:
    // Starship stops at the first successful compiler command,
    // even if its output has no version word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = tryToolCommandsInOrder(C_COMPILER_COMMANDS, folder, machine, timeout, cancellation);
    // if (output === undefined) return undefined;
    // ```
    let output = try_tool_commands_in_order(
        &C_COMPILER_COMMANDS,
        working_folder,
        machine,
        timeout,
        cancellation,
    )?;
    // What:
    // `.stdout` borrows the successful command's standard output text.
    // Why:
    // Starship's C module reads only stdout for both the version and the name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parseCCompilerOutput(output.stdout);
    // ```
    return parse_c_compiler_output(&output.stdout);
}
