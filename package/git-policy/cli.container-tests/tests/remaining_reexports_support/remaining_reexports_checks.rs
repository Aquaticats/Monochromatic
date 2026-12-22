//! What:
//!  Fixture index digest and shape checks for the remaining re-export corpus.
//! Why:
//!  The captured case bytes stay fixed and hash no living Markdown.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(sha256(readFile(path))).toBe(index.sha256);
//! ```

/// Import the fixture index verification helper.
use crate::support::fixture::verify_fixture_index;

#[test]
fn remaining_reexports_fixture_index_digests_match_the_committed_cases() {
    verify_fixture_index();
}
