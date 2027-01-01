//! What:
//!     The unit controls of reading stored scores one by one and all at once.
//! Why:
//!     `score` reads them all at once and `check` one by one,
//!     and a pair must get the same answer from both.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // place_scores.test.ts
//! ```

/// Import the code under test.
/// What:
///     `super::*` brings `score_source_for` and its limit.
/// Why:
///     The controls ask both kinds of source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scoreSourceFor, PAIRS_WORTH_READING_EVERY_SCORE } from './placeScores.ts';
/// ```
use super::*;
/// Import the record of one stored score.
/// What:
///     `StoredScore` is one row with its model,
///     instruction,
///     two hashes and score.
/// Why:
///     The fixture stores rows the way a run does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StoredScore } from './rerankStore.ts';
/// ```
use crate::rerank_store::StoredScore;
/// Import the temporary folder that removes itself.
/// What:
///     `TempDir` deletes its folder when it goes out of scope,
///     and `Builder` chooses where it stands.
/// Why:
///     The fixture database stands in the build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// What:
///     Checks both ways of reading give the same answer for stored,
///     reversed and unknown questions of every step.
/// Why:
///     A difference would make `check` and `score` disagree about the same pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('scores read at once and one by one are the same', () => { ... });
/// ```
#[test]
fn scores_read_at_once_and_one_by_one_are_the_same() {
    let build_folder = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&build_folder).expect("make the build folder");
    let folder: TempDir = Builder::new()
        .prefix("duplicate-prose-place-scores-")
        .tempdir_in(&build_folder)
        .expect("make the fixture folder");
    let mut store: VectorStore =
        VectorStore::open_for_writing(folder.path().join("scores.sqlite").as_path(), "score")
            .expect("open the fixture database");
    let steps: [(&'static str, &'static str, f64); 3] = [
        (RERANK_LITE_MODEL, RERANK_INSTRUCTION_ONCE, 0.25),
        (RERANK_INSTRUCTED_MODEL, RERANK_INSTRUCTION_ONCE, 0.5),
        (RERANK_LITE_MODEL, RERANK_INSTRUCTION_SAYS, 0.75),
    ];
    let first: [u8; 32] = [1; 32];
    let second: [u8; 32] = [2; 32];
    let unknown: [u8; 32] = [3; 32];
    let mut rows: Vec<StoredScore> = Vec::new();
    for (model, instruction, score) in steps {
        rows.push(StoredScore {
            model,
            instruction,
            query_sha256: first,
            document_sha256: second,
            score,
        });
    }
    store
        .record_rerank_batch(&[], rows.as_slice())
        .expect("store one direction for each step");
    for pairs in [
        PAIRS_WORTH_READING_EVERY_SCORE - 1,
        PAIRS_WORTH_READING_EVERY_SCORE,
    ] {
        let mut source: Box<dyn ScoreSource + '_> = score_source_for(&store, pairs)
            .expect("choose a source")
            .expect("a new database has the score tables");
        for (model, instruction, score) in steps {
            // Each case holds a question and its answer.
            for (query, document, answer) in [
                (first, second, Some(score)),
                (second, first, None),
                (first, unknown, None),
            ] {
                assert_eq!(
                    source
                        .stored_score(model, instruction, &query, &document)
                        .expect("read a score"),
                    answer,
                    "{pairs} pairs, {model}, {query:?}"
                );
            }
        }
    }
}
