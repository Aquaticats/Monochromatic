//! What:
//!  The lines one finished ignored-state copy says to the person:
//!  the one naming the entries the worktree wrote after the copy claimed its stage and the copy therefore kept,
//!  and the left-out lines beside it.
//! Why:
//!  Two commands finish a copy and both must say the same things:
//! the command that made one,
//! and the command that finished a journal a kill left.
//! One function decides the whole answer,
//! so neither caller reaches into the notices' own sets and neither can forget one,
//! and the notices file stays under the line limit that made this a file of its own
//! (`worktree_copy_notices.rs` keeps the left-out lines and the words of the destinations a copy may not fill).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = theLinesAFinishedCopySays({ destination, source, installed, left });
//! for (const line of lines) stderr.write(line);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_install::Installed;
// What: the count the left-out lines already name before they say how many more there are.
// Why: one count bounds every notice's flood, so this line names exactly as many entries as the others do.
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_notices::{
    NOTICE_PATHS,
    left_out_notices,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_repository_path::shown_repository_path;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_left_out::StagedLeftOut;
use std::path::Path;

/// What:
///  The one notice line for ignored entries the worktree itself wrote after the copy claimed its stage,
///  and the copy therefore kept as the worktree holds them.
/// Why:
///   A copy that keeps an entry must say which,
/// because the worktree does not hold the source's version of it and no later command names it:
/// the copy finished,
///  so no record of a missing file stands,
///  and the person needs the entry named to know what differs from the source.
/// Gotcha:
///   The entry kept is the worktree's own file,
/// so its bytes are not the source's,
///  and this line is where that shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: kept ${count} ignored ${noun} in ${quote(destination)} as that worktree holds ${them}, because something wrote ${them} there after the ignored-state copy was claimed: ${first.join(', ')}${more}. Nothing was copied over ${them} from ${quote(source)}, and the rest of the copy was installed.\n`
/// ```
fn kept_written_after_the_claim_notice(
    destination: &Path,
    source_root: &Path,
    kept: &[Vec<u8>],
    kept_existing_differences: bool,
) -> String {
    let mut named: Vec<String> = Vec::new();
    for path in kept.iter().take(NOTICE_PATHS) {
        named.push(quote(shown_repository_path(path.as_slice()).as_str()));
    }
    let rest: usize = kept.len().saturating_sub(NOTICE_PATHS);
    let more: String = if rest == 0 {
        String::new()
    } else {
        format!(" and {rest} more")
    };
    let one: bool = kept.len() == 1;
    let noun: &str = if one { "entry" } else { "entries" };
    // What: the pronoun and the three verb phrases that follow the list, as one entry or many inflect them.
    // Why:  `kept 1 ignored entry ... as that worktree holds them` would read as a fault of the two sentences after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const them = one ? 'it' : 'them'; const holds = one ? 'holds it' : 'holds them'; const wrote = one ? 'wrote it' : 'wrote them';
    // ```
    let them: &str = if one { "it" } else { "them" };
    let holds: &str = if one { "holds it" } else { "holds them" };
    let wrote: &str = if one { "wrote it" } else { "wrote them" };
    let reason: String = if kept_existing_differences {
        format!("the worktree already held {them} and this copy keeps what stands there")
    } else {
        format!("something {wrote} there after the ignored-state copy was claimed")
    };
    return format!(
        "monochromatic-git-policy-cli: kept {} ignored {noun} in {} as that worktree {holds}, because {reason}: {}{more}. Nothing was copied over {them} from {}, and the rest of the copy was installed.\n",
        kept.len(),
        quote(destination.to_string_lossy().as_ref()),
        named.join(", "),
        quote(source_root.to_string_lossy().as_ref())
    );
}

/// What:
///  Every line one finished copy says about the entries it did not install:
///  the kept entries the worktree wrote after the claim,
///  and the sets the staging left out,
///  in the order the person reads them.
/// Why:
///   Both commands that finish a copy say these lines to the same writer,
/// so one function answers them and a copy is never silent about an entry it kept or an entry it could not hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = kept.length ? [keptNotice, ...leftOutNotices(source, left)] : leftOutNotices(source, left);
/// ```
pub(crate) fn the_lines_a_finished_copy_says(
    destination: &Path,
    source_root: &Path,
    installed: &Installed,
    left: &StagedLeftOut,
) -> Vec<String> {
    if installed.kept.is_empty() {
        return left_out_notices(source_root, left);
    }
    let mut lines: Vec<String> = vec![kept_written_after_the_claim_notice(
        destination,
        source_root,
        installed.kept.as_slice(),
        installed.kept_existing_differences,
    )];
    lines.extend(left_out_notices(source_root, left));
    return lines;
}
