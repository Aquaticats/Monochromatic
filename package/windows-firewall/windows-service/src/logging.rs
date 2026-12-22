//! Where a service's output goes.
//!
//! What:
//!     This module configures the `tracing` subscriber for the service.
//!     In a real service run it writes a daily-rolling file under `%ProgramData%\wfwc\logs\`,
//!     while `--console` mode writes to stdout instead.
//! Why:
//!     A service has no console,
//!     so anything written to stdout is discarded.
//!     The primary sink is therefore a daily-rolling file under `%ProgramData%\wfwc\logs\`,
//!     written by `tracing-appender` from a dedicated thread so a slow disk cannot stall a sweep.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // init(toConsole): configure a logger to stdout or a rolling file and return the flush guard.
//! ```

/// Import the rolling file appender and its rotation enum.
/// What:
///     `tracing_appender::rolling` is the file-writing layer of `tracing_appender`.
///     `RollingFileAppender` owns the file naming and rotation logic,
///     while `Rotation` selects the time unit that starts a new file,
///     here `Rotation::DAILY`.
/// Why:
///     The service runs for months,
///     so plain append-only logging would grow without bound.
///     A rolling appender gives one file per day and bounded retention without a helper process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createWriteStream } from 'node:fs';
/// ```
use tracing_appender::rolling::{
    RollingFileAppender,
    Rotation,
};

/// Import the filter that reads the log level from an environment variable.
/// What:
///     `EnvFilter` is `tracing_subscriber`'s directive parser.
///     It turns text such as `WFWC_LOG=debug` into a level filter for the subscriber.
///     Its sibling `LevelFilter` is a fixed level with no text syntax.
/// Why:
///     Operators need to raise logging for a diagnosis without rebuilding the service,
///     and the default `info` stays quiet enough to leave running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const level = process.env.WFWC_LOG ?? "info";
/// ```
use tracing_subscriber::EnvFilter;

/// Import the shared path helper that names the log directory.
/// What:
///     `wfwc_core::config_store::log_dir` returns the `PathBuf` under `%ProgramData%\wfwc\logs\`.
///     It is the same helper the rest of the firewall crates use for their data layout,
///     so the service and the CLI agree on one directory.
/// Why:
///     The service must write logs where the CLI's diagnostics know to look,
///     and reusing the helper keeps that path in one place rather than copied as a literal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { logDir } from '../core/configStore.ts';
/// ```
use wfwc_core::config_store;

/// What:
///     `LogGuard` keeps the `tracing_appender` worker guard alive for as long as the process runs.
///     It wraps an `Option<WorkerGuard>`,
///     where `Option` is Rust's optional value and `WorkerGuard` is the flush-and-join handle.
///     `Option` is used instead of `Result` because having no file writer in console mode is normal,
///     not an error.
/// Why:
///     Must be held for the process's lifetime.
///
///     `tracing-appender`'s non-blocking writer hands work to a background thread;
///     dropping this guard flushes and joins it.
///     Letting it drop early — the classic mistake is `let _ = init()` — silently discards every buffered line,
///     so the log looks empty exactly when something has gone wrong.
///
///     `Option` because console mode has no file writer to guard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LogGuard {
///   constructor(readonly workerGuard: WorkerGuard | undefined) {}
/// }
/// ```
pub struct LogGuard(
    /// What:
    ///     The tuple field holds the optional `WorkerGuard` that flushes the background log thread.
    ///     `WorkerGuard` is the owned handle from `tracing_appender`,
    ///     while `Option<WorkerGuard>`
    ///     uses `Option` rather than `Result` because console mode legitimately has no file worker.
    /// Why:
    ///     Keeping the guard inside the returned value makes the caller hold it,
    ///     and `#[allow(dead_code)]` stays because the field is never read,
    ///     only kept alive until the value is dropped at process exit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // The constructor field is enough; JS keeps it alive while the instance is referenced.
    /// ```
    #[allow(dead_code)]
    Option<tracing_appender::non_blocking::WorkerGuard>,
);

