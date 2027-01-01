//! What:
//!     Unit controls for planning and grouping the step 5 statement questions.
//! Why:
//!     They check that stored statement scores are skipped,
//!     that missing earlier scores produce an upper-limit plan,
//!     and that one statement's places share one request without copying its text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // statement-plan.test.ts
//! ```

/// Import everything the parent module defines.
/// What:
///     `super::*` brings `plan_statement_directions`,
///     `plan_statement_reading` and `build_statement_tasks` into this test module.
/// Why:
///     The tests call the same planner and task builder the score command calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as statementPlan from './statementPlan.ts';
/// ```
use super::*;
/// Import the hash helper for database keys.
/// What:
///     `hash_of_text` computes the text digest every stored score uses;
///     its sibling is the statement index that stores each statement's digest.
/// Why:
///     The fixture stores directional scores under the hashes the planner looks up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hashOfText } from './embeddings.ts';
/// ```
use crate::embeddings::hash_of_text;
/// Import the stored score row type.
/// What:
///     `StoredScore` is one directional score row;
///     its sibling `RerankAnswerRecord` is one paid request's batch of rows.
/// Why:
///     The fixture plants the exact rows the score lookup reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StoredScore } from './rerankStore.ts';
/// ```
use crate::rerank_store::StoredScore;
/// Import the place index record types.
/// What:
///     `PlaceIndex` holds the listed places and `PlacePosition` holds one place;
///     their sibling `CandidatePair` names two place indexes.
/// Why:
///     The planner reads place hashes and token estimates from this index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlaceIndex, PlacePosition } from './scoringIndex.ts';
/// ```
use crate::scoring_index::{
    PlaceIndex,
    PlacePosition,
};
/// Import the statement index types and builder.
/// What:
///     `StatementIndex` shares each statement text once and `build_statement_index` builds it;
///     their sibling `IndexedStatement` holds one statement's fields.
/// Why:
///     The fixture builds the same shared statement index the score command uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildStatementIndex, type StatementIndex } from './statementIndex.ts';
/// ```
use crate::statement_index::{
    StatementIndex,
    build_statement_index,
};
/// Import the open SQLite store.
/// What:
///     `VectorStore::open_for_writing` creates the version 3 score tables;
///     its sibling `open_existing_read_only` opens the lookup.
/// Why:
///     The fixture writes stored score rows before the planner reads them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VectorStore } from './vectorStore.ts';
/// ```
use crate::vector_store::VectorStore;
/// Import the vector width constant.
/// What:
///     `VOYAGE_VECTOR_WIDTH` is the width every stored vector has;
///     its sibling is the model name.
/// Why:
///     The empty vector collection refuses a zero width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VOYAGE_VECTOR_WIDTH } from './voyageApi.ts';
/// ```
use crate::voyage_api::VOYAGE_VECTOR_WIDTH;
/// Import the vector collection for the empty index.
/// What:
///     `Vectors::with_capacity` makes an empty collection of the model width;
///     its sibling is the stored vector byte block.
/// Why:
///     Planning reads no vectors but the place index type carries one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vectors } from '@monochromatic-dev/nearest-vectors-core';
/// ```
use monochromatic_nearest_vectors::Vectors;
/// Import file-system helpers for the fixture folder.
/// What:
///     `std::fs::create_dir_all` makes Cargo's build folder;
///     its sibling `std::fs::write` writes one file.
/// Why:
///     The fixture database lives in a disposable folder under Cargo's build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync } from 'node:fs';
/// ```
use std::fs;
/// Import the disposable folder builder.
/// What:
///     `Builder::new().prefix(...).tempdir_in(...)` makes a folder under Cargo's build folder;
///     `TempDir` deletes it when dropped.
/// Why:
///     A test must not leave a fixture database behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync, rmSync } from 'node:fs';
/// ```
use std::path::PathBuf;
/// Import the disposable folder builder and guard.
/// What:
///     `Builder` creates a temporary folder and `TempDir` is its deleting guard;
///     their sibling `tempdir()` uses the system temporary folder.
/// Why:
///     The fixture database needs a folder that goes away after the test.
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
///     Builds a place index holding the supplied texts in listing order.
/// Why:
///     The planner reads place text hashes and estimated tokens from this shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function indexOf(texts: string[]): PlaceIndex { ... }
/// ```
fn index_of(texts: &[&str]) -> PlaceIndex {
    // `Vec::with_capacity` reserves one path and one place position per text.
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
            estimated_tokens: 20,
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
///     Makes a disposable score database and its folder.
/// Why:
///     The planner reads committed rows through a real version 3 score table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixtureStore(): [TempDir, string, VectorStore] { ... }
/// ```
fn fixture_store() -> (TempDir, PathBuf, VectorStore) {
    let build_folder: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&build_folder).expect("make the build folder");
    let folder: TempDir = Builder::new()
        .prefix("duplicate-prose-statement-plan-")
        .tempdir_in(&build_folder)
        .expect("make the statement-plan fixture folder");
    let database_path: PathBuf = folder.path().join("scores.sqlite");
    let store: VectorStore = VectorStore::open_for_writing(database_path.as_path(), "score")
        .expect("open the fixture score database");
    return (folder, database_path, store);
}

