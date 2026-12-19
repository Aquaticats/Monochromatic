//! What:
//! The unit tests of journals,
//! Cargo locks,
//! regular-file opens,
//! read-only Cargo homes and SQLite error classification.
//! Why:
//! Those cases guard the safety rules of the check:
//! leave a locked,
//! recovering or journaled database untouched,
//! take only `.package-cache`,
//! never open a non-regular file,
//! leave a damaged database in place when no lock was held,
//! continue like Cargo on a read-only home,
//! and delete only on SQLite damage.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // global-cache-repair/journal-and-lock.unit.test.ts
//! describe('journal and lock guards', () => { ... });
//! ```

/// What:
/// `use super::super::database_check::{DatabaseAssessment, assess_database, classify_sqlite_error};` imports the
/// read-only check and SQLite error classifier.
/// Why:
/// A control calls the read-only check directly with a hot journal,
/// and another checks every primary code class without a damaged SQLite file for each code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assessDatabase, classifySqliteError, DatabaseAssessment } from './database-check.ts';
/// ```
use super::super::database_check::{
    DatabaseAssessment,
    assess_database,
    classify_sqlite_error,
};
/// What:
/// `use super::super::removal::{journal_path_of, remove_database_with_journal};` imports the journal name and removal.
/// Why:
/// Controls call the removal directly with matching and mismatching identities.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { journalPathOf, removeDatabaseWithJournal } from './removal.ts';
/// ```
use super::super::removal::{
    journal_path_of,
    remove_database_with_journal,
};
/// What:
/// `use super::super::verified_record::record_path;` imports the record name beside Cargo's database.
/// Why:
/// The record controls write and check the record path beside each fixture Cargo home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recordPath } from './global-cache-repair/verified-record.ts';
/// ```
use super::super::verified_record::record_path;
/// What:
/// `use super::*;` imports the parent test helpers and the check under test.
/// Why:
/// Every control reuses the healthy-database and damage fixtures beside this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './global-cache-repair.unit.test.ts';
/// ```
use super::*;
/// What:
/// `use crate::lean_test_support::{make_pipe, within};` imports the FIFO maker and bounded-call helper.
/// Why:
/// A pipe at the database,
/// journal or record name must not hold the check,
/// and `within` turns a hang into a test failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { makePipe, within } from './lean-test-support.ts';
/// ```
use crate::lean_test_support::{
    make_pipe,
    within,
};
/// What:
/// `use rusqlite::Connection;` imports the SQLite connection used to leave a valid hot journal.
/// Why:
/// Opening a transaction with a small cache makes SQLite write a real rollback journal beside the database.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DatabaseSync } from 'node:sqlite';
/// ```
use rusqlite::Connection;
/// What:
/// `use rusqlite::Error as SqliteError;` imports SQLite's error type.
/// Why:
/// The classification control constructs SQLite failures with the primary codes Cargo can meet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's sqlite errors are Error objects with errcode fields.
/// ```
use rusqlite::Error as SqliteError;
/// What:
/// `use rustix::fs::{FlockOperation, flock};` imports the lock operations and call.
/// Why:
/// A control holds Cargo's lock in shared and exclusive modes while the check runs.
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
/// `use std::fs::File;` imports an open file handle.
/// Why:
/// The held lock stays open through the check and is dropped at the end of the control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a numerical descriptor
/// ```
use std::fs::File;
/// What:
/// `use std::os::unix::fs::{MetadataExt, PermissionsExt};` imports the Unix file identity and mode helpers.
/// Why:
/// The removal identity controls pass the file's device and inode,
/// and one control makes the Cargo home directory read-only and restores its mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, statSync } from 'node:fs';
/// ```
use std::os::unix::fs::{
    MetadataExt,
    PermissionsExt,
};

/// What:
/// `struct RestoreMode` holds a directory path and the mode it had before a control made it read-only.
/// Why:
/// The mode must be restored when the control ends,
/// including when an assertion panics,
/// so the temporary folder can be removed.
struct RestoreMode {
    /// The directory whose mode is restored.
    path: PathBuf,
    /// The mode bits to put back.
    mode: u32,
}

/// What:
/// `impl Drop for RestoreMode` restores the saved mode.
/// Why:
/// A panic must not leave a read-only directory behind for the test harness to clean up.
impl Drop for RestoreMode {
    /// What:
    /// `fn drop(&mut self)` sets the saved permissions on the directory.
    /// Why:
    /// A failed cleanup after a control would hide the real finding.
    fn drop(&mut self) {
        let _ = fs::set_permissions(&self.path, fs::Permissions::from_mode(self.mode));
    }
}

