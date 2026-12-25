//! Startup,
//! logging and QML-load tests for the binary entry point.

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