/// What:
///     `init` builds the service's tracing subscriber and returns the guard the caller must keep alive.
///     The `to_console` flag selects stdout instead of a file;
///     its sibling is the fixed `false` used under the SCM,
///     and `bool` is the same two-value type as TypeScript's `boolean`.
///     The return type is `LogGuard`,
///     which owns the optional flush guard.
/// Why:
///     The two entry points differ only in their sink,
///     so one function keeps the filter,
///     formatting and guard contract in one place.
///     It sets up logging.
///     Returns the guard the caller must keep alive.
///
///     In console mode this writes to stdout and never touches the log directory.
///     That is not just tidiness:
///     `%ProgramData%\wfwc` carries a protected ACL that grants unprivileged users read-only access,
///     so an unelevated `--console` run genuinely cannot create files there,
///     and trying would abort the process before it logged anything about why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function init(toConsole: boolean): LogGuard {
///   // Configure console or rolling-file logging and return the flush guard.
/// }
/// ```
pub fn init(to_console: bool) -> LogGuard {
    // WFWC_LOG overrides the level, e.g. `WFWC_LOG=debug`. Default is `info`,
    // which for this service means one line per sweep plus anything unusual —
    // quiet enough to leave running, loud enough to explain itself afterwards.
    // What:     `EnvFilter::try_from_env("WFWC_LOG")` reads and parses the environment variable.
    //           `.unwrap_or_else(...)` turns its `Err` into a fallback filter instead of panicking.
    //           The closure `|_|` ignores the parse error and `return`s `EnvFilter::new("info")`.
    // Why:      An operator's level must work without code changes,
    //           while an unset or malformed value must fall back to the safe default.
    // Gotcha:   `.unwrap_or_else` drops the parse error on purpose;
    //           the sibling `.unwrap_or` would compute the fallback eagerly even when parsing succeeded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const filter = parseEnvFilter(process.env.WFWC_LOG) ?? new EnvFilter("info");
    // ```
    let filter =
        EnvFilter::try_from_env("WFWC_LOG").unwrap_or_else(|_| return EnvFilter::new("info"));

    // What:     The builder is `tracing_subscriber`'s configured formatter.
    //           `.with_env_filter(filter)` installs the parsed filter.
    //           `.with_ansi(false)` disables terminal colour escapes in files.
    //           `.with_target(false)` omits the module path from each line.
    // Why:      The same chain builds the formatter for both sinks,
    //           and a log file should be plain text without terminal escape codes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const builder = fmt().withEnvFilter(filter).withAnsi(false).withTarget(false);
    // ```
    let builder = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_ansi(false)
        .with_target(false);

    // What:     `if to_console` selects stdout logging and ends the function early.
    //           `LogGuard(None)` constructs the tuple struct with `Option`'s absent `None` variant.
    // Why:      Console mode must not touch the log directory,
    //           and it has no `WorkerGuard` because stdout needs no background file flush.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (toConsole) { builder.init(); return new LogGuard(undefined); }
    // ```
    if to_console {
        // Install the console subscriber for the rest of the process.
        builder.init();
        // What:     `None` is the absent variant of `Option`, wrapped by `LogGuard`.
        // Why:      There is no file writer in console mode,
        //           so no `WorkerGuard` exists to flush.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new LogGuard(undefined);
        // ```
        return LogGuard(None);
    }

    // What:     `match file_writer()` runs the file sink's construction and inspects its `Option`.
    //           `Some((writer, guard))` destructures the present pair,
    //           and `None` is the absent case where the directory could not be opened.
    // Why:      Opening the log directory can fail,
    //           and a failed open must still leave the service running with stderr logging rather than abort.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = fileWriter();
    // if (opened !== undefined) { ... } else { ... }
    // ```
    match file_writer() {
        // The pair is the non-blocking writer plus the guard that keeps its worker thread alive.
        Some((writer, guard)) => {
            // Install the file subscriber using the non-blocking writer.
            builder.with_writer(writer).init();
            // What:     `Some(guard)` wraps the `WorkerGuard` in `Option` for `LogGuard`.
            // Why:      The caller must keep this guard until process exit,
            //           so it travels out in the returned value.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return new LogGuard(guard);
            // ```
            return LogGuard(Some(guard));
        }
        // The directory could not be opened; fall through to stderr-only logging.
        None => {
            // Under the SCM this goes nowhere, but a service that cannot write
            // its log must still reconcile the firewall. Losing logs is bad;
            // refusing to run is worse, and panicking during service start is
            // worst of all — the SCM reports only an opaque failure code.
            // Install the fallback subscriber before logging the reason to stderr.
            builder.init();
            // What:     `tracing::error!` writes one structured error line to the fallback subscriber.
            // Why:      The log file is unavailable,
            //           so the failure reason has to go wherever the subscriber still writes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.error(`could not open the log directory ${logDir()}; continuing without file logging`);
            // ```
            tracing::error!(
                "could not open the log directory {}; continuing without file logging",
                config_store::log_dir().display()
            );
            // What:     `LogGuard(None)` returns the absent optional guard.
            // Why:      No file writer was opened,
            //           so there is nothing for the caller to flush when the service ends.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return new LogGuard(undefined);
            // ```
            return LogGuard(None);
        }
    }
}

