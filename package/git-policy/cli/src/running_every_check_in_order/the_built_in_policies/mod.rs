//! What:
//! The checks this wrapper ships:
//! the built-in policies over the bytes a commit would save,
//! the policies over the words of a command,
//! and the name-description rule they share.
//! Why:
//! Each shipped check reads one subject and answers with the same three answers,
//! so they stand in one folder and the registry names them by the file they live in.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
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
//! - `direct_fix_install_judging.rs`:
//!   what a name holds,
//!   and whether it is exactly what an install put there.
//! - `direct_fix_install_journal_sweep.rs`:
//!   the sweep of the journals an interrupted fix left,
//!   and its sentences.
//! - `direct_fix_install_messages.rs`:
//!   the sentences an install reports.
//! - `name_description_characters.rs`:
//!   one character of a name,
//!   and where a word begins in a run of them.
//! - `name_description_thresholds.rs`:
//!   the name policy's thresholds,
//!   one constant each,
//!   named after the lint rule's constants.
//! - `name_description_markers.rs`:
//!   the structural marks that make a name specific,
//!   and the two shape questions.
//! - `name_description_words.rs`:
//!   splitting a name into its words,
//!   and their lowercase copies.
//! - `name_description_namespace.rs`:
//!   the namespace prefix of a name and the words after it.
//! - `name_description_verdict.rs`:
//!   one name's verdict,
//!   and the two names the owner's answer exempts.
//! - `name_description_refusal.rs`:
//!   the sentence a refused name is reported with.
//! - `policy_audited.rs`:
//!   the two commands the wrapper records and never refuses.
//! - `policy_catalog_specifiers_snapshot.rs`:
//!   the workspace file and the tracked manifests of one lifecycle's snapshot,
//!   read through the candidate store.
//! - `policy_catalog_specifiers_answer.rs`:
//!   the wanted paths chromapm's answer names,
//!   and the outcome when its run failed or the check is skipped.
//! - `policy_catalog_specifiers_findings.rs`:
//!   the findings chromapm's JSON lines carry.
//! - `policy_catalog_specifiers_question.rs`:
//!   the changed paths,
//!   tracked path list and framed snapshot bytes this policy gives chromapm,
//!   and the command and bounds every run takes.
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
//! - `forced_push_region.rs`:
//!   whether one push asks Git to force or delete a ref.
//! - `forced_push_probe_answer.rs`:
//!   the destination refs a dry run reports and why a probe failed.
//! - `policy_linked_worktree_the_places_it_judged.rs`:
//!   the two places a dirty refusal names,
//!   read from the identity the facts answered with.
//! - `policy_linked_worktree_work_a_form_would_discard.rs`:
//!   whether a form ends the operation it finds waiting,
//!   and what a clean's own exclusion patterns would delete.
//! - `policy_root_context.rs`:
//!   the optional root-context policy:
//!   no top-level `CONTEXT.md` enters the index.
//! - `rule_name_description_text.rs`:
//!   a name's bytes as text,
//!   and the last name in a worktree's path.
//! - `rule_name_description_branch.rs`:
//!   the branch names `git branch`,
//!   `git checkout` and `git switch` create explicitly.
//! - `rule_name_description_worktree_add_options.rs`:
//!   one `git worktree add` region read into its new branch and its operands.
//! - `rule_name_description_worktree_add.rs`:
//!   the names one `git worktree add` creates.
//! - `rule_name_description.rs`:
//!   which branch and worktree names one command creates.
//! - `the_answers_a_policy_gives.rs`:
//!   nothing found,
//!   one finding about the command,
//!   and the answer of a repository fact that could not be read,
//!   which every check of this folder ends with.
//! - `policy_real_home.rs`:
//!   the real-home policy:
//!   a repository whose wrapper state lives under this account's home is refused from another home.
//! - `policy_shallow_fetch.rs`:
//!   the shallow-fetch policy:
//!   a fetch or pull that would cut the history every linked worktree shares is refused.
//! - `policy_forced_push_messages.rs`:
//!   the sentences of the forced-push refusal and its unchecked notice.
//! - `policy_forced_push.rs`:
//!   the optional forced-push policy:
//!   a push that forces `main` is refused.
//! - `policy_branch_worktree.rs`:
//!   the branch-worktree-only check.
//! - `policy_linked_worktree_abort_carve_out.rs`:
//!   the abort and skip forms,
//!   decided by the work they would discard before any status is read.
//! - `policy_linked_worktree_conflicted_file_refusal.rs`:
//!   the refusal of a checkout or a restore that would replace a resolved file.
//! - `policy_linked_worktree_entries_in_the_way_refusal.rs`:
//!   the refusal of a forced form whose paths hold entries no repository holds.
//! - `policy_linked_worktree_nested_repositories.rs`:
//!   keeping the nested Git repositories a clean would delete,
//!   and the one place a form is let through.
//! - `policy_linked_worktree_shared_settings_refusal.rs`:
//!   the refusal of a write to the settings every worktree of one repository shares.
//! - `policy_linked_worktree_work_the_status_cannot_name.rs`:
//!   the refusal of a form that would write over an entry an index mark hides,
//!   or over a submodule's own tracked changes.
//! - `policy_linked_worktree.rs`:
//!   the linked-worktree check,
//!   in its own file so the registry of shipped policies stays readable.
//! - `policy_name_description.rs`:
//!   the name-description check.
//! - `worktree_place_destination_operands.rs`:
//!   the destination operand of a `git worktree move` region.
//! - `worktree_place_destination_first_operand.rs`:
//!   the first plain token of a `git worktree add` region and its index.
//! - `worktree_place_destination.rs`:
//!   the destination of a `git worktree add` or `git worktree move`,
//!   and the repository's worktree place.
//! - `policy_worktree_place_messages.rs`:
//!   the sentences of the worktree-place refusal.
//! - `policy_worktree_place.rs`:
//!   the optional worktree-place policy:
//!   every worktree of the repository lives under the place its settings name.
//!
//! In TS you’d write (pseudocode):
//! ```ts
//! // the_built_in_policies/index.ts: one `export * from './file'` per module below.
//! ```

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

