//! What:
//! The unit tests of the Cargo last-use database check and deletion on disposable Cargo homes.
//! Why:
//! Every test builds its own Cargo home in the build directory's scratch folder,
//! makes a healthy,
//! damaged,
//! missing,
//! locked or busy database there,
//! and never reads or writes this machine's own Cargo home.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // global-cache-repair.unit.test.ts
//! describe('repairCargoGlobalCache', () => { it('leaves a healthy database as it was', ...) });
//! ```

/// What:
/// `use rusqlite::Connection;` imports the SQLite connection the tests build their database with.
/// Why:
/// A healthy database and the damage planted in a test database are made through SQLite itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DatabaseSync } from 'node:sqlite';
/// ```
use rusqlite::Connection;
/// What:
/// `use rustix::fs::{FlockOperation, flock};` imports the exclusive lock operation and its call.
/// Why:
/// One control holds Cargo's lock exactly as Cargo does while the check runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node has no bindings for flock(2).
/// ```
use rustix::fs::{
    FlockOperation,
    flock,
};
/// What:
/// `use std::fs;` imports the file-system functions the fixtures write with.
/// Why:
/// Each fixture writes its database,
/// its journal and its lock files in the scratch folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
/// `use std::fs::File;` imports an open file handle.
/// Why:
/// A control holds one Cargo lock file open with `flock` while the check runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a numerical descriptor
/// ```
use std::fs::File;
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types.
/// Why:
/// The fixture helpers take a path to the database or the Cargo home,
/// and one control names an owned journal path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `use super::removal::{journal_path_of, remove_database_with_journal};` imports the journal-name builder and the
/// removal call the fixtures and checks use.
/// Why:
/// A damaged fixture writes the journal beside the database,
/// a check asserts that deletion removed it,
/// and one control calls the removal directly when its journal cannot be removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { journalPathOf, removeDatabaseWithJournal } from './global-cache-repair/removal.ts';
/// ```
use super::removal::{
    journal_path_of,
    remove_database_with_journal,
};
/// What:
/// `use super::*;` imports this module's parent,
/// the database check under test.
/// Why:
/// The controls call the parent's functions and read its constants without repeating their paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as subject from './global-cache-repair.ts';
/// ```
use super::*;

/// What:
/// `use crate::constants::WARNING_LEAD;` imports the lead every warning of this crate begins with.
/// Why:
/// A refusal line must start with that constant,
/// and the crate's guard forbids spelling the words again in this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WARNING_LEAD } from './constants.ts';
/// ```
use crate::constants::WARNING_LEAD;
/// What:
/// `use crate::test_scratch::scratch;` imports one empty scratch folder removed when the test ends.
/// Why:
/// No fixture may use the system temporary directory or the real Cargo home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scratch } from './test-scratch.ts';
/// ```
use crate::test_scratch::scratch;

/// The number of rows a fixture database holds so it spans several 4 KiB pages.
const ROWS_TO_SPAN_SEVERAL_PAGES: i64 = 200;
/// The bytes in one SQLite page header before its cell pointer array.
const BTREE_PAGE_HEADER_BYTES: usize = 8;
/// The offset of SQLite's page size field in the database header.
const PAGE_SIZE_FIELD_OFFSET: usize = 16;
/// The page size field value that means 65,536 bytes.
const PAGE_SIZE_ONE_MEANS: u16 = 1;
/// The page size in bytes when the header field reads 1.
const LARGE_PAGE_SIZE: usize = 65_536;
/// The two bytes written into a cell pointer to point past the page's end.
const POINTER_PAST_END: [u8; 2] = [0xFF, 0xFF];

/// What:
/// `fn write_healthy_database(path: &Path)` makes a SQLite database with a table and enough rows to span pages.
/// Why:
/// A database with one page cannot be damaged in its second page,
/// and the rows make SQLite read several pages in `PRAGMA quick_check`.
fn write_healthy_database(path: &Path) {
    let connection: Connection = Connection::open(path).expect("create a healthy database");
    connection
        .execute_batch("CREATE TABLE tracked (id INTEGER PRIMARY KEY, name TEXT, size INTEGER)")
        .expect("make the tracked table");
    let mut insert = connection
        .prepare("INSERT INTO tracked (name, size) VALUES (?1, ?2)")
        .expect("prepare the insert");
    let mut index: i64 = 0;
    while index < ROWS_TO_SPAN_SEVERAL_PAGES {
        // `format!` builds the row's long text value, and `.repeat(200)` repeats one character.
        let name: String = format!("crate-{index}-{}", "x".repeat(200));
        insert
            .execute((&name, index))
            .expect("insert one row into the fixture database");
        index += 1;
    }
}

