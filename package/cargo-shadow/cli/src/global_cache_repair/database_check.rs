//! What:
//! Asks SQLite read-only whether Cargo's last-use database is sound,
//! damaged or busy.
//! Why:
//! SQLite's own verdict is the only one that decides deletion,
//! and a read-only connection changes nothing in the database file.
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
    // `match` turns a readable check into its verdict and retries only a read-only refusal,
    // which SQLite returns when a rollback journal needs recovery before it can read the database.
    match run_quick_check(database_path, read_only_flags) {
        Ok(assessment) => {
            return assessment;
        }
        Err(error) if is_read_only_error(&error) => {
            // `SQLITE_OPEN_READ_WRITE` lets SQLite recover a rollback journal while Cargo's locks are held.
            // It has no create flag, so a database that went away is still refused rather than made.
            let read_write_flags: OpenFlags =
                OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
            // `match` turns the retried check into its verdict or a classified failure.
            match run_quick_check(database_path, read_write_flags) {
                Ok(assessment) => {
                    return assessment;
                }
                Err(retry_error) => {
                    return classify_sqlite_error(retry_error);
                }
            }
        }
        Err(error) => {
            return classify_sqlite_error(error);
        }
    }
}

/// What:
/// `fn is_read_only_error(error: &SqliteError) -> bool` says whether SQLite refused because the connection was read-only.
/// Why:
/// That refusal means a rollback journal needs recovery before the database can be read,
/// and the shadow may retry with a read-write connection while it holds Cargo's locks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isReadOnlyError(error: unknown): boolean {
///   return error?.errcode & 0xff === 8;
/// }
/// ```
fn is_read_only_error(error: &SqliteError) -> bool {
    // `if let` extracts SQLite's failure code from the error.
    if let SqliteError::SqliteFailure(failure, _) = error {
        return failure.code == ErrorCode::ReadOnly;
    }
    return false;
}

/// What:
/// `fn run_quick_check(database_path: &Path, flags: OpenFlags) -> Result<DatabaseAssessment, SqliteError>` opens one
/// connection and runs `PRAGMA quick_check` on it.
/// Why:
/// The read-only check and its read-write retry share the same query,
/// so the verdict cannot differ between them except for the journal recovery the retry allows.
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
/// `fn classify_sqlite_error(error: SqliteError) -> DatabaseAssessment` turns a SQLite error into damage,
/// busy or another failure.
/// Why:
/// Only `SQLITE_CORRUPT` and `SQLITE_NOTADB` justify deletion,
/// and `SQLITE_BUSY` and `SQLITE_LOCKED` are a database another connection is using.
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
fn classify_sqlite_error(error: SqliteError) -> DatabaseAssessment {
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
/// and the named codes come from the `ErrorCode` variants SQLite defines.
fn sqlite_code_name(code: ErrorCode) -> &'static str {
    // `match` maps each known primary code to its SQLite macro name.
    match code {
        ErrorCode::DatabaseCorrupt => {
            return "SQLITE_CORRUPT";
        }
        ErrorCode::NotADatabase => {
            return "SQLITE_NOTADB";
        }
        ErrorCode::DatabaseBusy => {
            return "SQLITE_BUSY";
        }
        ErrorCode::DatabaseLocked => {
            return "SQLITE_LOCKED";
        }
        ErrorCode::CannotOpen => {
            return "SQLITE_CANTOPEN";
        }
        ErrorCode::ReadOnly => {
            return "SQLITE_READONLY";
        }
        ErrorCode::SystemIoFailure => {
            return "SQLITE_IOERR";
        }
        _ => {
            return "SQLITE_ERROR";
        }
    }
}
