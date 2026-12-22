//! What:
//!  The lines a dry-run `native:install` prints from its plan.
//! Why:
//!  A dry run must show the same steps and checks as the real install,
//!  say whether the root-modes words are checked,
//!  and change nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // native-install.ts dry-run branch
//! ```

/// Import the captured Git program name used in the plan.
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
/// import { COMMIT_TIMING_FILE_NAME, LOCK_FILE_NAME, ROOT_MODES_FIRST_RELEASE, ROOT_MODE_WORDS, WRAPPER_TOOL_NAME, rootModesVersionLine, wrapperVersionLine } from './native-install-steps.ts';
/// ```
use crate::installation_release_version::{
    COMMIT_TIMING_FILE_NAME,
    LOCK_FILE_NAME,
    ROOT_MODE_WORDS,
    ROOT_MODES_FIRST_RELEASE,
    WRAPPER_TOOL_NAME,
    root_modes_version_line,
    wrapper_version_line,
};
/// Import the planned step records and their printed names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { installSteps, stepNameOf } from './native-install-steps.ts';
/// ```
use crate::installation_steps::{
    install_steps,
    step_name_of,
};

/// What:
///  `dry_run_lines` builds the complete printed plan of a dry run for one
///  checkout and release.
/// Why:
///  The dry run prints these lines and returns zero without running a command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dryRunLines({ repository, version, asksTheRootModes }): readonly string[] {
///   const lines = [`native:install would, in ${repository}:`];
///   for (const step of plan) lines.push(`  ${stepNameOf({ step })}`);
///   lines.push(`  then refuse unless what ${gitProgram} --version prints holds ${wrapperVersionLine({ version })}`);
///   if (asksTheRootModes) lines.push(`  and unless what ${gitProgram} ${rootModeWords.join(' ')} --version prints holds ${rootModesVersionLine({ version })}`);
///   else lines.push(`  and skip the words check, because ${version} is before ${rootModesFirstRelease} and its build cannot answer ${gitProgram} ${rootModeWords.join(' ')} --version`);
///   lines.push(`  move the machine-global lock row for ${wrapperToolName} with chromapm update --global ${wrapperToolName} when that row is older than ${version}`);
///   lines.push(`  commit ${lockFileName} when it moved, and print the newest line of ${commitTimingFileName} beside the common Git directory`);
///   lines.push('  and the service journal of the sample commit');
///   return lines;
/// }
/// ```
pub fn dry_run_lines(
    repository: &str,
    version: &str,
    asks_root_modes: bool,
) -> Vec<String> {
    // What: `plan` holds the same three steps a real install runs.
    // Why:
    //  The dry run shows the update,
    //  install and lock commit in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plan = installSteps({ repository, version });
    // ```
    let plan = install_steps(repository, version);
    // What:
    //  `lines` owns the printed plan lines in order (sibling `Vec<&str>` cannot
    //  hold formatted text).
    // Why:
    //  The caller prints each line in this order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines: string[] = [];
    // ```
    let mut lines: Vec<String> = Vec::new();
    // What: `format!` writes the heading naming the checkout.
    // Why:  A person reads which checkout a dry run would change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(`native:install would, in ${repository}:`);
    // ```
    lines.push(format!("native:install would, in {repository}:"));
    // What: `for` walks the three planned steps.
    // Why:
    //  Each step is printed with two leading spaces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const step of plan) lines.push(`  ${stepNameOf({ step })}`);
    // ```
    for step in &plan {
        // What: `format!` indents the step's program and arguments.
        // Why:  The captured dry run lists a step as `  <step name>`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(`  ${stepNameOf({ step })}`);
        // ```
        lines.push(format!("  {}", step_name_of(step)));
    }
    // What: `root_words` joins the two root-mode words with one space.
    // Why:  Both the ask and skip lines name the same words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rootWords = rootModeWords.join(' ');
    // ```
    let root_words: String = ROOT_MODE_WORDS.join(" ");
    // What: `version_line` is the wrapper version line a release must print.
    // Why:  The dry run states what `git --version` must hold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const versionLine = wrapperVersionLine({ version });
    // ```
    let version_line: String = wrapper_version_line(version);
    // What: `format!` writes the version check line.
    // Why:  The release check is part of the plan.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(`  then refuse unless what ${gitProgram} --version prints holds ${versionLine}`);
    // ```
    lines.push(format!(
        "  then refuse unless what {GIT_PROGRAM} --version prints holds {version_line}"
    ));
    if asks_root_modes {
        // What: `modes_line` is the root-modes version line a release must print.
        // Why:  Releases from the floor must answer the root-mode words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const modesLine = rootModesVersionLine({ version });
        // ```
        let modes_line: String = root_modes_version_line(version);
        // What: `format!` writes the root-modes check line.
        // Why:  The dry run shows the words check for a release that answers it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(`  and unless what ${gitProgram} ${rootWords} --version prints holds ${modesLine}`);
        // ```
        lines.push(format!(
            "  and unless what {GIT_PROGRAM} {root_words} --version prints holds {modes_line}"
        ));
    } else {
        // What: `format!` writes the skip sentence for an older release.
        // Why:  A build before the floor cannot answer the root modes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(`  and skip the words check, because ${version} is before ${rootModesFirstRelease} and its build cannot answer ${gitProgram} ${rootWords} --version`);
        // ```
        lines.push(format!(
            "  and skip the words check, because {version} is before {ROOT_MODES_FIRST_RELEASE} and its build cannot answer {GIT_PROGRAM} {root_words} --version"
        ));
    }
    // What: `format!` writes the machine-global lock repair plan line.
    // Why:  The dry run names the chromapm command and the older-row condition.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(`  move the machine-global lock row for ${wrapperToolName} with chromapm update --global ${wrapperToolName} when that row is older than ${version}`);
    // ```
    lines.push(format!(
        "  move the machine-global lock row for {WRAPPER_TOOL_NAME} with chromapm update --global {WRAPPER_TOOL_NAME} when that row is older than {version}"
    ));
    // What: `format!` writes the lock commit and timing-record plan line.
    // Why:  The dry run names both files and the common Git directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(`  commit ${lockFileName} when it moved, and print the newest line of ${commitTimingFileName} beside the common Git directory`);
    // ```
    lines.push(format!(
        "  commit {LOCK_FILE_NAME} when it moved, and print the newest line of {COMMIT_TIMING_FILE_NAME} beside the common Git directory"
    ));
    // What: `push` adds the captured final journal line.
    // Why:  The plan ends with the service journal of the sample commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push('  and the service journal of the sample commit');
    // ```
    lines.push(String::from(
        "  and the service journal of the sample commit",
    ));
    // What: `lines` returns the full dry-run plan.
    // Why:  The install flow prints each line unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lines;
    // ```
    return lines;
}