/// What:
///     `file_writer` opens today's rolling log file and builds the non-blocking writer pair.
///     It returns `Option<(NonBlocking, WorkerGuard)>`,
///     where `Option` is Rust's optional value and the tuple carries the writer and its flush guard.
///     `Option` is used instead of `Result` because a failure is logged by the caller and then ignored.
/// Why:
///     Separating construction from subscriber setup keeps `init` readable,
///     and returning the guard lets the caller hold it for the whole process lifetime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileWriter(): [NonBlocking, WorkerGuard] | undefined {
///   // Create the log directory and rolling appender, or return undefined on failure.
/// }
/// ```
fn file_writer() -> Option<(
    tracing_appender::non_blocking::NonBlocking,
    tracing_appender::non_blocking::WorkerGuard,
)> {
    // Ask the shared config helper for the log directory path.
    let dir = config_store::log_dir();
    // What:     `std::fs::create_dir_all(&dir)` creates the directory and its parents if missing.
    //           `&dir` borrows the `PathBuf` read-only as a `&Path`.
    //           `.ok()` turns the `Result` into an `Option`, discarding the io error.
    //           `?` returns `None` from `file_writer` when the call failed or the option was empty.
    // Why:      A missing log directory is the expected failure under an unelevated `--console` or a missing ACL,
    //           and `init` already has a fallback path for that case.
    // Gotcha:   `.ok()` deliberately throws away the io error,
    //           so the caller logs only that the directory could not be opened;
    //           `?` keeps the function's `Option` return type rather than panicking.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { mkdirSync(dir, { recursive: true }); } catch { return undefined; }
    // ```
    std::fs::create_dir_all(&dir).ok()?;

    // `builder().build()` returns a Result; the `rolling::daily` shorthand
    // panics instead, which is unacceptable at service start.
    // What:     `RollingFileAppender::builder()` starts a checked appender configuration.
    //           `.rotation(Rotation::DAILY)` starts a new file each day.
    //           `.filename_prefix("wfwc-svc")` and `.filename_suffix("log")` name the files.
    //           `.max_log_files(14)` keeps only the newest fourteen files.
    //           `.build(&dir)` creates the appender or returns an error, and `.ok()?` converts that failure to `None`.
    // Why:      Logging must not fill the disk over months,
    //           and a start-time panic would leave the SCM with an opaque failure code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const appender = rollingFileAppender({ rotation: 'daily', prefix: 'wfwc-svc', suffix: 'log', maxFiles: 14, dir });
    // if (appender === undefined) return undefined;
    // ```
    let appender = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("wfwc-svc")
        .filename_suffix("log")
        // Bounded so an unattended service cannot fill the disk over months.
        .max_log_files(14)
        .build(&dir)
        .ok()?;

    // What:     `tracing_appender::non_blocking(appender)` wraps the appender in a background worker thread.
    //           `Some(...)` wraps the writer and guard pair as the present `Option` value.
    // Why:      A slow disk must not stall a firewall sweep,
    //           and the worker guard is returned beside the writer so the caller can keep it alive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return nonBlocking(appender);
    // ```
    return Some(tracing_appender::non_blocking(appender));
}
