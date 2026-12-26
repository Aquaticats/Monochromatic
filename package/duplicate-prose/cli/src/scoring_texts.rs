//! What:
//!     Reads the current texts of requested passages from their files on demand.
//! Why:
//!     Workers hold texts only for the request they are sending,
//!     keeping peak memory near the vectors' own size,
//!     and re-check each text still hashes to the indexed value.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::embeddings::hash_of_text;
use crate::passages::Passage;
use std::path::PathBuf;
use crate::passages::passages_of_markdown;
use crate::scoring_index::PassageIndex;

/// What:
///     Reads the current texts of the requested passages from their files.
/// Why:
///     A worker holds texts only for the request it is sending,
///     keeping peak memory near the vectors' own size,
///     and checks each text still hashes to the indexed value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadPassageTexts(root: string, index: PassageIndex, passageIndices: number[]): string[]
/// ```
pub(crate) fn load_passage_texts(
    root: &Path,
    index: &PassageIndex,
    passage_indices: &[usize],
) -> Result<Vec<String>, String> {
    // `HashMap::new()` groups the requested passage indexes by their path id so each file is read once.
    let mut by_path: HashMap<usize, Vec<usize>> = HashMap::new();
    for (position, passage_index) in passage_indices.iter().enumerate() {
        let _ = position;
        let path_id: usize = index.positions[*passage_index].path_id;
        by_path.entry(path_id).or_default().push(*passage_index);
    }
    // `Vec::new()` builds the result in the caller's requested order.
    let mut texts: Vec<String> = vec![String::new(); passage_indices.len()];
    // `HashMap::new()` maps each requested passage index to its slot in `texts`.
    let mut slots: HashMap<usize, usize> = HashMap::new();
    for (slot, passage_index) in passage_indices.iter().enumerate() {
        slots.insert(*passage_index, slot);
    }
    for (path_id, requested) in by_path {
        let path: &str = index.paths[path_id].as_str();
        let full_path: PathBuf = root.join(path);
        let source: String = fs::read_to_string(&full_path).map_err(|error| {
            return format!(
                "{path}: cannot read tracked Markdown file: {error}; check that the file is readable UTF-8 text, then run duplicate-prose score again"
            );
        })?;
        let passages: Vec<Passage> = passages_of_markdown(source.as_str());
        for passage_index in requested {
            let wanted = &index.positions[passage_index];
            let found: Option<&Passage> = passages.iter().find(|passage| {
                return passage.start_line == wanted.start_line
                    && hash_of_text(passage.text.as_str()) == wanted.text_sha256;
            });
            let Some(passage) = found else {
                return Err(format!(
                    "{path}: passage at line {} changed since the passages were listed; run duplicate-prose embed to store its vector, then run duplicate-prose score again",
                    wanted.start_line
                ));
            };
            let slot: usize = slots[&passage_index];
            texts[slot] = passage.text.clone();
        }
    }
    return Ok(texts);
}
