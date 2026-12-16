//! What:
//!  entry point;
//!  boots a QGuiApplication + QQmlApplicationEngine and loads the QML UI.
//! Why:
//!  cxx-qt requires a QGuiApplication before any QObject exists;
//!  the engine then loads the qrc-embedded QML,
//!  which instantiates the Rust `AppBridge` QObject.
//!  This minimal shell proves the Rust <-> Qt/QtQuick pipeline and a native Wayland window before the
//!      directory model and drag-and-drop handlers land.

/// What:
///  the cxx-qt bridge module holding the app's root QObject.
/// Why:
///  declared here (not a separate lib) because this is a binary crate;
///  build.rs points at the same file so the C++ shim is generated.
pub mod cxxqt_object;

/// What:
///  Qt-to-tracing logging bridge (forwards Qt's own messages off-thread).
/// Why:
///  keeps Qt-internal logs off the synchronous default handler;
///  see qt_log.rs.
mod qt_log;

use std::{
    env::VarError,
    ffi::{c_int, c_void},
    fmt,
    io::Write,
    process::ExitCode,
};

use cxx::UniquePtr;
use cxx_qt_lib::{
    QGuiApplication,
    QQmlApplicationEngine,
    QUrl,
};
use tracing_appender::non_blocking::{
    ErrorCounter,
    NonBlocking,
    NonBlockingBuilder,
    WorkerGuard,
};
use tracing_subscriber::EnvFilter;

/// What:
///  the qrc URL of the QML entry file, produced by build.rs from the module URI.
/// Why:
///  keeps the module URI in one place instead of copying it into main.rs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QML_ENTRY_URL: string = process.env.FMQT_QML_ENTRY_URL!;
/// ```
const QML_ENTRY_URL: &str = env!("FMQT_QML_ENTRY_URL");

// What:     the C++ shim in src/qt_boot.cpp that checks engine.rootObjects().
// Why:      cxx-qt-lib 0.10.0 does not expose rootObjects(), so startup asks C++ directly.
//
// In TS you'd write (pseudocode):
// ```ts
// declare function fmqt_qml_engine_has_root_objects(engine: unknown): number;
// ```
unsafe extern "C" {
    // What:     return 1 when the engine has a root QML object, 0 when it has none or is null.
    // Why:      main can turn a failed load into a non-zero exit instead of a windowless process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function fmqt_qml_engine_has_root_objects(engine: unknown): number;
    // ```
    fn fmqt_qml_engine_has_root_objects(engine: *const c_void) -> c_int;
}

/// What:
///  reasons the GUI startup stops before the event loop.
/// Why:
///  main logs one plain diagnostic naming the failed piece and returns a failure status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartupError =
///   | { kind: 'nullHandle'; name: string }
///   | { kind: 'qmlLoadedNoRoot'; url: string };
/// ```
#[derive(Debug)]
enum StartupError {
    /// What:
    ///  a Qt constructor returned a null pointer for the named object.
    /// Why:
    ///  continuing would either run without a window or exit successfully having shown nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'nullHandle'; name: string }
    /// ```
    NullHandle(&'static str),
    /// What:
    ///  loading the QML entry URL produced no root object.
    /// Why:
    ///  names the affected qrc URL so a bad QML path or module URI is reported plainly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'qmlLoadedNoRoot'; url: string }
    /// ```
    QmlLoadedNoRoot {
        /// What:
        ///  the qrc URL that was loaded.
        /// Why:
        ///  the diagnostic tells the reader which URL failed to produce a window.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// url: string
        /// ```
        url: String,
    },
}

/// What:
///  human-readable startup failure text for the log.
/// Why:
///  callers print one complete sentence naming the failed input and what happens next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function formatStartupError(error: StartupError): string;
/// ```
impl fmt::Display for StartupError {
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            Self::NullHandle(name) => {
                return write!(
                    formatter,
                    "{name} construction returned a null pointer, so the application could not start. \
                     The system may be out of memory; the application is exiting with a failure status."
                );
            },
            Self::QmlLoadedNoRoot { url } => {
                return write!(
                    formatter,
                    "The QML component at {url} loaded no root object, so no window was created. \
                     Check the Qt warnings above for the QML syntax or module URI error; \
                     the application is exiting with a failure status."
                );
            },
        }
    }
}

