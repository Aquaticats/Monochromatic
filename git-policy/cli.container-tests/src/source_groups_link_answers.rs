//! What:
//!  The answer one allow-list line gets:
//!  a link the record allows,
//!  the refusal the record decides,
//!  or the fault the tree makes.
//! Why:
//!  A folder's link is written only when no use names the pair,
//!  the folders sit in no one loop,
//!  and the target is neither the folder nor an ancestor of it.
//!  Captured from `native-link-answers.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { answerOf, decidingUseOf } from './native-link-answers.ts';
//! ```

/// Import the list records and search answers.
use crate::source_groups_folder_rule_line::{
    FolderRuleListError,
    OwedLine,
    UseLine,
    UseSearch,
    use_naming_the_folder,
    use_of_the_pair,
};
/// Import loop lookup.
use crate::source_groups_folder_rule_loops::mark_of;
/// Import the tree readings and link plan.
use crate::source_groups_folder_rule_standing::{
    LinkPlan,
    Standing,
    is_ancestor_of,
    is_folder_of_the_tree,
    link_of,
    standing_at,
};
/// Import serialization for fixture comparisons.
use serde::Serialize;
/// Import paths for the crate root.
use std::path::Path;

/// What one line of the list says,
/// in the words the tool acts on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EntryAnswer = { kind: 'write'; ... } | { kind: 'refused'; ... } | { kind: 'fault'; ... };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind")]
pub enum EntryAnswer {
    /// A link the record allows.
    #[serde(rename = "write")]
    Write {
        /// The line of the list this entry stands on.
        line: usize,
        /// The entry's own line,
        /// trimmed.
        text: String,
        /// The entry's path relative to the crate's root.
        #[serde(rename = "entryPath")]
        entry_path: String,
        /// What the link's own text holds.
        #[serde(rename = "linkTarget")]
        link_target: String,
    },
    /// A link the record forbids.
    #[serde(rename = "refused")]
    Refused {
        /// The line of the list this entry stands on.
        line: usize,
        /// The entry's own line,
        /// trimmed.
        text: String,
        /// The line of the list that decides the refusal.
        #[serde(rename = "decidedBy")]
        decided_by: usize,
        /// Why the record forbids the link.
        reason: String,
    },
    /// An entry the tree does not explain.
    #[serde(rename = "fault")]
    Fault {
        /// The line of the list this entry stands on.
        line: usize,
        /// The entry's own line,
        /// trimmed.
        text: String,
        /// What the tree holds where the entry must go.
        reason: String,
    },
}

/// Helpers shared by the printed answer lines.
impl EntryAnswer {
    /// The line of the list this answer stands on.
    pub fn line(&self) -> usize {
        return match self {
            Self::Write {
                line,
                ..
            }
            | Self::Refused {
                line,
                ..
            }
            | Self::Fault {
                line,
                ..
            } => *line,
        };
    }
}

/// What one answer run reads of the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TreeReading = { readonly loopOf: ReadonlyMap<string, number>; readonly loopLines: ReadonlyMap<number, readonly number[]>; readonly groups: ReadonlySet<string> };
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TreeReading {
    /// The loop's mark for each folder that sits in one.
    pub loop_of: Vec<(String, usize)>,
    /// The lines of the uses inside each loop.
    pub loop_lines: Vec<(usize, Vec<usize>)>,
    /// The crate's group folders.
    pub groups: Vec<String>,
}

/// One refusal said in the answer's own words.
fn refused(
    owed: &OwedLine,
    decided_by: usize,
    reason: String,
) -> EntryAnswer {
    return EntryAnswer::Refused {
        line: owed.line,
        text: owed.text.clone(),
        decided_by,
        reason,
    };
}

/// One fault said in the answer's own words.
fn fault(
    owed: &OwedLine,
    reason: String,
) -> EntryAnswer {
    return EntryAnswer::Fault {
        line: owed.line,
        text: owed.text.clone(),
        reason,
    };
}

/// One link the record allows,
/// in the answer's own words.
fn allowed(
    owed: &OwedLine,
    plan: &LinkPlan,
) -> EntryAnswer {
    return EntryAnswer::Write {
        line: owed.line,
        text: owed.text.clone(),
        entry_path: plan.entry_path.clone(),
        link_target: plan.link_target.clone(),
    };
}

