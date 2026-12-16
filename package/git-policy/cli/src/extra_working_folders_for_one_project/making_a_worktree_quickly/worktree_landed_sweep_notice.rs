//! What:
//!  The words one landed sweep prints,
//!  one line per worktree it removed,
//!  left,
//!  could not prove it made,
//!  removed the files of without emptying the registration,
//!  or whose removal refused,
//!  and one for each commit a removal would have deleted.
//! Why:
//!   A command that removed a person's worktree by itself must say so,
//!  and one that left a landed worktree must say what kept it:
//!  the space a snapshot holds is invisible otherwise,
//!  and a person who expected a removed worktree needs to know it is still there and why.
//!  A removal whose files went and whose registration stayed is said in those terms,
//!  because the worktree is not in place any more
//!  and the report that finishes it is the only thing that says where the registration is.
//!  A commit held behind a reference lock lives in the worktree's own Git directory,
//!  so a removal deletes the only thing that names it;
//!  the line about it comes before the removal's line and names where this repository keeps it.
//!  Every line names the worktree,
//!  its branch,
//!  the branch that received the landed commits,
//!  and the one command that removes what the wrapper left.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const line of landedSweepLines(sweep)) process.stderr.write(line + '\n');
//! ```

use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::{
    HandedOverWorktree,
    LandedSweep,
};
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::UNVERIFIED_CREATION;
use std::path::Path;

/// The prefix every line of this program carries.
const PREFIX: &str = "monochromatic-git-policy-cli: ";

/// The command that removes a worktree a person read and decided to remove.
///  The path reaches Git as the operand part the crate's quoter builds:
///  the word that ends Git's options,
///  and then the path as a shell reads one word back.
fn removal_command(worktree: &Path) -> String {
    // What: the operand part of a `git worktree remove`: the end-of-options mark and the quoted path.
    // Why:  a worktree folder may begin with a dash, and Git reads such a word as an option without the mark.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const operand = operandAfterTheEndOfOptions(worktree);
    // ```
    let operand: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(
        worktree.as_os_str().as_encoded_bytes(),
    );
    return format!("git worktree remove {operand}");
}

/// What:
///  Where the wrapper keeps what became of a handed-over removal,
///  as the person reads it:
///  the work directory itself,
///  and the record's own name.
/// Why:
///  A record is a file under `pending`,
///  `claimed`,
///  `done` or `failed` below that directory,
///  and it moves between them,
///  so a line that named one of those paths named a file that is not there more often than one that is.
///  The directory and the name are what a person can open,
///  and the state they read in it is the outcome this program wrote:
///  `done` means the worktree is gone,
///  `failed` means a service kept it,
///  and the reason that service answered reaches the person on their next command
///  (`worktree_kept_notices.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordPlace = (record) => `${workDir(record.gitDir)} carries the record ${record.id}`;
/// ```
fn record_place(one: &HandedOverWorktree) -> String {
    let work: std::path::PathBuf =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(one.record.git_dir.as_path());
    return format!("{} carries the record {}", work.display(), one.record.id());
}

/// What:
///  The lines that say a removal of `worktree` went on past a program whose working folder the kernel hides,
///  one line for each such program and each named as the kernel shows it.
/// Why:
///  A removal that could not read a program's working folder went past that program on the strength of the program's
///  own short list,
///  and a person who reads that their worktree went must read which program the removal went past and that nothing
///  proves the program was working elsewhere:
///  the words say the removal went on past a listed program,
///  never that the program is outside the worktree,
///  which is the wording the owner's answer of 2026-11-15 asked for (issue 6321).
///  What the list gives up is in the same line,
///  so the person can decide about that folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pastProgramLines('/a worktree', ['kscreenlocker_g']) // ['monochromatic-git-policy-cli: the removal ... went on past ...']
/// ```
fn past_program_lines(
    worktree: &Path,
    past: &[String],
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for name in past {
        lines.push(format!(
            "{PREFIX}the removal of the worktree {} went on past a program named `{name}`, whose working folder the kernel hides: this program keeps a short list of programs whose hidden processes do not keep a landed worktree, so the removal went on past a listed program and nothing here proves that program was working elsewhere. A listed program that really works there loses that folder.",
            worktree.display()
        ));
    }
    return lines;
}

