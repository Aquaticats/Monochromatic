//! What:
//! The artifact row this host installs a tool from,
//! or the refusal that names the tool,
//! the platform,
//! the state that left the row out,
//! and the steps that settle it when the lock holds no row for this machine.
//! Why:
//! A lock is resolved on one machine and installed on another,
//! so the row this host needs may be missing;
//! one function answers with that row or with a message a person can act on,
//! so no installer fails later on an empty URL,
//! and the message names no step that cannot settle the state:
//! which rows a release gets is read from that release's asset names and from the platform id,
//! never from the host the resolution runs on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-artifact-row-of-this-host.ts
//! export function artifactForHost(scope: ScopeKind, tool: LockedTool, platform: string): Artifact;  // throws
//! ```

/// Imports `ToolchainError` from the toolchain error module,
/// the failure a lock with no row for this machine answers with.
use super::super::error::ToolchainError;
/// Imports `Artifact` and `LockedTool` from the toolchain model,
/// the record of a tool the lock names and the one row of it this host installs from.
use super::super::model::{
    Artifact,
    LockedTool,
};
/// Imports the builder of the command a printed remedy names,
/// so the command the refusal prints carries the scope word of the run that printed it.
use super::super::the_command_a_remedy_prints::the_command;
/// Imports the platform ids a lock records,
/// and the reader that says whether one names a `musl` machine.
use super::super::update_resolve::{
    LINUX_PLATFORMS,
    is_musl,
};

/// What:
/// The artifact row of the host's platform for a tool,
/// or an error naming the tool,
/// the platform and the steps that give this platform a row or an install.
/// Why:
/// A lock without a row for this platform cannot install the tool from an archive here;
/// the message says so rather than failing later on an empty URL,
/// and it says which steps can settle it,
/// because the two steps an older wording named were both impossible:
/// no machine writes a row a release does not name,
/// and the plan has no field that adds a platform.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function artifactForHost(tool: LockedTool, platform: string): Artifact  // throws
/// ```
pub fn artifact_for_host<'a>(
    scope: super::super::scope::ScopeKind,
    tool: &'a LockedTool,
    platform: &str,
) -> Result<&'a Artifact, ToolchainError> {
    for (row_platform, artifact) in &tool.artifacts {
        if row_platform == platform {
            return Ok(artifact);
        }
    }
    // What: `the_no_row_refusal` builds the whole sentence, and this line hands the caller the failure it made.
    // Why: the sentence has several parts and two shapes, so it lives in a function of its own rather than here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw noRowRefusal(scope, tool, platform);
    // ```
    return Err(the_no_row_refusal(scope, tool, platform));
}

