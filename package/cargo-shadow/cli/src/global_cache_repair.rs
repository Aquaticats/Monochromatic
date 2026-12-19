//! What:
//! Checks Cargo's SQLite last-use database before a cargo command and removes it when SQLite reports it damaged.
//! Why:
//! A damaged `.global-cache` makes every cargo command warn that it could not save last-use data,
//! and Cargo creates a fresh database when the damaged one is gone.
//! The check reads the shared database in the shadow's own process before any private Cargo namespace starts,
//! deletes the database and its rollback journal only while holding both Cargo package-cache locks without waiting,
//! and leaves a healthy,
//! missing,
//! locked or busy database alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // global-cache-repair.ts
//! export function repairCargoGlobalCache(cargoHome: string): GlobalCacheOutcome;
//! ```

/// What:
/// `use self::cargo_locks::{CargoLocks, LockFailure, take_cargo_locks};` imports the lock-taking helper and its result
/// and refusal types.
/// Why:
/// The check must hold both Cargo locks while it reads and deletes the database.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CargoLocks, LockFailure, takeCargoLocks } from './global-cache-repair/cargo-locks.ts';
/// ```
use self::cargo_locks::{
    CargoLocks,
    LockFailure,
    take_cargo_locks,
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
/// `use self::verified_record::{matches, record_path, remove, write};` imports the healthy-check record helpers.
/// Why:
/// The shim records a healthy database's identity so a repeat command skips the full SQLite read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { matches, recordPath, remove, write } from './global-cache-repair/verified-record.ts';
/// ```
use self::verified_record::{
    matches,
    record_path,
    remove,
    write,
};
/// What:
/// `use self::removal::remove_database_with_journal;` imports the deletion of the database and its journal.
/// Why:
/// The check calls it only after SQLite reports damage and while Cargo's locks are held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { removeDatabaseWithJournal } from './global-cache-repair/removal.ts';
/// ```
use self::removal::remove_database_with_journal;
/// What:
/// `use crate::constants::WARNING_LEAD;` imports the one text every warning of this crate begins with.
/// Why:
/// A refused check prints a warning,
/// and the crate's guard requires every warning to take the same lead from one constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WARNING_LEAD } from './constants.ts';
/// ```
use crate::constants::WARNING_LEAD;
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
/// `use std::fs;` imports the file-system module.
/// Why:
/// The check inspects the database and removes a damaged database with its journal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rmSync, statSync } from 'node:fs';
/// ```
use std::fs;
/// What:
/// `use std::io::ErrorKind;` imports the names of operating-system errors.
/// Why:
/// Only a missing database or a missing journal is left alone;
/// any other file-system failure is a refusal that keeps the database.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(error.code === 'ENOENT').toBe(true);
/// ```
use std::io::ErrorKind;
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
pub const GLOBAL_CACHE_DATABASE_FILE_NAME: &str = ".global-cache";

/// The name of Cargo's mutation lock,
/// the first package-cache lock Cargo takes.
pub const PACKAGE_CACHE_MUTATE_LOCK_FILE_NAME: &str = ".package-cache-mutate";

/// The name of Cargo's download lock,
/// the second package-cache lock Cargo takes.
pub const PACKAGE_CACHE_LOCK_FILE_NAME: &str = ".package-cache";

/// The suffix of SQLite's rollback journal beside the database Cargo opens.
pub const SQLITE_JOURNAL_SUFFIX: &str = "-journal";

/// Cargo's two package-cache lock files in the order Cargo takes them,
/// mutate first and download second.
pub const CARGO_LOCK_FILE_NAMES: [&str; 2] = [
    PACKAGE_CACHE_MUTATE_LOCK_FILE_NAME,
    PACKAGE_CACHE_LOCK_FILE_NAME,
];

/// What:
/// `pub enum GlobalCacheOutcome` is what one check found and did.
/// Why:
/// A caller and a control need to tell a healthy or missing database from a deleted one and from each refusal,
/// and only a deletion or a refusal prints a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GlobalCacheOutcome =
///   | { kind: 'missing'; databasePath: string }
///   | { kind: 'healthy'; databasePath: string }
///   | { kind: 'removed'; databasePath: string; reason: string }
///   | { kind: 'locked'; databasePath: string; lockPath: string }
///   | { kind: 'busy'; databasePath: string; reason: string }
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
    /// SQLite reported the database healthy,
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
    /// One of Cargo's locks was held,
    /// so the database was left alone for a running Cargo.
    Locked {
        /// The database that was left in place.
        database_path: PathBuf,
        /// The lock file another program holds.
        lock_path: PathBuf,
    },
    /// SQLite reported the database busy or locked,
    /// so it was left alone.
    Busy {
        /// The database that was left in place.
        database_path: PathBuf,
        /// SQLite's own words about the lock.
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
/// `pub fn repair_cargo_global_cache(cargo_home: &Path) -> GlobalCacheOutcome` checks one Cargo home's database and
/// deletes it when SQLite reports it damaged.
/// Why:
/// The shadow calls this before a cargo command,
/// and a test calls it on a disposable Cargo home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repairCargoGlobalCache(cargoHome: string): GlobalCacheOutcome {
///   if (!existsSync(join(cargoHome, '.global-cache'))) return { kind: 'missing', ... };
///   const locks = takeCargoLocks(cargoHome);
///   const assessment = assessDatabase(join(cargoHome, '.global-cache'));
///   if (assessment.kind === 'damaged') removeDatabaseWithJournal(...);
/// }
/// ```
pub fn repair_cargo_global_cache(cargo_home: &Path) -> GlobalCacheOutcome {
    return repair_cargo_global_cache_with_record(cargo_home, None);
}

/// What:
/// `pub(super) fn repair_cargo_global_cache_with_record(cargo_home: &Path, record: Option<&Path>) -> GlobalCacheOutcome`
/// checks one Cargo home's database and uses a healthy-check record when one is given.
/// Why:
/// The shim passes the record path so repeated cargo commands skip the full SQLite check while the database is
/// unchanged,
/// and unit tests pass no record path and always check the database.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repairCargoGlobalCacheWithRecord(cargoHome: string, record?: string): GlobalCacheOutcome { ... }
/// ```
pub(super) fn repair_cargo_global_cache_with_record(
    cargo_home: &Path,
    record: Option<&Path>,
) -> GlobalCacheOutcome {
    let database_path: PathBuf = cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    // `metadata` asks whether the name exists without reading the database;
    // only absence returns before any lock file is made.
    match fs::metadata(&database_path) {
        Ok(_) => {}
        Err(error) if error.kind() == ErrorKind::NotFound => {
            if let Some(record_path) = record {
                remove(record_path);
            }
            return GlobalCacheOutcome::Missing {
                database_path,
            };
        }
        Err(error) => {
            return GlobalCacheOutcome::Failed {
                database_path,
                reason: format!("could not inspect the database: {error}"),
            };
        }
    }
    // What: `let _locks` keeps the held lock values in scope until this function returns.
    // Why: dropping either open lock file releases Cargo's lock before the check and deletion are done.
    //
    // In TS you'd write (pseudocode):
    // ```
    // const locks = takeCargoLocks(cargoHome);
    // ```
    let _locks: CargoLocks = match take_cargo_locks(cargo_home) {
        Ok(held) => held,
        Err(LockFailure::Held(lock_path)) => {
            return GlobalCacheOutcome::Locked {
                database_path,
                lock_path,
            };
        }
        Err(LockFailure::Failed {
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
    // `metadata` reads the database's current file identity under Cargo's locks,
    // so the record and a new record name the version this check actually judged.
    let locked_metadata: fs::Metadata = match fs::metadata(&database_path) {
        Ok(found) => found,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            if let Some(record_path) = record {
                remove(record_path);
            }
            return GlobalCacheOutcome::Missing {
                database_path,
            };
        }
        Err(error) => {
            return GlobalCacheOutcome::Failed {
                database_path,
                reason: format!("could not inspect the database: {error}"),
            };
        }
    };
    if let Some(record_path) = record
        && matches(record_path, &locked_metadata)
    {
        return GlobalCacheOutcome::Healthy {
            database_path,
        };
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
            if let Some(record_path) = record {
                write(record_path, &locked_metadata);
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
        } => match remove_database_with_journal(&database_path) {
            Ok(()) => {
                if let Some(record_path) = record {
                    remove(record_path);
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
        },
    }
}

/// What:
/// `pub fn repair_and_report_cargo_global_cache()` checks Cargo's shared database before cargo runs and prints the one
/// line a deletion or refusal earned.
/// Why:
/// The shim calls this before it enters a private Cargo namespace,
/// and inside that namespace the private `.global-cache` belongs to that run and must not be read or locked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repairAndReportCargoGlobalCache(): void {
///   if (process.env.CARGO_SHADOW_PRIVATE_NAMESPACE_ACTIVE) return;
///   const home = cargoHomeFromEnvironment();
///   if (home === undefined) return;
///   const line = outcomeLine(repairCargoGlobalCache(home));
///   if (line !== undefined) console.error(line);
/// }
/// ```
pub fn repair_and_report_cargo_global_cache() {
    if crate::private_build_home::inside_private_namespace() {
        return;
    }
    // `let Some(..) else` binds the Cargo home when both variables allow one and returns otherwise.
    let Some(cargo_home) = cargo_home_from_environment() else {
        return;
    };
    let record: PathBuf = record_path(&cargo_home);
    let outcome: GlobalCacheOutcome = repair_cargo_global_cache_with_record(&cargo_home, Some(&record));
    // `if let Some(..)` prints only when the outcome earned a line.
    if let Some(line) = outcome_line(&outcome) {
        eprintln!("{line}");
    }
}

/// What:
/// `fn one_line(text: &str) -> String` turns every line break in SQLite's words into a space.
/// Why:
/// `PRAGMA quick_check` reports a damaged database in several lines,
/// and the shadow prints a deletion or refusal as exactly one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const oneLine = (text: string): string => text.replace(/[\r\n]/g, ' ');
/// ```
fn one_line(text: &str) -> String {
    // `String::new()` starts the owned one-line text with no characters.
    let mut cleaned: String = String::new();
    for character in text.chars() {
        if character == '\n' || character == '\r' {
            cleaned.push(' ');
        } else {
            cleaned.push(character);
        }
    }
    return cleaned;
}

/// What:
/// `pub fn outcome_line(outcome: &GlobalCacheOutcome) -> Option<String>` builds the one line a deletion or refusal prints.
/// Why:
/// A healthy or missing database prints nothing,
/// and every printed outcome has exactly one line in the shadow's own message style.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outcomeLine(outcome: GlobalCacheOutcome): string | undefined { ... }
/// ```
pub fn outcome_line(outcome: &GlobalCacheOutcome) -> Option<String> {
    // `match` picks the outcome arm and binds its fields.
    match outcome {
        GlobalCacheOutcome::Missing {
            ..
        }
        | GlobalCacheOutcome::Healthy {
            ..
        } => {
            return None;
        }
        GlobalCacheOutcome::Removed {
            database_path,
            reason,
        } => {
            // `format!` builds the one line from the path and SQLite's words,
            // and `Some` wraps it as the present value.
            return Some(format!(
                "cargo-shadow: removed damaged Cargo last-use database {}: SQLite said: {}",
                database_path.display(),
                one_line(reason)
            ));
        }
        GlobalCacheOutcome::Locked {
            database_path,
            lock_path,
        } => {
            return Some(format!(
                "{WARNING_LEAD}left Cargo last-use database {} in place: Cargo's lock {} is held, so Cargo may be running",
                database_path.display(),
                lock_path.display()
            ));
        }
        GlobalCacheOutcome::Busy {
            database_path,
            reason,
        } => {
            return Some(format!(
                "{WARNING_LEAD}left Cargo last-use database {} in place: SQLite said: {}",
                database_path.display(),
                one_line(reason)
            ));
        }
        GlobalCacheOutcome::Failed {
            database_path,
            reason,
        } => {
            return Some(format!(
                "{WARNING_LEAD}left Cargo last-use database {} in place: {}",
                database_path.display(),
                one_line(reason)
            ));
        }
    }
}

/// What:
/// `mod cargo_locks;` declares the helper that takes Cargo's two package-cache locks without waiting.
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
