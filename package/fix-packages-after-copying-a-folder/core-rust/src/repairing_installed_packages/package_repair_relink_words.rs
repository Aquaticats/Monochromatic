//! What:
//!  The words a person reads about a relink that was given up on:
//!  the warning about the links a failed repair can leave,
//!  and the commands that finish the job by hand.
//! Why:
//!  The relinking runs in the service,
//!  after the command that added the worktree returned,
//!  so a command that never finishes the job has nothing attached to it that could say so.
//!  A work record that reached `failed` is scanned by nothing:
//!  without a notice a person can use packages from the parent checkout when a local link is missing.
//!  The words hold what the last try failed with,
//!  which only the round that ran the tool saw (`package_repair_relink_failure.rs`),
//!  and the commands the record asked for,
//!  so the person reads why the wrapper stopped and what is left to do about it.
//!  Where the words wait in the worktree,
//!  and how a later command shows them once,
//!  is the program's work,
//!  which is why only the words stand in this library file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const words = (worktree, tools, triesAllowed, lastFailure) => string;
//! ```

/// What:
///  The pnpm command a person runs to relink a worktree's copied `node_modules` by hand.
/// Why:
///  The pnpm repair owns the words of its own command,
///  so the notice spells the command the tool would run rather than one of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { manualCommand } from './package_repair_pnpm';
/// ```
use crate::repairing_installed_packages::package_repair_pnpm::{
    manual_command,
    missing_metadata_package,
    online_manual_command,
};
/// What:
///  One tool whose copied state the record asked the service to relink.
/// Why:
///  The commands are one per tool,
///  so a record that asked for both offers both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RelinkTool } from './package_repair_relink_here';
/// ```
use crate::repairing_installed_packages::package_repair_relink_here::RelinkTool;
/// What:
///  The repository's own task that rebuilds a worktree's toolchain links.
/// Why:
///  The toolchain repair names it once,
///  and the notice offers the same command the repair would.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MANUAL_COMMAND } from './the_commands_a_repair_prints';
/// ```
use crate::repairing_installed_packages::the_commands_a_repair_prints::MANUAL_COMMAND;
/// What:
///  A path quoted for a shell,
///  whose sibling is the bare path a person copies by hand.
/// Why:
///  A worktree's path may hold a space or a quote,
///  and the command a person pastes must name that path exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellQuote } from '../worktree/shell_quote';
/// ```
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::shell_quotes::shell_quote;
/// What:
///  `Path` is a borrowed filesystem path,
///  whose owned sibling is `PathBuf`.
/// Why:
///  The worktree whose words these are is borrowed for the length of one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Path } from './paths';
/// ```
use std::path::Path;

/// Directory under the worktree's own Git directory that holds one notice per relink given up on,
/// which the program's own writer and readers of the notice both name.
pub const NOTICE_DIRECTORY: &str = "monochromatic-git-policy-cli/relink-notices";

/// What:
///  The commands that finish the relinking of `worktree` by hand,
///  one per tool the record asked for.
/// Why:
///   The two tools are run in the worktree and each rewrites its own links,
///   so a person who runs one and not the other is left with half the work;
///   the pnpm command names the worktree itself and works from any directory,
///   while the toolchain command is the repository's own task and is run in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commands = (worktree, tools) => tools.map((tool) => tool === 'pnpm' ? manualCommand(worktree) : 'cd -- ' + worktree + ' && ' + MANUAL_COMMAND);
/// ```
fn commands_for(
    worktree: &Path,
    tools: &[RelinkTool],
    missing_metadata: bool,
) -> Vec<String> {
    let mut commands: Vec<String> = Vec::with_capacity(tools.len());
    for tool in tools {
        commands.push(match tool {
            RelinkTool::Pnpm => {
                if missing_metadata {
                    online_manual_command(worktree)
                } else {
                    manual_command(worktree)
                }
            }
            RelinkTool::Toolchain => format!(
                "cd -- {} && {}",
                shell_quote(worktree.as_os_str().as_encoded_bytes()),
                MANUAL_COMMAND
            ),
        });
    }
    return commands;
}

