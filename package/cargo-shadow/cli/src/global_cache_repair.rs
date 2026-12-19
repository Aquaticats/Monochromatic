//! What:
//! Checks Cargo's SQLite last-use database before a cargo command and removes it when SQLite reports it damaged.
//! Why:
//! A damaged `.global-cache` makes every cargo command warn that it could not save last-use data,
//! and Cargo creates a fresh database when the damaged one is gone.
//! The check reads the shared database in the shadow's own process before any private Cargo namespace starts,
//! deletes the database and its rollback journal only while holding Cargo's `.package-cache` lock without waiting,
//! and leaves a healthy,
//! missing,
//! locked,
//! busy,
//! recovering or unlocked database alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // global-cache-repair.ts
//! export function repairCargoGlobalCache(cargoHome: string, recordPath: string): GlobalCacheOutcome;
//! ```

/// What:
/// `use self::cargo_locks::{CargoLocks, LockRefusal, take_cargo_lock};` imports the lock-taking helper and its result
/// and refusal types.
/// Why:
/// The check takes Cargo's `.package-cache` lock only when the database changed and removes a damaged database under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CargoLocks, LockRefusal, takeCargoLock } from './global-cache-repair/cargo-locks.ts';
/// ```
use self::cargo_locks::{
    CargoLocks,
    LockRefusal,
    take_cargo_lock,
};
/// What:
/// `use self::database_check::{DatabaseAssessment, assess_database};` imports SQLite's verdict type and the read-only
/// check.
/// Why:
/// Only a damaged verdict reaches deletion,
/// and a busy or failed verdict is reported without deleting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DatabaseAssessment, assessDatabase } from './global-cache-repair/database-check.ts';
/// ```
use self::database_check::{
    DatabaseAssessment,
    assess_database,
};
/// What:
/// `use self::removal::{journal_path_of, remove_database_with_journal};` imports the journal name and the deletion of
/// the database and its journal.
/// Why:
/// The check inspects the journal before reading,
/// and deletes the damaged database with its journal only while Cargo's lock is held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { journalPathOf, removeDatabaseWithJournal } from './global-cache-repair/removal.ts';
/// ```
use self::removal::{
    journal_path_of,
    remove_database_with_journal,
};
/// What:
/// `use self::verified_record::{matches, remove, write};` imports the healthy-check record helpers.
/// Why:
/// The record lets a repeat command skip the SQLite check and its lock while the database identity is unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { matches, recordPath, remove, write } from './global-cache-repair/verified-record.ts';
/// ```
use self::verified_record::{
    matches,
    remove,
    write,
};
/// What:
/// `use crate::lean_text::open_regular;` imports the open that never waits and refuses anything but a regular file.
/// Why:
/// The database is opened through this helper so a named pipe or device at `.global-cache` cannot hold the shadow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openRegular } from './lean-text.ts';
/// ```
use crate::lean_text::open_regular;
/// What:
/// `use std::env;` imports the process-environment module.
/// Why:
/// The Cargo home comes from `CARGO_HOME` or `HOME`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { env } from 'node:process';
/// ```
use std::env;
/// What:
/// `use std::ffi::{OsStr, OsString};` imports the borrowed and owned operating-system text types,
/// whose sibling `String` holds only valid UTF-8.
/// Why:
/// Paths in a Cargo home and its environment variables may hold bytes that are not valid UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node passes strings to native calls and adds the NUL itself.
/// ```
use std::ffi::{
    OsStr,
    OsString,
};
/// What:
/// `use std::fs::{self, File};` imports the file-system module and an open file handle.
/// Why:
/// The check reads metadata and the journal length,
/// and keeps the validated database file open while it reads that metadata.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statSync } from 'node:fs';
/// ```
use std::fs::{
    self,
    File,
};
/// What:
/// `use std::io::ErrorKind;` imports the names of operating-system errors.
/// Why:
/// A missing database,
/// lock or journal is told from a real error,
/// and a failed write of the one stderr line is ignored elsewhere so it cannot abort the shadow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeSync } from 'node:fs';
/// ```
use std::io::ErrorKind;
/// What:
/// `use std::os::unix::fs::MetadataExt;` imports the Unix device and inode fields.
/// Why:
/// A damaged database is removed only when its device and inode are the ones the check assessed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's statSync returns dev and ino.
/// ```
use std::os::unix::fs::MetadataExt;
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types.
/// Why:
/// The check works in a Cargo home and returns every path in its outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The name of the SQLite last-use database Cargo keeps in its home folder.
const GLOBAL_CACHE_DATABASE_FILE_NAME: &str = ".global-cache";