/// The use one owed line is decided by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// decidingUseOf({ uses, owed })
/// ```
pub fn deciding_use_of(
    uses: &[UseLine],
    owed: &OwedLine,
) -> UseSearch {
    if owed.summary {
        return use_naming_the_folder(uses, &owed.from);
    }
    return use_of_the_pair(uses, &owed.from, &owed.to);
}

/// The sentence that refuses one entry for the use line that decided it.
fn use_refusal(
    use_line: &UseLine,
    owed: &OwedLine,
) -> String {
    let quoted: String = format!("the list holds uses {} -> {}", use_line.from, use_line.to);
    if owed.summary {
        return format!(
            "{quoted}, so the group {} sits on one side of a loop it tolerates",
            owed.from
        );
    }
    return format!("{quoted}, a use inside a loop it tolerates");
}

/// The one folder of an entry that no folder of this tree holds.
fn missing_folder_of(
    crate_root: &Path,
    owed: &OwedLine,
) -> Result<String, FolderRuleListError> {
    let folders: [&str; 2] = [owed.from.as_str(), owed.to.as_str()];
    for folder in folders {
        let stands: bool = is_folder_of_the_tree(crate_root, folder)?;
        if !stands {
            return Ok(folder.to_string());
        }
    }
    return Ok(String::new());
}

/// The answer one owed link needs:
/// the link it owes,
/// the refusal the list decides,
/// or the fault the tree makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await answerOf({ crateRoot, owed, decidingUse, tree })
/// ```
pub fn answer_of(
    crate_root: &Path,
    owed: &OwedLine,
    deciding_use: &UseSearch,
    tree: &TreeReading,
) -> Result<EntryAnswer, FolderRuleListError> {
    if owed.summary && !tree.groups.contains(&owed.from) {
        return Ok(refused(
            owed,
            owed.line,
            format!(
                "{} is not a group folder of this tree, so its summary link is not this tool's to write",
                owed.from
            ),
        ));
    }
    if let UseSearch::Found {
        use_line,
    } = deciding_use
    {
        return Ok(refused(owed, use_line.line, use_refusal(use_line, owed)));
    }
    // The loop marks of the two folders.
    let from_loop = mark_of(&tree.loop_of, &owed.from);
    let to_loop = mark_of(&tree.loop_of, &owed.to);
    if !owed.summary && from_loop.is_some() && from_loop == to_loop {
        let inside: Vec<usize> = from_loop
            .and_then(|mark| {
                return tree
                    .loop_lines
                    .iter()
                    .find(|(key, _)| return *key == mark)
                    .map(|(_, lines)| return lines.clone());
            })
            .unwrap_or_default();
        let listed: Vec<String> = inside.iter().map(|line| return line.to_string()).collect();
        return Ok(refused(
            owed,
            inside.first().copied().unwrap_or(owed.line),
            format!(
                "{} and {} sit in one loop, and none of the uses lines {} names the pair",
                owed.from,
                owed.to,
                listed.join(", ")
            ),
        ));
    }
    if !owed.summary && owed.to == owed.from {
        return Ok(refused(
            owed,
            owed.line,
            format!(
                "{} is the folder itself, so a link would point at the folder it sits in",
                owed.to
            ),
        ));
    }
    if !owed.summary && is_ancestor_of(&owed.to, &owed.from) {
        return Ok(refused(
            owed,
            owed.line,
            format!(
                "{} is an ancestor of {}, so the link would point up its own tree",
                owed.to, owed.from
            ),
        ));
    }
    let missing: String = missing_folder_of(crate_root, owed)?;
    if !missing.is_empty() {
        return Ok(fault(
            owed,
            format!("{missing} is not a folder of this tree, so no link of it can be read"),
        ));
    }
    let plan: LinkPlan = link_of(crate_root, &owed.from, &owed.to);
    let standing: Standing = standing_at(&crate_root.join(&plan.entry_path))?;
    return match standing {
        Standing::Link {
            text,
        } if text == plan.link_target => Ok(allowed(owed, &plan)),
        Standing::Link {
            text,
        } => Ok(fault(
            owed,
            format!("{} already stands as a link to {text}", plan.entry_path),
        )),
        Standing::Other => Ok(fault(
            owed,
            format!("{} already stands, and it is not a link", plan.entry_path),
        )),
        Standing::Absent => Ok(allowed(owed, &plan)),
    };
}
