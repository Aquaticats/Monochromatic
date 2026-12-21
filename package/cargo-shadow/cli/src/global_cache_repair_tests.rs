//! What:
//! The unit tests of the Cargo last-use database check and deletion on disposable Cargo homes.
//! Why:
//! Every test builds its own Cargo home in the build directory's scratch folder,
//! makes a healthy,
//! damaged,
//! missing,
//! locked,
//! busy or journaled database there,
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
/// `use super::removal::journal_path_of;` imports the journal-name builder the fixtures use.
/// Why:
/// A damaged fixture writes the journal beside the database and checks that deletion removed it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { journalPathOf } from './global-cache-repair/removal.ts';
/// ```
use super::removal::journal_path_of;
/// What:
/// `use super::verified_record::record_path;` imports the record name beside Cargo's database.
/// Why:
/// The controls check and clear the record path beside each fixture Cargo home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recordPath } from './global-cache-repair/verified-record.ts';
/// ```
use super::verified_record::record_path;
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
/// A refusal line starts with that constant,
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

/// The name of Cargo's mutation lock,
/// which the check must not take.
const PACKAGE_CACHE_MUTATE_LOCK_FILE_NAME: &str = ".package-cache-mutate";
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
/// The byte at a SQLite page's start that marks a table b-tree leaf page.
const LEAF_TABLE_PAGE_TYPE: u8 = 13;
/// The offset of a page header's two-byte cell count.
const CELL_COUNT_FIELD_OFFSET: usize = 3;
/// The width of one cell pointer in a page's cell pointer array.
const CELL_POINTER_WIDTH: usize = 2;

/// What:
/// `fn repair(cargo_home: &Path) -> GlobalCacheOutcome` calls the shipped repair function with the home's record path.
/// Why:
/// Tests exercise the same function production calls instead of a test-only variant without a record.
fn repair(cargo_home: &Path) -> GlobalCacheOutcome {
    let record: PathBuf = record_path(cargo_home);
    return repair_cargo_global_cache(cargo_home, &record);
}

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
/// `fn fixture_page_size(bytes: &[u8]) -> usize` reads the page size from a SQLite database header.
/// Why:
/// The damage fixtures locate pages by that size instead of assuming a fixed page size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixturePageSize = (bytes: Uint8Array): number => {
///   const field = (bytes[16] << 8) | bytes[17];
///   return field === 1 ? 65536 : field;
/// };
/// ```
fn fixture_page_size(bytes: &[u8]) -> usize {
    // `u16::from_be_bytes` reads the big-endian page size field SQLite writes.
    let header_page_size: u16 = u16::from_be_bytes([
        bytes[PAGE_SIZE_FIELD_OFFSET],
        bytes[PAGE_SIZE_FIELD_OFFSET + 1],
    ]);
    // `if` maps the header's sentinel to 65,536 bytes and keeps every other value as its own size.
    if header_page_size == PAGE_SIZE_ONE_MEANS {
        return LARGE_PAGE_SIZE;
    }
    // `usize::from` widens the field to the platform's address width.
    return usize::from(header_page_size);
}

/// What:
/// `fn damage_second_page(path: &Path)` writes a cell pointer past the end of the database's second page.
/// Why:
/// SQLite's `PRAGMA quick_check` reports this damage as a row other than `ok`,
/// which is the damaged state the shadow must delete.
fn damage_second_page(path: &Path) {
    // `read` loads the whole fixture database so the page size can be read from its header.
    let mut bytes: Vec<u8> = fs::read(path).expect("read the healthy fixture database");
    let page_size: usize = fixture_page_size(&bytes);
    let offset: usize = page_size + BTREE_PAGE_HEADER_BYTES;
    assert!(
        bytes.len() > offset + POINTER_PAST_END.len(),
        "the fixture database holds fewer than two pages and cannot be damaged in its second page"
    );
    bytes[offset] = POINTER_PAST_END[0];
    bytes[offset + 1] = POINTER_PAST_END[1];
    // Write the damaged file under a new name and rename it over the database,
    // so the replacement has a new inode and no same-tick timestamp can leave the record matching.
    let mut replacement_name = path.as_os_str().to_os_string();
    replacement_name.push(".damaged");
    let replacement: PathBuf = PathBuf::from(replacement_name);
    fs::write(&replacement, bytes).expect("write the replacement damaged fixture database");
    fs::rename(&replacement, path).expect("replace the database with the damaged fixture");
}