/// The name of Cargo's download lock,
/// the one package-cache lock Cargo takes for database access.
const PACKAGE_CACHE_LOCK_FILE_NAME: &str = ".package-cache";

/// The suffix of SQLite's rollback journal beside the database Cargo opens.
const SQLITE_JOURNAL_SUFFIX: &str = "-journal";

/// What:
/// `pub enum GlobalCacheOutcome` is what one check found and did.
/// Why:
/// A caller and a control need to tell a healthy or missing database from a deleted one and from each refusal,
/// and only a removal or a refusal other than a held lock prints a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GlobalCacheOutcome =
///   | { kind: 'missing'; databasePath: string }
///   | { kind: 'healthy'; databasePath: string }
///   | { kind: 'removed'; databasePath: string; reason: string }
///   | { kind: 'locked'; databasePath: string }
///   | { kind: 'recoveryPending'; databasePath: string }
///   | { kind: 'busy'; databasePath: string; reason: string }
///   | { kind: 'damagedWithoutLock'; databasePath: string; reason: string }
///   | { kind: 'failed'; databasePath: string; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GlobalCacheOutcome {
    /// No database file was present,
    /// so none was made.
    Missing {
        /// The path that was absent.
        database_path: PathBuf,
    },
    /// SQLite reported the database healthy or its identity matched a healthy record,
    /// so it was left as it was.
    Healthy {
        /// The path that was checked.
        database_path: PathBuf,
    },
    /// SQLite reported the database damaged,
    /// so it and its journal were deleted.
    Removed {
        /// The path that was deleted.
        database_path: PathBuf,
        /// SQLite's own words about the damage.
        reason: String,
    },
    /// Cargo's lock was held,
    /// so the database was left alone without a line.
    Locked {
        /// The database that was left in place.
        database_path: PathBuf,
    },
    /// SQLite refused a read-only check because a journal waits for Cargo to roll it back,
    /// so the database was left alone without a line.
    RecoveryPending {
        /// The database that was left in place.
        database_path: PathBuf,
    },
    /// SQLite reported the database busy,
    /// so it was left alone.
    Busy {
        /// The database that was left in place.
        database_path: PathBuf,
        /// SQLite's own words about the lock.
        reason: String,
    },
    /// The database is damaged,
    /// but no Cargo lock was held so it was left in place.
    DamagedWithoutLock {
        /// The database that was left in place.
        database_path: PathBuf,
        /// Why Cargo's lock was not held.
        reason: String,
    },
    /// The check or the deletion could not finish,
    /// so nothing it could not delete safely was deleted.
    Failed {
        /// The database the check was working on.
        database_path: PathBuf,
        /// What refused the check or the deletion.
        reason: String,
    },
}

/// What:
/// `pub fn cargo_home_from_environment() -> Option<PathBuf>` reads the Cargo home from `CARGO_HOME` or `HOME`.
/// Why:
/// The shadow checks the same home Cargo will use,
/// and a process with neither variable names no home to check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cargoHomeFromEnvironment(): string | undefined {
///   return process.env.CARGO_HOME || (process.env.HOME ? process.env.HOME + '/.cargo' : undefined);
/// }
/// ```
pub fn cargo_home_from_environment() -> Option<PathBuf> {
    // `var_os` reads the named variable as operating-system text, which need not be valid UTF-8.
    let cargo_home: Option<OsString> = env::var_os("CARGO_HOME");
    let home: Option<OsString> = env::var_os("HOME");
    return cargo_home_from(cargo_home.as_deref(), home.as_deref());
}

