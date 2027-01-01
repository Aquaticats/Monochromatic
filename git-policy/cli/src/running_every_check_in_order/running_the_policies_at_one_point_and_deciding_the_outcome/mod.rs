//! Runs the configured policies at one point of a commit or push and decides the outcome:
//! what one lifecycle offers the content policies and the candidates it prepared for them,
//! the corrections a fixing pass proposes and a later pass reads,
//! whether the command may go on,
//! and the notice a command prints when this program cannot do that work yet.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `running_policies_in_order.rs`:
//!   ordered policy execution for one lifecycle point.
//! - `content_offered_to_policies.rs`:
//!   what a lifecycle offers content policies,
//!   and its candidates once prepared.
//! - `policy_content_the_corrections_of_a_pass.rs`:
//!   the corrections of a fixing lifecycle,
//!   and the corrected bytes a later pass reads.
//! - `work_not_ported_yet.rs`:
//!   the work of the installed monochromatic-git-policy-cli that is not ported,
//!   and the refusal notice.
//!
//! In TS you’d write (pseudocode):
//! ```ts
//! // running_the_policies_at_one_point_and_deciding_the_outcome/index.ts: one `export * from './file'` per module below.
//! ```
/// Ordered policy execution for one lifecycle point.
pub mod running_policies_in_order;

/// What a lifecycle offers content policies,
///  and its candidates once prepared.
pub mod content_offered_to_policies;

/// The corrections of a fixing lifecycle:
///  what a policy proposes,
///  and the corrections a later pass reads.
pub mod policy_content_the_corrections_of_a_pass;

/// The work of the installed monochromatic-git-policy-cli that is not ported,
///  and the refusal notice.
pub mod work_not_ported_yet;