/// What a name holds,
/// and whether it is exactly what an install put there.
pub mod direct_fix_install_judging;

/// The sweep of the journals an interrupted fix left,
/// and its sentences.
pub mod direct_fix_install_journal_sweep;

/// The sentences an install reports.
pub mod direct_fix_install_messages;

/// One character of a name,
/// and where a word begins in a run of them.
pub mod name_description_characters;

/// The name policy's thresholds,
/// one constant each,
/// named after the lint rule's constants.
pub mod name_description_thresholds;

/// The structural marks that make a name specific,
/// and the two shape questions.
pub mod name_description_markers;

/// Splitting a name into its words,
/// and their lowercase copies.
pub mod name_description_words;

/// The namespace prefix of a name and the words after it.
pub mod name_description_namespace;

/// One name's verdict,
/// and the two names the owner's answer exempts.
pub mod name_description_verdict;

/// The sentence a refused name is reported with.
pub mod name_description_refusal;

/// The two commands the wrapper records and never refuses.
pub mod policy_audited;

/// The three answers every check of this folder gives:
/// nothing found,
/// one finding about the command,
/// and a repository fact that could not be read.
pub mod the_answers_a_policy_gives;

/// The sentences of the forced-push refusal and its unchecked notice.
pub(crate) mod policy_forced_push_messages;

/// The optional forced-push policy:
///  a push that forces `main` is refused.
pub(crate) mod policy_forced_push;

/// The shallow-fetch policy:
///  a fetch or pull that would make a repository with linked worktrees shallow is refused.
pub(crate) mod policy_shallow_fetch;

/// The real-home policy:
///  a repository whose wrapper state lives under this account's home is refused from another home.
pub(crate) mod policy_real_home;

