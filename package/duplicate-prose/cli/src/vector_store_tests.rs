//! What:
//!     Unit controls for the schema version rule and the database path constants.
//! Why:
//!     They check that a newer or impossible schema version is refused without touching a file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // vector_store.test.ts
//! ```

/// Import everything the parent module defines,
/// including its private helpers.
/// What:
///     `super::*` brings the version checker and path constants into this test module.
/// Why:
///     These tests call the same version check the database open functions call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as vectorStore from './vector_store.ts';
/// ```
use super::*;
/// What:
///     `repository_root_above` walks up from a given folder to the checkout root,
///     and `main_checkout_of` leads from a linked worktree to its main checkout.
/// Why:
///     The tests of both start in made-up folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mainCheckoutOf, repositoryRootAbove } from './tracked_files.ts';
/// ```
use crate::tracked_files::{
    main_checkout_of,
    repository_root_above,
};
/// Import the file-system helpers for the repository-root walk test.
/// What:
///     `std::fs::create_dir_all` makes the fixture folders and `std::fs::write` makes the `.git` file.
/// Why:
///     The root walk sees a `.git` directory in a main checkout and a `.git` file in a linked worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// Import the process launcher for the killed-upgrade test.
/// What:
///     `std::process::Command` starts another program;
///     its sibling `Child` is the running process that can be killed and waited for.
/// Why:
///     The upgrade interruption test starts a second copy of this test binary and kills it
///     while it waits inside the database upgrade transaction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::Command;
/// Import the disposable folder builder for the walk fixture.
/// What:
///     `Builder::new().prefix(...).tempdir_in(...)` creates a folder under Cargo's build directory.
/// Why:
///     The test needs a made-up folder tree and deletes it when dropped.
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
///     Checks this build's schema version is accepted and a newer one is refused with both numbers.
/// Why:
///     A newer database must stop the run and stay unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a newer schema version is refused', () => { ... });
/// ```
#[test]
fn a_newer_schema_version_is_refused() {
    let path: PathBuf = PathBuf::from("fixture-index.sqlite");
    ensure_supported_version(path.as_path(), SCHEMA_VERSION, "embed")
        .expect("the current version is supported");
    let newer: i64 = SCHEMA_VERSION + 1;
    let error: String = ensure_supported_version(path.as_path(), newer, "embed")
        .expect_err("a newer version must be refused");
    assert!(error.contains("fixture-index.sqlite"));
    assert!(error.contains(&format!("version {newer}")));
    assert!(error.contains(&format!("({SCHEMA_VERSION})")));
    assert!(error.contains("newer than this duplicate-prose supports"));
    assert!(error.contains("run duplicate-prose embed again"));
}

/// What:
///     Checks a negative schema version is refused as invalid.
/// Why:
///     SQLite's `user_version` is signed,
///     so a negative value must not be treated as a new database.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a negative schema version is refused', () => { ... });
/// ```
#[test]
fn a_negative_schema_version_is_refused() {
    let path: PathBuf = PathBuf::from("fixture-index.sqlite");
    let error: String = ensure_supported_version(path.as_path(), -1, "embed")
        .expect_err("a negative version must be refused");
    assert!(error.contains("is invalid"));
}

/// What:
///     Checks the root walk finds the nearest folder holding a `.git` directory or file.
/// Why:
///     The database belongs at the checkout root even when the command starts in a subfolder,
///     and the repository's Git wrapper refuses a Git question asked below the root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the root walk stops at the nearest .git entry', () => { ... });
/// ```
#[test]
fn the_root_walk_stops_at_the_nearest_git_entry() {
    let build_folder: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    // `create_dir_all` makes Cargo's build folder when a clean checkout has not built yet.
    fs::create_dir_all(&build_folder).expect("make the build folder");
    let folder: TempDir = Builder::new()
        .prefix("duplicate-prose-root-walk-")
        .tempdir_in(&build_folder)
        .expect("make the root-walk fixture folder");
    let repo: PathBuf = folder.path().join("repo");
    let nested: PathBuf = repo.join("nested/deeper");
    fs::create_dir_all(&nested).expect("make the nested fixture folder");
    fs::create_dir_all(repo.join(".git")).expect("make a .git directory like a main checkout");
    let found_directory: PathBuf =
        repository_root_above(nested.as_path()).expect("the .git directory is found");
    assert_eq!(found_directory, repo);
    fs::remove_dir_all(repo.join(".git")).expect("remove the .git directory");
    fs::write(repo.join(".git"), "gitdir: /elsewhere\n")
        .expect("make a .git file like a linked worktree");
    let found_file: PathBuf =
        repository_root_above(nested.as_path()).expect("the .git file is found");
    assert_eq!(found_file, repo);
}