/// What:
///  guard for the non-blocking tracing writer and its dropped-line counter.
/// Why:
///  flushing the worker first and then reporting drops makes a stalled log sink visible at exit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LogGuard {
///   worker: WorkerGuard;
///   droppedLines: ErrorCounter;
///   [Symbol.dispose]() { flush(worker); reportIfNonZero(droppedLines); }
/// }
/// ```
struct LogGuard {
    /// What:
    ///  the tracing-appender worker guard, dropped before the drop count is read.
    /// Why:
    ///  dropping it drains queued lines so the count reflects every attempted send.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// worker: WorkerGuard | null
    /// ```
    worker: Option<WorkerGuard>,
    /// What:
    ///  the counter tracing-appender increments when a lossy send is dropped.
    /// Why:
    ///  reading it at shutdown turns silent drops into a diagnostic line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// droppedLines: ErrorCounter
    /// ```
    dropped_lines: ErrorCounter,
}

/// What:
///  flush the log worker, then report how many lines were dropped if any.
/// Why:
///  a stalled stderr must not make the loss invisible when the app exits normally.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// dispose() {
///   this.worker = null; // flush queued lines
///   const dropped = this.droppedLines.droppedLines();
///   if (dropped > 0) eprintln(`... ${dropped} log lines were dropped ...`);
/// }
/// ```
impl Drop for LogGuard {
    fn drop(&mut self) {
        // What:     drop the worker guard before reading the drop counter.
        // Why:      its destructor flushes the queue and stops the worker thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.worker = null;
        // ```
        drop(self.worker.take());
        // What:     read how many log lines tracing-appender refused to queue.
        // Why:      only a positive count needs a shutdown diagnostic.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const dropped = this.droppedLines.droppedLines();
        // ```
        let dropped = self.dropped_lines.dropped_lines();
        if dropped > 0 {
            // What:     write the dropped-line count directly to stderr.
            // Why:      this runs after the worker stopped, so tracing itself cannot carry it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.error(`${dropped} log lines were dropped ...`);
            // ```
            let _ = writeln!(
                std::io::stderr(),
                "file-manager-qt: {dropped} log lines were dropped because the log sink could not keep up"
            );
        }
    }
}

/// What:
///  resolve the EnvFilter from the RUST_LOG environment value.
/// Why:
///  an invalid RUST_LOG falls back to info with a warning naming the value and parse error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveLogFilter(raw: string | null): [EnvFilter, string | null]
/// ```
fn resolve_log_filter(
    rust_log: Result<String, VarError>,
) -> (EnvFilter, Option<String>) {
    match rust_log {
        Ok(value) => {
            match EnvFilter::try_new(&value) {
                Ok(filter) => return (filter, None),
                Err(error) => {
                    // What:     build a warning that keeps both the bad value and the parser error.
                    // Why:      a reader can correct RUST_LOG without guessing which directive failed.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const warning = `warning: ignoring invalid RUST_LOG=${JSON.stringify(value)}: ${error}; using info filter`;
                    // ```
                    let warning = format!(
                        "warning: ignoring invalid RUST_LOG={value:?}: {error}; using info filter"
                    );
                    return (EnvFilter::new("info"), Some(warning));
                },
            }
        },
        Err(VarError::NotPresent) => return (EnvFilter::new("info"), None),
        Err(VarError::NotUnicode(_)) => {
            // What:     warn when RUST_LOG exists but is not valid UTF-8.
            // Why:      a malformed setting must not silently degrade to the info filter.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [new EnvFilter('info'), 'warning: RUST_LOG is not valid Unicode; using info filter'];
            // ```
            let warning = String::from(
                "warning: RUST_LOG is not valid Unicode; using info filter",
            );
            return (EnvFilter::new("info"), Some(warning));
        },
    }
}

