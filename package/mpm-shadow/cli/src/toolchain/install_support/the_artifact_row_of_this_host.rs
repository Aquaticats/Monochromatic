//! What:
//! The artifact row this host installs a tool from,
//! or the sentence naming the tool and the platform when the lock holds no row for this machine.
//! Why:
//! A lock is resolved on one machine and installed on another,
//! so the row this host needs may be missing;
//! one function answers with that row or with a message a person can act on,
//! so no installer fails later on an empty URL.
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

/// What:
/// The artifact row of the host's platform for a tool,
/// or an error naming the tool and the platform.
/// Why:
/// A lock without a row for this platform cannot install the tool here;
/// the message says so rather than failing later on an empty URL.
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
    return Err(ToolchainError::failure(format!(
        "the toolchain lock has no artifact for {} on {platform}; run `{}` on a machine that resolves it, \
         or add the platform to the plan",
        tool.declaration.id,
        super::super::the_command_a_remedy_prints::the_command(scope, "update", "")
    )));
}