/// What:
/// `fn make_read_only(path: &Path) -> RestoreMode` removes write permission from a directory and returns its guard.
/// Why:
/// A read-only Cargo home makes lock-file creation fail with `PermissionDenied`,
/// which the check must treat as Cargo does.
fn make_read_only(path: &Path) -> RestoreMode {
    let metadata = fs::metadata(path).expect("read the fixture directory's metadata");
    let mode: u32 = metadata.permissions().mode() & 0o7777;
    fs::set_permissions(path, fs::Permissions::from_mode(0o555))
        .expect("make the fixture directory read-only");
    return RestoreMode {
        path: path.to_path_buf(),
        mode,
    };
}

/// What:
/// `fn hold_lock(path: &Path, shared: bool) -> File` opens a lock file and takes its lock without waiting.
/// Why:
/// Each lock control keeps the returned file alive until it has checked the outcome.
fn hold_lock(
    path: &Path,
    shared: bool,
) -> File {
    let file: File = File::open(path).expect("open the lock file to hold it");
    let operation: FlockOperation = if shared {
        FlockOperation::NonBlockingLockShared
    } else {
        FlockOperation::NonBlockingLockExclusive
    };
    flock(&file, operation).expect("hold the lock");
    return file;
}

/// What:
/// `fn hot_journal_pair(root: &Path) -> (Vec<u8>, Vec<u8>)` returns a database and its valid hot journal from an
/// interrupted transaction.
/// Why:
/// Copying both files out of an open transaction gives a hot-journal pair with no SQLite lock held,
/// so a read-only open can be tested directly.
fn hot_journal_pair(root: &Path) -> (Vec<u8>, Vec<u8>) {
    let source_directory: PathBuf = root.join("source");
    fs::create_dir_all(&source_directory).expect("make the source directory");
    let source_database: PathBuf = source_directory.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    write_healthy_database(&source_database);
    let connection: Connection =
        Connection::open(&source_database).expect("open the fixture database");
    connection
        .execute_batch("PRAGMA journal_mode=DELETE; PRAGMA cache_size=1; BEGIN IMMEDIATE;")
        .expect("begin a transaction with a small cache");
    let mut update = connection
        .prepare("UPDATE tracked SET name = ?1 WHERE id = ?2")
        .expect("prepare the update");
    let mut index: i64 = 1;
    while index <= ROWS_TO_SPAN_SEVERAL_PAGES {
        let value: String = format!("changed-{index}-{}", "y".repeat(1000));
        update
            .execute((&value, index))
            .expect("update a row to spill the journal");
        index += 1;
    }
    drop(update);
    let source_journal: PathBuf = journal_path_of(&source_database);
    let hot_journal: Vec<u8> = fs::read(&source_journal).expect("read the hot journal");
    assert!(!hot_journal.is_empty(), "the hot journal fixture is empty");
    let hot_database: Vec<u8> =
        fs::read(&source_database).expect("read the database with its hot journal");
    drop(connection);
    return (hot_database, hot_journal);
}

#[test]
fn leaves_a_damaged_database_alone_silently_when_cargos_package_cache_lock_is_held() {
    for shared in [false, true] {
        let root = scratch();
        let cargo_home: &Path = root.path();
        let database_path = cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
        write_healthy_database(&database_path);
        damage_second_page(&database_path);
        write_empty_journal(&database_path);
        write_lock_files(cargo_home);
        let lock_path = cargo_home.join(PACKAGE_CACHE_LOCK_FILE_NAME);
        let held: File = hold_lock(&lock_path, shared);

        let outcome: GlobalCacheOutcome = repair(cargo_home);

        assert_eq!(
            outcome,
            GlobalCacheOutcome::Locked {
                database_path: database_path.clone(),
            },
            "shared={shared}"
        );
        assert!(
            database_path.exists(),
            "shared={shared}: the database was deleted"
        );
        assert!(
            journal_path_of(&database_path).exists(),
            "shared={shared}: the journal was deleted"
        );
        assert_eq!(
            outcome_line(&outcome),
            None,
            "shared={shared}: a held Cargo lock printed a line"
        );
        drop(held);
    }
}