/// What:
/// `pub(crate) fn cargo_home_from(cargo_home: Option<&OsStr>, home: Option<&OsStr>) -> Option<PathBuf>` chooses Cargo's
/// home from values a control gives it.
/// Why:
/// The environment read has one rule that a test can check without changing this process's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cargoHomeFrom(cargoHome: string | undefined, home: string | undefined): string | undefined {
///   if (cargoHome) return cargoHome;
///   return home ? home + '/.cargo' : undefined;
/// }
/// ```
pub(crate) fn cargo_home_from(
    cargo_home: Option<&OsStr>,
    home: Option<&OsStr>,
) -> Option<PathBuf> {
    if let Some(chosen) = cargo_home
        && !chosen.is_empty()
    {
        // `Some` wraps the chosen path as the present value.
        return Some(PathBuf::from(chosen));
    }
    if let Some(user_home) = home
        && !user_home.is_empty()
    {
        // `Some` wraps the path under home as the present value.
        return Some(PathBuf::from(user_home).join(".cargo"));
    }
    return None;
}

/// What:
/// `fn open_database_file(database_path: &Path) -> Result<Option<File>, String>` opens the database only when it is a
/// regular file.
/// Why:
/// A named pipe or device at the database name must neither hold the shadow nor reach SQLite,
/// and absence is a separate answer from a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openDatabaseFile(path: string): File | undefined {
///   try { return openRegular(path); } catch (e) { if (e.code === 'ENOENT') return undefined; throw e; }
/// }
/// ```
fn open_database_file(database_path: &Path) -> Result<Option<File>, String> {
    // `match` separates absence from every failure that leaves the database alone.
    match open_regular(database_path, true) {
        Ok(file) => {
            return Ok(Some(file));
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Ok(None);
        }
        Err(error) => {
            return Err(error.to_string());
        }
    }
}

/// What:
/// `fn journal_is_regular(journal_path: &Path) -> Result<bool, String>` says whether the journal beside the database is
/// absent or a regular file.
/// Why:
/// SQLite opens the journal itself during its check,
/// and a named pipe or device at that name must be refused before SQLite can wait on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function journalIsRegular(path: string): boolean {
///   try { const s = lstatSync(path); return s.isFile(); }
///   catch (e) { if (e.code === 'ENOENT') return true; throw e; }
/// }
/// ```
fn journal_is_regular(journal_path: &Path) -> Result<bool, String> {
    // `symlink_metadata` checks the entry itself without opening the journal or following a link.
    match fs::symlink_metadata(journal_path) {
        Ok(metadata) => {
            return Ok(metadata.file_type().is_file());
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Ok(true);
        }
        Err(error) => {
            return Err(error.to_string());
        }
    }
}

/// What:
/// `pub fn repair_cargo_global_cache(cargo_home: &Path, record: &Path) -> GlobalCacheOutcome` checks one Cargo home's
/// database against its verified record and deletes it when SQLite reports it damaged.
/// Why:
/// The shadow calls this before a cargo command,
/// and a test calls it on a disposable Cargo home with its own record path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repairCargoGlobalCache(cargoHome: string, recordPath: string): GlobalCacheOutcome {
///   if (!existsSync(join(cargoHome, '.global-cache'))) return { kind: 'missing', ... };
///   if (recordMatches(recordPath, metadata)) return { kind: 'healthy', ... };
///   const locks = takeCargoLock(cargoHome);
///   // open under the lock, refuse a non-regular journal, assess read-only, then delete only under the lock
///   ...
/// }
/// ```
pub fn repair_cargo_global_cache(
    cargo_home: &Path,
    record: &Path,
) -> GlobalCacheOutcome {
    return repair_cargo_global_cache_updating(cargo_home, record, true);
}

