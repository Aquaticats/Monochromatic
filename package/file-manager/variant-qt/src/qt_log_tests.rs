//! Tests for the Qt-to-tracing message handler.

use std::process::Command;

use super::*;

/// What:
///  test that the fatal handler writes synchronously and marks the level.
/// Why:
///  a child process exits without dropping the log guard,
///  like Qt aborting after a fatal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('writes fatal messages synchronously');
/// ```
#[test]
fn fatal_qt_message_is_written_synchronously_before_exit() {
    const CHILD_ENV: &str = "FMQT_TEST_FATAL_LOG_CHILD";
    if std::env::var_os(CHILD_ENV).is_some() {
        // What:     install the same logging pipeline main uses.
        // Why:      the old fatal arm queued into this non-blocking sink.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = setupTracing();
        // ```
        let _guard = crate::setup_tracing();
        // What:     call the callback with QtFatalMsg (kind 3), a category, and a message.
        // Why:      verifies the fatal arm directly without invoking Qt's abort.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fmqt_forward_log(3, 'qt.test.category', 'fatal assertion from test');
        // ```
        let category = b"qt.test.category\0";
        let message = b"fatal assertion from test\0";
        unsafe {
            // SAFETY: both byte strings are nul-terminated and live through the call.
            fmqt_forward_log(
                3,
                category.as_ptr().cast(),
                message.as_ptr().cast(),
            );
        }
        // What:     leave without running destructors, like abort after a fatal handler.
        // Why:      proves the fatal line was written before the process ended.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.exit(0);
        // ```
        std::process::exit(0);
    }
    let output = Command::new(std::env::current_exe().expect("test binary"))
        .arg("fatal_qt_message_is_written_synchronously_before_exit")
        .arg("--nocapture")
        .env(CHILD_ENV, "1")
        .output()
        .expect("run child test");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("qt fatal"), "stderr was: {stderr}");
    assert!(
        stderr.contains("qt.test.category"),
        "stderr was: {stderr}"
    );
    assert!(
        stderr.contains("fatal assertion from test"),
        "stderr was: {stderr}"
    );
}