#[test]
fn ignores_a_held_mutate_lock_and_deletes_the_damaged_database() {
    for shared in [false, true] {
        let root = scratch();
        let cargo_home: &Path = root.path();
        let database_path = cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
        write_healthy_database(&database_path);
        damage_second_page(&database_path);
        write_empty_journal(&database_path);
        let mutate_path = cargo_home.join(PACKAGE_CACHE_MUTATE_LOCK_FILE_NAME);
        fs::write(&mutate_path, b"").expect("write the mutate lock file");
        let held: File = hold_lock(&mutate_path, shared);

        let outcome: GlobalCacheOutcome = repair(cargo_home);

        assert!(
            matches!(&outcome, GlobalCacheOutcome::Removed { .. }),
            "shared={shared}: the mutate lock stopped the check: {outcome:?}"
        );
        assert!(!database_path.exists());
        drop(held);
    }
}

#[test]
fn leaves_a_healthy_database_and_a_foreign_journal_untouched() {
    let root = scratch();
    let cargo_home: &Path = root.path();
    let database_path = cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    write_healthy_database(&database_path);
    let (_, foreign_journal): (Vec<u8>, Vec<u8>) = hot_journal_pair(root.path());
    let journal_path: PathBuf = journal_path_of(&database_path);
    fs::write(&journal_path, &foreign_journal).expect("write a foreign journal");
    let database_before: Vec<u8> =
        fs::read(&database_path).expect("read the database before the check");
    let journal_before: Vec<u8> =
        fs::read(&journal_path).expect("read the journal before the check");

    let outcome: GlobalCacheOutcome = repair(cargo_home);

    assert!(
        matches!(&outcome, GlobalCacheOutcome::RecoveryPending { .. }),
        "a foreign journal was not left for recovery: {outcome:?}"
    );
    assert_eq!(
        fs::read(&database_path).expect("read the database after the check"),
        database_before,
        "the foreign journal changed the healthy database"
    );
    assert_eq!(
        fs::read(&journal_path).expect("read the journal after the check"),
        journal_before,
        "the foreign journal was changed"
    );
    assert_eq!(outcome_line(&outcome), None);
}

#[test]
fn leaves_a_healthy_database_and_its_own_hot_journal_untouched() {
    let root = scratch();
    let (hot_database, hot_journal): (Vec<u8>, Vec<u8>) = hot_journal_pair(root.path());
    let cargo_home: PathBuf = root.path().join("cargo-home");
    fs::create_dir_all(&cargo_home).expect("make the Cargo home");
    let database_path: PathBuf = cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    let journal_path: PathBuf = journal_path_of(&database_path);
    fs::write(&database_path, &hot_database).expect("copy the database with its hot journal");
    fs::write(&journal_path, &hot_journal).expect("copy the hot journal");

    let assessment: DatabaseAssessment = assess_database(&database_path);
    assert_eq!(
        assessment,
        DatabaseAssessment::RecoveryPending,
        "the read-only check did not report a journal needing rollback"
    );
    assert_eq!(
        fs::read(&database_path).expect("read the database after assess_database"),
        hot_database,
        "assess_database changed the database beside its hot journal"
    );
    assert_eq!(
        fs::read(&journal_path).expect("read the journal after assess_database"),
        hot_journal,
        "assess_database changed the hot journal"
    );

    let outcome: GlobalCacheOutcome = repair(&cargo_home);

    assert!(
        matches!(&outcome, GlobalCacheOutcome::RecoveryPending { .. }),
        "a hot journal was not left for recovery: {outcome:?}"
    );
    assert_eq!(
        fs::read(&database_path).expect("read the database after the check"),
        hot_database
    );
    assert_eq!(
        fs::read(&journal_path).expect("read the journal after the check"),
        hot_journal
    );
    assert_eq!(outcome_line(&outcome), None);
}

#[test]
fn deletes_a_damaged_database_beside_a_zero_header_journal() {
    let root = scratch();
    let cargo_home: &Path = root.path();
    let database_path = cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    write_healthy_database(&database_path);
    damage_second_page(&database_path);
    let journal_path: PathBuf = journal_path_of(&database_path);
    fs::write(&journal_path, vec![0u8; 512]).expect("write a zero-header journal");

    let outcome: GlobalCacheOutcome = repair(cargo_home);

    assert!(
        matches!(&outcome, GlobalCacheOutcome::Removed { .. }),
        "a damaged database beside a zero-header journal was not removed: {outcome:?}"
    );
    assert!(!database_path.exists());
    assert!(!journal_path.exists());
}

