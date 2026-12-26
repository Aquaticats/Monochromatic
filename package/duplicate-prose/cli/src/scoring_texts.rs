//! What:
//!     Reads the current texts of requested passages from their files on demand.
//! Why:
//!     Workers hold texts only for the request they are sending,
//!     keeping peak memory near the vectors' own size,
//!     and re-check each text still hashes to the indexed value.

/// Import the map that groups requested passage indexes by file.
/// What:
///     `HashMap` keeps unique keys with no order;
///     its siblings `BTreeMap` keeps sorted order and `Vec` keeps duplicates.
/// Why:
///     Grouping by path id reads each requested file only once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map<number, number[]>.
/// ```
use std::collections::HashMap;
/// Import the UTF-8 file reader.
/// What:
///     `std::fs::read_to_string` reads one whole UTF-8 file;
///     its sibling `read` returns bytes.
/// Why:
///     Each requested Markdown file is re-read to get its current passage texts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;
/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows the checkout root and `PathBuf` owns a joined path;
///     their siblings are `&str` and `String`.
/// Why:
///     The reader joins each relative path under the borrowed root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the passage text hash.
/// What:
///     `hash_of_text` computes the 32-byte SHA-256 of a text;
///     its sibling `hash_and_estimate` is test-only.
/// Why:
///     A re-read passage must still hash to the indexed value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hashOfText } from './embeddings.ts';
/// ```
use crate::embeddings::hash_of_text;
/// Import the passage record and extractor.
/// What:
///     `Passage` holds one passage's line and text,
///     and `passages_of_markdown` extracts all passages of a file;
///     its sibling `parsed passages` is the returned list.
/// Why:
///     The reader finds the indexed passage by line and hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { passagesOfMarkdown, type Passage } from './passages.ts';
/// ```
use crate::passages::{
    Passage,
    passages_of_markdown,
};
/// Import the passage index.
/// What:
///     `PassageIndex` holds the checkout root facts,
///     positions and paths;
///     its sibling `PassagePosition` holds one position's line and hash.
/// Why:
///     The reader looks up requested passages in this index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PassageIndex } from './scoring_index.ts';
/// ```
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