/// What:
///  build the lossy non-blocking writer and its guard with explicit bounds.
/// Why:
///  the app never stalls its UI thread on stderr, but keeps the drop counter to report losses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildLogWriter(sink: Writer, limit: number): [NonBlocking, LogGuard]
/// ```
fn build_log_writer<W: Write + Send + 'static>(
    sink: W,
    buffered_lines_limit: usize,
) -> (NonBlocking, LogGuard) {
    // What:     build the writer with an explicit lossy policy and line limit.
    // Why:      logging stays off the UI thread, and drops can be counted and reported.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [writer, worker] = NonBlockingBuilder.default()
    //   .lossy(true).bufferedLinesLimit(limit).threadName('file-manager-qt-log').finish(sink);
    // ```
    let (writer, worker) = NonBlockingBuilder::default()
        .lossy(true)
        .buffered_lines_limit(buffered_lines_limit)
        .thread_name("file-manager-qt-log")
        .finish(sink);
    // What:     clone the counter handle before moving the writer into tracing.
    // Why:      the guard reads this handle at shutdown to report dropped lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const droppedLines = writer.errorCounter();
    // ```
    let dropped_lines = writer.error_counter();
    // What:     combine the worker guard and counter into one shutdown guard.
    // Why:      the worker flushes first, then the drop count is reported.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [writer, { worker, droppedLines }];
    // ```
    return (writer, LogGuard {
        worker: Some(worker),
        dropped_lines,
    });
}

/// What:
///  install the process-wide non-blocking tracing subscriber and return its guard.
/// Why:
///  the app logs extensively (repo LOG rule);
///  tracing-appender's NonBlocking writer drains to stderr on a dedicated thread,
///  so logging never blocks the UI/render thread.
///  The returned guard must outlive all logging:
///  dropping it flushes buffered lines, stops the worker, and reports dropped-line losses.
///  The writer is explicitly lossy so a stalled stderr never stalls the UI thread;
///  the trade-off is that lines are dropped when the buffer fills, and the guard reports
///  that count at controlled exit. An abrupt abort loses queued lines; Qt fatal messages
///  bypass this sink and are written synchronously by qt_log.rs.
///  RUST_LOG overrides the default `info` filter, and an invalid value is reported before
///  the info fallback is installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setupTracing(): LogGuard {
///   const [writer, guard] = buildLogWriter(stderr, DEFAULT_BUFFERED_LINES_LIMIT);
///   const [filter, warning] = resolveLogFilter(process.env.RUST_LOG);
///   if (warning) console.error(warning);
///   tracingSubscriber.fmt().withEnvFilter(filter).withWriter(writer).init();
///   return guard;
/// }
/// ```
fn setup_tracing() -> LogGuard {
    // What:     build the bounded lossy writer with the library's default line limit.
    // Why:      keeps the hot path non-blocking while preserving a drop counter.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [writer, guard] = buildLogWriter(stderr, DEFAULT_BUFFERED_LINES_LIMIT);
    // ```
    let (writer, guard) = build_log_writer(
        std::io::stderr(),
        tracing_appender::non_blocking::DEFAULT_BUFFERED_LINES_LIMIT,
    );
    // What:     resolve RUST_LOG and keep any fallback reason as plain text.
    // Why:      malformed user input is reported instead of silently becoming info.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [filter, warning] = resolveLogFilter(process.env.RUST_LOG);
    // ```
    let (filter, fallback_warning) = resolve_log_filter(std::env::var(EnvFilter::DEFAULT_ENV));
    if let Some(warning) = fallback_warning {
        // What:     write the fallback warning before installing the subscriber.
        // Why:      it must appear even when the selected filter would hide warnings.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(warning);
        // ```
        eprintln!("{warning}");
    }
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(writer)
        .init();
    return guard;
}