/// What:
/// `fn damage_second_page(path: &Path)` writes a cell pointer past the end of the database's second page.
/// Why:
/// SQLite reports the damaged image as malformed when it reads that page,
/// which is the damaged state the shadow must delete.
fn damage_second_page(path: &Path) {
    // `read` loads the whole fixture database so the page size can be read from its header.
    let mut bytes: Vec<u8> = fs::read(path).expect("read the healthy fixture database");
    // `u16::from_be_bytes` reads the big-endian page size field SQLite writes.
    let header_page_size: u16 = u16::from_be_bytes([
        bytes[PAGE_SIZE_FIELD_OFFSET],
        bytes[PAGE_SIZE_FIELD_OFFSET + 1],
    ]);
    let page_size: usize = if header_page_size == PAGE_SIZE_ONE_MEANS {
        LARGE_PAGE_SIZE
    } else {
        usize::from(header_page_size)
    };
    let offset: usize = page_size + BTREE_PAGE_HEADER_BYTES;
    assert!(
        bytes.len() > offset + POINTER_PAST_END.len(),
        "the fixture database holds fewer than two pages and cannot be damaged in its second page"
    );
    bytes[offset] = POINTER_PAST_END[0];
    bytes[offset + 1] = POINTER_PAST_END[1];
    fs::write(path, bytes).expect("write the damaged fixture database");
}

/// What:
/// `fn write_lock_files(cargo_home: &Path)` creates both Cargo lock files in a fixture Cargo home.
/// Why:
/// A healthy fixture keeps its lock files byte for byte,
/// and a damaged fixture leaves them beside the deleted database.
fn write_lock_files(cargo_home: &Path) {
    for name in CARGO_LOCK_FILE_NAMES {
        fs::write(cargo_home.join(name), b"lock-bytes").expect("write a Cargo lock file");
    }
}

/// What:
/// `fn write_journal(database_path: &Path)` writes an empty SQLite rollback journal beside the database.
/// Why:
/// SQLite's read-only check leaves an empty journal in place,
/// so the deletion itself is what removes it with the database and no journal stays behind for Cargo's fresh one.
fn write_journal(database_path: &Path) {
    fs::write(journal_path_of(database_path), b"")
        .expect("write the fixture journal");
}

/// What:
/// `fn assert_one_refusal_line(outcome: &GlobalCacheOutcome, path: &Path)` checks one warning line naming the database.
/// Why:
/// A refusal prints exactly one line in the shadow's warning style,
/// and a control that only checked the outcome would miss a missing or multiplied line.
fn assert_one_refusal_line(
    outcome: &GlobalCacheOutcome,
    path: &Path,
) {
    let line: String = outcome_line(outcome).expect("a refusal outcome prints one line");
    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(line.starts_with(WARNING_LEAD), "{line}");
    assert!(line.contains(&path.display().to_string()), "{line}");
}

#[test]
fn leaves_a_healthy_database_byte_for_byte_as_it_was() {
    let root = scratch();
    let cargo_home: &Path = root.path();
    let database_path = cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    write_healthy_database(&database_path);
    write_lock_files(cargo_home);
    let before: Vec<u8> = fs::read(&database_path).expect("read the database before the check");

    let outcome: GlobalCacheOutcome = repair_cargo_global_cache(cargo_home);

    assert_eq!(
        outcome,
        GlobalCacheOutcome::Healthy {
            database_path: database_path.clone()
        }
    );
    assert_eq!(
        fs::read(&database_path).expect("read the database after the check"),
        before
    );
    assert_eq!(
        fs::read(cargo_home.join(PACKAGE_CACHE_MUTATE_LOCK_FILE_NAME))
            .expect("read the mutate lock"),
        b"lock-bytes"
    );
    assert_eq!(outcome_line(&outcome), None);
}

