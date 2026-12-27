//! What:
//!     Unit controls for the shared statement index of every listed place.
//! Why:
//!     They check equal statement texts share one entry,
//!     each place keeps its own statement order,
//!     and the shorter-place word count comes from the place text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // statement-index.test.ts
//! ```

/// Import everything the parent module defines.
/// What:
///     `super::*` brings `build_statement_index`,
///     `StatementIndex` and the hash helper into this test module.
/// Why:
///     The tests call the same index builder the score command calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as statementIndex from './statementIndex.ts';
/// ```
use super::*;
/// Import the place index record types.
/// What:
///     `PlaceIndex` holds the listed places and `PlacePosition` holds one place's fields;
///     their siblings are the candidate pair and listed places records.
/// Why:
///     The index builder reads only place texts and keeps positions in that order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlaceIndex, PlacePosition } from './scoringIndex.ts';
/// ```
use crate::scoring_index::{
    PlaceIndex,
    PlacePosition,
};
/// Import the vector width the empty collection needs.
/// What:
///     `VOYAGE_VECTOR_WIDTH` is the width every stored vector has;
///     its sibling is the model name.
/// Why:
///     The vector collection refuses a zero width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VOYAGE_VECTOR_WIDTH } from './voyageApi.ts';
/// ```
use crate::voyage_api::VOYAGE_VECTOR_WIDTH;
/// Import the empty vector collection for the test index.
/// What:
///     `Vectors::with_capacity` makes an empty collection of the model width;
///     its sibling in the crate is the vector byte block stored in SQLite.
/// Why:
///     Building statements never searches vectors but the place index type carries one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vectors } from '@monochromatic-dev/nearest-vectors-core';
/// ```
use monochromatic_nearest_vectors::Vectors;

/// What:
///     Builds a place index holding the given texts in that listing order.
/// Why:
///     The statement index builder reads only texts and position order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function indexOf(texts: string[]): PlaceIndex { ... }
/// ```
fn index_of(texts: &[&str]) -> PlaceIndex {
    // `Vec::with_capacity` reserves one path and one position per supplied text.
    let mut paths: Vec<String> = Vec::with_capacity(texts.len());
    let mut positions: Vec<PlacePosition> = Vec::with_capacity(texts.len());
    for (index, text) in texts.iter().enumerate() {
        paths.push(format!("file{index}.md"));
        positions.push(PlacePosition {
            path_id: index,
            start_line: 1,
            titles: String::new(),
            paragraph_first_lines: vec![1],
            text: text.to_string(),
            text_sha256: hash_of_text(text),
            estimated_tokens: 10,
        });
    }
    return PlaceIndex {
        never_compared_pairs: Vec::new(),
        paths,
        positions,
        vectors: Vectors::with_capacity(VOYAGE_VECTOR_WIDTH, 0)
            .expect("the model width is nonzero"),
        vector_to_place: Vec::new(),
    };
}

/// What:
///     Checks that a statement standing in two places is stored once and keeps both places' order.
/// Why:
///     Step 5 must not copy or ask the same statement text once per place or pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('equal statements share one entry and each place keeps its order', () => { ... });
/// ```
#[test]
fn equal_statements_share_one_entry_and_each_place_keeps_its_order() {
    let shared: &str = "The first shared statement holds more than six words in total here.";
    let first_only: &str =
        "The first place adds its own different statement with enough words here.";
    let second_only: &str = "The second place adds another statement with enough words of its own.";
    let first_text: String = format!("{shared}\n{first_only}");
    let second_text: String = format!("{second_only}\n{shared}");
    let index: PlaceIndex = index_of(&[first_text.as_str(), second_text.as_str()]);
    let statements: StatementIndex = build_statement_index(&index);
    assert_eq!(statements.by_place[0].len(), 2);
    assert_eq!(statements.by_place[1].len(), 2);
    let first_shared: usize = statements.by_place[0][0];
    let second_shared: usize = statements.by_place[1][1];
    assert_eq!(first_shared, second_shared);
    assert_ne!(statements.by_place[0][1], statements.by_place[1][1]);
    assert_eq!(statements.statements.len(), 3);
    assert_eq!(statements.statements[first_shared].text, shared.to_string());
    assert_eq!(
        statements.statements[first_shared].text_sha256,
        hash_of_text(shared)
    );
    assert_eq!(
        statements.statements[first_shared].estimated_tokens,
        estimated_tokens_for_text(shared)
    );
    assert_eq!(
        statements.place_word_counts[0],
        first_text.split_whitespace().count()
    );
    assert_eq!(
        statements.place_word_counts[1],
        second_text.split_whitespace().count()
    );
}
