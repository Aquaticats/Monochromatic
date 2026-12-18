//! What:
//!  The parts of a shadow that belong to one commit alone:
//! whether a finished tree may be handed to the commit,
//! whether its worktree holds a conclusion its commit concludes,
//! and the conclusion state and ref store the commit writes into the shadow once the tree is its own.
//! Why:
//!  A commit takes a finished tree,
//! a pooled member or makes its own,
//! and a member of the pool is made before any commit names a branch,
//! so what names this invocation's branch and base runs after the claim as it runs after a creation.
//! The checks that decide whether a drawn tree may be asked for are the commit's own,
//! not the service's.
//!  Kept apart from the creation so both stay under the file limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! mayBeHandedATree(template, carryConclusion); conclusionStatePresent(gitDir); carryTheCommitParts({ ... });
//! ```

/// Invocation capture.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation::InvocationCapture;
/// The build phase's stretches,
/// which the carried parts are named under.
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_build_part_durations::BuildPartClock;
/// The conclusion state the commit copies into its shadow.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::conclusion_copy::copy_conclusion_state;
/// The facts a shadow is made from.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_create_template::ShadowTemplate;
/// The shadow ref store's writer,
/// and the refs it is written from.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_ref_write::write_shadow_refs;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_refs::SnapshotSources;
/// Process context and the failure of a step.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitFailure,
};
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  Whether the worktree holds the state a conclusion leaves,
///  which is the state a commit may conclude.
/// Why:
///   The landing that concludes compares what Git removed in the shadow with the copy of those files,
///  and it reads the shadow at the path the commit's own scratch tree holds,
///  so the hand-out is bounded by the presence of the state itself and not by the caller's wish to carry it:
///  every explicit-path commit asks to carry it,
/// and almost none of them has any
///  (`doc/planning/git-policy-cli-shadow-pool-claim-rename-options.md`,
///  "The design the owner's decision made").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const conclusionStatePresent = (gitDir) => REMOVED_CONCLUSION_FILES.some((name) => exists(join(gitDir, name)));
/// ```
pub(crate) fn conclusion_state_present(git_dir: &Path) -> bool {
    for name in crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::conclusion_cleanup::REMOVED_CONCLUSION_FILES {
        if git_dir.join(name).exists() {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether the shadow still holds the entries this commit's build was given,
///  which is what Git needs to work in it.
/// Why:
///  A removal is not one step:
///  a process killed between its steps leaves the root directory with some of its entries gone,
///  and a root that exists answers nothing about whether Git can work there
///  (`fatal: not a git repository`).
///  What the build was given is the creation's own entries and the ref store this commit's attempt wrote:
///  `HEAD` and the ref it names when the base is a commit,
///  `config`,
///  the `objects` tree down to the `alternates` file that reaches the real object store,
///  `refs`,
///  and the packed refs of the files backend.
///  A reftable shadow keeps its refs in Git's own tables and so has no packed file to look for.
///  A tree that holds them all and still fails Git failed for the repository's or the volume's reason and is the commit's to
///  report,
///  and a tree that has lost any of them is one the commit builds in another tree rather than fails in
///  (`service_native.rs`,
///  `build_with_git`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whole = (tree, template, base) => hasFile('HEAD') && hasFile('config') && hasDir('objects') && hasDir('objects/info')
///   && hasFile('objects/info/alternates') && hasDir('refs') && (reftable || hasFile('packed-refs'))
///   && (reftable || base === 'unborn' || hasFile(headTargetOf(readFile('HEAD'))));
/// ```
pub(crate) fn the_shadow_holds_what_a_build_needs(
    tree: &Path,
    template: &ShadowTemplate,
    base: &crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::Base,
) -> bool {
    use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::RefFormat;
    if !the_shadow_holds_what_a_creation_makes(tree, template) {
        return false;
    }
    // A reftable repository's shadow keeps its refs in Git's own tables, so no loose ref and no packed file of ours stands
    //  for one; the creation's question has already asked for the list of those tables.
    if template.ref_format == RefFormat::Reftable {
        return true;
    }
    if template.ref_format == RefFormat::Files && !entry_is_a_file(&tree.join("packed-refs")) {
        return false;
    }
    if matches!(
        base,
        crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::Base::Unborn
    ) {
        return true;
    }
    // The ref `HEAD` names is a loose file this attempt wrote, unless `HEAD` is detached and names the commit itself.
    let Ok(head) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file(
        tree.join("HEAD").as_path(),
        crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::SMALL_FILE_LIMIT,
    ) else {
        return false;
    };
    let text: String = String::from_utf8_lossy(head.as_slice()).trim().to_string();
    let Some(name) = text.strip_prefix("ref: ") else {
        return true;
    };
    return entry_is_a_file(&tree.join(name.trim()));
}

/// What:
///  Whether the shadow still holds the entries a creation makes,
///  which are the entries every later write of the commit is written on top of.
/// Why:
///  It is the question a write that failed is asked,
///  where the ref store of the attempt may be exactly what could not be written
///  (`shadow_create.rs`,
///  `a_shadow_from_the_handed_tree`):
///  `HEAD` and `config` as files,
///  the `objects` tree down to the `alternates` file that reaches the real object store,
///  and `refs` as a directory.
///  A tree that has lost any of them is one a removal reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = (tree) => hasFile('HEAD') && hasFile('config') && hasDir('objects') && hasDir('objects/info')
///   && hasFile('objects/info/alternates') && hasDir('refs');
/// ```
pub(crate) fn the_shadow_holds_what_a_creation_makes(
    tree: &Path,
    template: &ShadowTemplate,
) -> bool {
    if !entry_is_a_directory(tree)
        || !entry_is_a_file(&tree.join("HEAD"))
        || !entry_is_a_file(&tree.join("config"))
    {
        return false;
    }
    let objects: std::path::PathBuf = tree.join("objects");
    if !entry_is_a_directory(&objects)
        || !entry_is_a_directory(&objects.join("info"))
        || !entry_is_a_file(&objects.join("info").join("alternates"))
    {
        return false;
    }
    if !entry_is_a_directory(&tree.join("refs")) {
        return false;
    }
    // What: A reftable shadow's ref store is its list of tables and every table the list names.
    // Why:  The list alone answers nothing: a removal killed between entries leaves the list naming a table that is gone,
    //       and Git then refuses the commit's ref transaction
    //       (`fatal: reftable: transaction prepare: file does not exist`, measured with Git 2.56.0).
    //       A store whose list cannot be read is a store this cannot say is whole, and a store that cannot be said to be whole
    //       is one the commit builds in another tree rather than fails in (`service_native.rs`, `build_with_git`).
    if template.ref_format
        == crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::RefFormat::Reftable
    {
        return the_reftable_store_is_whole(tree);
    }
    return true;
}

/// What:
///  Whether a reftable store is whole:
///  its list of tables is a file,
///  and every table the list names is a file too.
/// Why:
///  It is the store as Git reads it,
///  and Git reads the list and then the tables it names.
///  A list that cannot be read says nothing about the tables,
///  so the store is not called whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whole = (tree) => { const list = read('reftable/tables.list'); return list !== undefined && list.split('\n').every((name) => name.trim() === '' || isFile(`reftable/${name.trim()}`)) }
/// ```
fn the_reftable_store_is_whole(tree: &Path) -> bool {
    let list: std::path::PathBuf = tree.join("reftable").join("tables.list");
    let Ok(bytes) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file(
        list.as_path(),
        crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::SMALL_FILE_LIMIT,
    ) else {
        return false;
    };
    let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
    for line in text.lines() {
        let name: &str = line.trim();
        if name.is_empty() {
            continue;
        }
        if !entry_is_a_file(&tree.join("reftable").join(name)) {
            return false;
        }
    }
    return true;
}

/// What:
///  Whether this attempt may ask the service for a drawn shadow.
/// Why:
///   Three cases the hand-out cannot serve,
/// each of which keeps the commit on the path it knows:
///  a reftable repository's shadow is Git's own tables,
///  a linked worktree that keeps its own `info` builds its own directory,
///  and both are never drawn for,
/// so asking would be one round trip for nothing.
///  A commit that concludes a merge,
///  a cherry-pick or a revert copies the state that conclusion leaves and compares it with what Git removed in the
///  shadow,
///  reading the shadow at the path its own scratch tree holds,
///  so it takes a member or makes its creation until that comparison names the tree the request built in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mayBeHandedATree = (template, carryConclusion) => template.refFormat !== 'reftable' && !keepsItsOwnInfo(template) && !carryConclusion;
/// ```
pub(crate) fn may_be_handed_a_tree(
    template: &ShadowTemplate,
    carry_conclusion: bool,
) -> bool {
    if carry_conclusion {
        return false;
    }
    if template.ref_format == crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::RefFormat::Reftable {
        return false;
    }
    return !crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_links::keeps_its_own_info(
        template.common_dir.as_path(),
        template.git_dir.as_path(),
    )
    .unwrap_or(false);
}

/// What:
///  Adds what belongs to this commit alone:
/// the conclusion state it concludes and the ref store it points at.
/// Why:
///   A member of the pool is made before any commit names a branch,
/// so these two run after the claim as they run after a creation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await carryTheCommitParts({ context, cwd, capture, shadow, transactionDirectory, carryConclusion, clock });
/// ```
pub(crate) fn carry_the_commit_parts(
    context: &GitContext,
    cwd: &Path,
    capture: &InvocationCapture,
    shadow: &Path,
    transaction_directory: &Path,
    carry_conclusion: bool,
    clock: &mut BuildPartClock,
) -> Result<(), GitFailure> {
    let layout = &capture.layout;
    clock.next("shadow conclusion");
    if carry_conclusion {
        copy_conclusion_state(
            context,
            cwd,
            layout.git_dir.as_path(),
            shadow,
            transaction_directory,
            layout.ref_format,
        )?;
    }
    clock.next("shadow refs");
    write_shadow_refs(
        context,
        cwd,
        shadow,
        &SnapshotSources::of(
            layout.git_dir.clone(),
            layout.common_dir.clone(),
            layout.ref_format,
            layout.object_format.as_str(),
        ),
        &layout.target_ref,
        &layout.symbolic_head,
        &capture.base,
    )?;
    return Ok(());
}

/// What:
///  Whether the named path itself is a regular file,
///  without following a link.
/// Why:
///  Every shadow tree check asks the same question of one entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryIsAFile(path: Path): boolean {
///   const metadata = symlinkMetadata(path);
///   return metadata !== undefined && metadata.isFile();
/// }
/// ```
fn entry_is_a_file(path: &Path) -> bool {
    return match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata.is_file(),
        Err(_) => false,
    };
}

/// What:
///  Whether the named path itself is a directory,
///  without following a link.
/// Why:
///  Every shadow tree check asks the same question of one entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryIsADirectory(path: Path): boolean {
///   const metadata = symlinkMetadata(path);
///   return metadata !== undefined && metadata.isDir();
/// }
/// ```
fn entry_is_a_directory(path: &Path) -> bool {
    return match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata.is_dir(),
        Err(_) => false,
    };
}