/// What:
///     Checks a linked worktree finds its main checkout,
///     and that a main checkout and a submodule find themselves.
/// Why:
///     All worktrees share the database of the main checkout,
///     so a text paid for in one costs nothing in the others.
///     The files are written the way `git worktree add` and `git submodule add` write them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a linked worktree finds its main checkout', () => { ... });
/// ```
#[test]
fn a_linked_worktree_finds_its_main_checkout() {
    let build_folder: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&build_folder).expect("make the build folder");
    let folder: TempDir = Builder::new()
        .prefix("duplicate-prose-main-checkout-")
        .tempdir_in(&build_folder)
        .expect("make the main-checkout fixture folder");
    // `canonicalize` resolves links in the build folder's own path, as the lookup does.
    let base: PathBuf = fs::canonicalize(folder.path()).expect("resolve the fixture folder");
    let main: PathBuf = base.join("main");
    let worktree: PathBuf = base.join("worktree");
    let submodule: PathBuf = main.join("submodule");
    let worktree_git: PathBuf = main.join(".git/worktrees/worktree");
    let submodule_git: PathBuf = main.join(".git/modules/submodule");
    for made in [&worktree, &submodule, &worktree_git, &submodule_git] {
        fs::create_dir_all(made).expect("make a fixture folder");
    }
    fs::write(worktree_git.join("commondir"), "../..\n").expect("name the shared Git folder");
    fs::write(
        worktree.join(".git"),
        format!("gitdir: {}\n", worktree_git.display()),
    )
    .expect("make the worktree's .git file");
    fs::write(
        submodule.join(".git"),
        "gitdir: ../.git/modules/submodule\n",
    )
    .expect("make the submodule's .git file");
    assert_eq!(main_checkout_of(worktree.as_path()), Ok(main.clone()));
    assert_eq!(main_checkout_of(main.as_path()), Ok(main.clone()));
    assert_eq!(main_checkout_of(submodule.as_path()), Ok(submodule.clone()));
    fs::write(worktree.join(".git"), "something else\n").expect("break the worktree's .git file");
    let error: String =
        main_checkout_of(worktree.as_path()).expect_err("a broken .git file is refused");
    assert!(error.contains("git worktree repair"), "error: {error}");
}

/// What:
///     Checks one stored vector takes fewer than twice its width in database bytes.
/// Why:
///     The measured version 1 WITHOUT ROWID table took about 4.6 bytes per width byte (4693 bytes for a 1024-wide vector),
///     while the ordinary table took about 1.4 (1430 bytes);
///     a regression to rowid-less rows must fail this bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a vector keeps its bytes compact relative to its width', () => { ... });
/// ```
#[test]
fn a_vector_takes_less_than_twice_its_width_in_bytes() {
    let build_folder: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&build_folder).expect("make the build folder");
    let folder: TempDir = Builder::new()
        .prefix("duplicate-prose-vector-bytes-")
        .tempdir_in(&build_folder)
        .expect("make the vector-bytes fixture folder");
    let database_path: PathBuf = folder.path().join("bytes.sqlite");
    let vector_count: usize = 2_000;
    let mut store: VectorStore = VectorStore::open_for_writing(database_path.as_path(), "embed")
        .expect("open the fixture database for writing");
    let mut vectors: Vec<super::StoredVector> = Vec::with_capacity(vector_count);
    for index in 0..vector_count {
        let mut hash: [u8; 32] = [0u8; 32];
        hash[0] = (index & 0xff) as u8;
        hash[1] = ((index >> 8) & 0xff) as u8;
        vectors.push(super::StoredVector {
            text_sha256: hash,
            vector_bytes: vec![(index & 0x7f) as u8; crate::voyage_api::VOYAGE_VECTOR_WIDTH],
        });
    }
    store
        .record_embedding_answer(
            crate::voyage_api::VOYAGE_MODEL,
            "2026-12-26T00:00:00Z",
            vectors.as_slice(),
            1,
            0.0,
        )
        .expect("store the fixture vectors");
    store
        .connection
        .execute_batch("PRAGMA wal_checkpoint(TRUNCATE)")
        .expect("checkpoint the fixture database");
    drop(store);
    let database_bytes: u64 = fs::metadata(&database_path)
        .expect("read the fixture database size")
        .len();
    let bytes_per_vector: u64 = database_bytes / vector_count as u64;
    let bound: u64 = (crate::voyage_api::VOYAGE_VECTOR_WIDTH as u64) * 2;
    assert!(
        bytes_per_vector < bound,
        "a vector takes {bytes_per_vector} bytes, bound {bound} for width {}",
        crate::voyage_api::VOYAGE_VECTOR_WIDTH
    );
}