/// What:
///  The one line a person reads about a relink that was given up on:
///  why the worktree's links cannot be assumed to work,
///  whether a tool answered and with what,
///  and the command the record's tool finishes the job with.
/// Why:
///   It names the worktree,
///   and it says what failed rather than only how often the service tried,
///   because a count names nothing a person can change.
///   The command is offered as the step that follows that change,
///   never as the fix on its own:
///   the wrapper ran it,
///   and it cannot run anything else for the tools the record asked for.
///   `tries_the_record_allows` is the record's bound and never the count it reached:
///   the count rises when a pass killed after the words is recovered again,
///   and the words a second telling writes over the first must say what the first said.
///   A record with no kept answer does not claim the service stopped or that no tool ran,
///   because either may have happened:
///   it says what is true,
///  that no answer was kept,
///  and where the rest is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const warning = `Package links may be missing or may resolve to another checkout.`;
/// const commands = tools.map((tool) => commandFor(worktree, tool));
/// return [worktree, warning, failureOrJournal(triesAllowed, lastFailure), remedy(commands)].join(' ');
/// ```
pub fn words_for(
    worktree: &Path,
    tools: &[RelinkTool],
    tries_the_record_allows: u32,
    last_failure: Option<&str>,
) -> String {
    let missing_package: Option<String> = last_failure.and_then(missing_metadata_package);
    let commands: Vec<String> = commands_for(worktree, tools, missing_package.is_some());
    let opening: String = format!(
        "monochromatic-git-policy-cli: the package state of {} was not relinked successfully. Package links may be missing or may resolve to another checkout.",
        worktree.display()
    );
    // The tool's own words are quoted as they came, minus the stop that would double the sentence's own period.
    let what_happened: String = match last_failure
        .map(|reason| return reason.trim_end_matches(['.', ' ', '\n']))
    {
        Some(reason) => format!(
            "The wrapper tried {tries_the_record_allows} times and gave up. The last try failed with: {reason}."
        ),
        None => String::from(
            "No tool's answer was kept for this record, so what stopped it is only in the commit service's journal.",
        ),
    };
    // What: the remedy sentence, specialised when the failure names a package whose offline metadata is missing.
    // Why:  the person needs the package name and the one online command that fetches it, not the offline command that refused.
    // In TS: `const remedy = missingPackage ? `The offline metadata for ${missingPackage} is missing. Run ${commands[0]} to fetch it and relink the worktree.` : ...;`
    let remedy: String = match missing_package {
        // What: a pnpm metadata refusal was named in the record.
        // Why:  name the package and offer the online install first, plus the toolchain command when the record asked for it.
        // In TS: `if (missingPackage) return ...`
        Some(package) => {
            // What: the pnpm command that fetches the missing metadata.
            // Why:  it is the one command that fixes this cause.
            // In TS: `const pnpmCommand = onlineManualCommand(worktree);`
            let pnpm_command: String = online_manual_command(worktree);
            // What: whether the record also asked for the toolchain repair.
            // Why:  a record naming both tools still names both remedies when the toolchain needs one.
            // In TS: `const withToolchain = tools.includes('toolchain');`
            let with_toolchain: bool = tools.contains(&RelinkTool::Toolchain);
            // What: the complete remedy for a missing mirror.
            // Why:  it names the package and one online command that fetches it.
            // In TS: `return `${base} The offline metadata for ${package} is missing. Run `${pnpmCommand}` to fetch it and relink the worktree.${withToolchain ? ` If the toolchain links also need rebuilding, run `${toolchainCommand}`.` : ''}`;`
            if with_toolchain {
                format!(
                    "The offline metadata for {package} is missing. Run `{pnpm_command}` to fetch it and relink the worktree. If the toolchain links also need rebuilding, run `{}`.",
                    commands.get(1).cloned().unwrap_or_default()
                )
            } else {
                format!(
                    "The offline metadata for {package} is missing. Run `{pnpm_command}` to fetch it and relink the worktree."
                )
            }
        }
        // What: any other failure keeps the existing remedy.
        // Why:  the cause is unknown and the offline command is the repair's normal retry.
        // In TS: `return `Check the cause and correct it before retrying the affected tool with ...`;`
        None => format!(
            "Check the cause and correct it before retrying the affected tool with `{}`.",
            commands.join("` or `")
        ),
    };
    return format!("{opening} {what_happened} {remedy}");
}

/// The words' controls stay out of the release executable.
#[cfg(test)]
#[path = "package_repair_relink_words_tests.rs"]
mod tests;
