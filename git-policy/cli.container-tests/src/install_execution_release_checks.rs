//! What:
//!  The installed release checks of `native:install`:
//!  the wrapper version line and the root-mode words line.
//! Why:
//!  An install must refuse a build that is not the release asked for,
//!  must ask the root-mode words from the release floor onward,
//!  and must let an older release roll back without a check it cannot answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // native-install.ts release checks
//! ```

/// Import the command runner seam and outcome record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const versionAnswer = await runGateCommandOrThrow(...);
/// ```
use crate::install_execution_command::{
    InstallCommandOutcome,
    InstallCommandRunner,
};
/// Import the bounded Git version query.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // runGateCommandOrThrow({ program: gitProgram, args: ['--version'], workingDirectory: repository })
/// ```
use crate::install_execution_git_query::git_version_command_with;
/// Import the refusal type for a release mismatch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // new NativeGateError(message)
/// ```
use crate::installation_gate_error::InstallationGateError;
/// Import the Git program name the sentences name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gitProgram } from './native-gate-paths.ts';
/// ```
use crate::installation_git_common_directory::GIT_PROGRAM;
/// Import the release metadata and version-line builders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ROOT_MODES_FIRST_RELEASE, ROOT_MODE_WORDS, WRAPPER_TOOL_NAME, rootModesVersionLine, wrapperVersionLine } from './native-install-steps.ts';
/// ```
use crate::installation_release_version::{
    ROOT_MODE_WORDS,
    ROOT_MODES_FIRST_RELEASE,
    WRAPPER_TOOL_NAME,
    root_modes_version_line,
    wrapper_version_line,
};
/// Import JavaScript-compatible trimming for the printed answer and refusal detail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // .trim() and .trimEnd()
/// ```
use monochromatic_javascript_text::trim_javascript as javascript_trimmed;
/// Import the end trim helper for the printed answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // .trimEnd()
/// ```
use monochromatic_javascript_text::trim_javascript_end as javascript_trim_end;

/// What:
///  `wrapper_command_name` strips the captured `cargo:` tool prefix from the wrapper tool id.
///  Its sibling `WRAPPER_TOOL_NAME` keeps the full tool id.
/// Why:
///  Every mismatch refusal tells a person which command to check on `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// wrapperToolName.slice('cargo:'.length)
/// ```
fn wrapper_command_name() -> &'static str {
    // What:
    //  `strip_prefix` returns the name without the `cargo:` prefix or the whole
    //  id when the prefix is absent.
    // Why:
    //  The captured hint names the executable, not the tool id.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return wrapperToolName.startsWith('cargo:') ? wrapperToolName.slice('cargo:'.length) : wrapperToolName;
    // ```
    return WRAPPER_TOOL_NAME
        .strip_prefix("cargo:")
        .unwrap_or(WRAPPER_TOOL_NAME);
}