/// What:
///  load one QML URL into the engine and require at least one root object.
/// Why:
///  QQmlApplicationEngine::load returns nothing, so an empty root list is the only
///  signal that a bad path, syntax error, or module rename produced no window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadQml(engine: QQmlApplicationEngine, url: string): void {
///   engine.load(url);
///   if (!engine.rootObjects().length) throw { kind: 'qmlLoadedNoRoot', url };
/// }
/// ```
fn load_qml(
    engine: &mut UniquePtr<QQmlApplicationEngine>,
    url: &str,
) -> Result<(), StartupError> {
    // What:     borrow the pinned engine to call its void load method.
    // Why:      a null engine is an explicit startup failure, never silently skipped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const qmlEngine = engine ?? throw { kind: 'nullHandle', name: 'QQmlApplicationEngine' };
    // ```
    let Some(qml_engine) = engine.as_mut() else {
        return Err(StartupError::NullHandle("QQmlApplicationEngine"));
    };
    qml_engine.load(&QUrl::from(url));
    // What:     ask the C++ shim whether the engine holds any root object.
    // Why:      a non-empty list means the QML component loaded and created its window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hasRootObjects = fmqt_qml_engine_has_root_objects(engine.as_ptr()) !== 0;
    // ```
    let has_root_objects = unsafe {
        // SAFETY: engine is still alive here and the C++ shim only reads rootObjects().
        fmqt_qml_engine_has_root_objects(engine.as_ptr().cast()) != 0
    };
    if !has_root_objects {
        // What:     return the URL-bearing failure for an empty root-object list.
        // Why:      main logs it and exits non-zero instead of running without a window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'qmlLoadedNoRoot', url };
        // ```
        return Err(StartupError::QmlLoadedNoRoot {
            url: String::from(url),
        });
    }
    return Ok(());
}

/// What:
///  build the Qt application and QML engine, load the UI, and run the event loop.
/// Why:
///  `QGuiApplication` owns the platform integration (the Wayland QPA plugin on this KWin session);
///  `QQmlApplicationEngine::load` resolves the module URI to the qrc path that build.rs embedded;
///  `exec` blocks until the last window closes, and its status is returned to the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startGui(app: UniquePtr<QGuiApplication>, engine: UniquePtr<QQmlApplicationEngine>, url: string): ExitCode {
///   if (!app || !engine) throw ...;
///   loadQml(engine, url);
///   return exec(app);
/// }
/// ```
fn start_gui_with_url(
    mut app: UniquePtr<QGuiApplication>,
    mut engine: UniquePtr<QQmlApplicationEngine>,
    url: &str,
) -> Result<ExitCode, StartupError> {
    // What:     check both constructors' null handles before touching either pointer.
    // Why:      a null app once exited 0 silently and a null engine ran an empty windowless loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (app == null && engine == null) throw nullHandle('QGuiApplication and QQmlApplicationEngine');
    // if (app == null) throw nullHandle('QGuiApplication');
    // if (engine == null) throw nullHandle('QQmlApplicationEngine');
    // ```
    if app.is_null() {
        if engine.is_null() {
            return Err(StartupError::NullHandle(
                "QGuiApplication and QQmlApplicationEngine",
            ));
        }
        return Err(StartupError::NullHandle("QGuiApplication"));
    }
    if engine.is_null() {
        return Err(StartupError::NullHandle("QQmlApplicationEngine"));
    }
    // What:     load the QML entry URL and require a root object.
    // Why:      a failed load stops here with a named failure instead of entering exec.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // loadQml(engine, url);
    // ```
    load_qml(&mut engine, url)?;
    // What:     borrow the pinned application to enter its event loop.
    // Why:      exec blocks until the last window closes and returns Qt's exit status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const guiApp = app ?? throw nullHandle('QGuiApplication');
    // ```
    let Some(gui_app) = app.as_mut() else {
        return Err(StartupError::NullHandle("QGuiApplication"));
    };
    // What:     run the Qt event loop and capture its integer status.
    // Why:      the status must become the process exit code instead of being discarded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = guiApp.exec();
    // ```
    let status = gui_app.exec();
    if status == 0 {
        return Ok(ExitCode::SUCCESS);
    }
    // What:     map a non-zero Qt status into a valid process exit code.
    // Why:      ExitCode accepts only a byte, so clamp out-of-range values to 1.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ExitCode.from(status >= 0 && status <= 255 ? status : 1);
    // ```
    let exit_code = u8::try_from(status).unwrap_or(1);
    return Ok(ExitCode::from(exit_code));
}