#[test]
fn keeps_the_database_when_the_journal_path_cannot_be_removed() {
    let root = scratch();
    let database_path: PathBuf = root.path().join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    fs::write(&database_path, b"database bytes").expect("write a database fixture");
    let metadata = fs::metadata(&database_path).expect("read the database metadata");
    let journal_path: PathBuf = journal_path_of(&database_path);
    fs::create_dir(&journal_path).expect("put a directory at the journal name");

    let result = remove_database_with_journal(&database_path, metadata.dev(), metadata.ino());

    assert!(
        result.is_err(),
        "removing a directory as the journal did not fail"
    );
    assert!(
        database_path.exists(),
        "the database was deleted before its journal could be removed"
    );
}

#[test]
fn keeps_a_replaced_database_file_in_place() {
    let root = scratch();
    let database_path: PathBuf = root.path().join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    fs::write(&database_path, b"database bytes").expect("write a database fixture");
    let metadata = fs::metadata(&database_path).expect("read the database metadata");

    let result = remove_database_with_journal(&database_path, metadata.dev(), metadata.ino() + 1);

    assert!(
        result.is_err(),
        "removing a database with another inode did not fail"
    );
    assert!(
        database_path.exists(),
        "a database that no longer matched the assessed inode was removed"
    );
}

#[test]
fn reports_a_failed_journal_removal_and_keeps_the_database() {
    if skip_if_permissions_are_ignored("the failed journal removal control") {
        return;
    }
    let root = scratch();
    let cargo_home: &Path = root.path();
    let database_path = cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    write_healthy_database(&database_path);
    damage_second_page(&database_path);
    write_empty_journal(&database_path);
    write_lock_files(cargo_home);
    let guard: RestoreMode = make_read_only(cargo_home);

    let outcome: GlobalCacheOutcome = repair(cargo_home);
    drop(guard);

    assert!(
        matches!(&outcome, GlobalCacheOutcome::Failed { .. }),
        "the failed journal removal was not reported: {outcome:?}"
    );
    if let GlobalCacheOutcome::Failed {
        reason,
        ..
    } = &outcome
    {
        assert!(
            reason.contains("could not remove the damaged database"),
            "{reason}"
        );
    }
    assert!(
        database_path.exists(),
        "the database was deleted before its journal"
    );
    assert!(journal_path_of(&database_path).exists());
    assert_one_refusal_line(&outcome, &database_path);
}

#[test]
fn skips_a_repeated_check_until_the_database_changes() {
    let root = scratch();
    let cargo_home: &Path = root.path();
    let database_path = cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    write_healthy_database(&database_path);
    let first: GlobalCacheOutcome = repair(cargo_home);
    assert!(
        matches!(&first, GlobalCacheOutcome::Healthy { .. }),
        "{first:?}"
    );
    assert!(
        record_path(cargo_home).exists(),
        "a healthy check left no record"
    );
    let lock_path = cargo_home.join(PACKAGE_CACHE_LOCK_FILE_NAME);
    let _ = fs::remove_file(&lock_path);
    let second: GlobalCacheOutcome = repair(cargo_home);
    assert!(
        matches!(&second, GlobalCacheOutcome::Healthy { .. }),
        "{second:?}"
    );
    assert!(
        !lock_path.exists(),
        "the record match took Cargo's lock and created its lock file"
    );
    fs::write(&lock_path, b"").expect("write the lock file");
    let held: File = hold_lock(&lock_path, false);
    let third: GlobalCacheOutcome = repair(cargo_home);
    assert!(
        matches!(&third, GlobalCacheOutcome::Healthy { .. }),
        "the record match tried to take Cargo's held lock: {third:?}"
    );
    drop(held);

    fs::write(&database_path, b"not a sqlite database ".repeat(100))
        .expect("replace the database with a damaged file");
    let fourth: GlobalCacheOutcome = repair(cargo_home);
    assert!(
        matches!(&fourth, GlobalCacheOutcome::Removed { .. }),
        "the changed database skipped the check: {fourth:?}"
    );
    assert!(
        !record_path(cargo_home).exists(),
        "the record of the removed database is still there"
    );
}