/// What:
/// The refusal a lock with no row for this platform answers with,
/// as its parts:
/// the tool and the platform,
/// the platforms a lock records and what the chooser gives this one,
/// why no other machine and no asset glob settles it,
/// and every step that does.
/// Why:
/// A person whose platform has no row needs the state named before the steps mean anything,
/// and each step has to be one that can settle the state on the machine it is read on;
/// the parts are lines of their own because that is how the terminal shows them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noRowRefusal(scope: ScopeKind, tool: LockedTool, platform: string): Error {
///   const recorded = LINUX_PLATFORMS.join(', ');
///   const parts = [`the toolchain lock has no artifact for ${tool.id} on ${platform}.`];
///   if (!LINUX_PLATFORMS.includes(platform)) parts.push(`... four Linux platforms only ...`);
///   else if (isMusl(platform)) parts.push(`... a musl platform gets a row only ...`);
///   else parts.push(`... this platform's row needs an asset whose name says this CPU ...`);
///   parts.push(`... never from the host the resolution runs on ...`);
///   if (LINUX_PLATFORMS.includes(platform)) parts.push(`- Name a version whose release ... update ...`);
///   parts.push(`- Install ... by a step that reads no artifact row ...`);
///   return failureLines(parts);
/// }
/// ```
fn the_no_row_refusal(
    scope: super::super::scope::ScopeKind,
    tool: &LockedTool,
    platform: &str,
) -> ToolchainError {
    // What: the four platform ids a lock records, written as one list between brackets, the way prose quotes them.
    // Why: "why is my platform not in the lock" is answered by that list, and it is read from the one table the
    //  lock is written from, so a fifth platform would be named here without this sentence changing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recorded = LINUX_PLATFORMS.join(', ');
    // ```
    let recorded: String = LINUX_PLATFORMS.join(", ");
    // What: `Vec<String>` is a growable list, held on the heap, whose items are owned `String`s (the sibling of
    //  `&[String]`, a borrowed list, and of `[String; N]`, a fixed-length array).
    // Why: the parts of the refusal are built one at a time, and their number depends on the platform, so a list
    //  that grows is what the `push` calls below need.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts: string[] = [];
    // ```
    let mut lines: Vec<String> = Vec::new();
    // What: `push` adds one item to the end of a `Vec`, which is how a list grows by one part per statement.
    // Why: each part below is one line a person reads, so each one is its own item.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // parts.push(`the toolchain lock has no artifact for ${tool.declaration.id} on ${platform}.`);
    // ```
    lines.push(format!(
        "the toolchain lock has no artifact for {} on {platform}.",
        tool.declaration.id
    ));
    // What: `contains` asks a fixed-size array whether one of its items equals this text.
    // Why: whether a release could ever get this platform a row is a different answer for a platform a lock records
    //  and for one it never records, and the person needs the one that holds for their machine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recordedPlatform = LINUX_PLATFORMS.includes(platform);
    // ```
    let is_recorded: bool = LINUX_PLATFORMS.contains(&platform);
    if !is_recorded {
        lines.push(format!(
            "The lock records a downloaded tool for the four Linux platforms only ({recorded}), \
             so it can hold no row for {platform} whatever a release names."
        ));
    } else if is_musl(platform) {
        lines.push(format!(
            "The lock records a downloaded tool for the four Linux platforms only ({recorded}), and a `-musl` platform \
             gets a row only when an asset's name says `musl`, so the lock holds no row for {platform}."
        ));
    } else {
        lines.push(format!(
            "The lock records a downloaded tool for the four Linux platforms only ({recorded}), and this platform's row \
             needs an asset whose name says this CPU, so the lock holds no row for {platform}."
        ));
    }
    lines.push(format!(
        "That answer comes from the release's asset names and the platform id, and never from the host the resolution \
         runs on, so no other machine gives {platform} a row this release does not name; `options.asset` only narrows \
         the names the chooser may pick from."
    ));
    if is_recorded {
        // What: the request the plan holds for this tool, as the plan writes it (`github:owner/repo@latest`), built by
        //  the request's own `text` method rather than spelled here.
        // Why: the step below tells a person to name a version in that very text, so quoting it is what makes the step
        //  carry out, and a request read from the plan cannot go stale in this sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const request = tool.declaration.request.text();
        // ```
        let request: String = tool.declaration.request.text();
        lines.push(format!(
            "- Name a version whose release carries a build this platform can take: write that version into the plan's \
             request for {} (today it reads `{request}`), then run `{}` and install again.",
            tool.declaration.id,
            // What: the update command, with this tool's id as its one name, in the scope of the run that prints it.
            // Why: a named update resolves this row and leaves every other row alone, and the scope word makes the
            //  command the one this run's own scope needs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // theCommand(scope, 'update', tool.declaration.id)
            // ```
            the_command(scope, "update", &tool.declaration.id)
        ));
    }
    lines.push(format!(
        "- Install {} on this machine by a step that reads no artifact row: the program's own installer, the system \
         package manager, or a plan request that installs it from a package registry (`cargo:`, `npm:`, `pipx:`, \
         `go:`).",
        tool.declaration.id
    ));
    // What: `failure_lines` builds the one error whose parts are already lines.
    // Why: the terminal shows each part on a line of its own, and only this function knows which breaks are the
    //  refusal's own; `failure` would carry them as characters of one part instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return failureLines(parts);
    // ```
    return ToolchainError::failure_lines(lines);
}
