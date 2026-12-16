//! Route Qt's own logging into the non-blocking tracing sink.
//!
//! Qt's default message handler is synchronous on the emitting thread.
//!  The C++ shim in `qt_log.cpp` installs a `qInstallMessageHandler` that forwards every Qt message here,
//!  where it becomes a tracing event and rides the same off-thread NonBlocking writer as the rest of the app,
//!  so Qt-internal logs cannot block the UI/render thread.
//!
//! Limitation: Qt fatal messages (kind 3) are written synchronously to stderr instead,
//! because Qt aborts after the handler returns and abort runs no destructors to flush the sink.
//! Non-fatal messages can still be lost when the lossy sink fills or the process aborts;
//! setup_tracing reports dropped-line counts at controlled exit.

/// Imports the C string and integer FFI types used by the Qt-to-tracing callback.
use std::ffi::{
    CStr,
    c_char,
    c_int,
};

// C++ shim in qt_log.cpp; extern block itself carries no docs (cxx/rustc forbid it).
unsafe extern "C" {
    /// Installs the process-wide Qt message handler that forwards into `fmqt_forward_log`.
    fn fmqt_install_qt_message_handler();
}

/// What:
///  install the Qt-to-tracing message-handler bridge.
/// Why:
///  call once at startup,
///  after the tracing subscriber is set up,
///  so Qt's own qDebug/qCDebug/qWarning flow off-thread through tracing instead of Qt's synchronous default handler.
pub fn install() {
    // SAFETY: registers a process-wide Qt handler; the C++ side only passes borrowed,
    // nul-terminated C strings into `fmqt_forward_log` below.
    unsafe { fmqt_install_qt_message_handler() };
}

/// What:
///  C-ABI callback the Qt handler invokes for each Qt log message.
/// Why:
///  maps QtMsgType (0 debug,
///  1 warning,
///  2 critical,
///  3 fatal,
///  4 info) to a tracing level
///      and emits the event under target "qt" with the Qt logging category as a field.
///  Fatal messages bypass tracing and write one marked line synchronously to stderr,
///  because Qt aborts after the handler returns and the non-blocking worker never flushes.
///
/// # Safety
/// `category_ptr` and `message_ptr` must each be null or a valid nul-terminated C string that outlives this call.
///  The Qt handler passes borrowed `QByteArray::constData` and the Qt category pointer,
///  which satisfy this.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fmqt_forward_log(
    kind: c_int,
    category_ptr: *const c_char,
    message_ptr: *const c_char,
) {
    // SAFETY: the C++ handler passes nul-terminated UTF-8 (from QByteArray::constData) and the
    // Qt category pointer or a fallback literal; both outlive this synchronous call.
    // The decoded strings take the plain names; the pointer parameters keep `_ptr` so
    // neither decoded binding shadows its input.
    let category = if category_ptr.is_null() {
        "qt"
    } else {
        unsafe { CStr::from_ptr(category_ptr) }
            .to_str()
            .unwrap_or("qt")
    };
    let message = if message_ptr.is_null() {
        ""
    } else {
        unsafe { CStr::from_ptr(message_ptr) }
            .to_str()
            .unwrap_or("<non-utf8 qt message>")
    };
    match kind {
        0 => tracing::debug!(target: "qt", category, "{message}"),
        4 => tracing::info!(target: "qt", category, "{message}"),
        1 => tracing::warn!(target: "qt", category, "{message}"),
        2 => tracing::error!(target: "qt", category, "{message}"),
        3 => {
            // What:     write the fatal line directly to stderr and flush it.
            // Why:      Qt aborts after this handler returns, so buffered tracing output is lost.
            // Gotcha:   `qt fatal` marks the level distinctly from a non-fatal critical error.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const stderr = process.stderr;
            // stderr.write(`qt fatal [${category}] ${message}\n`);
            // stderr.flush?.();
            // ```
            let mut stderr = std::io::stderr().lock();
            let _ = std::io::Write::write_fmt(
                &mut stderr,
                format_args!("qt fatal [{category}] {message}\n"),
            );
            let _ = std::io::Write::flush(&mut stderr);
        },
        _ => tracing::error!(target: "qt", category, "{message}"),
    }
}

/// What:
///  tests for the Qt message handler's fatal path.
/// Why:
///  a fatal message must leave the process synchronously and carry a distinct marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// describe('qt_log', () => { ... });
/// ```
#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;

    /// What:
    ///  test that the fatal handler writes synchronously and marks the level.
    /// Why:
    ///  a child process exits without dropping the log guard, like Qt aborting after a fatal.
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
}