/// What:
///  load the compiled QML entry URL from build.rs.
/// Why:
///  keeps main.rs free of a second hand-written copy of the module URI.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startGui(app, engine): ExitCode {
///   return startGuiWithUrl(app, engine, QML_ENTRY_URL);
/// }
/// ```
fn start_gui(
    app: UniquePtr<QGuiApplication>,
    engine: UniquePtr<QQmlApplicationEngine>,
) -> Result<ExitCode, StartupError> {
    return start_gui_with_url(app, engine, QML_ENTRY_URL);
}

/// What:
///  log a startup error and turn it into a failure exit status.
/// Why:
///  both null handles and a QML load failure reach the terminal with one diagnostic and non-zero exit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishStartup(result: Result<ExitCode, StartupError>): ExitCode {
///   if (result.ok) return result.value;
///   tracing.error(`${result.error}`);
///   return ExitCode.FAILURE;
/// }
/// ```
fn finish_startup(result: Result<ExitCode, StartupError>) -> ExitCode {
    match result {
        Ok(exit_code) => return exit_code,
        Err(error) => {
            // What:     log the failure text through the installed tracing subscriber.
            // Why:      the reader sees which handle or URL failed before the process exits.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // tracing.error(`${error}`);
            // ```
            tracing::error!("{error}");
            return ExitCode::FAILURE;
        },
    }
}

/// What:
///  build the Qt application and QML engine, load the UI, and run the event loop.
/// Why:
///  `QGuiApplication` owns the platform integration (the Wayland QPA plugin on this KWin session);
///  `QQmlApplicationEngine::load` resolves the module URI to the qrc path that build.rs embedded;
///  `exec` blocks until the last window closes;
///  a failed startup is logged and exits non-zero.
fn main() -> ExitCode {
    // Hold the guard for the whole process: dropping it flushes and stops the log worker.
    let _log_guard = setup_tracing();
    qt_log::install();
    tracing::info!("file-manager-qt starting");
    // What:     construct both Qt objects and run the GUI startup.
    // Why:      the startup result becomes the process exit status instead of being discarded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return finishStartup(startGui(QGuiApplication.new(), QQmlApplicationEngine.new()));
    // ```
    return finish_startup(start_gui(
        QGuiApplication::new(),
        QQmlApplicationEngine::new(),
    ));
}

/// What:
///  tests for startup failures, filter fallback, and dropped-line reporting.
/// Why:
///  each fix's guard is proven by behavior rather than by reading the code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// describe('main startup', () => { ... });
/// ```
#[cfg(test)]
mod tests {
    use std::{
        process::Command,
        sync::{
            Arc,
            Mutex,
        },
        time::Duration,
    };

    use super::*;

    // What:     a Write sink that appends every log line into shared memory.
    // Why:      tests inspect the exact diagnostic text written by tracing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // class SharedBuffer { write(bytes) { this.buffer.push(...bytes); } }
    // ```
    struct SharedBuffer(Arc<Mutex<Vec<u8>>>);

    impl Write for SharedBuffer {
        fn write(
            &mut self,
            bytes: &[u8],
        ) -> std::io::Result<usize> {
            self.0.lock().expect("log buffer lock").extend_from_slice(bytes);
            return Ok(bytes.len());
        }

        fn flush(&mut self) -> std::io::Result<()> {
            return Ok(());
        }
    }

    // What:     a Write sink that sleeps on every write to model a stalled stderr.
    // Why:      fills the bounded log queue so tracing-appender drops lines deterministically.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // class SlowSink { write(bytes) { sleep(30ms); return bytes.length; } }
    // ```
    struct SlowSink;

    impl Write for SlowSink {
        fn write(
            &mut self,
            bytes: &[u8],
        ) -> std::io::Result<usize> {
            std::thread::sleep(Duration::from_millis(30));
            return Ok(bytes.len());
        }

        fn flush(&mut self) -> std::io::Result<()> {
            return Ok(());
        }
    }

