//! What:
//!     Unit controls for the version 3 rerank score writes and reads.
//! Why:
//!     They check that a batch stores each model and instruction once
//!     and that lookups,
//!     query sets and averaged scores read the same rows back.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rerank_store.test.ts
//! ```

/// Import everything the parent rerank store module defines.
/// What:
///     `super::*` brings the score row types and the store extension methods into this test module.
/// Why:
///     The test builds the same records the writer thread passes to `record_rerank_batch`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as rerankStore from './rerank_store.ts';
/// ```
use super::*;
/// Import the file-system helper for the fixture folder.
/// What:
///     `std::fs::create_dir_all` makes Cargo's build folder when it does not exist yet.
/// Why:
///     The temporary fixture folder must sit inside that folder beside the package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync } from 'node:fs';
/// ```
use std::fs;
/// Import the path type for the fixture database file.
/// What:
///     `std::path::PathBuf` owns one file-system path;
///     its sibling `&Path` only borrows a path.
/// Why:
///     The fixture database path is built once and borrowed by each store call and connection check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::PathBuf;
/// Import the disposable folder builder for the fixture.
/// What:
///     `Builder::new().prefix(...).tempdir_in(...)` creates a folder under Cargo's build directory;
///     `TempDir` deletes it when dropped.
/// Why:
///     Each test needs its own empty database folder that goes away afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync, rmSync } from 'node:fs';
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// What:
///     Checks one batch stores each model and instruction once
///     and reads back lookups,
///     query hashes and averaged scores.
/// Why:
///     The compact score table keeps a key row once and the reads must still find every directional score.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a batch stores each score key once and reads its scores back', () => { ... });
/// ```
#[test]
fn a_batch_stores_each_score_key_once_and_reads_its_scores_back() {
    let build_folder: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&build_folder).expect("make the build folder");
    let folder: TempDir = Builder::new()
        .prefix("duplicate-prose-rerank-store-")
        .tempdir_in(&build_folder)
        .expect("make the rerank-store fixture folder");
    let database_path: PathBuf = folder.path().join("scores.sqlite");
    let mut store: VectorStore = VectorStore::open_for_writing(database_path.as_path(), "score")
        .expect("open the fixture database for writing");
    let lite_model: &'static str = crate::rerank_api::RERANK_LITE_MODEL;
    let instructed_model: &'static str = crate::rerank_api::RERANK_INSTRUCTED_MODEL;
    let instruction: &'static str = crate::rerank_api::RERANK_INSTRUCTION_ONCE;
    let query_hash: [u8; 32] = [3u8; 32];
    let document_hash: [u8; 32] = [4u8; 32];
    let equal_hash: [u8; 32] = [5u8; 32];
    let forward_score: f64 = 0.8;
    let backward_score: f64 = 0.6;
    let equal_score: f64 = 1.0;
    // `.to_string()` copies the literal time into an owned `String` because the record owns its time text.
    let requested_at: String = "2026-12-26T00:00:00Z".to_string();
    let forward_answer: RerankAnswerRecord = RerankAnswerRecord {
        model: lite_model,
        instruction: "",
        // `.clone()` copies the owned time text for the first answer.
        requested_at: requested_at.clone(),
        query_sha256: query_hash,
        document_scores: vec![(document_hash, forward_score)],
        tokens: 10,
        us_dollars: 0.01,
    };
    let backward_answer: RerankAnswerRecord = RerankAnswerRecord {
        model: lite_model,
        instruction: "",
        requested_at,
        query_sha256: document_hash,
        document_scores: vec![(query_hash, backward_score)],
        tokens: 10,
        us_dollars: 0.01,
    };
    let free_score: StoredScore = StoredScore {
        model: instructed_model,
        instruction,
        query_sha256: equal_hash,
        document_sha256: equal_hash,
        score: equal_score,
    };
    store
        .record_rerank_batch(&[forward_answer, backward_answer], &[free_score])
        .expect("store the fixture rerank batch");
    let key_count: i64 = store
        .connection
        .query_row("SELECT COUNT(*) FROM rerank_score_keys", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count stored score keys");
    assert_eq!(key_count, 2);
    let score_count: i64 = store
        .connection
        .query_row("SELECT COUNT(*) FROM rerank_scores", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count stored scores");
    assert_eq!(score_count, 3);
    let mut lookup = store
        .prepare_score_lookup()
        .expect("prepare the score lookup")
        .expect("the version 3 lookup exists");
    assert_eq!(
        lookup
            .score(lite_model, "", &query_hash, &document_hash)
            .expect("read the forward score"),
        Some(forward_score)
    );
    assert_eq!(
        lookup
            .score(lite_model, "", &document_hash, &query_hash)
            .expect("read the backward score"),
        Some(backward_score)
    );
    assert_eq!(
        lookup
            .score(instructed_model, instruction, &equal_hash, &equal_hash)
            .expect("read the equal-text score"),
        Some(equal_score)
    );
    let queries: std::collections::HashSet<[u8; 32]> = store
        .queries_of(lite_model, "")
        .expect("read the lite query hashes");
    assert_eq!(queries.len(), 2);
    assert!(queries.contains(&query_hash));
    assert!(queries.contains(&document_hash));
    let mut visited: usize = 0;
    store
        .visit_average_scores(lite_model, "", |first, second, average| {
            assert_eq!(first, query_hash);
            assert_eq!(second, document_hash);
            assert_eq!(average, (forward_score + backward_score) / 2.0);
            visited += 1;
        })
        .expect("visit the averaged lite scores");
    assert_eq!(visited, 1);
    // `drop(lookup)` ends the immutable borrow so the store can write the second batch.
    drop(lookup);
    store
        .record_rerank_batch(
            &[],
            &[StoredScore {
                model: instructed_model,
                instruction,
                query_sha256: equal_hash,
                document_sha256: equal_hash,
                score: equal_score,
            }],
        )
        .expect("store the free score a second time");
    let key_count_after_replace: i64 = store
        .connection
        .query_row("SELECT COUNT(*) FROM rerank_score_keys", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count stored score keys after the second write");
    assert_eq!(key_count_after_replace, 2);
}
