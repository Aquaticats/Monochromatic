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
    assert_eq!(SCHEMA_VERSION, 2);
}