/// What:
///     Builds one directional stored score row.
/// Why:
///     The fixture plants the exact keys the planner reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function row(model, instruction, queryHash, documentHash, score): StoredScore
/// ```
fn row(
    model: &'static str,
    instruction: &'static str,
    query_sha256: [u8; 32],
    document_sha256: [u8; 32],
    score: f64,
) -> StoredScore {
    return StoredScore {
        model,
        instruction,
        query_sha256,
        document_sha256,
        score,
    };
}

/// What:
///     Checks a stored statement score is skipped and only missing directions are planned.
/// Why:
///     A resumed run must not pay twice for a statement already answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a stored statement score is not planned again', () => { ... });
/// ```
#[test]
fn a_stored_statement_score_is_not_planned_again() {
    let first: &str = "First place statement one has enough words here. First place statement two has enough words here.";
    let second: &str = "Second place statement one has enough words here. Second place statement two has enough words here.";
    let index: PlaceIndex = index_of(&[first, second]);
    let statements: StatementIndex = build_statement_index(&index);
    let first_hash: [u8; 32] = hash_of_text(first);
    let second_hash: [u8; 32] = hash_of_text(second);
    let first_statement = &statements.statements[statements.by_place[0][0]];
    let (_folder, database_path, mut store) = fixture_store();
    let rows: Vec<StoredScore> = vec![
        row(
            RERANK_LITE_MODEL,
            RERANK_INSTRUCTION_ONCE,
            first_hash,
            second_hash,
            0.8,
        ),
        row(
            RERANK_LITE_MODEL,
            RERANK_INSTRUCTION_ONCE,
            second_hash,
            first_hash,
            0.7,
        ),
        row(
            RERANK_INSTRUCTED_MODEL,
            RERANK_INSTRUCTION_ONCE,
            first_hash,
            second_hash,
            0.6,
        ),
        row(
            RERANK_INSTRUCTED_MODEL,
            RERANK_INSTRUCTION_ONCE,
            second_hash,
            first_hash,
            0.5,
        ),
        row(
            RERANK_LITE_MODEL,
            RERANK_INSTRUCTION_SAYS,
            first_statement.text_sha256,
            second_hash,
            0.9,
        ),
    ];
    store
        .record_rerank_batch(&[], rows.as_slice())
        .expect("store the fixture rows");
    let read_only: VectorStore =
        VectorStore::open_existing_read_only(database_path.as_path(), "score")
            .expect("open the fixture read-only")
            .expect("the fixture database exists");
    let mut lookup: crate::rerank_store::ScoreLookup<'_> = read_only
        .prepare_score_lookup()
        .expect("prepare the fixture lookup")
        .expect("the version 3 lookup exists");
    let pair: CandidatePair = CandidatePair {
        first: 0,
        second: 1,
    };
    let plan: StatementPlan =
        plan_statement_directions(&index, &statements, &[pair], Some(&mut lookup), false)
            .expect("planning the partial pair works");
    assert!(!plan.upper_limit);
    assert_eq!(plan.pairs_missing_statement, 1);
    let total_directions: usize = statements.by_place[0].len() + statements.by_place[1].len();
    assert_eq!(plan.directions.len(), total_directions - 1);
    assert!(
        plan.directions
            .iter()
            .all(|(statement_id, _)| return *statement_id != statements.by_place[0][0])
    );
}

