//! What:
//! Asks SQLite read-only whether Cargo's last-use database is sound,
//! damaged or busy.
//! Why:
//! SQLite's own verdict is the only one that decides deletion,
//! and a read-only connection changes nothing in the database file.
//! A read-only refusal such as `SQLITE_READONLY` is reported as a non-damage failure,
//! never turned into a read-write open that could roll a journal into the database.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // global-cache-repair/database-check.ts
//! export function assessDatabase(databasePath: string): DatabaseAssessment;
//! ```

/// What:
/// `use rusqlite::{Connection, Error as SqliteError, ErrorCode, OpenFlags};` imports the SQLite wrapper's connection,
/// error type,
/// error-code enum and open flags.
/// Why:
/// SQLite is the only judge of whether the database is damaged,
/// busy or healthy,
/// and its error code says which of those the file is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DatabaseSync } from 'node:sqlite';
/// ```
use rusqlite::{
    Connection,
    Error as SqliteError,
    ErrorCode,
    OpenFlags,
};
/// What:
/// `use std::path::Path;` imports the borrowed path type.
/// Why:
/// The assessment takes the database's path and gives it to SQLite's open call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::Path;
/// What:
/// `use std::time::Duration;` imports a span of time.
/// Why:
/// SQLite's busy wait is set to zero so a locked database answers at once instead of holding cargo back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a number of milliseconds
/// ```
use std::time::Duration;

/// What an assessment of an existing database found.
/// Why:
/// The outer check needs only the cases of an existing file,
/// not the missing case it answers before taking locks.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum DatabaseAssessment {
    /// SQLite's quick check said the database is sound.
    Healthy,
    /// SQLite said the file is corrupt or is not a database.
    Damaged {
        /// SQLite's own words and code.
        reason: String,
    },
    /// SQLite said another connection holds the database.
    Busy {
        /// SQLite's own words and code.
        reason: String,
    },
    /// SQLite or this process could not finish the check.
    Failed {
        /// What failed.
        reason: String,
    },
}

/// What:
/// `pub(super) fn assess_database(database_path: &Path) -> DatabaseAssessment` asks SQLite read-only whether the
/// database is sound,
/// damaged or busy.
/// Why:
/// SQLite's own verdict is the only one that decides deletion,
/// and a read-only connection changes nothing in the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assessDatabase(databasePath: string): DatabaseAssessment {
///   const db = openReadOnly(databasePath, 0);
///   const rows = db.prepare('PRAGMA quick_check').all();
///   if (rows.every((row) => row === 'ok')) return { kind: 'healthy' };
/// }
/// ```
pub(super) fn assess_database(database_path: &Path) -> DatabaseAssessment {
    // `SQLITE_OPEN_READ_ONLY` opens the file without writing it;
    // `SQLITE_OPEN_NO_MUTEX` is enough because this connection stays on one thread.
    let read_only_flags: OpenFlags =
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    // `match` turns the read-only check into its verdict or passes the SQLite error to classification.
    match run_quick_check(database_path, read_only_flags) {
        Ok(assessment) => {
            return assessment;
        }
        Err(error) => {
            return classify_sqlite_error(error);
        }
    }
}

/// What:
/// `fn run_quick_check(database_path: &Path, flags: OpenFlags) -> Result<DatabaseAssessment, SqliteError>` opens one
/// connection and runs `PRAGMA quick_check` on it.
/// Why:
/// The check keeps SQLite errors separate from verdicts so the caller can classify every SQLite failure in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runQuickCheck(path: string, flags: number): DatabaseAssessment {
///   const db = open(path, flags);
///   db.busy_timeout(0);
///   const rows = db.prepare('PRAGMA quick_check').all();
///   if (rows.every((row) => row === 'ok')) return { kind: 'healthy' };
/// }
/// ```
fn run_quick_check(
    database_path: &Path,
    flags: OpenFlags,
) -> Result<DatabaseAssessment, SqliteError> {
    // `open_with_flags` asks SQLite for a connection with the chosen flags.
    let connection: Connection = Connection::open_with_flags(database_path, flags)?;
    // `busy_timeout` with zero makes a locked database answer at once instead of waiting.
    connection.busy_timeout(Duration::ZERO)?;
    // `prepare` asks SQLite to compile the quick-check statement, which reads the schema.
    let mut statement = connection.prepare("PRAGMA quick_check")?;
    // `query` runs the statement with no bound parameters and returns its rows.
    let mut rows = statement.query([])?;
    let mut saw_row: bool = false;
    // `loop` reads rows until the statement ends or a row other than `ok` appears.
    loop {
        // `next` advances to the next row or the end of the statement.
        let row: &rusqlite::Row<'_> = match rows.next()? {
            Some(found) => found,
            None => {
                break;
            }
        };
        saw_row = true;
        // `get(0)` reads the first column of the row as owned text.
        let word: String = row.get(0)?;
        if word != "ok" {
            return Ok(DatabaseAssessment::Damaged {
                reason: format!("quick_check returned: {word}"),
            });
        }
    }
    if !saw_row {
        return Ok(DatabaseAssessment::Failed {
            reason: String::from("PRAGMA quick_check returned no rows"),
        });
    }
    return Ok(DatabaseAssessment::Healthy);
}

