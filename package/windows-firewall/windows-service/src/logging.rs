//! Where a service's output goes.
//!
//! A service has no console,
//! so anything written to stdout is discarded.
//! The primary sink is therefore a daily-rolling file under
//! `%ProgramData%\wfwc\logs\`,
//! written by `tracing-appender` from a dedicated
//! thread so a slow disk cannot stall a sweep.

use tracing_appender::rolling::{
    RollingFileAppender,
    Rotation,
};
use tracing_subscriber::EnvFilter;
use wfwc_core::config_store;

/// Must be held for the process's lifetime.
///
/// `tracing-appender`'s non-blocking writer hands work to a background thread;
/// dropping this guard flushes and joins it.
/// Letting it drop early — the classic
/// mistake is `let _ = init()` — silently discards every buffered line,
/// so the log looks empty exactly when something has gone wrong.
///
/// `Option` because console mode has no file writer to guard.
pub struct LogGuard(#[allow(dead_code)] Option<tracing_appender::non_blocking::WorkerGuard>);

/// Set up logging.
/// Returns the guard the caller must keep alive.
///
/// In console mode this writes to stdout and never touches the log directory.
/// That is not just tidiness:
/// `%ProgramData%\wfwc` carries a protected ACL that
/// grants unprivileged users read-only access,
/// so an unelevated `--console` run
/// genuinely cannot create files there,
/// and trying would abort the process
/// before it logged anything about why.
pub fn init(to_console: bool) -> LogGuard {
    // WFWC_LOG overrides the level, e.g. `WFWC_LOG=debug`. Default is `info`,
    // which for this service means one line per sweep plus anything unusual —
    // quiet enough to leave running, loud enough to explain itself afterwards.
    let filter =
        EnvFilter::try_from_env("WFWC_LOG").unwrap_or_else(|_| return EnvFilter::new("info"));

    let builder = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_ansi(false)
        .with_target(false);

    if to_console {
        builder.init();
        return LogGuard(None);
    }

    match file_writer() {
        Some((writer, guard)) => {
            builder.with_writer(writer).init();
            return LogGuard(Some(guard));
        }
        None => {
            // Under the SCM this goes nowhere, but a service that cannot write
            // its log must still reconcile the firewall. Losing logs is bad;
            // refusing to run is worse, and panicking during service start is
            // worst of all — the SCM reports only an opaque failure code.
            builder.init();
            tracing::error!(
                "could not open the log directory {}; continuing without file logging",
                config_store::log_dir().display()
            );
            return LogGuard(None);
        }
    }
}

fn file_writer() -> Option<(
    tracing_appender::non_blocking::NonBlocking,
    tracing_appender::non_blocking::WorkerGuard,
)> {
    let dir = config_store::log_dir();
    std::fs::create_dir_all(&dir).ok()?;

    // `builder().build()` returns a Result; the `rolling::daily` shorthand
    // panics instead, which is unacceptable at service start.
    let appender = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("wfwc-svc")
        .filename_suffix("log")
        // Bounded so an unattended service cannot fill the disk over months.
        .max_log_files(14)
        .build(&dir)
        .ok()?;

    return Some(tracing_appender::non_blocking(appender));
}