/// What:
/// `fn repair_cargo_global_cache_updating(cargo_home, record, update_record)` checks one Cargo home and records the
/// database identity only when `update_record` is true.
/// Why:
/// A command that enters the private Cargo namespace must leave the shared Cargo home unchanged,
/// so it reads the existing record but neither writes nor removes one there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repairCargoGlobalCacheUpdating(cargoHome: string, recordPath: string, updateRecord: boolean): GlobalCacheOutcome { ... }
/// ```
fn repair_cargo_global_cache_updating(
    cargo_home: &Path,
    record: &Path,
    update_record: bool,
) -> GlobalCacheOutcome {
    let database_path: PathBuf = cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    let journal_path: PathBuf = journal_path_of(&database_path);
    let first_file: File = match open_database_file(&database_path) {
        Ok(Some(file)) => file,
        Ok(None) => {
            if update_record {
                remove(record);
            }
            return GlobalCacheOutcome::Missing {
                database_path,
            };
        }
        Err(reason) => {
            return GlobalCacheOutcome::Failed {
                database_path,
                reason: format!("could not open the database: {reason}"),
            };
        }
    };
    let first_metadata: fs::Metadata = match first_file.metadata() {
        Ok(found) => found,
        Err(error) => {
            return GlobalCacheOutcome::Failed {
                database_path,
                reason: format!("could not read the database metadata: {error}"),
            };
        }
    };
    if matches(record, &first_metadata) {
        return GlobalCacheOutcome::Healthy {
            database_path,
        };
    }
    drop(first_file);
    // `locks` keeps the held lock value in scope until this function returns;
    // dropping the open lock file releases Cargo's lock before the check and deletion are done.
    //
    // In TS you'd write (pseudocode):
    // ```
    // const locks = takeCargoLock(cargoHome);
    // ```
    let locks: CargoLocks = match take_cargo_lock(cargo_home) {
        Ok(held) => held,
        Err(LockRefusal::Held) => {
            return GlobalCacheOutcome::Locked {
                database_path,
            };
        }
        Err(LockRefusal::Failed {
            lock_path,
            reason,
        }) => {
            return GlobalCacheOutcome::Failed {
                database_path,
                reason: format!(
                    "could not take Cargo's lock {}: {reason}",
                    lock_path.display()
                ),
            };
        }
    };
    let locked_file: File = match open_database_file(&database_path) {
        Ok(Some(file)) => file,
        Ok(None) => {
            if update_record {
                remove(record);
            }
            return GlobalCacheOutcome::Missing {
                database_path,
            };
        }
        Err(reason) => {
            return GlobalCacheOutcome::Failed {
                database_path,
                reason: format!("could not open the database: {reason}"),
            };
        }
    };
    let locked_metadata: fs::Metadata = match locked_file.metadata() {
        Ok(found) => found,
        Err(error) => {
            return GlobalCacheOutcome::Failed {
                database_path,
                reason: format!("could not read the database metadata: {error}"),
            };
        }
    };
    // `journal_is_regular` refuses a pipe or device at the journal name before SQLite can open it.
    match journal_is_regular(&journal_path) {
        Ok(true) => {}
        Ok(false) => {
            return GlobalCacheOutcome::Failed {
                database_path,
                reason: String::from("the database journal is not a regular file"),
            };
        }
        Err(reason) => {
            return GlobalCacheOutcome::Failed {
                database_path,
                reason: format!("could not inspect the database journal: {reason}"),
            };
        }
    }
    // What: `match` chooses the outcome arm by the assessment value.
    // Why: only SQLite's damaged verdict reaches deletion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const assessment = assessDatabase(databasePath);
    // switch (assessment.kind) { ... }
    // ```
    match assess_database(&database_path) {
        DatabaseAssessment::Healthy => {
            if update_record {
                write(record, &locked_metadata);
            }
            return GlobalCacheOutcome::Healthy {
                database_path,
            };
        }
        DatabaseAssessment::Busy {
            reason,
        } => {
            return GlobalCacheOutcome::Busy {
                database_path,
                reason,
            };
        }
        DatabaseAssessment::RecoveryPending => {
            return GlobalCacheOutcome::RecoveryPending {
                database_path,
            };
        }
        DatabaseAssessment::Failed {
            reason,
        } => {
            return GlobalCacheOutcome::Failed {
                database_path,
                reason,
            };
        }
        DatabaseAssessment::Damaged {
            reason,
        } => {
            // `match` on the lock either removes the assessed file under the lock or leaves it in place.
            match locks {
                CargoLocks::Skipped(skip) => {
                    return GlobalCacheOutcome::DamagedWithoutLock {
                        database_path,
                        reason: skip.description().to_string(),
                    };
                }
                CargoLocks::Held(_held_file) => {
                    match remove_database_with_journal(
                        &database_path,
                        locked_metadata.dev(),
                        locked_metadata.ino(),
                    ) {
                        Ok(()) => {
                            if update_record {
                                remove(record);
                            }
                            return GlobalCacheOutcome::Removed {
                                database_path,
                                reason,
                            };
                        }
                        Err(error) => {
                            return GlobalCacheOutcome::Failed {
                                database_path,
                                reason: format!("could not remove the damaged database: {error}"),
                            };
                        }
                    }
                }
            }
        }
    }
}