/// What:
/// `pub(super) fn classify_sqlite_error(error: SqliteError) -> DatabaseAssessment` turns a SQLite error into damage,
/// busy or another failure.
/// Why:
/// Only `SQLITE_CORRUPT` and `SQLITE_NOTADB` justify deletion,
/// and `SQLITE_BUSY` and `SQLITE_LOCKED` are a database another connection is using;
/// every other SQLite error leaves the database in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function classifySqliteError(error: unknown): DatabaseAssessment {
///   const code = error.errcode & 0xff;
///   if (code === 11 || code === 26) return { kind: 'damaged', reason: ... };
///   if (code === 5 || code === 6) return { kind: 'busy', reason: ... };
///   return { kind: 'failed', reason: ... };
/// }
/// ```
pub(super) fn classify_sqlite_error(error: SqliteError) -> DatabaseAssessment {
    // `if let` extracts the failure code and SQLite's optional words from the error.
    if let SqliteError::SqliteFailure(failure, detail) = &error {
        // `detail` carries SQLite's own message when it supplied one;
        // `.clone()` copies that borrowed text into an owned `String`.
        let words: String = match detail {
            Some(text) => text.clone(),
            None => error.to_string(),
        };
        // `sqlite_code_name` names the primary code this package reports.
        let reason: String = format!("{words} ({})", sqlite_code_name(failure.code));
        // `match` sends damage to deletion, busy to a refusal and every other code to a failure.
        match failure.code {
            ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase => {
                return DatabaseAssessment::Damaged {
                    reason,
                };
            }
            ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked => {
                return DatabaseAssessment::Busy {
                    reason,
                };
            }
            _ => {
                return DatabaseAssessment::Failed {
                    reason,
                };
            }
        }
    }
    return DatabaseAssessment::Failed {
        reason: error.to_string(),
    };
}

/// What:
/// `fn sqlite_code_name(code: ErrorCode) -> &'static str` names one SQLite primary error code in the words SQLite uses.
/// Why:
/// A person and a control read which code judged the database,
/// and every `ErrorCode` variant has its SQLite macro name rather than a catch-all label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sqliteCodeName = (code: ErrorCode): string => SQLITE_NAMES[code];
/// ```
fn sqlite_code_name(code: ErrorCode) -> &'static str {
    // `match` maps every primary code variant to its SQLite macro name.
    match code {
        ErrorCode::InternalMalfunction => {
            return "SQLITE_INTERNAL";
        }
        ErrorCode::PermissionDenied => {
            return "SQLITE_PERM";
        }
        ErrorCode::OperationAborted => {
            return "SQLITE_ABORT";
        }
        ErrorCode::DatabaseBusy => {
            return "SQLITE_BUSY";
        }
        ErrorCode::DatabaseLocked => {
            return "SQLITE_LOCKED";
        }
        ErrorCode::OutOfMemory => {
            return "SQLITE_NOMEM";
        }
        ErrorCode::ReadOnly => {
            return "SQLITE_READONLY";
        }
        ErrorCode::OperationInterrupted => {
            return "SQLITE_INTERRUPT";
        }
        ErrorCode::SystemIoFailure => {
            return "SQLITE_IOERR";
        }
        ErrorCode::DatabaseCorrupt => {
            return "SQLITE_CORRUPT";
        }
        ErrorCode::NotFound => {
            return "SQLITE_NOTFOUND";
        }
        ErrorCode::DiskFull => {
            return "SQLITE_FULL";
        }
        ErrorCode::CannotOpen => {
            return "SQLITE_CANTOPEN";
        }
        ErrorCode::FileLockingProtocolFailed => {
            return "SQLITE_PROTOCOL";
        }
        ErrorCode::SchemaChanged => {
            return "SQLITE_SCHEMA";
        }
        ErrorCode::TooBig => {
            return "SQLITE_TOOBIG";
        }
        ErrorCode::ConstraintViolation => {
            return "SQLITE_CONSTRAINT";
        }
        ErrorCode::TypeMismatch => {
            return "SQLITE_MISMATCH";
        }
        ErrorCode::ApiMisuse => {
            return "SQLITE_MISUSE";
        }
        ErrorCode::NoLargeFileSupport => {
            return "SQLITE_NOLFS";
        }
        ErrorCode::AuthorizationForStatementDenied => {
            return "SQLITE_AUTH";
        }
        ErrorCode::ParameterOutOfRange => {
            return "SQLITE_RANGE";
        }
        ErrorCode::NotADatabase => {
            return "SQLITE_NOTADB";
        }
        ErrorCode::Unknown => {
            return "SQLITE_ERROR";
        }
        _ => {
            return "SQLITE_UNKNOWN";
        }
    }
}
