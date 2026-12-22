//! What:
//!  Write each `uses/` link the folder rule's allow list names,
//!  delete that finding's line in the same change,
//!  and answer every entry the list holds.
//! Why:
//!  The linter reports each owed link,
//!  and a round needs the link written and the line removed as one change,
//!  with refusals and tree faults reported in the list's own order.
//!  Captured from `native-write-uses-links.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { answerLine, reportLines, writeUsesLinks } from './native-write-uses-links.ts';
//! ```

/// Import serialization for fixture comparisons.
use serde::Serialize;
/// Import the answer records and tree reading.
use crate::source_groups_link_answers::{
    EntryAnswer,
    TreeReading,
    answer_of,
    deciding_use_of,
};
/// Import the list reader and refusal.
use crate::source_groups_folder_rule_line::{
    FolderRuleListError,
    ListReading,
    read_the_list,
    read_the_list_file,
};
/// Import loop readings and tree readings.
use crate::source_groups_folder_rule_loops::{
    loop_lines_of,
    loops_of,
};
/// Import tree helpers.
use crate::source_groups_folder_rule_standing::{
    Standing,
    allow_list_of,
    group_folders_of,
    no_group_folder_note,
    relative_path_between,
    standing_at,
};
/// Import filesystem writes for links and the atomic list rename.
use std::os::unix::fs::symlink;
/// Import paths for the crate root and list path.
use std::path::{
    Path,
    PathBuf,
};

/// The name this tool prints in every refusal it makes.
pub const PROGRAM_NAME: &str = "native-write-uses-links";
/// The arrow printed between a link and its target.
const ARROW: &str = "->";
/// The line break the list is split and written with.
const LINE_BREAK: &str = "\n";

/// What one run of the tool answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WriteUsesLinksReport = { allowList: string; dryRun: boolean; entriesRead: number; answered: readonly EntryAnswer[]; summaryLinks: number; groupFolders: number; exitCode: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteUsesLinksReport {
    /// The list the run read,
    /// relative to the crate's root.
    pub allow_list: String,
    /// Whether the run changed nothing.
    pub dry_run: bool,
    /// How many data lines the list holds.
    pub entries_read: usize,
    /// One answer per line that names an owed link,
    /// in list order.
    pub answered: Vec<EntryAnswer>,
    /// How many summary lines the list holds.
    pub summary_links: usize,
    /// How many group folders the tree holds.
    pub group_folders: usize,
    /// The status the command exits with.
    pub exit_code: u8,
}

/// Write the links one reading allows and delete their lines from the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeTheLinks({ crateRoot, text, path, answers })
/// ```
fn write_the_links(
    crate_root: &Path,
    text: &str,
    path: &Path,
    answers: &[EntryAnswer],
) -> Result<(), FolderRuleListError> {
    // The answers whose link the record allows.
    let mut gone: Vec<usize> = Vec::new();
    for answer in answers {
        let (line, entry_path, link_target) = match answer {
            EntryAnswer::Write {
                line,
                entry_path,
                link_target,
                ..
            } => (*line, entry_path, link_target),
            _ => continue,
        };
        gone.push(line);
        // The absolute path of the link this answer owes.
        let entry: PathBuf = crate_root.join(entry_path);
        let standing = standing_at(&entry)?;
        if let Standing::Link { text: standing_text } = &standing
            && standing_text == link_target
        {
            continue;
        }
        if let Some(parent) = entry.parent()
            && let Err(error) = std::fs::create_dir_all(parent)
        {
            return Err(FolderRuleListError::new(error.to_string()));
        }
        if let Err(error) = symlink(link_target, &entry) {
            return Err(FolderRuleListError::new(error.to_string()));
        }
    }
    // The list's lines without the lines of links this run wrote.
    let kept: Vec<&str> = text
        .split(LINE_BREAK)
        .enumerate()
        .filter(|(index, _)| return !gone.contains(&(index + 1)))
        .map(|(_, line)| return line)
        .collect();
    // The temporary file renamed over the list in one step.
    let temporary: PathBuf = PathBuf::from(format!(
        "{}.writing-{}",
        path.display(),
        std::process::id()
    ));
    if let Err(error) = std::fs::write(&temporary, kept.join(LINE_BREAK)) {
        return Err(FolderRuleListError::new(error.to_string()));
    }
    if let Err(error) = std::fs::rename(&temporary, path) {
        return Err(FolderRuleListError::new(error.to_string()));
    }
    return Ok(());
}

