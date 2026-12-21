//! What:
//! The dispatch of one mechanism of a run:
//! the arm each mechanism has,
//! and the report it answers with.
//! Why:
//! The run walks the order once here,
//! so the order has one place to change,
//! and the two long passes start after the position the last run recorded.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function runMechanism(mechanism: Mechanism, context: RunContext): MechanismReport
//! ```
/// Imports the mechanism this dispatch switches on,
/// the word its own line opens with,
/// and the long pass it continues.
use super::mechanisms_and_options::{
    Mechanism,
    label,
    long_pass,
};
/// Imports what a mechanism reports and what it is given.
use super::report_and_context::{
    MechanismReport,
    RunContext,
};
/// Imports the listing of the profile directories the units pass walks,
/// and what a listed one is.
use super::unit_profile_listing::{
    ListedProfile,
    unit_profiles,
};
/// Imports the tree a reported position is named by and the trees of the base with the folders of it this pass could not list.
use crate::lean_build_trees::{
    SourceScopes,
    Tree,
    TreeListing,
};
/// Imports the long pass and the position the last run stopped at.
use crate::lean_progress::{
    LongPass,
    resume_index,
};
/// Imports the name this file uses from `crate::lean_run_discovery`.
use crate::lean_run_discovery::{
    target_directories,
    verification_directories,
};
/// Imports the steps of the mechanisms this file dispatches.
use crate::lean_run_steps::{
    UnitsPass,
    run_podman,
    run_records,
    run_toolchains,
    sweep_and_cap,
};
/// Imports the tree listing and the report of the idle-trees pass.
use crate::lean_run_trees::{
    tree_report_with_the_folders_not_listed,
    trees_in_order_with_the_folders_not_listed,
};
/// Imports the owned path type the recorded positions are keys of.
use std::path::PathBuf;
/// What:
/// `fn kept_everything(mechanism: Mechanism) -> String` is the one line a mechanism reports when this pass may weigh no age at all.
/// Why:
/// Every mechanism of the run removes by an age,
/// so a pass whose clock record could not be read judges nothing anywhere,
/// and a mechanism that printed no line would read as one that looked and found nothing to do.
/// The clause is `crate::lean_clock::keep_everything_note()`,
/// so the five lines cannot say it five ways.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keptEverything = (mechanism: Mechanism): string => `${nameOf(mechanism)}: ${keepEverythingNote()}`;
/// ```
fn kept_everything(mechanism: Mechanism) -> String {
    return format!(
        "{}: {}",
        label(mechanism),
        crate::lean_clock::keep_everything_note()
    );
}