/// What:
/// `fn damage_every_leaf_page_cell_pointer(path: &Path)` writes `0xFFFF` into every cell pointer of every table leaf
/// page.
/// Why:
/// SQLite's `PRAGMA quick_check` then prints many damaged rows in one report,
/// which shows that the line names only the first row and counts the rest.
fn damage_every_leaf_page_cell_pointer(path: &Path) {
    // `read` loads the whole fixture database so every page can be checked.
    let mut bytes: Vec<u8> = fs::read(path).expect("read the healthy fixture database");
    let page_size: usize = fixture_page_size(&bytes);
    // `page_number` starts at the second page because the first holds the file header and schema.
    let mut page_number: usize = 2;
    let mut damaged_a_page: bool = false;
    // `while` visits each page that lies whole inside the fixture file.
    while page_number * page_size <= bytes.len() {
        // `page_start` is the first byte of this page.
        let page_start: usize = (page_number - 1) * page_size;
        if bytes[page_start] == LEAF_TABLE_PAGE_TYPE {
            // `u16::from_be_bytes` reads the page header's big-endian cell count.
            let cell_count: usize = usize::from(u16::from_be_bytes([
                bytes[page_start + CELL_COUNT_FIELD_OFFSET],
                bytes[page_start + CELL_COUNT_FIELD_OFFSET + 1],
            ]));
            let mut cell_index: usize = 0;
            // `while` writes the past-the-end pointer into every cell pointer of this leaf page.
            while cell_index < cell_count {
                // `pointer_offset` locates one two-byte entry in the cell pointer array after the page header.
                let pointer_offset: usize =
                    page_start + BTREE_PAGE_HEADER_BYTES + cell_index * CELL_POINTER_WIDTH;
                bytes[pointer_offset] = POINTER_PAST_END[0];
                bytes[pointer_offset + 1] = POINTER_PAST_END[1];
                cell_index += 1;
            }
            damaged_a_page = true;
        }
        page_number += 1;
    }
    assert!(
        damaged_a_page,
        "the fixture database holds no table leaf page to damage"
    );
    // Write the damaged file under a new name and rename it over the database,
    // so the replacement has a new inode and no same-tick timestamp can leave the record matching.
    let mut replacement_name = path.as_os_str().to_os_string();
    replacement_name.push(".damaged");
    let replacement: PathBuf = PathBuf::from(replacement_name);
    fs::write(&replacement, bytes).expect("write the replacement damaged fixture database");
    fs::rename(&replacement, path).expect("replace the database with the damaged fixture");
}