    // What:     run an action with a local tracing subscriber capturing info logs.
    // Why:      lets a test assert the plain diagnostic text without installing a global subscriber.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function captureLogs(action: () => void): string
    // ```
    fn capture_logs<F: FnOnce()>(action: F) -> String {
        let buffer = Arc::new(Mutex::new(Vec::new()));
        let buffer_handle = Arc::clone(&buffer);
        let subscriber = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_env_filter(EnvFilter::new("info"))
            .with_writer(move || {
                return SharedBuffer(Arc::clone(&buffer_handle));
            })
            .finish();
        tracing::subscriber::with_default(subscriber, action);
        let bytes = buffer.lock().expect("log buffer lock").clone();
        return String::from_utf8_lossy(&bytes).into_owned();
    }

    // What:     a test child that writes more lines than the one-line queue holds.
    // Why:      verifies the shutdown guard reports dropped lines on real backpressure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // it('reports dropped lines');
    // ```
    #[test]
    fn log_guard_reports_dropped_lines_after_the_sink_stalls() {
        const CHILD_ENV: &str = "FMQT_TEST_LOG_GUARD_CHILD";
        if std::env::var_os(CHILD_ENV).is_some() {
            // What:     build a tiny lossy writer behind a slow sink.
            // Why:      eight writes into a one-line queue must produce at least one drop.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [writer, guard] = buildLogWriter(new SlowSink(), 1);
            // ```
            let (mut writer, guard) = build_log_writer(SlowSink, 1);
            for _ in 0..8 {
                let _ = writer.write_all(b"line\n");
            }
            drop(guard);
            return;
        }
        let output = Command::new(std::env::current_exe().expect("test binary"))
            .arg("log_guard_reports_dropped_lines_after_the_sink_stalls")
            .arg("--nocapture")
            .env(CHILD_ENV, "1")
            .output()
            .expect("run child test");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("log lines were dropped"),
            "child stderr was: {stderr}"
        );
    }

    // What:     test that malformed RUST_LOG keeps both the value and parser error.
    // Why:      the old fallback discarded the reason and ran silently at info.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // it('reports invalid RUST_LOG');
    // ```
    #[test]
    fn invalid_rust_log_reports_the_value_and_parse_error() {
        let value = "bogus===";
        let expected_error = EnvFilter::try_new(value)
            .expect_err("fixture value must fail to parse")
            .to_string();
        let (filter, fallback_warning) = resolve_log_filter(Ok(String::from(value)));
        assert_eq!(format!("{filter}"), "info");
        let warning = fallback_warning.expect("invalid RUST_LOG must produce a warning");
        assert!(warning.contains(value), "warning was: {warning}");
        assert!(warning.contains(&expected_error), "warning was: {warning}");
    }

    // What:     test that unset RUST_LOG stays quiet with the info filter.
    // Why:      the normal default must not gain a warning.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // it('uses info quietly when RUST_LOG is unset');
    // ```
    #[test]
    fn unset_rust_log_uses_info_without_a_warning() {
        let (filter, warning) = resolve_log_filter(Err(VarError::NotPresent));
        assert_eq!(format!("{filter}"), "info");
        assert!(warning.is_none());
    }

    // What:     test that both null constructors become one named failure and exit status.
    // Why:      previously both null arms fell through silently with exit code 0.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // it('reports null handles');
    // ```
    #[test]
    fn null_handles_log_both_names_and_return_failure() {
        let logs = capture_logs(|| {
            let result = start_gui(UniquePtr::null(), UniquePtr::null());
            let exit_code = finish_startup(result);
            assert_eq!(
                format!("{exit_code:?}"),
                format!("{:?}", ExitCode::FAILURE)
            );
        });
        assert!(logs.contains("QGuiApplication"), "logs were: {logs}");
        assert!(
            logs.contains("QQmlApplicationEngine"),
            "logs were: {logs}"
        );
    }

    // What:     test that a null engine beside a live application reports the engine name.
    // Why:      covers the engine-only null arm separately from the both-null arm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // it('reports a null engine beside a live app');
    // ```
    #[test]
    fn null_engine_with_live_app_logs_engine_name_and_returns_failure() {
        const CHILD_ENV: &str = "FMQT_TEST_NULL_ENGINE_CHILD";
        if std::env::var_os(CHILD_ENV).is_some() {
            let app = QGuiApplication::new();
            let result = start_gui_with_url(app, UniquePtr::null(), QML_ENTRY_URL);
            let logs = capture_logs(|| {
                let exit_code = finish_startup(result);
                assert_eq!(
                    format!("{exit_code:?}"),
                    format!("{:?}", ExitCode::FAILURE)
                );
            });
            assert!(
                logs.contains("QQmlApplicationEngine"),
                "logs were: {logs}"
            );
            assert!(!logs.contains("QGuiApplication"), "logs were: {logs}");
            return;
        }
        let output = Command::new(std::env::current_exe().expect("test binary"))
            .arg("null_engine_with_live_app_logs_engine_name_and_returns_failure")
            .arg("--nocapture")
            .env(CHILD_ENV, "1")
            .env("QT_QPA_PLATFORM", "offscreen")
            .env("QT_QUICK_BACKEND", "software")
            .output()
            .expect("run child test");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            output.status.success(),
            "stdout was: {stdout}\nstderr was: {stderr}"
        );
    }

    // What:     test that loading a missing qrc URL yields the named failure error.
    // Why:      the old main ignored the empty root list and entered the event loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // it('rejects a missing QML URL');
    // ```
    #[test]
    fn missing_qml_url_is_reported_with_its_url() {
        const CHILD_ENV: &str = "FMQT_TEST_QML_LOAD_CHILD";
        if std::env::var_os(CHILD_ENV).is_some() {
            let _app = QGuiApplication::new();
            let url = "qrc:/dev/monochromatic/file_manager/qml/missing.qml";
            let mut engine = QQmlApplicationEngine::new();
            let result = load_qml(&mut engine, url);
            match result {
                Err(StartupError::QmlLoadedNoRoot { url: reported }) => {
                    assert_eq!(reported, url);
                },
                other => panic!("expected QmlLoadedNoRoot, got {other:?}"),
            }
            return;
        }
        let output = Command::new(std::env::current_exe().expect("test binary"))
            .arg("missing_qml_url_is_reported_with_its_url")
            .arg("--nocapture")
            .env(CHILD_ENV, "1")
            .env("QT_QPA_PLATFORM", "offscreen")
            .env("QT_QUICK_BACKEND", "software")
            .output()
            .expect("run child test");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            output.status.success(),
            "stdout was: {stdout}\nstderr was: {stderr}"
        );
    }

    // What:     positive control that the compiled qrc entry URL loads a root object.
    // Why:      proves the missing-URL check is not passing by rejecting every load.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // it('loads the built QML entry URL');
    // ```
    #[test]
    fn built_qml_entry_url_loads_a_root_object() {
        const CHILD_ENV: &str = "FMQT_TEST_QML_VALID_CHILD";
        if std::env::var_os(CHILD_ENV).is_some() {
            let _app = QGuiApplication::new();
            let mut engine = QQmlApplicationEngine::new();
            let result = load_qml(&mut engine, QML_ENTRY_URL);
            assert!(result.is_ok(), "entry URL failed: {result:?}");
            return;
        }
        let output = Command::new(std::env::current_exe().expect("test binary"))
            .arg("built_qml_entry_url_loads_a_root_object")
            .arg("--nocapture")
            .env(CHILD_ENV, "1")
            .env("QT_QPA_PLATFORM", "offscreen")
            .env("QT_QUICK_BACKEND", "software")
            .output()
            .expect("run child test");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            output.status.success(),
            "stdout was: {stdout}\nstderr was: {stderr}"
        );
    }
}

/// What:
///  tests for the bench scroll-repro QML scenes.
/// Why:
///  kept in the binary crate so the test target links the Qt bridge symbols.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// describe('bench scroll scenes', () => { ... });
/// ```
#[cfg(test)]
#[path = "bench_scroll_tests.rs"]
mod bench_scroll_tests;
