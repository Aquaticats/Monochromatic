//! What:
//!  The page that keeps the top docs of the indexes a move replaced,
//!  with each record appended under its index path and commit.
//! Why:
//!  An old index's paragraph speaks of a folder that no longer stands,
//!  and no sentence of it may be lost when its index is replaced.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-the-top-docs-of-the-indexes-a-move-replaced.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { planOldTopDocs } from './native-source-folder-move-the-top-docs-of-the-indexes-a-move-replaced.ts';
//! ```

/// Import the narrow page records and file reader.
use crate::source_move_index_files_and_paths::read_text_or_missing;
use crate::source_move_index_types::{
    OLD_TOP_DOCS_PAGE,
    OldTopDocsAnswer,
    OldTopDocsPage,
    SourceMoveIndexError,
};
use crate::source_placement::{
    RetiredIndexTopDoc,
    SplitIndexPlacement,
};
use std::path::Path;

/// The inputs of the replaced top-docs page planner.
pub struct PlanOldTopDocsInput<'a> {
    /// The crate's root.
    pub crate_root: &'a Path,
    /// The old folder's own name.
    pub old_folder: &'a str,
    /// Each index the folder's own index was split into.
    pub split_indexes: &'a [SplitIndexPlacement],
    /// Each index the move retires without carrying a line of it.
    pub retired_index_top_docs: &'a [RetiredIndexTopDoc],
    /// The commit message.
    pub message: &'a str,
}

/// Set one record keyed by its text,
/// keeping the first insertion position when the text appears again.
fn set_record(
    records: &mut Vec<(String, String)>,
    text: &str,
    source: &str,
) {
    for record in records.iter_mut() {
        if record.0 == text {
            record.1 = source.to_string();
            return;
        }
    }
    records.push((text.to_string(), source.to_string()));
}

/// The page that keeps the top docs of the indexes a move replaced.
pub fn plan_old_top_docs(
    input: &PlanOldTopDocsInput<'_>
) -> Result<OldTopDocsAnswer, SourceMoveIndexError> {
    // Each record's paragraph text and source path,
    // deduplicated by text in insertion order.
    let mut every_record: Vec<(String, String)> = Vec::new();
    for split in input.split_indexes {
        set_record(&mut every_record, &split.old_paragraph, &split.source);
    }
    for retired in input.retired_index_top_docs {
        set_record(&mut every_record, &retired.top_doc, &retired.source);
    }
    // The records that carry a nonblank paragraph.
    let mut records: Vec<(String, String)> = Vec::new();
    for (text, source) in every_record {
        if text.trim().is_empty() {
            continue;
        }
        records.push((source, text));
    }
    if records.is_empty() {
        return Ok(OldTopDocsAnswer::NoPage);
    }
    let path: &str = OLD_TOP_DOCS_PAGE;
    let before: Option<String> = read_text_or_missing(&input.crate_root.join(path))?;
    let standing: String = match before {
        Some(found) => found,
        None => {
            return Err(SourceMoveIndexError::Refusal(format!(
                "this move replaces the index of '{}', whose `What:`/`Why:` paragraph no new index carries, and the page that keeps it, '{}', is not there: the move refuses rather than lose a sentence of the old index",
                input.old_folder, path
            )));
        }
    };
    // The first line of the commit message.
    let commit_line: &str = input.message.split('\n').next().unwrap_or("");
    // Each record's appended block.
    let mut appended: Vec<String> = Vec::new();
    for (source, text) in &records {
        appended.push(format!(
            "### `{source}`\n\nThe commit `{commit_line}` moved this folder.\n\n````text\n{text}\n````\n"
        ));
    }
    // The page text without its trailing newlines.
    let trimmed: &str = standing.trim_end_matches('\n');
    let text: String = format!("{trimmed}\n\n{}", appended.join("\n"));
    return Ok(OldTopDocsAnswer::Page(OldTopDocsPage {
        path: path.to_string(),
        text,
        paragraphs: records.len(),
    }));
}