/// What:
///     Checks missing earlier scores make the statement plan an upper limit with no store.
/// Why:
///     An estimate before the earlier steps runs must count every pair as possibly qualifying.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('missing earlier scores make an upper limit plan', () => { ... });
/// ```
#[test]
fn missing_earlier_scores_make_an_upper_limit_plan() {
    let first: &str = "First place statement one has enough words here. First place statement two has enough words here.";
    let second: &str = "Second place statement one has enough words here. Second place statement two has enough words here.";
    let index: PlaceIndex = index_of(&[first, second]);
    let statements: StatementIndex = build_statement_index(&index);
    let pair: CandidatePair = CandidatePair {
        first: 0,
        second: 1,
    };
    let with_unknown: StatementPlan =
        plan_statement_directions(&index, &statements, &[pair], None, true)
            .expect("planning without a store works");
    assert!(with_unknown.upper_limit);
    assert_eq!(with_unknown.pairs_missing_statement, 1);
    assert_eq!(
        with_unknown.directions.len(),
        statements.by_place[0].len() + statements.by_place[1].len()
    );
    let without_unknown: StatementPlan =
        plan_statement_directions(&index, &statements, &[pair], None, false)
            .expect("planning without a store works");
    assert!(without_unknown.directions.is_empty());
    assert_eq!(without_unknown.pairs_missing_statement, 0);
}

/// What:
///     Checks one statement's several places group into one task that names the shared statement id.
/// Why:
///     One request asks one statement about every place it must still be compared with,
///     and tasks carry no copy of the statement text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('one statement groups its places in one task', () => { ... });
/// ```
#[test]
fn one_statement_groups_its_places_in_one_task() {
    let first: &str = "First place statement has enough words to stay alone here.";
    let second: &str = "Second place statement has enough words to stay alone here.";
    let third: &str = "Third place statement has enough words to stay alone here.";
    let index: PlaceIndex = index_of(&[first, second, third]);
    let statements: StatementIndex = build_statement_index(&index);
    let statement_id: usize = statements.by_place[0][0];
    // `vec![...]` lists the two document places the same statement must still be asked about.
    let directions: Vec<(usize, usize)> = vec![(statement_id, 1), (statement_id, 2)];
    let tasks: Vec<RerankTask> = build_statement_tasks(
        &index,
        &statements,
        directions.as_slice(),
        RERANK_LITE_MODEL,
        RERANK_INSTRUCTION_SAYS,
    );
    assert_eq!(tasks.len(), 1);
    assert!(matches!(tasks[0].query, RerankQuery::Statement(id) if id == statement_id));
    assert_eq!(tasks[0].document_places, vec![1, 2]);
    assert_eq!(tasks[0].model, RERANK_LITE_MODEL);
    assert_eq!(tasks[0].instruction, RERANK_INSTRUCTION_SAYS);
    assert!(tasks[0].query_tokens > statements.statements[statement_id].estimated_tokens);
}

/// What:
///     Returns an absent database path under Cargo's build folder for the reading wrapper test.
/// Why:
///     The wrapper must treat a missing file as an empty score table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function absentDatabasePath(): string { return '/tmp/no-such-database.sqlite'; }
/// ```
fn absent_database_path() -> PathBuf {
    return PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("no-such-statement-plan-database.sqlite");
}

/// What:
///     The unit control that the path-taking reading wrapper still reads no scores from an absent file.
/// Why:
///     `plan_statement_reading` must treat a missing database as every statement score missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a missing database plans every statement score as missing', () => { ... });
/// ```
#[test]
fn a_missing_database_plans_every_statement_score_as_missing() {
    let first: &str = "First place statement has enough words to stay alone here.";
    let second: &str = "Second place statement has enough words to stay alone here.";
    let index: PlaceIndex = index_of(&[first, second]);
    let statements: StatementIndex = build_statement_index(&index);
    let pair: CandidatePair = CandidatePair {
        first: 0,
        second: 1,
    };
    let absent: PathBuf = absent_database_path();
    let plan: StatementPlan = plan_statement_reading(
        absent.as_path(),
        &index,
        &statements,
        &[pair],
        "score",
        true,
    )
    .expect("an absent database is an empty score table");
    assert!(plan.upper_limit);
    assert_eq!(plan.pairs_missing_statement, 1);
}