/// What:
///     Checks the database path constants name the accepted file.
/// Why:
///     Git ignores `.duplicate-prose.local.dir` through the `*.local.*` pattern,
///     and the brief names `index.sqlite`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the database names match the brief', () => { ... });
/// ```
#[test]
fn the_database_names_match_the_brief() {
    assert_eq!(DATABASE_DIRECTORY, ".duplicate-prose.local.dir");
    assert_eq!(DATABASE_FILE_NAME, "index.sqlite");
    assert_eq!(SCHEMA_VERSION, 3);
}

/// What:
///     Creates a version 1 fixture database with one vector and one cost row.
/// Why:
///     The version 1 upgrade test needs real old rows to prove the upgrade keeps every paid row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createVersionOneFixture(path: string): void { ... }
/// ```
fn create_version_one_fixture(path: &Path) {
    let connection: Connection =
        Connection::open(path).expect("create the version 1 fixture database");
    connection
        .execute_batch(
            "CREATE TABLE vectors (
                model TEXT NOT NULL,
                text_sha256 BLOB NOT NULL,
                vector BLOB NOT NULL,
                PRIMARY KEY (model, text_sha256)
            ) WITHOUT ROWID;
            CREATE TABLE requests (
                id INTEGER PRIMARY KEY,
                requested_at TEXT NOT NULL,
                model TEXT NOT NULL,
                text_count INTEGER NOT NULL,
                tokens INTEGER NOT NULL,
                us_dollars REAL NOT NULL
            );
            PRAGMA user_version = 1;",
        )
        .expect("create the version 1 schema");
    let vector: Vec<u8> = vec![7u8; 16];
    connection
        .execute(
            "INSERT INTO vectors (model, text_sha256, vector) VALUES (?1, ?2, ?3)",
            rusqlite::params![crate::voyage_api::VOYAGE_MODEL, vec![1u8; 32], vector],
        )
        .expect("insert the version 1 vector row");
    connection
        .execute(
            "INSERT INTO requests (requested_at, model, text_count, tokens, us_dollars) VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![crate::voyage_api::VOYAGE_MODEL, "2026-12-26T00:00:00Z", 1, 10, 0.25],
        )
        .expect("insert the version 1 cost row");
}

/// What:
///     Creates a version 2 fixture database with one vector,
///     one cost row and two old score rows.
/// Why:
///     The version 2 upgrade test checks that every vector and cost row stays
///     while the old score rows that belong to retired instructions are left out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createVersionTwoFixture(path: string): void { ... }
/// ```
fn create_version_two_fixture(path: &Path) {
    let connection: Connection =
        Connection::open(path).expect("create the version 2 fixture database");
    connection
        .execute_batch(
            "CREATE TABLE vectors (
                id INTEGER PRIMARY KEY,
                model TEXT NOT NULL,
                text_sha256 BLOB NOT NULL,
                vector BLOB NOT NULL,
                UNIQUE (model, text_sha256)
            );
            CREATE TABLE requests (
                id INTEGER PRIMARY KEY,
                requested_at TEXT NOT NULL,
                model TEXT NOT NULL,
                text_count INTEGER NOT NULL,
                tokens INTEGER NOT NULL,
                us_dollars REAL NOT NULL
            );
            CREATE TABLE rerank_scores (
                id INTEGER PRIMARY KEY,
                model TEXT NOT NULL,
                instruction TEXT NOT NULL,
                query_sha256 BLOB NOT NULL,
                document_sha256 BLOB NOT NULL,
                score REAL NOT NULL,
                UNIQUE (model, instruction, query_sha256, document_sha256)
            );
            PRAGMA user_version = 2;",
        )
        .expect("create the version 2 schema");
    let vector: Vec<u8> = vec![7u8; 16];
    connection
        .execute(
            "INSERT INTO vectors (model, text_sha256, vector) VALUES (?1, ?2, ?3)",
            rusqlite::params![crate::voyage_api::VOYAGE_MODEL, vec![1u8; 32], vector],
        )
        .expect("insert the version 2 vector row");
    connection
        .execute(
            "INSERT INTO requests (requested_at, model, text_count, tokens, us_dollars) VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![crate::voyage_api::VOYAGE_MODEL, "2026-12-26T00:00:00Z", 1, 10, 0.25],
        )
        .expect("insert the version 2 cost row");
    connection
        .execute(
            "INSERT INTO rerank_scores (model, instruction, query_sha256, document_sha256, score) VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params!["old-model", "old instruction", vec![2u8; 32], vec![3u8; 32], 0.5],
        )
        .expect("insert the first old score row");
    connection
        .execute(
            "INSERT INTO rerank_scores (model, instruction, query_sha256, document_sha256, score) VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params!["old-model", "old instruction", vec![3u8; 32], vec![2u8; 32], 0.7],
        )
        .expect("insert the second old score row");
}