/// What:
/// `fn quick_check_first_damage_row_and_more_rows(path: &Path) -> (String, usize)` reads SQLite's own quick-check
/// report and returns its first damage row and the number of damage rows after it.
/// Why:
/// The fixture's expected line is derived from what SQLite printed,
/// not from a constant in the test,
/// and SQLite's `*** ... ***` database heading describes no damage.
fn quick_check_first_damage_row_and_more_rows(path: &Path) -> (String, usize) {
    // `open_with_flags` reads the fixture without writing a journal or changing its bytes.
    let connection: Connection = Connection::open_with_flags(
        path,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .expect("open the damaged fixture read-only");
    // `query_row` reads the single SQLite row that carries the whole quick-check report.
    let report: String = connection
        .query_row("PRAGMA quick_check", [], |row| {
            return row.get(0);
        })
        .expect("read SQLite's quick-check report");
    // `first_damage` holds the first damage row once one appears, or remains absent until then.
    let mut first_damage: Option<&str> = None;
    let mut more_rows: usize = 0;
    // `for` walks each report line and skips SQLite's `*** ... ***` database heading.
    for line in report.lines() {
        if line.starts_with("***") {
            continue;
        }
        if first_damage.is_none() {
            // `Some` wraps the first damage line as the present value.
            first_damage = Some(line);
        } else {
            more_rows += 1;
        }
    }
    // `match` returns the first damage row or fails when SQLite reported no damage row.
    let first_row: &str = match first_damage {
        Some(found) => found,
        None => panic!("SQLite's quick-check report held no damage row"),
    };
    // `to_string` copies the borrowed first row into an owned String.
    return (first_row.to_string(), more_rows);
}

/// What:
/// `fn ignores_permissions() -> bool` says whether this account ignores file permission bits,
/// as root does.
/// Why:
/// Controls built on a mode that refuses access cannot be built for such an account.
fn ignores_permissions() -> bool {
    use std::os::unix::fs::MetadataExt;
    return fs::metadata("/proc/self")
        .map(|metadata| {
            return metadata.uid() == 0;
        })
        .unwrap_or(true);
}

/// What:
/// `fn skip_if_permissions_are_ignored(what: &str)` ends a control that needs a non-root account where this account ignores file modes.
/// Why:
/// A test that cannot refuse an operation to root proves nothing there,
/// so it fails with the line the package's `test` task reads as a test that did not run.
fn skip_if_permissions_are_ignored(what: &str) {
    if ignores_permissions() {
        crate::test_scratch::skip_or_fail(&format!(
            "{what} needs a non-root account that obeys file modes; this account ignores them"
        ));
    }
}

/// What:
/// `fn write_lock_files(cargo_home: &Path)` creates both Cargo lock files in a fixture Cargo home.
/// Why:
/// A healthy fixture keeps its lock files byte for byte,
/// and tests holding a lock need the lock file to exist.
fn write_lock_files(cargo_home: &Path) {
    for name in [
        PACKAGE_CACHE_LOCK_FILE_NAME,
        PACKAGE_CACHE_MUTATE_LOCK_FILE_NAME,
    ] {
        fs::write(cargo_home.join(name), b"lock-bytes").expect("write a Cargo lock file");
    }
}

/// What:
/// `fn write_empty_journal(database_path: &Path)` writes an empty SQLite rollback journal beside the database.
/// Why:
/// SQLite's read-only check leaves an empty journal in place,
/// so the deletion itself is what removes it with the database.
fn write_empty_journal(database_path: &Path) {
    fs::write(journal_path_of(database_path), b"").expect("write the fixture journal");
}

/// What:
/// `fn assert_one_refusal_line(outcome: &GlobalCacheOutcome, path: &Path)` checks one warning line naming the database.
/// Why:
/// A busy or failed outcome prints exactly one line in the shadow's warning style,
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

    let outcome: GlobalCacheOutcome = repair(cargo_home);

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
        fs::read(cargo_home.join(PACKAGE_CACHE_LOCK_FILE_NAME)).expect("read the download lock"),
        b"lock-bytes"
    );
    assert!(
        record_path(cargo_home).exists(),
        "no healthy record was written"
    );
    assert_eq!(outcome_line(&outcome), None);
}