/// The branch-worktree-only check.
pub mod policy_branch_worktree;

/// The workspace file and tracked manifests of one lifecycle's snapshot.
pub(crate) mod policy_catalog_specifiers_snapshot;

/// The wanted paths chromapm's answer names,
///  and the outcome when its run failed or the check is skipped.
pub(crate) mod policy_catalog_specifiers_answer;

/// The findings chromapm's JSON lines carry.
pub(crate) mod policy_catalog_specifiers_findings;

/// The changed paths,
///  tracked path list and framed snapshot bytes this policy gives chromapm,
///  and the command and bounds every run takes.
pub(crate) mod policy_catalog_specifiers_question;

/// The optional catalog-specifier policy over the shared rule crate:
///  every dependency in a tracked `package.json` is a catalog or workspace reference.
pub mod policy_catalog_specifiers;

/// The object names a final-newline pass has already judged canonical,
/// so the gate over a landed commit reads none of those bytes again.
pub mod policy_final_newline_canonical_objects;

/// The built-in final-newline policy:
///  canonical final LF,
///  preserved paths,
///  findings.
pub mod policy_final_newline;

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

/// Whether one push asks Git to force or delete a ref.
pub(crate) mod forced_push_region;

/// The destination refs a dry run reports and why a probe failed.
pub(crate) mod forced_push_probe_answer;

/// The abort and skip forms,
///  decided by the work they would discard before any status is read.
pub mod policy_linked_worktree_abort_carve_out;

/// The refusal of a checkout or a restore that would replace a conflict's resolution.
pub mod policy_linked_worktree_conflicted_file_refusal;

/// The refusal of a forced form whose paths hold entries no repository holds.
pub mod policy_linked_worktree_entries_in_the_way_refusal;

/// Keeping the nested Git repositories a clean would delete,
///  and the one place a form is let through.
pub mod policy_linked_worktree_nested_repositories;

/// The refusal of a write to the settings every worktree of one repository shares,
///  with the two readings it needs.
pub mod policy_linked_worktree_shared_settings_refusal;

/// The two places a dirty refusal names,
/// read from the identity the facts answered with.
pub mod policy_linked_worktree_the_places_it_judged;

/// Whether a form ends the operation it finds waiting,
///  and what a clean's own exclusion patterns would delete.
pub mod policy_linked_worktree_work_a_form_would_discard;

/// The refusal of a form that would write over work an index mark or a submodule hides from the status.
pub mod policy_linked_worktree_work_the_status_cannot_name;

/// The linked-worktree check,
/// in its own file so the registry of shipped policies stays readable.
pub mod policy_linked_worktree;

/// The name-description check.
pub mod policy_name_description;

/// The optional root-context policy:
///  no top-level `CONTEXT.md` enters the index.
pub mod policy_root_context;

/// A name's bytes as text,
/// and the last name in a worktree's path.
pub mod rule_name_description_text;

/// The branch names `git branch`,
/// `git checkout` and `git switch` create explicitly.
pub mod rule_name_description_branch;

/// One `git worktree add` region read into its new branch and its operands.
pub mod rule_name_description_worktree_add_options;

/// The names one `git worktree add` creates.
pub mod rule_name_description_worktree_add;

/// Which branch and worktree names one command creates.
pub mod rule_name_description;

/// The destination operand of a `git worktree move` region.
#[cfg(unix)]
pub(crate) mod worktree_place_destination_operands;

/// The first plain token of a `git worktree add` region and its index.
#[cfg(unix)]
pub(crate) mod worktree_place_destination_first_operand;

/// The destination of a `git worktree add` or `git worktree move`,
/// and the repository's worktree place.
#[cfg(unix)]
pub(crate) mod worktree_place_destination;

/// The sentences of the worktree-place refusal.
#[cfg(unix)]
pub(crate) mod policy_worktree_place_messages;

/// The optional worktree-place policy:
///  every worktree of the repository lives under the place its settings name.
pub(crate) mod policy_worktree_place;