/// What:
/// `pub(crate) fn run_mechanism(mechanism: Mechanism, context: &RunContext) -> MechanismReport` runs one mechanism and returns
/// its summary lines and where the next run continues.
/// Why:
/// `run_lean` walks `RUN_ORDER` and each mechanism is one arm here,
/// so the order has one place to change,
/// and the two long passes start after the position the last run recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runMechanism(mechanism: Mechanism, context: RunContext): MechanismReport
/// ```
pub(crate) fn run_mechanism(
    mechanism: Mechanism,
    context: &RunContext,
) -> MechanismReport {
    // What: `crate::lean_clock::keeps_everything()` is true when the record of the two clocks is there and could not be read, so a
    // step it holds cannot be told from ordinary time.
    // Why: every arm below decides a removal, a size or a stop on an age weighed against the pass's clock, and no age can be weighed
    // here: nothing is judged, and the position a long pass recorded stays where it was (High 4 of the second-pass read of
    // `0.1.5-alpha.29`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (keepsEverything()) { const pass = longPass(mechanism); return { lines: [keptEverything(mechanism)], resumeAfter: pass === undefined ? undefined : context.progress.after(pass) }; }
    // ```
    if crate::lean_clock::keeps_everything() {
        // What: `pass` is the long pass this mechanism continues, or nothing for a mechanism that keeps no position.
        // Why: a pass that judged nothing may not move the front the next run starts at.
        let pass: Option<LongPass> = long_pass(mechanism);
        // What: `position` is the front the last run recorded for that long pass, copied out of the record and left as it was.
        // Why: the report is what the run writes back, so a copy of the same front leaves the record unchanged.
        let position: Option<PathBuf> = match pass {
            Some(found) => context.progress.after(found).map(PathBuf::from),
            None => None,
        };
        return MechanismReport {
            lines: vec![kept_everything(mechanism)],
            resume_after: position,
        };
    }
    return match mechanism {
        Mechanism::Trees => match context.base {
            Some(found) => {
                // What: `listing` is the base's trees in the pass's own order and every folder of it this pass could not list.
                // Why: the trees behind such a folder are not judged, and the report names the folder so a person does not read the
                // count as the whole base (Medium 3 of the second-pass read of `0.1.5-alpha.25`).
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const listing = treesInOrderWithTheFoldersNotListed(found, context.deadline);
                // ```
                // What: `listing` is the base's trees and folders, and nothing when the deadline stopped the listing.
                // Why: a listing of a loaded base is itself longer than a bound, and a pass that named a part of the base as the base
                // would report a tree it never reached as absent.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const listing = treesInOrderWithTheFoldersNotListed(found, context.deadline); if (listing === undefined) return { lines: ['idle trees: the deadline passed while listing the host build base, so no tree was judged'], resumeAfter: context.progress.after(LongPass.Trees) };
                // ```
                let listing: TreeListing = match trees_in_order_with_the_folders_not_listed(
                    found,
                    &context.deadline,
                ) {
                    Some(whole_base) => whole_base,
                    None => {
                        return MechanismReport {
                            lines: vec![String::from(
                                "idle trees: the deadline passed while listing the host build base, so no tree was judged",
                            )],
                            resume_after: context
                                .progress
                                .after(LongPass::Trees)
                                .map(PathBuf::from),
                        };
                    }
                };
                let trees: Vec<Tree> = listing.trees;
                let mut keys: Vec<PathBuf> = Vec::with_capacity(trees.len());
                for tree in &trees {
                    keys.push(tree.path.clone());
                }
                let start: usize = resume_index(&keys, context.progress.after(LongPass::Trees));
                // What: `SourceScopes::new(found, context.cargo_home)` says where this pass's sources can lie: nowhere under
                // the base, and nowhere under this run's cargo home.
                // Why: Both are needed to keep a copy's own build output from being read as a lead to a workspace.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const scopes = sourceScopes(found, context.cargoHome);
                // ```
                let scopes: SourceScopes = SourceScopes::new(found, context.cargo_home);
                tree_report_with_the_folders_not_listed(
                    &trees,
                    &listing.folders_not_listed,
                    &listing.directories_left_alone,
                    start,
                    context.options,
                    &context.deadline,
                    context.environment,
                    &scopes,
                    context.pinned,
                )
            }
            None => MechanismReport {
                lines: vec![String::from(
                    "idle trees: no build.build-dir with {workspace-path-hash} in the Cargo configuration, so there is no host build base",
                )],
                resume_after: None,
            },
        },
        Mechanism::Units => {
            // Listing the profile directories reads every tree and every target directory,
            // and the deadline reaches that listing, so it is a step a bound can end.
            let listing_began: std::time::Instant = std::time::Instant::now();
            // What: `profiles` is the directories this pass judges, and nothing when the deadline stopped the listing.
            // Why: a pass that judged part of a listing would report the directories it never reached as absent, and the next pass
            // lists them again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const listing = unitProfiles(context.base, context.checkouts, context.deadline); if (listing === undefined) return { lines: ['older-compiler sweep: the deadline passed while listing the profile directories, so no profile directory was judged'], resumeAfter: context.progress.after(LongPass.Units) };
            // ```
            let listing = match unit_profiles(context.base, context.checkouts, &context.deadline) {
                Some(found) => found,
                None => {
                    return MechanismReport {
                        lines: vec![String::from(
                            "older-compiler sweep: the deadline passed while listing the profile directories, so no profile directory was judged",
                        )],
                        resume_after: context.progress.after(LongPass::Units).map(PathBuf::from),
                    };
                }
            };
            let listing_seconds: u64 = listing_began.elapsed().as_secs();
            let profiles = &listing.profiles;
            let mut keys: Vec<PathBuf> = Vec::with_capacity(profiles.len());
            for (profile, _cap, _place) in profiles {
                keys.push(profile.clone());
            }
            let start: usize = resume_index(&keys, context.progress.after(LongPass::Units));
            let chosen: &[ListedProfile] = &profiles[start..];
            let state: Option<PathBuf> = crate::lean_progress::state_directory();
            let UnitsPass {
                mut lines,
                judged,
            } = sweep_and_cap(
                chosen,
                context.base,
                state.as_deref(),
                context.options.dry_run,
                &context.deadline,
                context.environment,
            );
            let last_judged: Option<&ListedProfile> = if judged > 0 {
                Some(&chosen[judged - 1])
            } else {
                None
            };
            let resume_after: Option<PathBuf> = match (judged < chosen.len(), last_judged) {
                (true, Some(last)) => Some(last.0.clone()),
                (true, None) if start > 0 => Some(profiles[start - 1].0.clone()),
                _ => None,
            };
            lines.insert(
                1,
                format!(
                    "  listed {} profile directories in {} s",
                    profiles.len(),
                    listing_seconds
                ),
            );
            // The position notes come before the notes of what was skipped or left alone.
            if let (true, Some(last)) = (judged < chosen.len(), last_judged) {
                lines.insert(
                    1,
                    format!(
                        "  the deadline passed after {judged} of {} profile directories, at {}",
                        chosen.len(),
                        last.0.display()
                    ),
                );
            }
            if start > 0 {
                lines.insert(1, format!("  this pass started after {}, the profile directory the last run stopped at", profiles[start - 1].0.display()));
            }
            listing.report_skipped_targets(&mut lines);
            MechanismReport {
                lines,
                resume_after,
            }
        }
        Mechanism::Records => {
            let mut targets: Vec<PathBuf> = Vec::new();
            for checkout in context.checkouts {
                targets.extend(target_directories(checkout));
            }
            MechanismReport {
                lines: run_records(
                    &verification_directories(&targets),
                    context.options.dry_run,
                    &context.deadline,
                    context.environment,
                ),
                resume_after: None,
            }
        }
        Mechanism::Toolchains => MechanismReport {
            lines: run_toolchains(
                &context.rustup_home.join("toolchains"),
                context.pinned,
                context.options.dry_run,
                &context.deadline,
                context.environment,
            ),
            resume_after: None,
        },
        Mechanism::Podman => {
            let main: PathBuf = match crate::lean_checkouts::main_checkout(&context.options.start) {
                Some(found) => found,
                None => match context.checkouts.first() {
                    Some(first) => first.clone(),
                    None => {
                        return MechanismReport {
                            lines: vec![String::from(
                                "podman: no checkout was found, so nothing was judged",
                            )],
                            resume_after: None,
                        };
                    }
                },
            };
            MechanismReport {
                lines: run_podman(&main, context.options.dry_run, &context.deadline),
                resume_after: None,
            }
        }
    };
}