/// What:
/// `pub use self::report::repair_and_report_cargo_global_cache;` re-exports the shadow-start check and report from its
/// split module.
/// Why:
/// The parent file stays under the crate's code-line limit and the shim keeps one path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { repairAndReportCargoGlobalCache } from './global-cache-repair/report.ts';
/// ```
pub use self::report::repair_and_report_cargo_global_cache;

/// What:
/// `mod report;` declares the check-and-report entry point for one shadow start.
/// Why:
/// The parent file would exceed the crate's code-line limit without this split.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as report from './global-cache-repair/report.ts';
/// ```
mod report;

/// What:
/// `pub use self::outcome_line::outcome_line;` re-exports the line builder from its split module.
/// Why:
/// The parent file stays under the crate's code-line limit and callers keep one path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { outcomeLine } from './global-cache-repair/outcome-line.ts';
/// ```
pub use self::outcome_line::outcome_line;

/// What:
/// `mod outcome_line;` declares the one-line outcome formatter.
/// Why:
/// The parent file would exceed the crate's code-line limit without this split.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as outcomeLine from './global-cache-repair/outcome-line.ts';
/// ```
mod outcome_line;

/// What:
/// `mod cargo_locks;` declares the helper that takes Cargo's `.package-cache` lock without waiting.
/// Why:
/// The parent file would exceed the crate's code-line limit without this split.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cargoLocks from './global-cache-repair/cargo-locks.ts';
/// ```
mod cargo_locks;

/// What:
/// `mod database_check;` declares the read-only SQLite assessment.
/// Why:
/// The parent file would exceed the crate's code-line limit without this split.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as databaseCheck from './global-cache-repair/database-check.ts';
/// ```
mod database_check;

/// What:
/// `mod verified_record;` declares the healthy-check record beside Cargo's database.
/// Why:
/// The parent file would exceed the crate's code-line limit without this split,
/// and the record keeps the full SQLite check off repeat cargo commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as verifiedRecord from './global-cache-repair/verified-record.ts';
/// ```
mod verified_record;

/// What:
/// `mod removal;` declares the deletion of a damaged database and its journal.
/// Why:
/// The parent file would exceed the crate's code-line limit without this split.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as removal from './global-cache-repair/removal.ts';
/// ```
mod removal;

/// What:
/// `#[cfg(test)] #[path = "global_cache_repair_tests.rs"] mod global_cache_repair_tests;` declares the controls beside
/// this module.
/// Why:
/// The file is compiled only for tests and holds every test of the check and deletion on disposable Cargo homes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // global-cache-repair.unit.test.ts
/// ```
#[cfg(test)]
#[path = "global_cache_repair_tests.rs"]
mod global_cache_repair_tests;