#[test]
fn leaves_a_read_only_lock_file_or_cargo_home_without_a_lock_warning() {
    if skip_if_permissions_are_ignored("the read-only lock control") {
        return;
    }
    let lock_root = scratch();
    let lock_home: &Path = lock_root.path();
    let lock_database = lock_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    write_healthy_database(&lock_database);
    let lock_path = lock_home.join(PACKAGE_CACHE_LOCK_FILE_NAME);
    fs::write(&lock_path, b"").expect("write the lock file");
    fs::set_permissions(&lock_path, fs::Permissions::from_mode(0o444))
        .expect("make the lock file read-only");
    let read_only_lock_outcome: GlobalCacheOutcome = repair(lock_home);
    assert!(
        matches!(&read_only_lock_outcome, GlobalCacheOutcome::Healthy { .. }),
        "a read-only lock file stopped the check: {read_only_lock_outcome:?}"
    );
    assert_eq!(outcome_line(&read_only_lock_outcome), None);

    let home_root = scratch();
    let read_only_home: &Path = home_root.path();
    let home_database = read_only_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    write_healthy_database(&home_database);
    let guard: RestoreMode = make_read_only(read_only_home);
    let read_only_home_outcome: GlobalCacheOutcome = repair(read_only_home);
    drop(guard);
    assert!(
        matches!(&read_only_home_outcome, GlobalCacheOutcome::Healthy { .. }),
        "a read-only Cargo home stopped the check: {read_only_home_outcome:?}"
    );
    assert_eq!(outcome_line(&read_only_home_outcome), None);
    assert!(
        !read_only_home.join(PACKAGE_CACHE_LOCK_FILE_NAME).exists(),
        "the read-only home gained a lock file"
    );
}

#[test]
fn leaves_a_damaged_database_in_place_when_cargo_lock_is_skipped() {
    if skip_if_permissions_are_ignored("the skipped lock deletion control") {
        return;
    }
    let root = scratch();
    let cargo_home: &Path = root.path();
    let database_path = cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    write_healthy_database(&database_path);
    damage_second_page(&database_path);
    write_empty_journal(&database_path);
    let lock_path = cargo_home.join(PACKAGE_CACHE_LOCK_FILE_NAME);
    fs::write(&lock_path, b"").expect("write the lock file");
    fs::set_permissions(&lock_path, fs::Permissions::from_mode(0o444))
        .expect("make the lock file read-only");

    let outcome: GlobalCacheOutcome = repair(cargo_home);

    assert!(
        matches!(&outcome, GlobalCacheOutcome::DamagedWithoutLock { .. }),
        "a damaged database was not left in place without a lock: {outcome:?}"
    );
    assert!(
        database_path.exists(),
        "the database was deleted without a lock"
    );
    assert!(
        journal_path_of(&database_path).exists(),
        "the journal was deleted without a lock"
    );
    let line: String =
        outcome_line(&outcome).expect("a damaged database without a lock prints one line");
    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(line.starts_with(WARNING_LEAD), "{line}");
    assert!(line.contains("damaged Cargo last-use database"), "{line}");
    assert!(line.contains("Cargo's lock was not taken"), "{line}");
}

#[test]
fn leaves_a_named_pipe_at_the_database_alone_without_waiting() {
    let root = scratch();
    let cargo_home: PathBuf = root.path().to_path_buf();
    let database_path: PathBuf = cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    make_pipe(&database_path);
    let record: PathBuf = record_path(&cargo_home);
    let check_home: PathBuf = cargo_home.clone();
    let outcome: GlobalCacheOutcome = within(move || {
        return repair_cargo_global_cache(&check_home, &record);
    });

    assert!(
        matches!(&outcome, GlobalCacheOutcome::Failed { .. }),
        "a named pipe at the database was not refused: {outcome:?}"
    );
    if let GlobalCacheOutcome::Failed {
        reason,
        ..
    } = &outcome
    {
        assert!(reason.contains("not a regular file"), "{reason}");
    }
    assert!(
        database_path.exists(),
        "the named pipe at the database was removed"
    );
    assert_one_refusal_line(&outcome, &database_path);
}

