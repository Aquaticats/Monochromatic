//! What:
//!  The policy engine:
//!  the registry,
//!  triggers,
//!  events,
//!  the passes over candidates and direct fixes.
//! Why:
//!  Policies are the reason the wrapper exists,
//!  so the engine and its shared pieces have one home.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `diagnostics.rs`:
//!   JSONL event rendering for wrapper-made diagnostics.
//! - `direct_fix_install_attributes_reading.rs`:
//!   the calls that read what a file carries outside its bytes:
//!   the list of names,
//!   one value,
//!   and the retry that reads them until the length the kernel reports fits.
//! - `direct_fix_install_attributes.rs`:
//!   the extended attributes a replacement carries with it.
//! - `direct_fix_install_writes.rs`:
//!   the swap and the replacement write an install uses.
//! - `direct_fix_install_journal.rs`:
//!   the journal an install is recorded in,
//!   and the sweep that finishes what a kill interrupted.
//! - `direct_fix_install_records.rs`:
//!   the correction an install is given,
//!   the site it prepared,
//!   and what it leaves for the person.
//! - `direct_fix_install_judging.rs`:
//!   what a name holds,
//!   and whether it is exactly what an install put there.
//! - `direct_fix_install_journal_sweep.rs`:
//!   the sweep of the journals an interrupted fix left,
//!   and its sentences.
//! - `direct_fix_install_messages.rs`:
//!   the sentences an install reports.
//! - `direct_fix_install_preparing.rs`:
//!   proving every selected file still holds the bytes the fix read,
//!   and writing the corrected bytes into its journal.
//! - `direct_fix_install.rs`:
//!   installing a direct fix's corrections into the worktree,
//!   all or none.
//! - `event_hints.rs`:
//!   the intent-guessing hint that follows a finding,
//!   an engine failure or a notice.
//! - `event_path.rs`:
//!   a pathname as events report it:
//!   text,
//!   plus base64 `pathBytes` when it is not UTF-8.
//! - `path_bytes.rs`:
//!   exact repository path bytes as the operating system takes them,
//!   and as text for messages.
//! - `policy_audited.rs`:
//!   the two commands the wrapper records and never refuses.
//! - `policy_convergence.rs`:
//!   the bounded loop that repeats a pass after corrections changed candidate content.
//! - `policy_registry.rs`:
//!   the fixed registry of shipped policies.
//! - `policy_trigger.rs`:
//!   lifecycle triggers and the trigger set of every shipped policy.
//! - `policy_events_kinds.rs`:
//!   the kinds of event one policy pass produces,
//!   their fields and the hints they carry.
//! - `policy_events.rs`:
//!   the JSON Lines rendering of those events,
//!   numbered in emission order.
//! - `policy_engine.rs`:
//!   ordered policy execution for one lifecycle point.
//! - `the_answers_a_policy_gives.rs`:
//!   nothing found,
//!   one finding about the command,
//!   and the answer of a repository fact that could not be read,
//!   which every check of this folder ends with.
//! - `policy_branch_worktree.rs`:
//!   the branch-worktree-only check.
//! - `name_description_thresholds.rs`:
//!   the name policy's thresholds,
//!   one constant each,
//!   named after the lint rule's constants.
//! - `name_description_characters.rs`:
//!   one character of a name,
//!   and where a word begins in a run of them.
//! - `name_description_words.rs`:
//!   splitting a name into its words,
//!   and their lowercase copies.
//! - `name_description_namespace.rs`:
//!   the namespace prefix of a name and the words after it.
//! - `name_description_markers.rs`:
//!   the structural marks that make a name specific,
//!   and the two shape questions.
//! - `name_description_verdict.rs`:
//!   one name's verdict,
//!   and the two names the owner's answer exempts.
//! - `name_description_refusal.rs`:
//!   the sentence a refused name is reported with.
//! - `policy_name_description.rs`:
//!   the name-description check.
//! - `policy_content.rs`:
//!   what a lifecycle offers content policies,
//!   and its candidates once prepared.
//! - `policy_content_the_corrections_of_a_pass.rs`:
//!   the corrections of a fixing lifecycle,
//!   and the corrected bytes a later pass reads.
//! - `policy_catalog_specifiers.rs`:
//!   the optional catalog-specifier policy over the shared rule crate:
//!   every dependency in a tracked `package.json` is a catalog or workspace reference.
//! - `policy_final_newline_canonical_objects.rs`:
//!   the object names a final-newline pass has already judged canonical,
//!   so the gate over a landed commit reads none of those bytes again.
//! - `policy_final_newline.rs`:
//!   the built-in final-newline policy:
//!   canonical final LF,
//!   preserved paths,
//!   findings.
//! - `policy_forbidden_strings_scan_outcomes.rs`:
//!   what one candidate's scan becomes:
//!   the outcome of a scan that could not complete,
//!   the finding of each match,
//!   and the record of a candidate a parent commit's tree already holds.
//! - `policy_forbidden_strings_scanner.rs`:
//!   the scanner one invocation uses:
//!   where its rules come from,
//!   the one attempt to load them,
//!   and who writes the compiled rules into the shared cache.
//! - `policy_forbidden_strings.rs`:
//!   the optional forbidden-strings policy over the linked scanner,
//!   with redacted findings.
//! - `policy_linked_worktree_conflicted_file_refusal.rs`:
//!   the refusal of a checkout or a restore that would replace a resolved file.
//! - `policy_linked_worktree_nested_repositories.rs`:
//!   keeping the nested Git repositories a clean would delete,
//!   and the one place a form is let through.
//! - `policy_linked_worktree_shared_settings_refusal.rs`:
//!   the refusal of a write to the settings every worktree of one repository shares.
//! - `policy_linked_worktree_work_a_form_would_discard.rs`:
//!   whether a form ends the operation it finds waiting,
//!   and what a clean's own exclusion patterns would delete.
//! - `policy_linked_worktree_the_places_it_judged.rs`:
//!   the two places a dirty refusal names,
//!   read from the identity the facts answered with.
//! - `policy_linked_worktree_abort_carve_out.rs`:
//!   the abort and skip forms,
//!   decided by the work they would discard before any status is read.
//! - `policy_linked_worktree_entries_in_the_way_refusal.rs`:
//!   the refusal of a forced form whose paths hold entries no repository holds.
//! - `policy_linked_worktree_work_the_status_cannot_name.rs`:
//!   the refusal of a form that would write over an entry an index mark hides,
//!   or over a submodule's own tracked changes.
//! - `policy_linked_worktree.rs`:
//!   the linked-worktree check,
//!   in its own file so the registry of shipped policies stays readable.
//! - `policy_root_context.rs`:
//!   the optional root-context policy:
//!   no top-level `CONTEXT.md` enters the index.
//! - `policy_checks.rs`:
//!   the shipped policies as checks over rule cores and repository facts.
//! - `policy_transforms.rs`:
//!   the fixed argument transforms of a forwarded command,
//!   in order.
//! - `policy_pass.rs`:
//!   one complete pass:
//!   built-in policies,
//!   fixed transforms,
//!   optional policies.
//! - `direct_fix.rs`:
//!   the direct fix:
//!   converge corrections in memory,
//!   then install them.
//! - `unported.rs`:
//!   the work of the installed monochromatic-git-policy-cli that is not ported,
//!   and the refusal notice.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // policy/index.ts: one `export * from './file'` per module below.
//! ```

