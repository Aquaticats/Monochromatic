//! What:
//!     Times the grouping of scored pairs and the one-pass reading of statement scores at growing sizes.
//! Why:
//!     A report over this repository groups tens of thousands of pairs and reads about 700,000 statement scores,
//!     so both work that grew quadratically or queried the database once per statement would not end in time.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // report-speed.unit.test.ts
//! ```

/// Import the one-pass score loader under test.
/// What:
///     `load_stored_place_scores` reads the three score-step tables into memory in one pass;
///     its sibling `StoredPlaceScores` answers lookups from the loaded maps.
/// Why:
///     The second speed test times this new reading over many statement scores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadStoredPlaceScores } from './placeScores.ts';
/// ```
use crate::place_scores::load_stored_place_scores;
/// Import the grouping under test.
/// What:
///     `build_groups` turns scored pairs into ordered groups.
/// Why:
///     Its time is what this file checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildGroups } from './reportGrouping.ts';
/// ```
use crate::report_grouping::build_groups;
/// Import the records the grouping takes.
/// What:
///     `ReportPlace` is one place and `ScoredPair` is two of them with a score.
/// Why:
///     The test makes its own places and pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReportPlace, ScoredPair } from './reportModel.ts';
/// ```
use crate::report_model::{
    ReportPlace,
    ScoredPair,
};
/// Import the model and instruction that key the statement score rows.
/// What:
///     `RERANK_LITE_MODEL` names step 5's model and `RERANK_INSTRUCTION_SAYS` its instruction;
///     their siblings are the other model and the `once` instruction.
/// Why:
///     The fixture stores rows under the same key the report reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RERANK_INSTRUCTION_SAYS, RERANK_LITE_MODEL } from './rerankApi.ts';
/// ```
use crate::rerank_api::{
    RERANK_INSTRUCTION_SAYS,
    RERANK_LITE_MODEL,
};
/// Import the SQLite store that owns the fixture score rows.
/// What:
///     `VectorStore` opens the fixture database and holds its connection;
///     its sibling `ScoreLookup` reads one directional score.
/// Why:
///     The speed test reads many statement scores from a real version 3 database.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VectorStore } from './vectorStore.ts';
/// ```
use crate::vector_store::VectorStore;
/// Import the repository's own check of growing time.
/// What:
///     `assert_time_grows_linearly` runs the work at a size and at four times that size
///     and fails when the time grows faster than the input.
/// Why:
///     Absolute times differ between computers,
///     while the growth does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertTimeGrowsLinearly } from '@monochromatic-dev/time-growth';
/// ```
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;
/// Import the SQLite parameter macro for building fixture rows.
/// What:
///     `params!` binds query values in order;
///     its sibling `Transaction` groups writes.
/// Why:
///     The fixture inserts many statement score rows in one transaction before timing the read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: preparedStatement.run(...values).
/// ```
use rusqlite::params;
/// Import the function that keeps the compiler from leaving the work out.
/// What:
///     `black_box` returns its argument and hides from the compiler that nobody uses it.
/// Why:
///     Unused groups would otherwise never be built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing to import: JavaScript engines need no such hint here.
/// ```
use std::hint::black_box;
/// Import file helpers for making the fixture folder inside Cargo's target folder.
/// What:
///     `std::fs::create_dir_all` creates folders and `PathBuf` owns a path;
///     their siblings `std::fs::write` writes a file and `&Path` borrows a path.
/// Why:
///     The SQLite fixture file must live inside the package's build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync } from 'node:fs';
/// ```
use std::{
    fs,
    path::PathBuf,
};
/// Import the disposable folder builder for the fixture database.
/// What:
///     `Builder::new().prefix(...).tempdir_in(...)` creates a folder under Cargo's build directory;
///     `TempDir` deletes it when dropped.
/// Why:
///     A speed test must not leave fixture databases behind.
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
///     How many places the smaller run groups.
/// Why:
///     It is large enough to measure and small enough for every test run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_PLACE_COUNT = 400;
/// ```
const FIRST_PLACE_COUNT: usize = 400;

/// What:
///     Makes one long chain of places where only neighbours match.
/// Why:
///     A chain is the hard case:
///     it leaves pairs over for another round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chain(count: number): [ReportPlace[], ScoredPair[]]
/// ```
fn chain(count: usize) -> (Vec<ReportPlace>, Vec<ScoredPair>) {
    let mut places: Vec<ReportPlace> = Vec::with_capacity(count);
    let mut pairs: Vec<ScoredPair> = Vec::with_capacity(count);
    for index in 0..count {
        places.push(ReportPlace {
            path: format!("folder{index}/file.md"),
            start_line: 1,
            text: format!("place {index}"),
            text_sha256: [0u8; 32],
        });
        if index > 0 {
            pairs.push(ScoredPair {
                first: index - 1,
                second: index,
                score: 0.8,
            });
        }
    }
    return (places, pairs);
}