#[test]
fn deletes_a_damaged_database_and_its_journal_from_a_non_ok_quick_check_row() {
    let root = scratch();
    let cargo_home: &Path = root.path();
    let database_path = cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    write_healthy_database(&database_path);
    let first: GlobalCacheOutcome = repair(cargo_home);
    assert!(
        matches!(&first, GlobalCacheOutcome::Healthy { .. }),
        "{first:?}"
    );
    assert!(record_path(cargo_home).exists());
    damage_second_page(&database_path);
    write_empty_journal(&database_path);

    let outcome: GlobalCacheOutcome = repair(cargo_home);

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
            reason.starts_with("quick_check returned:"),
            "the damaged fixture did not take the quick_check row path: {reason}"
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
        !record_path(cargo_home).exists(),
        "the healthy record of the removed database is still there"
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
fn removal_line_names_the_first_damaged_row_and_counts_the_rest() {
    let root = scratch();
    let cargo_home: &Path = root.path();
    let database_path = cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    write_healthy_database(&database_path);
    damage_every_leaf_page_cell_pointer(&database_path);
    write_empty_journal(&database_path);
    let (first_row, more_rows) = quick_check_first_damage_row_and_more_rows(&database_path);
    assert!(
        more_rows > 1,
        "the fixture SQLite report held too few damage rows after the first: {more_rows}"
    );

    let outcome: GlobalCacheOutcome = repair(cargo_home);

    let line: String = outcome_line(&outcome).expect("a removal prints one line");
    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(
        line.contains(&first_row),
        "the line did not name SQLite's first damage row {first_row:?}: {line}"
    );
    assert!(
        line.contains(&format!("and {more_rows} more rows")),
        "the line did not say how many damage rows followed the first ({more_rows}): {line}"
    );
    assert!(
        !line.contains("*** in database main ***"),
        "the line named SQLite's heading instead of damage: {line}"
    );
    assert!(
        line.contains("Cargo makes a fresh database on its next save"),
        "the line did not say what happens next: {line}"
    );
}

#[test]
fn outcome_line_keeps_a_heading_only_report_and_a_single_damage_row_working() {
    let database_path = PathBuf::from("/scratch/.global-cache");
    let heading_only = GlobalCacheOutcome::Removed {
        database_path: database_path.clone(),
        reason: String::from("quick_check returned: *** in database main ***"),
    };
    let heading_line: String =
        outcome_line(&heading_only).expect("a heading-only report prints one line");
    assert!(
        heading_line.contains("*** in database main ***"),
        "{heading_line}"
    );
    assert!(
        !heading_line.contains("more row"),
        "a heading-only report claimed more rows: {heading_line}"
    );

    let one_row = GlobalCacheOutcome::Removed {
        database_path,
        reason: String::from(
            "quick_check returned: *** in database main ***\nTree 7 page 7 cell 0: invalid page number 126",
        ),
    };
    let one_row_line: String = outcome_line(&one_row).expect("one damage row prints one line");
    assert!(
        one_row_line.contains("Tree 7 page 7 cell 0: invalid page number 126"),
        "{one_row_line}"
    );
    assert!(
        !one_row_line.contains("*** in database main ***"),
        "the one-row line kept SQLite's heading: {one_row_line}"
    );
    assert!(
        !one_row_line.contains("more row"),
        "one damage row claimed more rows: {one_row_line}"
    );
}

#[test]
fn deletes_a_file_that_is_not_a_database() {
    let root = scratch();
    let cargo_home: &Path = root.path();
    let database_path = cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    fs::write(&database_path, b"not a sqlite database ".repeat(100))
        .expect("write a file that is not a database");
    write_empty_journal(&database_path);

    let outcome: GlobalCacheOutcome = repair(cargo_home);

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
    fs::write(record_path(cargo_home), b"stale record").expect("write a stale record");

    let outcome: GlobalCacheOutcome = repair(cargo_home);

    assert_eq!(
        outcome,
        GlobalCacheOutcome::Missing {
            database_path: cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME),
        }
    );
    assert!(!cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME).exists());
    assert!(!cargo_home.join(PACKAGE_CACHE_LOCK_FILE_NAME).exists());
    assert!(
        !cargo_home
            .join(PACKAGE_CACHE_MUTATE_LOCK_FILE_NAME)
            .exists()
    );
    assert!(
        !record_path(cargo_home).exists(),
        "the stale record is still there"
    );
    assert_eq!(outcome_line(&outcome), None);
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

    let outcome: GlobalCacheOutcome = repair(cargo_home);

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
fn leaves_a_database_it_cannot_open_in_place() {
    skip_if_permissions_are_ignored("the unreadable database control");
    let root = scratch();
    let cargo_home: &Path = root.path();
    let database_path = cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    write_healthy_database(&database_path);
    fs::set_permissions(
        &database_path,
        std::os::unix::fs::PermissionsExt::from_mode(0o000),
    )
    .expect("make the database unreadable");
    let outcome: GlobalCacheOutcome = repair(cargo_home);
    assert!(
        matches!(&outcome, GlobalCacheOutcome::Failed { .. }),
        "an unreadable database did not fail in place: {outcome:?}"
    );
    assert!(database_path.exists(), "an unreadable database was deleted");
    assert_one_refusal_line(&outcome, &database_path);
    fs::set_permissions(
        &database_path,
        std::os::unix::fs::PermissionsExt::from_mode(0o644),
    )
    .expect("restore the database mode");
}

#[test]
fn picks_cargo_home_when_set_and_home_dot_cargo_otherwise() {
    let root = scratch();
    let home = root.path().join("home");
    let home_text = home.to_string_lossy().into_owned();
    let chosen = cargo_home_from(
        Some(std::ffi::OsStr::new("/scratch/cargo")),
        Some(std::ffi::OsStr::new(&home_text)),
    );
    assert_eq!(chosen, Some(PathBuf::from("/scratch/cargo")));
    let empty = cargo_home_from(
        Some(std::ffi::OsStr::new("")),
        Some(std::ffi::OsStr::new(&home_text)),
    );
    assert_eq!(empty, Some(home.join(".cargo")));
    let absent = cargo_home_from(None, Some(std::ffi::OsStr::new(&home_text)));
    assert_eq!(absent, Some(home.join(".cargo")));
    assert_eq!(cargo_home_from(None, None), None);
}

/// What:
/// `mod journal_and_lock_tests;` declares the controls of journals,
/// lock holds,
/// regular-file opens and read-only homes.
/// Why:
/// Those cases share the journal and lock fixtures and keep this file under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './global-cache-repair/journal-and-lock-tests.ts';
/// ```
#[path = "global_cache_repair_tests/journal_and_lock_tests.rs"]
mod journal_and_lock_tests;
