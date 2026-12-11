//! What:
//!  The words a person reads about a relink that was given up on:
//!  the one line that says what the worktree holds now,
//!  and the commands that finish the job by hand.
//! Why:
//!  The relinking runs in the service,
//!  after the command that added the worktree returned,
//!  so a command that never finishes the job has nothing attached to it that could say so.
//!  A work record that reached `failed` is scanned by nothing:
//!  without a notice the person keeps a worktree whose package links name the checkout it was copied from,
//!  and learns of it only when a tool fails in it.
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
use crate::repairing_installed_packages::package_repair_pnpm::manual_command;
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
use crate::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote;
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
/// const commands = (worktree, tools) => tools.map((tool) => tool === 'pnpm' ? manualCommand(worktree) : 'mise run toolchain:install');
/// ```
fn commands_for(
    worktree: &Path,
    tools: &[RelinkTool],
) -> Vec<String> {
    let mut commands: Vec<String> = Vec::with_capacity(tools.len());
    for tool in tools {
        commands.push(match tool {
            RelinkTool::Pnpm => manual_command(worktree),
            RelinkTool::Toolchain => format!(
                "cd -- {} && {MANUAL_COMMAND}",
                shell_quote(worktree.as_os_str().as_encoded_bytes())
            ),
        });
    }
    return commands;
}

/// What:
///  The one line a person reads about a relink that was given up on:
///  what the worktree holds now,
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
/// const words = (worktree, tools, triesAllowed, lastFailure) => `monochromatic-git-policy-cli: the package state of ${worktree} was not relinked, so its links still name the checkout it was copied from. ${lastFailure === undefined ? `No tool's answer was kept for this record, so what stopped it is only in the commit service's journal.` : `The wrapper tried ${triesAllowed} times and gave up. The last try failed with: ${lastFailure.replace(/[. \\n]+$/, '')}.`} Running the same command again would fail the same way, so something only you can change has to come first; after that, ${tools.map((t) => `\\`${commands(t)}\\``).join(' or ')} finishes the job.`;
/// ```
pub fn words_for(
    worktree: &Path,
    tools: &[RelinkTool],
    tries_the_record_allows: u32,
    last_failure: Option<&str>,
) -> String {
    let commands: Vec<String> = commands_for(worktree, tools);
    let opening: String = format!(
        "monochromatic-git-policy-cli: the package state of {} was not relinked, so its links still name the checkout it was copied from.",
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
    return format!(
        "{opening} {what_happened} Running the same command again would fail the same way, so something only you can change has to come first; after that, `{}` finishes the job.",
        commands.join("` or `")
    );
}

/// The words' controls stay out of the release executable.
#[cfg(test)]
#[path = "package_repair_relink_words_tests.rs"]
mod tests;