/// What:
///  The lines one sweep prints on standard error,
///  each without its newline.
/// Why:
///   A caller writes them once and a control reads them as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// landedSweepLines(sweep) // string[]
/// ```
pub fn landed_sweep_lines(sweep: &LandedSweep) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    if let Some(reason) = sweep.failed.as_ref() {
        // A commit that was kept is said even when another one stopped the sweep, so the person reading where one went is not
        //  left believing the removal kept nothing of any of them.
        for kept in &sweep.kept_commits {
            lines.push(format!("{PREFIX}{kept}"));
        }
        lines.push(format!(
            "{PREFIX}no landed worktree was looked at after this merge, because {reason}."
        ));
        if sweep.refused_commits {
            // A later merge is the one retry a person would try, and it is up to date: saying so keeps the silence that follows
            //  from reading as a removal that happened.
            lines.push(format!(
                "{PREFIX}running this merge again removes nothing: a branch that already landed makes the merge up to date, so no \
                 landed worktree is looked at. The commands above are the ones that finish it."
            ));
        }
        return lines;
    }
    // A held commit is said before the removal it would not survive, so a person reading the same output knows where it went.
    for kept in &sweep.kept_commits {
        lines.push(format!("{PREFIX}{kept}"));
    }
    for problem in &sweep.rescue_problems {
        lines.push(format!("{PREFIX}{problem}"));
    }
    if sweep.held > 0 {
        lines.push(format!(
            "{PREFIX}{} held worktree(s) whose branch landed are left in place while the programs holding them still run; list them with `git monochromatic-git-policy-cli doctor`",
            sweep.held
        ));
    }
    for removed in &sweep.removed {
        lines.push(format!(
            "{PREFIX}removed the worktree {} by itself, because its branch {} is now on {}; the branch stays, and the ignored files there went with it because the worktree this merge ran in holds every one of them, which is what frees the space its snapshot held. A directory Git ignores went with it unread, so anything you kept inside one went with the worktree too; reading every file below such a directory would cost the whole tree on every merge.",
            removed.worktree.display(),
            removed.branch,
            sweep.landed_branch
        ));
        lines.extend(past_program_lines(
            removed.worktree.as_path(),
            removed.past_programs.as_slice(),
        ));
    }
    // A worktree whose volume went away during its pass is said as that path's own ending: the emptied root went with one
    // `rmdir`, and nothing this removal deleted is what freed the space its snapshot held, because the subvolume had gone by
    // another command's delete.
    for removed in &sweep.removed_emptied {
        lines.push(format!(
            "{PREFIX}removed the worktree {} by itself, because its branch {} is now on {}: the subvolume or mount point that \
             stood inside it had gone by the time its pass ended, so the emptied root went with one `rmdir`, every other entry \
             of it was removed by this merge, and Git no longer lists it. The branch stays.",
            removed.worktree.display(),
            removed.branch,
            sweep.landed_branch
        ));
        lines.extend(past_program_lines(
            removed.worktree.as_path(),
            removed.past_programs.as_slice(),
        ));
    }
    // A worktree removed around something someone else put inside it is said with what was left and what frees the path, and
    //  the same words are recorded for the person whose merge this was: the path they want next is still taken, and the output
    //  of a merge is easily missed.
    for removed in &sweep.removed_around {
        lines.push(
            crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume_reports::landed_around_line(
                sweep.landed_branch.as_str(),
                removed.worktree.as_path(),
                removed.branch.as_str(),
                removed.left.as_slice(),
            ),
        );
        lines.extend(past_program_lines(
            removed.worktree.as_path(),
            removed.past_programs.as_slice(),
        ));
    }
    for unfinished in &sweep.unfinished {
        lines.push(format!(
            "{PREFIX}removed the worktree {} by itself, because its branch {} is now on {}, and could not remove its registration, so Git still lists the worktree as missing; this is what finishes it:",
            unfinished.worktree.display(),
            unfinished.branch,
            sweep.landed_branch
        ));
        lines.push(unfinished.report.clone());
        lines.extend(past_program_lines(
            unfinished.worktree.as_path(),
            unfinished.past_programs.as_slice(),
        ));
    }
    // The service request is already recorded. Explain the operation that can follow this merge.
    for handed in &sweep.handed_over {
        let (action, outcome) = if handed.record.oid.len() == crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::SHA256_HEX_LENGTH {
            (
                "The service will recheck the ZFS worktree. If it is safe to remove, the service will destroy the clone and its snapshots, including wholly ignored directories.",
                "`done` means the request finished. A changed registration stays. Use `git worktree list` to check.",
            )
        } else {
            (
                "The service will ask Git to check tracked files and remove the worktree after the merge.",
                "`done` under it means the worktree is gone.",
            )
        };
        lines.push(format!(
            "{PREFIX}handed the removal of the worktree {} to the commit service. Its branch {} is now on {}. {action} The branch stays. See {}. {outcome} `failed` means it was kept, with the reason on your next command's standard error. If nothing there is yours and you want it gone now, `{}` removes it.",
            handed.worktree.display(),
            handed.branch,
            sweep.landed_branch,
            record_place(handed),
            removal_command(handed.worktree.as_path())
        ));
        lines.extend(past_program_lines(
            handed.worktree.as_path(),
            handed.past_programs.as_slice(),
        ));
    }
    // A removal that refused already says what stands in the way and what clears it, so no line here adds the command that
    // would refuse the same way again.
    for refused in &sweep.refused {
        lines.push(format!(
            "{PREFIX}left the worktree {} in place, though its branch {} is now on {}, and nothing there was removed: {}",
            refused.worktree.display(),
            refused.branch,
            sweep.landed_branch,
            refused.why
        ));
    }
    for kept in &sweep.kept {
        lines.push(format!(
            "{PREFIX}left the worktree {} in place, though its branch {} is now on {}: {}. Remove it with `{}` when nothing there is yours.",
            kept.worktree.display(),
            kept.branch,
            sweep.landed_branch,
            kept.why,
            removal_command(kept.worktree.as_path())
        ));
    }
    for unproven in &sweep.unproven {
        lines.push(format!(
            "{PREFIX}left the worktree {} in place, though its branch {} is now on {}, because {UNVERIFIED_CREATION}. Check those files before running `{}`.",
            unproven.worktree.display(),
            unproven.branch,
            sweep.landed_branch,
            removal_command(unproven.worktree.as_path())
        ));
    }
    return lines;
}

/// Notice controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_landed_sweep_notice_tests.rs"]
mod tests;
