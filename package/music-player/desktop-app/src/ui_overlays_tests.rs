//! Tests for `ui_overlays`:
//! a feedback message the queue refuses is logged before it disappears.

use super::*;
use std::io::Write;
use std::sync::{
    Arc,
    Mutex,
    PoisonError,
};

/// What:
/// `CapturedLog` collects the bytes a test subscriber writes.
/// Why:
/// the binary crate cannot use the library's test-only log capture,
/// and the refusal log is the behaviour under test.
#[derive(Clone, Default)]
struct CapturedLog(Arc<Mutex<Vec<u8>>>);

/// What:
/// `CapturedLogWriter` appends one formatted tracing record to `CapturedLog`.
/// Why:
/// `MakeWriter` needs a fresh writer per record sharing the same buffer.
struct CapturedLogWriter(Arc<Mutex<Vec<u8>>>);

impl Write for CapturedLogWriter {
    fn write(
        &mut self,
        bytes: &[u8],
    ) -> std::io::Result<usize> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .extend_from_slice(bytes);
        return Ok(bytes.len());
    }

    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for CapturedLog {
    type Writer = CapturedLogWriter;

    fn make_writer(&'a self) -> Self::Writer {
        return CapturedLogWriter(Arc::clone(&self.0));
    }
}

impl CapturedLog {
    /// What:
    /// `text` returns everything written to the buffer as text.
    /// Why:
    /// the test compares the formatted record with the expected warning.
    fn text(&self) -> String {
        let bytes = self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        return String::from_utf8(bytes).expect("the log record is UTF-8");
    }
}

#[test]
fn a_feedback_message_the_queue_refuses_is_logged_before_it_disappears() {
    let log = CapturedLog::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(log.clone())
        .with_ansi(false)
        .finish();
    let result = tracing::subscriber::with_default(subscriber, || {
        return add_message(FeedbackKind::Notice, "   ", Hold::Brief, None, None);
    });
    assert_eq!(result, None, "the blank text is refused");
    let output = log.text();
    assert!(
        output.contains("feedback message rejected"),
        "the refusal is logged; got {output:?}"
    );
    assert!(
        output.contains("Feedback message text must not be blank."),
        "the log names the queue's reason; got {output:?}"
    );
    assert!(
        output.contains("text_length=3"),
        "the log gives the text length without the text; got {output:?}"
    );
}