/// What:
///     Checks schema version 3 stores the key once and has no second index.
/// Why:
///     The whole change saves room by keeping model and instruction in one small key table
///     and making the score table's primary key the only index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('schema version three has compact score tables', () => { ... });
/// ```
#[test]
fn schema_version_three_stores_the_score_key_once_and_has_no_second_index() {
    let build_folder: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&build_folder).expect("make the build folder");
    let folder: TempDir = Builder::new()
        .prefix("duplicate-prose-schema-three-")
        .tempdir_in(&build_folder)
        .expect("make the schema-three fixture folder");
    let path: PathBuf = folder.path().join("schema.sqlite");
    let store: VectorStore = VectorStore::open_for_writing(path.as_path(), "score")
        .expect("open the fixture database for writing");
    let score_sql: String = store
        .connection
        .query_row(
            "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'rerank_scores'",
            [],
            |row| return row.get::<_, String>(0),
        )
        .expect("read the rerank_scores table definition");
    assert!(score_sql.contains("WITHOUT ROWID"), "sql: {score_sql}");
    assert!(
        score_sql.contains("PRIMARY KEY (score_key_id, query_sha256, document_sha256)"),
        "sql: {score_sql}"
    );
    assert!(!score_sql.contains("instruction"), "sql: {score_sql}");
    assert!(!score_sql.contains("model"), "sql: {score_sql}");
    let key_sql: String = store
        .connection
        .query_row(
            "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'rerank_score_keys'",
            [],
            |row| return row.get::<_, String>(0),
        )
        .expect("read the rerank_score_keys table definition");
    assert!(
        key_sql.contains("UNIQUE (model, instruction)"),
        "sql: {key_sql}"
    );
    let second_indexes: i64 = store
        .connection
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'index' AND tbl_name = 'rerank_scores'",
            [],
            |row| return row.get::<_, i64>(0),
        )
        .expect("count extra rerank_scores indexes");
    assert_eq!(second_indexes, 0);
}

