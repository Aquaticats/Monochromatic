//! What:
//! Whether removing the versions a plan names leaves the plan's root with no finished version of the tool at all,
//! asked again when the plan is applied.
//! Why:
//! Another tree can install a newer version into that root between the plan and its application,
//! and that root then owns its `current` link;
//! a forward written on the older answer would overwrite a link that is now the newer copy's own,
//! so the question is asked a second time rather than trusted from the plan.
//! A planned older version a running process keeps is still one of the planned versions,
//! so it lets the root's `current` forward to the winner while the active file stays.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // whether-a-removal-empties-the-root.ts
//! export function emptiedBy(ctx: Context, plan: LoserPlan): boolean
//! ```

/// Imports `finished_versions_of` from the cargo installs module,
/// the versions of the tool in the plan's root whose install finished.
use super::super::cargo_installs::finished_versions_of;
/// Imports `Context` from the toolchain context module,
/// whose tools the plan's tool id is looked up in.
use super::super::context::Context;
/// Imports `find_tool` from the util module,
/// which finds a tool's lock row by the id the plan names.
use super::super::util::find_tool;
/// Imports `LoserPlan` from the sibling file that holds the shapes of a plan,
/// the decision this question is asked about.
use super::the_shapes_a_plan_is_made_of::LoserPlan;

/// What:
/// Whether removing the planned versions leaves the plan's root with no finished version of the tool,
/// asked again when the plan is applied.
/// Why:
/// Another tree can install a newer version into the root between the plan and its application;
/// that root then owns its `current`,
/// and a forward would overwrite it.
/// A planned older version kept for a running process does not stop the forward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function emptiedBy(ctx: Context, plan: LoserPlan): boolean
/// ```
pub fn emptied_by(
    ctx: &Context,
    plan: &LoserPlan,
) -> bool {
    let Some(tool) = find_tool(ctx.tools, &plan.tool_id) else {
        return false;
    };
    for version in finished_versions_of(&plan.root, tool) {
        let mut planned: bool = false;
        for copy in &plan.copies {
            if copy.version == version {
                planned = true;
            }
        }
        if !planned {
            return false;
        }
    }
    return true;
}
