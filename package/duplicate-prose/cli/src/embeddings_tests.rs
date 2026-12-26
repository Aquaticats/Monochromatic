//! What:
//!     Unit controls for the embedding helpers that need no server:
//!     hashing,
//!     request ranges and text deduplication inputs.
//! Why:
//!     They check batching under both Voyage limits and the hash key without network or database.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // embeddings.test.ts
//! ```

/// Import everything the parent module defines,
/// including its private helpers.
/// What:
///     `super::*` brings `hash_of_text`,
/// `request_ranges` and `MissingText` into this test module.
/// Why:
///     These tests call the same grouping code the command calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as embeddings from './embeddings.ts';
/// ```
use super::*;

/// What:
///     Builds a missing-text entry with a chosen estimate.
/// Why:
///     Range tests need only the token estimates and distinct hashes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function item(index: number, estimatedTokens: number): MissingText {
///   return { hash: new Uint8Array(32), text: `text${index}`, estimatedTokens };
/// }
/// ```
fn item(
    index: usize,
    estimated_tokens: usize,
) -> MissingText {
    return MissingText {
        hash: hash_of_text(format!("text{index}").as_str()),
        text: format!("text{index}"),
        estimated_tokens,
    };
}

/// What:
///     Checks the same text hashes to the same 32 bytes and different text hashes differently.
/// Why:
///     The stored vector is found by this hash on a later run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('text hashing is stable and distinct', () => { ... });
/// ```
#[test]
fn text_hashing_is_stable_and_distinct() {
    let first: [u8; 32] = hash_of_text("the same passage");
    let second: [u8; 32] = hash_of_text("the same passage");
    let other: [u8; 32] = hash_of_text("another passage");
    assert_eq!(first, second);
    assert_ne!(first, other);
}

/// What:
///     Checks ranges split at the text limit and at the token limit.
/// Why:
///     Sending more than 1000 texts or 120000 estimated tokens would reach Voyage over its limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('ranges split at the text and token limits', () => { ... });
/// ```
#[test]
fn ranges_split_at_the_text_and_token_limits() {
    let texts: Vec<MissingText> = (0..(MAX_TEXTS_PER_REQUEST + 1))
        .map(|index| return item(index, 1))
        .collect();
    let text_ranges: Vec<(usize, usize)> = request_ranges(texts.as_slice());
    assert_eq!(
        text_ranges,
        vec![
            (0, MAX_TEXTS_PER_REQUEST),
            (MAX_TEXTS_PER_REQUEST, MAX_TEXTS_PER_REQUEST + 1)
        ]
    );
    let half: usize = MAX_TOKENS_PER_REQUEST / 2;
    let tokens: Vec<MissingText> = vec![item(0, half), item(1, half), item(2, 1)];
    let token_ranges: Vec<(usize, usize)> = request_ranges(tokens.as_slice());
    assert_eq!(token_ranges, vec![(0, 2), (2, 3)]);
}

/// What:
///     Checks an item whose own estimate exceeds the token limit still forms a range of one.
/// Why:
///     Splitting an empty range is impossible;
///     the server refusal on that one text must be reported instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an over-limit single text forms a range of one', () => { ... });
/// ```
#[test]
fn an_over_limit_single_text_forms_a_range_of_one() {
    let texts: Vec<MissingText> = vec![item(0, MAX_TOKENS_PER_REQUEST + 1), item(1, 1)];
    let ranges: Vec<(usize, usize)> = request_ranges(texts.as_slice());
    assert_eq!(ranges, vec![(0, 1), (1, 2)]);
    let empty: Vec<MissingText> = Vec::new();
    assert!(request_ranges(empty.as_slice()).is_empty());
}