#[test]
fn leaves_a_named_pipe_at_the_journal_alone_without_waiting() {
    let root = scratch();
    let cargo_home: PathBuf = root.path().to_path_buf();
    let database_path: PathBuf = cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    write_healthy_database(&database_path);
    let journal_path: PathBuf = journal_path_of(&database_path);
    make_pipe(&journal_path);
    let record: PathBuf = record_path(&cargo_home);
    let check_home: PathBuf = cargo_home.clone();
    let outcome: GlobalCacheOutcome = within(move || {
        return repair_cargo_global_cache(&check_home, &record);
    });

    assert!(
        matches!(&outcome, GlobalCacheOutcome::Failed { .. }),
        "a named pipe at the journal was not refused: {outcome:?}"
    );
    if let GlobalCacheOutcome::Failed {
        reason,
        ..
    } = &outcome
    {
        assert!(reason.contains("not a regular file"), "{reason}");
    }
    assert!(database_path.exists());
    assert!(
        journal_path.exists(),
        "the named pipe at the journal was removed"
    );
    assert_one_refusal_line(&outcome, &database_path);
}

#[test]
fn leaves_a_symbolic_link_at_the_journal_alone_without_following_it() {
    let root = scratch();
    let cargo_home: PathBuf = root.path().to_path_buf();
    let database_path: PathBuf = cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    write_healthy_database(&database_path);
    let target = root.path().join("journal-target");
    fs::write(&target, b"target bytes").expect("write the journal link target");
    let journal_path: PathBuf = journal_path_of(&database_path);
    std::os::unix::fs::symlink(&target, &journal_path).expect("link the journal to the target");
    let record: PathBuf = record_path(&cargo_home);
    let outcome: GlobalCacheOutcome = repair_cargo_global_cache(&cargo_home, &record);

    assert!(
        matches!(&outcome, GlobalCacheOutcome::Failed { .. }),
        "a symbolic link at the journal was not refused: {outcome:?}"
    );
    assert_eq!(
        fs::read(&target).expect("read the target after the check"),
        b"target bytes"
    );
}

#[test]
fn leaves_a_named_pipe_at_the_record_alone_without_waiting() {
    let root = scratch();
    let cargo_home: PathBuf = root.path().to_path_buf();
    let database_path: PathBuf = cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    write_healthy_database(&database_path);
    let record: PathBuf = record_path(&cargo_home);
    make_pipe(&record);
    let check_home: PathBuf = cargo_home.clone();
    let check_record: PathBuf = record.clone();
    let outcome: GlobalCacheOutcome = within(move || {
        return repair_cargo_global_cache(&check_home, &check_record);
    });

    assert!(
        matches!(&outcome, GlobalCacheOutcome::Healthy { .. }),
        "a named pipe at the record stopped the check: {outcome:?}"
    );
    assert!(record.exists(), "the named pipe at the record was removed");
    assert_eq!(outcome_line(&outcome), None);
}

#[test]
fn classifies_sqlite_errors_by_primary_code() {
    for code in [
        rusqlite::ffi::SQLITE_CANTOPEN,
        rusqlite::ffi::SQLITE_IOERR,
        rusqlite::ffi::SQLITE_READONLY,
    ] {
        let error = SqliteError::SqliteFailure(
            rusqlite::ffi::Error::new(code),
            Some(String::from("not damage")),
        );
        assert!(
            matches!(
                classify_sqlite_error(error),
                DatabaseAssessment::Failed { .. }
            ),
            "{code}"
        );
    }
    for code in [
        rusqlite::ffi::SQLITE_READONLY_ROLLBACK,
        rusqlite::ffi::SQLITE_READONLY_RECOVERY,
    ] {
        let error = SqliteError::SqliteFailure(
            rusqlite::ffi::Error::new(code),
            Some(String::from("attempt to write a readonly database")),
        );
        assert_eq!(
            classify_sqlite_error(error),
            DatabaseAssessment::RecoveryPending,
            "{code}"
        );
    }
    for code in [rusqlite::ffi::SQLITE_BUSY, rusqlite::ffi::SQLITE_LOCKED] {
        let error = SqliteError::SqliteFailure(
            rusqlite::ffi::Error::new(code),
            Some(String::from("locked")),
        );
        assert!(
            matches!(
                classify_sqlite_error(error),
                DatabaseAssessment::Busy { .. }
            ),
            "{code}"
        );
    }
    for code in [rusqlite::ffi::SQLITE_CORRUPT, rusqlite::ffi::SQLITE_NOTADB] {
        let error = SqliteError::SqliteFailure(
            rusqlite::ffi::Error::new(code),
            Some(String::from("damaged")),
        );
        assert!(
            matches!(
                classify_sqlite_error(error),
                DatabaseAssessment::Damaged { .. }
            ),
            "{code}"
        );
    }
}