/// What:
///  `check_installed_release_with` checks and prints the installed wrapper's version line,
///  then checks and prints its root-mode words line when the release answers them.
/// Why:
///  A wrong installed release or lost root-mode dispatch refuses before the lock is committed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function checkInstalledRelease({ repository, version, asksTheRootModes }): Promise<void> {
///   const versionAnswer = await runGateCommandOrThrow({ program: gitProgram, args: ['--version'], workingDirectory: repository });
///   printLine((versionAnswer.stdout + versionAnswer.stderr).trimEnd());
///   if (!(versionAnswer.stdout + versionAnswer.stderr).includes(wrapperVersionLine({ version }))) throw new NativeGateError(...);
///   if (asksTheRootModes) {
///     const modesReported = (await runGateCommandOrThrow({ program: gitProgram, args: [rootModeWords[0], rootModeWords[1], '--version'], workingDirectory: repository })).stdout;
///     printLine(modesReported.trimEnd());
///     if (!modesReported.includes(rootModesVersionLine({ version }))) throw new NativeGateError(...);
///   } else {
///     printLine(`${version} is before ${rootModesFirstRelease}, ...`);
///   }
/// }
/// ```
pub fn check_installed_release_with(
    runner: &mut dyn InstallCommandRunner,
    repository: &str,
    version: &str,
    asks_root_modes: bool,
    environment: &[(String, String)],
    print_line: &mut dyn FnMut(&str),
) -> Result<(), InstallationGateError> {
    // What: `version_arguments` holds the one `--version` argument.
    // Why:  The installed wrapper's version line is asked with that option.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const versionArguments = ['--version'];
    // ```
    let version_arguments: Vec<String> = vec![String::from("--version")];
    // What: `version_answer` is the completed Git version command.
    // Why:  Its two streams are printed and searched for the release line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const versionAnswer = await runGateCommandOrThrow(...);
    // ```
    let version_answer: InstallCommandOutcome = git_version_command_with(
        runner,
        repository,
        version_arguments.as_slice(),
        environment,
    )?;
    // What: `version_combined` owns standard output then standard error.
    // Why:  The release check reads either stream the installed wrapper uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const combined = versionAnswer.stdout + versionAnswer.stderr;
    // ```
    let version_combined: String = format!("{}{}", version_answer.stdout, version_answer.stderr);
    // What: `version_printed` borrows the combined answer without trailing whitespace.
    // Why:  The captured command prints the answer with `.trimEnd()`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // printLine(combined.trimEnd());
    // ```
    let version_printed: &str = javascript_trim_end(version_combined.as_str());
    // What: `print_line` writes the installed version answer.
    // Why:  A person reads what the installed wrapper printed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // printLine(versionPrinted);
    // ```
    print_line(version_printed);
    // What: `version_line` is the release text the answer must hold.
    // Why:  A different release refuses the install.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const versionLine = wrapperVersionLine({ version });
    // ```
    let version_line: String = wrapper_version_line(version);
    if !version_combined.contains(version_line.as_str()) {
        // What: `reported` is the answer trimmed on both sides, or `(nothing)`.
        // Why:
        //  The captured refusal names what the wrapper actually printed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reported = combined.trim() || '(nothing)';
        // ```
        let trimmed: &str = javascript_trimmed(version_combined.as_str());
        // What: `reported` owns the trimmed detail or the captured placeholder.
        // Why:
        //  The refusal sentence reads either the printed answer or `(nothing)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reported = trimmed === '' ? '(nothing)' : trimmed;
        // ```
        let reported: String = if trimmed.is_empty() {
            // What: `String::from("(nothing)")` owns the captured placeholder.
            // Why:  An empty answer is visible in the refusal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // '(nothing)'
            // ```
            String::from("(nothing)")
        } else {
            // What: `to_owned()` copies the trimmed detail.
            // Why:  The refusal owns its sentence after the answer is dropped.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // trimmed
            // ```
            trimmed.to_owned()
        };
        // What: `command_name` is the wrapper executable's name without `cargo:`.
        // Why:  The refusal hint names the command to locate on `PATH`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const commandName = wrapperToolName.slice('cargo:'.length);
        // ```
        let command_name: &str = wrapper_command_name();
        // What: `Err` wraps the captured wrong-release refusal.
        // Why:  The install commits nothing when the wrapper is another release.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeGateError(`${gitProgram} --version does not name ${version}, ...`);
        // ```
        return Err(InstallationGateError::new(format!(
            "{GIT_PROGRAM} --version does not name {version}, so the installed wrapper is not the release that was asked for. What it printed: {reported}. Check that {WRAPPER_TOOL_NAME} resolves to {version} (pants --no-pantsd run //:chromapm.install, or command -v {command_name}) and that the wrapper's directory comes before any other {GIT_PROGRAM} on PATH."
        )));
    }
    if asks_root_modes {
        // What: `modes_arguments` holds the two root-mode words then `--version`.
        // Why:  The wrapper answers its root-mode release line for these words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const modesArguments = [rootModeWords[0], rootModeWords[1], '--version'];
        // ```
        let modes_arguments: Vec<String> = vec![
            String::from(ROOT_MODE_WORDS[0]),
            String::from(ROOT_MODE_WORDS[1]),
            String::from("--version"),
        ];
        // What: `modes_answer` is the completed root-mode version command.
        // Why:  Its standard output carries the root-mode release line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const modesAnswer = await runGateCommandOrThrow(...);
        // ```
        let modes_answer: InstallCommandOutcome =
            git_version_command_with(runner, repository, modes_arguments.as_slice(), environment)?;
        // What: `modes_printed` borrows the standard output without trailing whitespace.
        // Why:  The captured command prints the answer with `.trimEnd()`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // printLine(modesAnswer.stdout.trimEnd());
        // ```
        let modes_printed: &str = javascript_trim_end(modes_answer.stdout.as_str());
        // What: `print_line` writes the root-modes answer.
        // Why:  A person reads what the installed build answered.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // printLine(modesPrinted);
        // ```
        print_line(modes_printed);
        // What: `modes_line` is the root-mode release text the answer must hold.
        // Why:  A build that lost the dispatch refuses the install.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const modesLine = rootModesVersionLine({ version });
        // ```
        let modes_line: String = root_modes_version_line(version);
        if !modes_answer.stdout.contains(modes_line.as_str()) {
            // What: `modes_trimmed` borrows the answer trimmed on both sides.
            // Why:  The refusal names what the build printed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const trimmed = modesAnswer.stdout.trim();
            // ```
            let modes_trimmed: &str = javascript_trimmed(modes_answer.stdout.as_str());
            // What: `reported` owns the trimmed detail or the captured placeholder.
            // Why:  An empty answer is visible in the refusal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const reported = modesTrimmed || '(nothing)';
            // ```
            let reported: String = if modes_trimmed.is_empty() {
                // What: `String::from("(nothing)")` owns the captured placeholder.
                // Why:  The refusal names the empty answer.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // '(nothing)'
                // ```
                String::from("(nothing)")
            } else {
                // What: `to_owned()` copies the trimmed printed answer.
                // Why:  The refusal owns its sentence.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // modesTrimmed
                // ```
                modes_trimmed.to_owned()
            };
            // What: `root_words` joins the words used in the refusal.
            // Why:  The captured sentence spells the queried command.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const rootWords = rootModeWords.join(' ');
            // ```
            let root_words: String = ROOT_MODE_WORDS.join(" ");
            // What: `command_name` is the wrapper executable's name without `cargo:`.
            // Why:  The hint names the command to locate on `PATH`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const commandName = wrapperToolName.slice('cargo:'.length);
            // ```
            let command_name: &str = wrapper_command_name();
            // What: `Err` wraps the captured lost-root-modes refusal.
            // Why:  The install commits nothing when the build answers no root modes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NativeGateError(`${gitProgram} ${rootWords} --version does not name ${version}, ...`);
            // ```
            return Err(InstallationGateError::new(format!(
                "{GIT_PROGRAM} {root_words} --version does not name {version}, so this build does not answer the root modes. What it printed: {reported}. Every release from {ROOT_MODES_FIRST_RELEASE} answers the words, so this build has lost the dispatch, or the wrapper on PATH is another release: check that the archive the lock names carries the root modes and that the wrapper on PATH is the release asked for (pants --no-pantsd run //:chromapm.install, or command -v {command_name})."
            )));
        }
    } else {
        // What: `root_words` joins the two root-mode words with one space.
        // Why:  The skip sentence names the command an older build cannot answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rootWords = rootModeWords.join(' ');
        // ```
        let root_words: String = ROOT_MODE_WORDS.join(" ");
        // What: `skip_line` is the captured skip sentence for an older release.
        // Why:
        //  A rollback to a release before the floor still installs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const skipLine = `${version} is before ${rootModesFirstRelease}, the first release whose build answers the root modes' words, so the words check is skipped: a build of ${version} cannot answer ${gitProgram} ${rootWords} --version at all, and this install keeps the checks that release can answer.`;
        // ```
        let skip_line: String = format!(
            "{version} is before {ROOT_MODES_FIRST_RELEASE}, the first release whose build answers the root modes' words, so the words check is skipped: a build of {version} cannot answer {GIT_PROGRAM} {root_words} --version at all, and this install keeps the checks that release can answer."
        );
        // What: `print_line` writes the skip sentence.
        // Why:  The install explains why the words check did not run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // printLine(skipLine);
        // ```
        print_line(skip_line.as_str());
    }
    // What: `Ok(())` reports both release checks passed or skipped.
    // Why:  The install may repair the global lock and commit the lockfile.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}
