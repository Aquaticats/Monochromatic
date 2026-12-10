//! What:
//!  One complete policy pass over the shipped policies:
//!  the built-in policies,
//!  then
//!       the fixed argument transforms of a forwarded command,
//!  then the optional policies.
//! Why:
//!  Every lifecycle runs the same three stages in the same order,
//!  and each stage can
//!      end the pass.
//!  Keeping the sequence in one place means a wrapped command and a
//!      direct `git monochromatic-git-policy-cli check` cannot drift apart in what they run or when they stop.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const result = await runPolicyEngine({ args, trigger, config, selectedPolicyIds });
//! ```

/// What:
///  `use` brings names from sibling files into this file;
///  `super::` means "the parent
///       module",
///  where every sibling file of this crate is declared.
/// Why:
///   The pass joins the stage runner,
///  the shipped checks and the fixed transforms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runPolicyStage } from './policy_engine.ts';
/// ```
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::guarded_forwarded_command::GuardedForwarded;
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::the_list_of_shipped_checks::{
    ShippedChecks,
    guarded_forwarded,
};
use crate::running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::{
    StageEnd,
    StageRequest,
    StageResult,
    run_policy_stage,
};
use crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::PolicyEvent;
use crate::understanding_the_git_command_you_typed::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::{
    POLICY_REGISTRY,
    PolicyId,
};
use crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::fixed_changes_to_a_command::{
    TransformResult,
    apply_fixed_transforms,
};
use crate::running_every_check_in_order::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger;
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// What:
///  `OsString` is owned operating-system text of raw bytes.
///  Sibling the reader might
///       expect:
///  `String`,
///  which must be valid UTF-8.
/// Why:
///   The pass hands back the arguments Git will receive,
///  byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string, but byte-preserving.
/// ```
use std::ffi::OsString;

/// What:
///  What one pass produced.
///  A `struct` is a record with named fields;
///  `Vec<T>` is an
///       owned list.
///  `#[derive(...)]` asks the compiler to generate copying,
///  debug
///       printing and `==`.
/// Why:
///   The caller needs the arguments to forward,
///  every event in emission order,
///  and
///       how the pass ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PassResult = { args: string[]; events: PolicyEvent[]; end: StageEnd };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PassResult {
    /// The arguments after the fixed transforms;
    ///  the input arguments when the pass ended
    /// before or inside them.
    pub arguments: Vec<OsString>,
    /// Every event of the pass,
    ///  in emission order.
    pub events: Vec<PolicyEvent>,
    /// How the pass ended.
    pub end: StageEnd,
}

/// What:
///  The shipped policies of one kind,
///  in registry order.
///  `optional` selects the
///       policies that are off unless the configuration lists them;
///  `Vec<PolicyId>` is the
///       owned result.
/// Why:
///   The registry is the only list of policies;
///  the two stages are its two halves,
///  so
///       a policy added there lands in exactly one stage without a second list to update.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const policiesOfKind = (optional: boolean) => POLICY_REGISTRY.filter(p => p.offUnlessListed === optional).map(p => p.id);
/// ```
pub fn policies_of_kind(optional: bool) -> Vec<PolicyId> {
    // `Vec::<PolicyId>::new()` is an empty owned list; `mut` allows pushing.
    let mut policies: Vec<PolicyId> = Vec::<PolicyId>::new();
    // `for descriptor in POLICY_REGISTRY` borrows each compiled-in row in order.
    for descriptor in POLICY_REGISTRY {
        if descriptor.off_unless_listed == optional {
            policies.push(descriptor.id);
        }
    }
    return policies;
}

/// What:
///  Run one pass for `request` over `checks`.
///  `<F: RepositoryFacts>` says the function
///       works with any one facts provider `F`;
///  `&mut ShippedChecks<F>` lends the shipped
///       policies and their provider for writing,
///  because checks cache repository facts.
/// Why:
///   The order is the installed wrapper's.
///  Built-in policies read the command before
///       it is rewritten.
///  The fixed transforms run only for a forwarded command.
///  Optional
///       policies run last.
///  A stage that did not complete ends the pass with the
///       arguments it was given,
///  and nothing after it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runPolicyPass(request: StageRequest, checks: ShippedChecks): Promise<PassResult>;
/// ```
pub fn run_policy_pass<F: RepositoryFacts>(
    request: &StageRequest,
    checks: &mut ShippedChecks<F>,
) -> PassResult {
    // `.as_slice()` lends an owned list as a borrowed view.
    let built_in: StageResult =
        run_policy_stage(request, policies_of_kind(false).as_slice(), checks);
    // `mut` allows the later stages to append their events.
    let mut events: Vec<PolicyEvent> = built_in.events;
    if built_in.end != StageEnd::Completed {
        return PassResult {
            // `.clone()` copies the untouched input arguments for the caller.
            arguments: checks.arguments.clone(),
            events,
            end: built_in.end,
        };
    }
    // `mut` allows the transforms to replace the arguments.
    let mut arguments: Vec<OsString> = checks.arguments.clone();
    if request.trigger == Trigger::PreForward {
        // An alias makes the typed word differ from the command Git runs: the guard decided on the expansion, the
        //  transforms add their tokens to that same expansion, and that is what the wrapper forwards.
        let forwarded: GuardedForwarded = guarded_forwarded(checks);
        arguments = forwarded.arguments;
        // `&mut checks.facts` lends the provider for writing: a transform may ask Git one fact.
        let transformed: TransformResult = apply_fixed_transforms(
            arguments.as_slice(),
            request.controls.commit_only_escaped,
            request
                .controls
                .escaped
                .contains(&PolicyId::LinkedWorktreeOnly),
            &mut checks.facts,
        );
        // A transform that kept or changed something says so before Git runs (`checks.notices`).
        for notice in &transformed.notices {
            checks.notices.push(notice.clone());
        }
        // A complete transform stage reports nothing but rejections, so any event of a
        // complete stage is one; an incomplete stage is handled first.
        let rejected: bool = !transformed.events.is_empty();
        // `.extend(list)` moves every item of `list` onto the end.
        events.extend(transformed.events);
        if !transformed.complete {
            return PassResult {
                arguments,
                events,
                end: StageEnd::Failed,
            };
        }
        if rejected && !request.controls.keep_going {
            return PassResult {
                arguments,
                events,
                end: StageEnd::Stopped,
            };
        }
        arguments = transformed.arguments;
    }
    let optional: StageResult =
        run_policy_stage(request, policies_of_kind(true).as_slice(), checks);
    events.extend(optional.events);
    return PassResult {
        arguments,
        events,
        end: optional.end,
    };
}

/// Stage order,
///  stopping and argument hand-over stay out of the release executable.
#[cfg(test)]
#[path = "one_complete_policy_pass_tests.rs"]
mod tests;