/// JSONL event rendering for wrapper-made diagnostics.
pub mod diagnostics;

/// The fixed registry of shipped policies.
pub mod policy_registry;

/// Lifecycle triggers and the trigger set of every shipped policy.
pub mod policy_trigger;

/// The kinds of event one policy pass produces,
///  their fields and the hints they carry.
pub mod policy_events_kinds;

/// The JSON Lines rendering of those events,
///  numbered in emission order.
pub mod policy_events;

/// A pathname as events report it:
///  text,
///  plus base64 `pathBytes` when it is not UTF-8.
pub mod event_path;

/// Exact repository path bytes as the operating system takes them,
/// and as text for messages.
pub mod path_bytes;

/// Ordered policy execution for one lifecycle point.
pub mod policy_engine;

/// The three answers every check of this folder gives:
/// nothing found,
/// one finding about the command,
/// and a repository fact that could not be read.
pub mod the_answers_a_policy_gives;

/// The bounded loop that repeats a pass after corrections changed candidate content.
pub mod policy_convergence;

/// The intent-guessing hint that follows a finding,
/// an engine failure or a notice.
pub mod event_hints;

/// The shipped policies as checks over rule cores and repository facts.
pub mod policy_checks;

/// The refusal of a checkout or a restore that would replace a conflict's resolution.
pub mod policy_linked_worktree_conflicted_file_refusal;

/// The refusal of a write to the settings every worktree of one repository shares,
///  with the two readings it needs.
pub mod policy_linked_worktree_shared_settings_refusal;

/// Whether a form ends the operation it finds waiting,
///  and what a clean's own exclusion patterns would delete.
pub mod policy_linked_worktree_work_a_form_would_discard;

/// The two places a dirty refusal names,
/// read from the identity the facts answered with.
pub mod policy_linked_worktree_the_places_it_judged;

/// The abort and skip forms,
///  decided by the work they would discard before any status is read.
pub mod policy_linked_worktree_abort_carve_out;

