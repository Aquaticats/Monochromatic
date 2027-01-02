//! What:
//!     Reads the JSON value out of one Google Cloud command answer.
//! Why:
//!     Zone requests and listing requests both parse answers without a use loop.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const valueOfAnswer = (answer, project, what) => parseGcloudJson({ answer, project, what });
//! ```

/// Import the JSON value type an answer holds.
use serde_json::Value;

/// Import the command answer shape.
use crate::gcloud::gcloud_answer::GcloudAnswer;

/// Import the JSON answer parser.
use crate::gcloud::gcloud_https_pages::parse_gcloud_json;

/// Read the JSON value one command answer printed as its records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const valueOfAnswer = (answer, project, what) => parseGcloudJson({ answer, project, what });
/// ```
pub(crate) fn value_of_answer(
    answer: &GcloudAnswer,
    project: &str,
    what: &str,
) -> Result<Value, crate::gcloud::gcloud_https_pages::GcloudReadError> {
    return parse_gcloud_json(answer, Some(project), what);
}

/// Read one answer whose records are already a JSON list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answerWithItems = (items) => ({ status: 0, stdout: JSON.stringify(items), stderr: '', timedOut: false });
/// ```
pub(crate) fn answer_with_items(items: &[Value]) -> GcloudAnswer {
    return GcloudAnswer {
        status: Some(0),
        stdout: serde_json::to_string(&Value::Array(items.to_vec())).unwrap_or_default(),
        stderr: String::new(),
        timed_out: false,
        deadline_ms: None,
        api_unanswered: false,
    };
}