#[test]
fn deletes_a_damaged_database_and_its_journal() {
    let root = scratch();
    let cargo_home: &Path = root.path();
    let database_path = cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    write_healthy_database(&database_path);
    damage_second_page(&database_path);
    write_journal(&database_path);
    write_lock_files(cargo_home);

    let outcome: GlobalCacheOutcome = repair_cargo_global_cache(cargo_home);

    assert!(
        matches!(&outcome, GlobalCacheOutcome::Removed { .. }),
        "the damaged database was not removed: {outcome:?}"
    );
    if let GlobalCacheOutcome::Removed {
        reason,
        ..
    } = &outcome
    {
        assert!(
            !reason.is_empty(),
            "the deletion line carries no SQLite words"
        );
    }
    assert!(
        !database_path.exists(),
        "the damaged database is still there"
    );
    assert!(
        !journal_path_of(&database_path).exists(),
        "the journal is still there"
    );
    assert!(
        cargo_home
            .join(PACKAGE_CACHE_MUTATE_LOCK_FILE_NAME)
            .exists()
    );
    let line: String = outcome_line(&outcome).expect("a removal prints one line");
    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(line.starts_with("cargo-shadow: "), "{line}");
    assert!(
        line.contains(&database_path.display().to_string()),
        "{line}"
    );
}

#[test]
fn deletes_a_file_that_is_not_a_database() {
    let root = scratch();
    let cargo_home: &Path = root.path();
    let database_path = cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    fs::write(&database_path, b"not a sqlite database ".repeat(100))
        .expect("write a file that is not a database");
    write_journal(&database_path);

    let outcome: GlobalCacheOutcome = repair_cargo_global_cache(cargo_home);

    assert!(
        matches!(&outcome, GlobalCacheOutcome::Removed { .. }),
        "a file SQLite calls not a database was not removed: {outcome:?}"
    );
    assert!(!database_path.exists());
    assert!(!journal_path_of(&database_path).exists());
}

#[test]
fn leaves_a_missing_database_missing_and_creates_no_lock_files() {
    let root = scratch();
    let cargo_home: &Path = root.path();

    let outcome: GlobalCacheOutcome = repair_cargo_global_cache(cargo_home);

    assert_eq!(
        outcome,
        GlobalCacheOutcome::Missing {
            database_path: cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME),
        }
    );
    assert!(!cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME).exists());
    assert!(
        !cargo_home
            .join(PACKAGE_CACHE_MUTATE_LOCK_FILE_NAME)
            .exists()
    );
    assert!(!cargo_home.join(PACKAGE_CACHE_LOCK_FILE_NAME).exists());
    assert_eq!(outcome_line(&outcome), None);
}

#[test]
fn leaves_a_damaged_database_alone_when_either_cargo_lock_is_held() {
    for held_name in CARGO_LOCK_FILE_NAMES {
        let root = scratch();
        let cargo_home: &Path = root.path();
        let database_path = cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
        write_healthy_database(&database_path);
        damage_second_page(&database_path);
        write_journal(&database_path);
        write_lock_files(cargo_home);
        let lock_path = cargo_home.join(held_name);
        let held_file: File = File::open(&lock_path).expect("open the held lock file");
        flock(&held_file, FlockOperation::NonBlockingLockExclusive)
            .expect("hold the lock like a running Cargo");

        let outcome: GlobalCacheOutcome = repair_cargo_global_cache(cargo_home);

        assert_eq!(
            outcome,
            GlobalCacheOutcome::Locked {
                database_path: database_path.clone(),
                lock_path: lock_path.clone(),
            },
            "{held_name}"
        );
        assert!(
            database_path.exists(),
            "{held_name}: the database was deleted"
        );
        assert!(
            journal_path_of(&database_path).exists(),
            "{held_name}: the journal was deleted"
        );
        assert_one_refusal_line(&outcome, &database_path);
        drop(held_file);
    }
}