/// What:
///     Checks four times the pairs take about four times as long to group.
/// Why:
///     The test runner discovers and runs this test,
///     and a quadratic grouping fails it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('grouping time grows linearly', () => { ... });
/// ```
#[test]
fn grouping_time_grows_linearly() {
    assert_time_grows_linearly(
        "scored pairs to group for the report",
        FIRST_PLACE_COUNT,
        |count: usize| return chain(count),
        |value: &mut (Vec<ReportPlace>, Vec<ScoredPair>)| {
            black_box(build_groups(value.0.as_slice(), value.1.as_slice()));
        },
    );
}

/// What:
///     How many statement scores one series starts with.
/// Why:
///     It is small enough for a quick fixture and lets the helper double until a timed read is measurable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_STATEMENT_SCORE_COUNT = 200;
/// ```
const FIRST_STATEMENT_SCORE_COUNT: usize = 200;

/// What:
///     One fixture database with an open store holding the requested number of statement scores.
/// Why:
///     The timed read must open no file and create no rows itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StatementScoreFixture = { folder: TempDir; store: VectorStore };
/// ```
struct StatementScoreFixture {
    /// The disposable folder that removes the SQLite file when the input is dropped.
    _folder: TempDir,
    /// The open version 3 store whose statement scores the timed reader visits.
    store: VectorStore,
}

/// What:
///     Builds a version 3 database with the requested number of step 5 score rows.
/// Why:
///     Rebuilding the input inside the input builder keeps fixture writes out of the timed reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function statementScores(count: number): StatementScoreFixture { ... }
/// ```
fn statement_scores(count: usize) -> StatementScoreFixture {
    // `PathBuf::from` joins the package's build folder where temporary fixture folders belong.
    let build_folder: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&build_folder).expect("make the build folder");
    let folder: TempDir = Builder::new()
        .prefix("duplicate-prose-report-read-")
        .tempdir_in(&build_folder)
        .expect("make the report-read fixture folder");
    let database_path: PathBuf = folder.path().join("scores.sqlite");
    // `open_for_writing` creates the version 3 score tables in the new fixture file.
    let mut store: VectorStore = VectorStore::open_for_writing(database_path.as_path(), "report")
        .expect("open the fixture score database");
    store
        .connection
        .execute(
            "INSERT OR IGNORE INTO rerank_score_keys (model, instruction) VALUES (?1, ?2)",
            params![RERANK_LITE_MODEL, RERANK_INSTRUCTION_SAYS],
        )
        .expect("insert the statement score key");
    let score_key_id: i64 = store
        .connection
        .query_row(
            "SELECT id FROM rerank_score_keys WHERE model = ?1 AND instruction = ?2",
            params![RERANK_LITE_MODEL, RERANK_INSTRUCTION_SAYS],
            |row| return row.get::<_, i64>(0),
        )
        .expect("read the statement score key");
    // `transaction` commits all fixture rows in one write so setup stays quick.
    let transaction = store
        .connection
        .transaction()
        .expect("start the fixture score transaction");
    {
        let mut insert = transaction
            .prepare(
                "INSERT OR REPLACE INTO rerank_scores (score_key_id, query_sha256, document_sha256, score) VALUES (?1, ?2, ?3, ?4)",
            )
            .expect("prepare the fixture statement score insert");
        for index in 0..count {
            let mut query_sha256: [u8; 32] = [0u8; 32];
            query_sha256[0..8].copy_from_slice(&(index as u64).to_le_bytes());
            let document_sha256: [u8; 32] = [0u8; 32];
            insert
                .execute(params![score_key_id, query_sha256, document_sha256, 0.5])
                .expect("insert one fixture statement score");
        }
    }
    transaction
        .commit()
        .expect("commit the fixture statement scores");
    return StatementScoreFixture {
        _folder: folder,
        store,
    };
}

/// What:
///     Loads every statement score and hides the loaded table from the optimizer.
/// Why:
///     The whole one-pass reading is timed,
///     including filling the in-memory statement score map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAllScores(value: StatementScoreFixture) {
///   blackBox(loadStoredPlaceScores(value.store));
/// }
/// ```
fn read_all_scores(value: &mut StatementScoreFixture) {
    let loaded = load_stored_place_scores(Some(&value.store)).expect("load fixture scores");
    // `black_box` forces the score map to be built and read before the call returns.
    black_box(loaded.says.len());
    black_box(loaded);
}

/// What:
///     Checks that reading statement scores grows linearly with the score count.
/// Why:
///     The report reads about 700,000 statement scores in one pass,
///     and one query per statement would fail this growth check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('reading statement scores grows linearly', () => {
///   assertTimeGrowsLinearly('statement scores to read', FIRST_STATEMENT_SCORE_COUNT, statementScores, readAllScores);
/// });
/// ```
#[test]
fn reading_statement_scores_grows_linearly() {
    assert_time_grows_linearly(
        "statement scores to read for the report",
        FIRST_STATEMENT_SCORE_COUNT,
        |count: usize| return statement_scores(count),
        |value: &mut StatementScoreFixture| read_all_scores(value),
    );
}