/// What:
///     Checks a version 1 file upgrades to version 3 and keeps its vector and cost rows.
/// Why:
///     The upgrade must not lose anything paid for before the score layout changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a version one database upgrades to version three', () => { ... });
/// ```
#[test]
fn a_version_one_database_upgrades_to_version_three_and_keeps_its_rows() {
    let build_folder: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&build_folder).expect("make the build folder");
    let folder: TempDir = Builder::new()
        .prefix("duplicate-prose-upgrade-one-")
        .tempdir_in(&build_folder)
        .expect("make the version-one upgrade fixture folder");
    let path: PathBuf = folder.path().join("version-one.sqlite");
    create_version_one_fixture(path.as_path());
    let store: VectorStore = VectorStore::open_for_writing(path.as_path(), "score")
        .expect("upgrade the version one database");
    assert_eq!(store.schema_version_value, SCHEMA_VERSION);
    let version: i64 = store
        .connection
        .query_row("PRAGMA user_version", [], |row| return row.get::<_, i64>(0))
        .expect("read schema version");
    assert_eq!(version, SCHEMA_VERSION);
    let vector_count: i64 = store
        .connection
        .query_row("SELECT COUNT(*) FROM vectors", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count vectors");
    assert_eq!(vector_count, 1);
    let request_count: i64 = store
        .connection
        .query_row("SELECT COUNT(*) FROM requests", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count requests");
    assert_eq!(request_count, 1);
    let vector_sql: String = store
        .connection
        .query_row(
            "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'vectors'",
            [],
            |row| return row.get::<_, String>(0),
        )
        .expect("read the vectors table definition");
    assert!(!vector_sql.contains("WITHOUT ROWID"), "sql: {vector_sql}");
    assert!(
        vector_sql.contains("id INTEGER PRIMARY KEY"),
        "sql: {vector_sql}"
    );
    let score_count: i64 = store
        .connection
        .query_row("SELECT COUNT(*) FROM rerank_scores", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count upgraded score rows");
    assert_eq!(score_count, 0);
}

/// What:
///     Checks a version 2 file upgrades to version 3 and keeps vectors and requests,
///     while its old score rows are left out.
/// Why:
///     Old scores belong to paragraphs and instructions this version stops asking,
///     and nothing reads them again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a version two database upgrades to version three', () => { ... });
/// ```
#[test]
fn a_version_two_database_upgrades_to_version_three_and_leaves_old_scores_out() {
    let build_folder: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&build_folder).expect("make the build folder");
    let folder: TempDir = Builder::new()
        .prefix("duplicate-prose-upgrade-two-")
        .tempdir_in(&build_folder)
        .expect("make the version-two upgrade fixture folder");
    let path: PathBuf = folder.path().join("version-two.sqlite");
    create_version_two_fixture(path.as_path());
    let store: VectorStore = VectorStore::open_for_writing(path.as_path(), "score")
        .expect("upgrade the version two database");
    assert_eq!(store.schema_version_value, SCHEMA_VERSION);
    let version: i64 = store
        .connection
        .query_row("PRAGMA user_version", [], |row| return row.get::<_, i64>(0))
        .expect("read schema version");
    assert_eq!(version, SCHEMA_VERSION);
    let vector_count: i64 = store
        .connection
        .query_row("SELECT COUNT(*) FROM vectors", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count vectors");
    assert_eq!(vector_count, 1);
    let request_count: i64 = store
        .connection
        .query_row("SELECT COUNT(*) FROM requests", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count requests");
    assert_eq!(request_count, 1);
    let score_count: i64 = store
        .connection
        .query_row("SELECT COUNT(*) FROM rerank_scores", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count upgraded score rows");
    assert_eq!(score_count, 0);
    let key_count: i64 = store
        .connection
        .query_row("SELECT COUNT(*) FROM rerank_score_keys", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count upgraded score keys");
    assert_eq!(key_count, 0);
    let score_sql: String = store
        .connection
        .query_row(
            "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'rerank_scores'",
            [],
            |row| return row.get::<_, String>(0),
        )
        .expect("read the upgraded rerank_scores table definition");
    assert!(score_sql.contains("WITHOUT ROWID"), "sql: {score_sql}");
}

/// What:
///     Checks opening an older database read-only finds no scores and fails nothing.
/// Why:
///     An older tool or a report run must keep working against a file it does not upgrade.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a read-only older database finds no scores and fails nothing', () => { ... });
/// ```
#[test]
fn a_read_only_older_database_finds_no_scores_and_fails_nothing() {
    let build_folder: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&build_folder).expect("make the build folder");
    let folder: TempDir = Builder::new()
        .prefix("duplicate-prose-read-only-older-")
        .tempdir_in(&build_folder)
        .expect("make the read-only fixture folder");
    let version_one_path: PathBuf = folder.path().join("version-one.sqlite");
    let version_two_path: PathBuf = folder.path().join("version-two.sqlite");
    create_version_one_fixture(version_one_path.as_path());
    create_version_two_fixture(version_two_path.as_path());
    for (path, expected_version) in [
        (version_one_path.as_path(), 1_i64),
        (version_two_path.as_path(), 2_i64),
    ] {
        let before: Vec<u8> = fs::read(path).expect("read the fixture bytes before opening");
        let store: Option<VectorStore> = VectorStore::open_existing_read_only(path, "report")
            .expect("open the older database read-only");
        let Some(open) = store else {
            panic!("the fixture database exists");
        };
        assert_eq!(open.schema_version_value, expected_version);
        assert!(
            open.prepare_score_lookup()
                .expect("prepare the read-only score lookup")
                .is_none()
        );
        open.visit_average_scores(
            "old-model",
            "old instruction",
            |_first, _second, _average| {
                panic!("an older read-only database has no version 3 scores to visit");
            },
        )
        .expect("visit older score averages without failing");
        let queries: std::collections::HashSet<[u8; 32]> = open
            .queries_of("old-model", "old instruction")
            .expect("read older query hashes without failing");
        assert!(queries.is_empty());
        drop(open);
        let after: Vec<u8> = fs::read(path).expect("read the fixture bytes after opening");
        assert_eq!(before, after);
    }
}

/// What:
///     Opens the fixture named by the parent test's environment variables.
/// Why:
///     The parent test starts this test function in a child process and kills it
///     while it waits inside the upgrade transaction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('child process opens the upgrade fixture', () => { ... });
/// ```
#[test]
fn child_process_opens_the_upgrade_fixture() {
    let Some(path) = std::env::var_os("DUPLICATE_PROSE_UPGRADE_FIXTURE_PATH") else {
        return;
    };
    let marker_path = std::env::var_os("DUPLICATE_PROSE_UPGRADE_MARKER_PATH")
        .expect("the parent test passes the marker path");
    fs::write(&marker_path, "opening").expect("write the child marker file");
    let result: Result<VectorStore, String> =
        VectorStore::open_for_writing(std::path::Path::new(&path), "score");
    match result {
        Ok(store) => drop(store),
        Err(error) => eprintln!("{error}"),
    }
}

/// What:
///     Checks killing a process inside the upgrade leaves the version 2 database whole.
/// Why:
///     A cut-off upgrade must lose nothing paid for and must still open as version 2 on the next run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a process killed in the upgrade leaves the old database whole', () => { ... });
/// ```
#[test]
fn a_process_killed_in_the_upgrade_leaves_the_version_two_database_whole() {
    let build_folder: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&build_folder).expect("make the build folder");
    let folder: TempDir = Builder::new()
        .prefix("duplicate-prose-killed-upgrade-")
        .tempdir_in(&build_folder)
        .expect("make the killed-upgrade fixture folder");
    let path: PathBuf = folder.path().join("version-two.sqlite");
    let marker_path: PathBuf = folder.path().join("child-started.marker");
    create_version_two_fixture(path.as_path());
    let holder: Connection =
        Connection::open(path.as_path()).expect("open the lock holder connection");
    holder
        .execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA wal_checkpoint(TRUNCATE); BEGIN IMMEDIATE;",
        )
        .expect("hold the write lock in write-ahead logging mode");
    let current_exe: PathBuf = std::env::current_exe().expect("find this test binary");
    let mut child: std::process::Child = Command::new(current_exe)
        .args(["--nocapture", "child_process_opens_the_upgrade_fixture"])
        .env("DUPLICATE_PROSE_UPGRADE_FIXTURE_PATH", &path)
        .env("DUPLICATE_PROSE_UPGRADE_MARKER_PATH", &marker_path)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("start the upgrade child process");
    let deadline = std::time::Instant::now() + Duration::from_secs(30);
    while !marker_path.exists() {
        if let Some(status) = child.try_wait().expect("check whether the child exited") {
            panic!("the upgrade child exited before opening the database: {status}");
        }
        assert!(
            std::time::Instant::now() < deadline,
            "timed out waiting for the upgrade child to open the database"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    std::thread::sleep(Duration::from_millis(500));
    assert!(
        child
            .try_wait()
            .expect("check whether the child exited")
            .is_none(),
        "the upgrade child should be blocked on the held write lock"
    );
    child.kill().expect("kill the upgrade child process");
    let _status = child.wait().expect("wait for the killed upgrade child");
    holder
        .execute_batch("ROLLBACK")
        .expect("release the held write lock");
    drop(holder);
    let database: Connection =
        Connection::open(path.as_path()).expect("open the fixture after the kill");
    let version: i64 = database
        .query_row("PRAGMA user_version", [], |row| return row.get::<_, i64>(0))
        .expect("read the unchanged schema version");
    assert_eq!(version, 2);
    let vector_count: i64 = database
        .query_row("SELECT COUNT(*) FROM vectors", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count the unchanged vectors");
    assert_eq!(vector_count, 1);
    let request_count: i64 = database
        .query_row("SELECT COUNT(*) FROM requests", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count the unchanged requests");
    assert_eq!(request_count, 1);
    let score_count: i64 = database
        .query_row("SELECT COUNT(*) FROM rerank_scores", [], |row| {
            return row.get::<_, i64>(0);
        })
        .expect("count the unchanged old scores");
    assert_eq!(score_count, 2);
    let key_table_count: i64 = database
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'rerank_score_keys'",
            [],
            |row| return row.get::<_, i64>(0),
        )
        .expect("check that the version 3 key table was not created");
    assert_eq!(key_table_count, 0);
}