#[test]
fn leaves_a_busy_database_alone_and_reports_it_busy() {
    let root = scratch();
    let cargo_home: &Path = root.path();
    let database_path = cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    write_healthy_database(&database_path);
    write_lock_files(cargo_home);
    let holder: Connection = Connection::open(&database_path).expect("open the holding connection");
    holder
        .execute_batch("BEGIN EXCLUSIVE")
        .expect("take SQLite's write lock");

    let outcome: GlobalCacheOutcome = repair_cargo_global_cache(cargo_home);

    assert!(
        matches!(&outcome, GlobalCacheOutcome::Busy { .. }),
        "a busy database was not reported busy: {outcome:?}"
    );
    if let GlobalCacheOutcome::Busy {
        reason,
        ..
    } = &outcome
    {
        assert!(reason.contains("SQLITE_BUSY"), "{reason}");
    }
    assert!(database_path.exists(), "the busy database was deleted");
    assert_one_refusal_line(&outcome, &database_path);
    drop(holder);
}

#[test]
fn keeps_the_database_when_the_journal_cannot_be_removed() {
    let root = scratch();
    let database_path: PathBuf = root.path().join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    fs::write(&database_path, b"database bytes").expect("write a database fixture");
    let journal_path: PathBuf = journal_path_of(&database_path);
    fs::create_dir(&journal_path).expect("put a directory at the journal name");

    let result = remove_database_with_journal(&database_path);

    let error = result.expect_err("removing a directory as the journal fails");
    assert!(
        database_path.exists(),
        "the database was deleted although its journal stayed"
    );
    let outcome: GlobalCacheOutcome = GlobalCacheOutcome::Failed {
        database_path: database_path.clone(),
        reason: format!("could not remove the damaged database: {error}"),
    };
    assert_one_refusal_line(&outcome, &database_path);
}

#[test]
fn deletes_a_damaged_database_beside_a_non_empty_journal() {
    let root = scratch();
    let cargo_home: &Path = root.path();
    let database_path = cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    write_healthy_database(&database_path);
    damage_second_page(&database_path);
    fs::write(journal_path_of(&database_path), b"hot journal bytes")
        .expect("write a non-empty journal beside the damaged database");
    write_lock_files(cargo_home);

    let outcome: GlobalCacheOutcome = repair_cargo_global_cache(cargo_home);

    assert!(
        matches!(&outcome, GlobalCacheOutcome::Removed { .. }),
        "the damaged database beside a non-empty journal was not removed: {outcome:?}"
    );
    assert!(!database_path.exists());
    assert!(!journal_path_of(&database_path).exists());
}

#[test]
fn skips_a_repeated_check_until_the_database_changes() {
    let root = scratch();
    let cargo_home: &Path = root.path();
    let database_path = cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    write_healthy_database(&database_path);
    write_lock_files(cargo_home);
    let record: PathBuf = record_path(cargo_home);

    let first: GlobalCacheOutcome = repair_cargo_global_cache_with_record(cargo_home, Some(&record));
    assert!(matches!(&first, GlobalCacheOutcome::Healthy { .. }), "{first:?}");
    assert!(record.exists(), "a healthy check left no record for the next command");
    let second: GlobalCacheOutcome = repair_cargo_global_cache_with_record(cargo_home, Some(&record));
    assert!(matches!(&second, GlobalCacheOutcome::Healthy { .. }), "{second:?}");

    fs::write(&database_path, b"not a sqlite database ".repeat(100))
        .expect("replace the database with a damaged file");
    let third: GlobalCacheOutcome = repair_cargo_global_cache_with_record(cargo_home, Some(&record));
    assert!(
        matches!(&third, GlobalCacheOutcome::Removed { .. }),
        "the changed database skipped the check: {third:?}"
    );
    assert!(!record.exists(), "the record of the removed database is still there");
}

#[test]
fn picks_cargo_home_when_set_and_home_dot_cargo_otherwise() {
    let chosen = cargo_home_from(
        Some(std::ffi::OsStr::new("/scratch/cargo")),
        Some(std::ffi::OsStr::new("/home/someone")),
    );
    assert_eq!(chosen, Some(PathBuf::from("/scratch/cargo")));
    let empty = cargo_home_from(
        Some(std::ffi::OsStr::new("")),
        Some(std::ffi::OsStr::new("/home/someone")),
    );
    assert_eq!(empty, Some(PathBuf::from("/home/someone").join(".cargo")));
    let absent = cargo_home_from(None, Some(std::ffi::OsStr::new("/home/someone")));
    assert_eq!(absent, Some(PathBuf::from("/home/someone").join(".cargo")));
    assert_eq!(cargo_home_from(None, None), None);
}
