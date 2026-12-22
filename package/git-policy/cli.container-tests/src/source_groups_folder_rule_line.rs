//! What:
//!  What one line of the folder rule's allow list means.
//! Why:
//!  Each data line records a tolerated use,
//!  an owed folder link or an owed group summary link,
//!  and any other line of those shapes is refused with its place.
//!  Captured from `native-folder-rule-line.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { FolderRuleListError, readTheList, readTheListFile, useOfThePair, useNamingTheFolder } from './native-folder-rule-line.ts';
//! ```

/// Import serialization for fixture comparisons.
use serde::Serialize;
/// Import formatting for the refusal sentence.
use std::fmt;
/// Import paths for the list file reader.
use std::path::Path;

/// The arrow one line writes between its two folders.
const ARROW: &str = "->";
/// The word that records a tolerated use.
const USE_WORD: &str = "uses";
/// The word that records a link a folder owes.
const MISSING_LINK_WORD: &str = "missing-link";
/// The word that records a summary link a group owes.
const SUMMARY_MISSING_WORD: &str = "summary-missing";
/// The space one line's words are separated by.
const WORD_SPACE: &str = " ";
/// The mark that starts an explanatory comment line.
const COMMENT_MARK: &str = "#";

/// One use the list records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UseLine = { readonly line: number; readonly from: string; readonly to: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UseLine {
    /// The line of the list the use stands on.
    pub line: usize,
    /// The folder whose code makes the use.
    pub from: String,
    /// The folder the use names.
    pub to: String,
}

/// One line that names a link a folder or a group owes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwedLine = { readonly line: number; readonly text: string; readonly from: string; readonly to: string; readonly summary: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OwedLine {
    /// The line of the list the finding stands on.
    pub line: usize,
    /// The line's own text,
    /// trimmed.
    pub text: String,
    /// The folder that owes the link,
    /// or the group.
    pub from: String,
    /// The folder the link points at,
    /// or the entry the summary links.
    pub to: String,
    /// Whether this line is a group's summary link.
    pub summary: bool,
}

/// Every use and owed link one list holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListReading = { readonly uses: readonly UseLine[]; readonly owed: readonly OwedLine[]; readonly entriesRead: number };
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListReading {
    /// The uses the list records.
    pub uses: Vec<UseLine>,
    /// The links a folder or a group owes.
    pub owed: Vec<OwedLine>,
    /// How many data lines the list holds.
    pub entries_read: usize,
}

/// What the search for the use that decides one entry found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UseSearch = { readonly kind: 'found'; readonly use: UseLine } | { readonly kind: 'absent' };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind")]
pub enum UseSearch {
    /// A line the search found.
    #[serde(rename = "found")]
    Found {
        /// The use that line records.
        #[serde(rename = "use")]
        use_line: UseLine,
    },
    /// The list holds no such line.
    #[serde(rename = "absent")]
    Absent,
}

/// What the list or one line could not be read as.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FolderRuleListError extends Error { public constructor(message: string, options?: ErrorOptions) }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderRuleListError {
    /// The refusal sentence.
    message: String,
}

/// Helpers on the allow-list refusal.
impl FolderRuleListError {
    /// Construct a refusal from its sentence.
    pub fn new(message: String) -> Self {
        return Self {
            message,
        };
    }

    /// The JavaScript error class name a reader sees.
    pub fn name(&self) -> &'static str {
        return "FolderRuleListError";
    }

    /// The refusal sentence.
    pub fn message(&self) -> &str {
        return self.message.as_str();
    }
}

/// Render the refusal as its sentence.
impl fmt::Display for FolderRuleListError {
    /// Write the carried message.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(&self.message);
    }
}

/// Mark the refusal as a standard error.
impl std::error::Error for FolderRuleListError {}

/// The list,
/// line number and text a refusal names.
struct LinePlace<'text> {
    /// The list's path as the refusal prints it.
    path: &'text str,
    /// The line of the list.
    line: usize,
    /// The line's trimmed text.
    text: &'text str,
}

/// The sentence refusing one line that is not the shape its word names.
fn unreadable_shape(
    place: &LinePlace<'_>,
    shape: &str,
) -> FolderRuleListError {
    return FolderRuleListError::new(format!(
        "{} line {} holds `{}`, which is not the shape a line of this list takes: {shape}, with the words separated by one space.",
        place.path, place.line, place.text
    ));
}

