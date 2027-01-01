//! What:
//!  The names of the tools a copied-folder repair runs,
//!  and the sentence for one that was stopped at its ceiling.
//! Why:
//!  The repair report and the filling of one build folder both word a ceiling the same way,
//!  so the enum and the sentence live in the library both name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Tool = 'pnpm' | 'cargo' | 'toolchain';
//! function ceilingReason(tool: Tool, ceilingMs: number): string;
//! ```

/// Import the span of time a ceiling is written as.
use std::time::Duration;

/// What:
///  The tool a finding or a stopped filling is about.
/// Why:
///   The report names tools that ran and tools the service will try,
///  and the filling names Cargo when its clean reached the ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Tool = 'pnpm' | 'cargo' | 'toolchain';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tool {
    /// pnpm relinked `node_modules`.
    Pnpm,
    /// Cargo build state was cloned and the worktree's own crates were cleaned.
    Cargo,
    /// The worktree's toolchain program rebuilt the worktree's toolchain links and launchers.
    Toolchain,
}

/// What:
///  The reason of a tool that was stopped at the ceiling:
/// the tool,
/// what it was doing,
/// how long it ran,
/// and that its whole process group was stopped.
/// Why:
///   The owner,
/// 2026-11-04,
/// "Silence plus a ceiling (Recommended)":
/// the tool is "ended with an error naming the tool".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ceilingReason(tool: Tool, ceilingMs: number): string;
/// ```
pub fn ceiling_reason(
    tool: Tool,
    ceiling: Duration,
) -> String {
    let doing: &str = match tool {
        Tool::Pnpm => "pnpm, relinking node_modules",
        Tool::Cargo => "cargo, cloning and cleaning build state",
        Tool::Toolchain => "chromapm install, rebuilding the links and launchers",
    };
    return format!(
        "{doing}, ran for {} seconds, the longest the wrapper lets one repair tool run, and was stopped with its whole process group; if the repository is very large, run it by hand",
        ceiling.as_secs()
    );
}
