//! What:
//!  The lifted and folded crate lists read from the lifts file.
//! Why:
//!  The checker needs the folded set and the lift order,
//!  and a lifts file that lacks either list is refused with the TypeScript sentence.
//!  Captured from `the-group-of-each-target-folder-reading-the-record.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { librariesOf } from './the-group-of-each-target-folder-reading-the-record.ts';
//! ```

/// Import document-ordered JSON for member lookup.
use crate::crate_loop_json_order::OrderedJson;
/// Import the lifts file's path constant.
use crate::source_groups_group_record::THE_LIFTED_LIBRARIES;
/// Import the shared group refusal.
use crate::source_placement_reading_the_group_record::GroupRecordError;

/// The folded crate set and the lifted crate order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type { folded: Set<string>; lifted: readonly string[] }
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LibrariesLists {
    /// The crate names folded into the program,
    /// each once in its first-seen order.
    pub folded: Vec<String>,
    /// The crate names lifted later in lift order.
    pub lifted: Vec<String>,
}

/// The string entries of one JSON array member,
/// ignoring non-string entries and non-arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textsOf(value: unknown): readonly string[] {
///   if (!Array.isArray(value)) return [];
///   return value.filter((one): one is string => typeof one === 'string');
/// }
/// ```
fn texts_of(value: Option<&OrderedJson>) -> Vec<String> {
    // The strings found so far.
    let mut texts: Vec<String> = Vec::new();
    let items = match value {
        Some(OrderedJson::Array(found)) => found,
        _ => return texts,
    };
    for item in items {
        if let Some(text) = item.as_str() {
            texts.push(text.to_string());
        }
    }
    return texts;
}

/// Read the folded and lifted lists from one parsed lifts file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folded = textsOf(parsed['folded into the program']);
/// const lifted = textsOf(parsed['lifted, in the order of the lifts']);
/// if (folded.length === 0 || lifted.length === 0) throw new TheGroupOfEachTargetFolderError([...]);
/// return { folded: new Set(folded), lifted };
/// ```
pub fn libraries_of(parsed: &OrderedJson) -> Result<LibrariesLists, GroupRecordError> {
    let folded_texts: Vec<String> = texts_of(parsed.member("folded into the program"));
    let lifted: Vec<String> = texts_of(parsed.member("lifted, in the order of the lifts"));
    if folded_texts.is_empty() || lifted.is_empty() {
        return Err(GroupRecordError::new(vec![format!(
            "{THE_LIFTED_LIBRARIES} holds no list of folded or of lifted crate names"
        )]));
    }
    // The folded set keeps insertion order and each name once.
    let mut folded: Vec<String> = Vec::new();
    for crate_name in folded_texts {
        if !folded.contains(&crate_name) {
            folded.push(crate_name);
        }
    }
    return Ok(LibrariesLists {
        folded,
        lifted,
    });
}