/// The two folders one `uses` line names.
fn use_pair(
    words: &[&str],
    place: &LinePlace<'_>,
) -> Result<(String, String), FolderRuleListError> {
    let word: Option<&str> = words.first().copied();
    let from: Option<&str> = words.get(1).copied();
    let written_arrow: Option<&str> = words.get(2).copied();
    let to: Option<&str> = words.get(3).copied();
    let invalid = words.len() != 4
        || word != Some(USE_WORD)
        || written_arrow != Some(ARROW)
        || from.is_none()
        || to.is_none()
        || from == Some("")
        || to == Some("");
    if invalid {
        let shape: String = format!("{USE_WORD} <folder> {ARROW} <folder>");
        return Err(unreadable_shape(place, &shape));
    }
    let from_text: &str = from.unwrap_or("");
    let to_text: &str = to.unwrap_or("");
    return Ok((from_text.to_string(), to_text.to_string()));
}

/// The folder and its target one owed-link line names.
fn owed_pair(
    words: &[&str],
    place: &LinePlace<'_>,
    word: &str,
) -> Result<(String, String), FolderRuleListError> {
    let folder_link: bool = word == MISSING_LINK_WORD;
    let shape: String = if folder_link {
        format!("{MISSING_LINK_WORD} <folder> {ARROW} <target>")
    } else {
        format!("{SUMMARY_MISSING_WORD} <group> <entry>")
    };
    let from: Option<&str> = words.get(1).copied();
    let written_arrow: Option<&str> = words.get(2).copied();
    let target: Option<&str> = words.get(3).copied();
    let to: Option<&str> = if folder_link {
        target
    } else {
        written_arrow
    };
    let expected_words: usize = if folder_link {
        4
    } else {
        3
    };
    let invalid = words.len() != expected_words
        || words.first().copied() != Some(word)
        || (folder_link && written_arrow != Some(ARROW))
        || from.is_none()
        || to.is_none()
        || from == Some("")
        || to == Some("");
    if invalid {
        return Err(unreadable_shape(place, &shape));
    }
    let from_text: &str = from.unwrap_or("");
    let to_text: &str = to.unwrap_or("");
    return Ok((from_text.to_string(), to_text.to_string()));
}

/// The uses and owed links one allow list holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readTheList({ text, path })
/// ```
pub fn read_the_list(
    text: &str,
    path: &str,
) -> Result<ListReading, FolderRuleListError> {
    // Every data line's number and trimmed text.
    let mut data: Vec<(usize, String)> = Vec::new();
    for (index, raw) in text.split('\n').enumerate() {
        let trimmed: &str = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with(COMMENT_MARK) {
            continue;
        }
        data.push((index + 1, trimmed.to_string()));
    }
    let entries_read: usize = data.len();
    // The uses and owed links found so far.
    let mut uses: Vec<UseLine> = Vec::new();
    let mut owed: Vec<OwedLine> = Vec::new();
    for (line, line_text) in &data {
        // The line's words in order.
        let words: Vec<&str> = line_text.split(WORD_SPACE).collect();
        let word: &str = words.first().copied().unwrap_or("");
        let place = LinePlace {
            path,
            line: *line,
            text: line_text.as_str(),
        };
        if word == USE_WORD {
            let (from, to) = use_pair(&words, &place)?;
            uses.push(UseLine {
                line: *line,
                from,
                to,
            });
            continue;
        }
        if word != MISSING_LINK_WORD && word != SUMMARY_MISSING_WORD {
            continue;
        }
        let (from, to) = owed_pair(&words, &place, word)?;
        owed.push(OwedLine {
            line: *line,
            text: line_text.clone(),
            from,
            to,
            summary: word == SUMMARY_MISSING_WORD,
        });
    }
    return Ok(ListReading {
        uses,
        owed,
        entries_read,
    });
}

/// Read the list's own text from one path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = await readTheListFile('layout-allow-list/folder-rule.txt');
/// ```
pub fn read_the_list_file(path: &Path) -> Result<String, FolderRuleListError> {
    return match std::fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(error) => Err(FolderRuleListError::new(format!(
            "the allow list {} cannot be read: {error}",
            path.display()
        ))),
    };
}

/// The first use line naming one pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// useOfThePair({ uses, from, to })
/// ```
pub fn use_of_the_pair(
    uses: &[UseLine],
    from: &str,
    to: &str,
) -> UseSearch {
    for use_line in uses {
        if use_line.from == from && use_line.to == to {
            return UseSearch::Found {
                use_line: use_line.clone(),
            };
        }
    }
    return UseSearch::Absent;
}

/// The first use line naming one folder on either side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// useNamingTheFolder({ uses, folder })
/// ```
pub fn use_naming_the_folder(
    uses: &[UseLine],
    folder: &str,
) -> UseSearch {
    for use_line in uses {
        if use_line.from == folder || use_line.to == folder {
            return UseSearch::Found {
                use_line: use_line.clone(),
            };
        }
    }
    return UseSearch::Absent;
}
