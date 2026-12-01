//! What:
//! Why the older copies of one tool in one root stay,
//! asked before any link is looked at,
//! or nothing when nothing known says they must.
//! Why:
//! Two states make an older copy the only working one:
//! the managed install of this tool failed in this run,
//! and the newest copy has no working program for a declared bin,
//! where the question that says so may have ended at its deadline and then says nothing about the copy.
//! Removing a copy that was the last working one costs the program;
//! keeping a stale one costs a link,
//! so the answer is given before a link is moved.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // why-the-older-copies-stay.ts
//! function preconditionReason(ctx: Context, tool: LockedTool, copies: LoserCopy[], failed: [string, string][]): string | undefined
//! ```

/// Imports `PathBuf` from `std::path`,
/// the owned path a toolchain's bin directory is answered with,
/// whose sibling `Path` only borrows one.
use std::path::PathBuf;

/// Imports `Context` from the toolchain context module,
/// whose scope,
/// environment and tools the question about the newest copy is asked through.
use super::super::context::Context;
/// Imports `find_tool_bin` from the layout module,
/// the search that says whether a declared bin of a tool is really there.
use super::super::layout::find_tool_bin;
/// Imports `LockedTool` from the toolchain model,
/// the record of a tool the lock names.
use super::super::model::LockedTool;
/// Imports `LoserCopy` from the sibling file that holds the shapes of a plan,
/// the record of one older copy.
use super::the_shapes_a_plan_is_made_of::LoserCopy;

/// Why the older copies stay before any link is looked at,
/// or `None`.
pub(super) fn precondition_reason(
    ctx: &Context,
    tool: &LockedTool,
    copies: &[LoserCopy],
    failed: &[(String, String)],
) -> Option<String> {
    for (id, _) in failed {
        if *id == tool.declaration.id {
            return Some(format!(
                "the managed install of {id} failed in this run, so this may be the only working copy"
            ));
        }
    }
    for copy in copies {
        for (bin, _) in &copy.bins {
            // What:
            // the toolchain `rustup` says this row's channel is,
            // and the copy kept whole when that question was ended at its deadline.
            // Why:
            // The newest copy's program is what says this older one is redundant,
            // and a question nobody answered says nothing of the kind:
            // keeping the copy costs a stale link, removing one that was the last working copy costs the program.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let theToolchain: string | undefined;
            // try { theToolchain = theToolchainsBinDir(ctx, tool); } catch (error) { return error.message; }
            // ```
            let the_toolchains_bin: Option<PathBuf> = match ctx.the_toolchains_bin_dir(tool) {
                Ok(answer) => answer,
                Err(error) => return Some(error.message),
            };
            if find_tool_bin(
                tool,
                bin,
                ctx.scope,
                ctx.env,
                &[],
                the_toolchains_bin.as_deref(),
            )
            .is_none()
            {
                return Some(format!(
                    "the newest copy has no working {bin}, so this may be the only working one"
                ));
            }
        }
    }
    return None;
}