/// The linked-worktree check,
/// in its own file so the registry of shipped policies stays readable.
pub mod policy_linked_worktree;

/// Keeping the nested Git repositories a clean would delete,
///  and the one place a form is let through.
pub mod policy_linked_worktree_nested_repositories;

/// The refusal of a forced form whose paths hold entries no repository holds.
pub mod policy_linked_worktree_entries_in_the_way_refusal;

/// The refusal of a form that would write over work an index mark or a submodule hides from the status.
pub mod policy_linked_worktree_work_the_status_cannot_name;

/// What a lifecycle offers content policies,
///  and its candidates once prepared.
pub mod policy_content;

/// The corrections of a fixing lifecycle:
///  what a policy proposes,
///  and the corrections a later pass reads.
pub mod policy_content_the_corrections_of_a_pass;

/// The built-in final-newline policy:
///  canonical final LF,
///  preserved paths,
///  findings.
pub mod policy_final_newline;

/// The object names a final-newline pass has already judged canonical,
/// so the gate over a landed commit reads none of those bytes again.
pub mod policy_final_newline_canonical_objects;

/// The optional root-context policy:
///  no top-level `CONTEXT.md` enters the index.
pub mod policy_root_context;

/// The optional catalog-specifier policy over the shared rule crate:
///  every dependency in a tracked `package.json` is a catalog or workspace reference.
pub mod policy_catalog_specifiers;

/// The branch-worktree-only check.
pub mod policy_branch_worktree;

/// The two commands the wrapper records and never refuses.
pub mod policy_audited;

/// The name policy's thresholds,
/// one constant each,
/// named after the lint rule's constants.
pub mod name_description_thresholds;

/// One character of a name,
/// and where a word begins in a run of them.
pub mod name_description_characters;

/// Splitting a name into its words,
/// and their lowercase copies.
pub mod name_description_words;

/// The namespace prefix of a name and the words after it.
pub mod name_description_namespace;

/// The structural marks that make a name specific,
/// and the two shape questions.
pub mod name_description_markers;

/// One name's verdict,
/// and the two names the owner's answer exempts.
pub mod name_description_verdict;

/// The sentence a refused name is reported with.
pub mod name_description_refusal;

/// The name-description check.
pub mod policy_name_description;

/// What one candidate's scan becomes:
///  the outcome of a scan that could not complete,
///  the finding of each match,
///  and the record of a candidate a parent commit's tree already holds.
pub mod policy_forbidden_strings_scan_outcomes;

/// The scanner one invocation uses:
///  where its rules come from,
///  the one attempt to load them,
///  and who writes the compiled rules into the shared cache.
pub mod policy_forbidden_strings_scanner;

/// The optional forbidden-strings policy over the linked scanner,
///  with redacted findings.
pub mod policy_forbidden_strings;

/// Installing a direct fix's corrections into the worktree,
///  all or none.
pub mod direct_fix_install;

/// The calls that read what a file carries outside its bytes:
/// the list of names,
/// one value,
/// and the retry that reads them until the length the kernel reports fits.
pub mod direct_fix_install_attributes_reading;

/// The extended attributes a replacement carries with it.
pub mod direct_fix_install_attributes;

/// The swap and the replacement write an install uses.
pub mod direct_fix_install_writes;

/// The journal an install is recorded in,
/// and the sweep that finishes what a kill interrupted.
pub mod direct_fix_install_journal;

/// The correction an install is given,
///  the site it prepared,
///  and what it leaves for the person.
pub mod direct_fix_install_records;

/// The sweep of the journals an interrupted fix left,
/// and its sentences.
pub mod direct_fix_install_journal_sweep;

/// The sentences an install reports.
pub mod direct_fix_install_messages;

/// Proving every selected file still holds the bytes the fix read,
///  and writing the corrected bytes into its journal.
pub mod direct_fix_install_preparing;

/// What a name holds,
/// and whether it is exactly what an install put there.
pub mod direct_fix_install_judging;

/// The direct fix:
///  converge corrections in memory,
///  then install them.
pub mod direct_fix;

/// The fixed argument transforms of a forwarded command,
///  in order.
pub mod policy_transforms;

/// One complete pass:
///  built-in policies,
///  fixed transforms,
///  optional policies.
pub mod policy_pass;

/// The work of the installed monochromatic-git-policy-cli that is not ported,
///  and the refusal notice.
pub mod unported;

/// A scripted repository-facts provider for unit tests;
///  never in the release build.
#[cfg(test)]
pub(crate) mod policy_test_support;

/// The scripted provider's answers to the facts interface;
///  never in the release build.
#[cfg(test)]
pub(crate) mod policy_test_support_answers;
