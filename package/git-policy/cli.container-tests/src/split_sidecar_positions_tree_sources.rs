//! What:
//!  The typed conversion from the shared source walk record to the tree facts
//!  source record.
//! Why:
//!  The placement tree,
//!  folder file lists and sidecar subject readers all take the tree source
//!  record,
//!  while the rounds are handed the shared source walk.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // { files: string[]; sources: string[]; texts: ReadonlyMap<string, string> }
//! ```

/// Import the shared input source walk.
use crate::split_placement_inputs::CrateSources as InputSources;
/// Import the tree facts source walk.
use crate::split_rust_source_paths::CrateSources as TreeSources;
/// Import ordered maps for source texts.
use std::collections::BTreeMap;

/// Convert the shared source walk into the tree facts source record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { files: string[]; sources: string[]; texts: ReadonlyMap<string, string> };
/// ```
pub fn tree_sources_of_input(sources: &InputSources) -> TreeSources {
    let files: Vec<String> = sources
        .files
        .iter()
        .map(|path| return path.to_string_lossy().into_owned())
        .collect();
    let source_paths: Vec<String> = sources
        .sources
        .iter()
        .map(|path| return path.to_string_lossy().into_owned())
        .collect();
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    for (path, text) in &sources.texts {
        let _ = texts.insert(
            path.to_string_lossy().into_owned(),
            text.clone(),
        );
    }
    return TreeSources {
        files,
        sources: source_paths,
        texts,
    };
}
