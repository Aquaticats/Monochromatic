//! What:
//!     Shows the failure sentence a timed-out disk delete prints.
//! Why:
//!     A deadline sentence is a plain function of the answer and needs no real wait.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The controls of gcloud_destroy_text.ts in TS form.
//! ```

/// Import the answer type the sentence reads.
use crate::gcloud::gcloud_https_client::GcloudAnswer;

/// Import the disk sentence under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { deleteDiskFailureOf } from './gcloud-destroy-text.ts';
/// ```
use super::delete_disk_failure_of;

/// A timed-out disk delete prints today's deadline sentence.
/// What:
///     `fn words_a_timed_out_disk_delete_today` builds an answer with `timed_out: true`
///     and checks the disk failure sentence it produces.
///     Its sibling is the real timeout the retry wait takes;
/// this exercises the sentence without waiting for the bound.
/// Why:
///     A deadline sentence is a plain function of the answer and needs no real wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(deleteDiskFailureOf({ answer: { timedOut: true, stderr: '', stdout: '' }, project, diskName, zone })).toBe('deleting the Google Cloud disk mvm-wt-keep in us-central1-a failed: the gcloud command did not finish before its deadline');
/// ```
#[test]
fn words_a_timed_out_disk_delete_today() {
    let answer: GcloudAnswer = GcloudAnswer {
        status: None,
        stdout: String::new(),
        stderr: String::new(),
        timed_out: true,
        deadline_ms: None,
        api_unanswered: false,
    };
    assert_eq!(
        delete_disk_failure_of(
            &answer,
            "blue-example-project",
            "mvm-wt-keep",
            "us-central1-a"
        ),
        "deleting the Google Cloud disk mvm-wt-keep in us-central1-a failed: the gcloud command did not finish before its deadline"
    );
}