/// Write each link the record allows,
/// delete the lines of links written,
/// and answer every entry of the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeUsesLinks({ crateRoot, allowListPath, dryRun })
/// ```
pub fn write_uses_links(
    crate_root: &Path,
    allow_list_path: Option<&Path>,
    dry_run: bool,
) -> Result<WriteUsesLinksReport, FolderRuleListError> {
    // The list this run reads.
    let path: PathBuf = match allow_list_path {
        Some(named) => named.to_path_buf(),
        None => allow_list_of(crate_root),
    };
    // The list's path relative to the crate's root.
    let allow_list: String = relative_path_between(crate_root, &path);
    let text: String = read_the_list_file(&path)?;
    let reading: ListReading = read_the_list(&text, &allow_list)?;
    let summary_links: usize = reading.owed.iter().filter(|owed| return owed.summary).count();
    // The crate's group folders, read only when a summary line asks.
    let groups: Vec<String> = if summary_links == 0 {
        Vec::new()
    } else {
        group_folders_of(crate_root)?
    };
    let loop_of: Vec<(String, usize)> = loops_of(&reading.uses);
    let loop_lines: Vec<(usize, Vec<usize>)> = loop_lines_of(&reading.uses, &loop_of);
    let tree = TreeReading {
        loop_of,
        loop_lines,
        groups: groups.clone(),
    };
    // The entries this run answers.
    let mut answered: Vec<EntryAnswer> = Vec::new();
    for owed in &reading.owed {
        if owed.summary && groups.is_empty() {
            continue;
        }
        let deciding_use = deciding_use_of(&reading.uses, owed);
        answered.push(answer_of(crate_root, owed, &deciding_use, &tree)?);
    }
    if !dry_run {
        write_the_links(crate_root, &text, &path, &answered)?;
    }
    let faulty: bool = answered
        .iter()
        .any(|answer| return matches!(answer, EntryAnswer::Fault { .. }));
    return Ok(WriteUsesLinksReport {
        allow_list,
        dry_run,
        entries_read: reading.entries_read,
        answered,
        summary_links,
        group_folders: groups.len(),
        exit_code: if dry_run || !faulty {
            0
        } else {
            1
        },
    });
}

/// One printed line for one answer of the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// answerLine({ answer, dryRun })
/// ```
pub fn answer_line(
    answer: &EntryAnswer,
    dry_run: bool,
) -> String {
    let head: String = format!("line {}: ", answer.line());
    return match answer {
        EntryAnswer::Refused {
            text,
            decided_by,
            reason,
            ..
        } => format!("{head}REFUSED {text}, decided by line {decided_by}: {reason}"),
        EntryAnswer::Fault {
            text, reason, ..
        } => format!("{head}FAULT {text}, {reason}"),
        EntryAnswer::Write {
            entry_path,
            link_target,
            ..
        } => {
            let verb: &str = if dry_run {
                "would write"
            } else {
                "wrote"
            };
            let deletion: &str = if dry_run {
                "delete the line"
            } else {
                "deleted the line"
            };
            format!("{head}{verb} {entry_path} {ARROW} {link_target}, and {deletion}")
        }
    };
}

/// Every line one run prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// reportLines(report)
/// ```
pub fn report_lines(report: &WriteUsesLinksReport) -> Vec<String> {
    let mode: &str = if report.dry_run {
        "dry run of"
    } else {
        "write run of"
    };
    let mut lines: Vec<String> = vec![format!(
        "{PROGRAM_NAME}: {mode} {}",
        report.allow_list
    )];
    if report.summary_links > 0 && report.group_folders == 0 {
        lines.push(format!("note: {}", no_group_folder_note()));
    }
    for answer in &report.answered {
        lines.push(answer_line(answer, report.dry_run));
    }
    let writes: usize = report
        .answered
        .iter()
        .filter(|answer| return matches!(answer, EntryAnswer::Write { .. }))
        .count();
    let refusals: usize = report
        .answered
        .iter()
        .filter(|answer| return matches!(answer, EntryAnswer::Refused { .. }))
        .count();
    let faults: usize = report
        .answered
        .iter()
        .filter(|answer| return matches!(answer, EntryAnswer::Fault { .. }))
        .count();
    lines.push(format!(
        "totals: entries read: {}, this tool's: {}, writes: {writes}, refusals: {refusals}, faults: {faults}",
        report.entries_read,
        report.answered.len()
    ));
    return lines;
}
