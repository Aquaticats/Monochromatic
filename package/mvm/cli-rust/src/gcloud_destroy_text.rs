//! What:
//!     Builds the sentences a Google Cloud destroy prints when its delete fails or the listing never confirms it gone.
//! Why:
//!     Today's program masks a failed delete's words and names the machine and both commands in one sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/{destroy-and-list,wait-until-a-gcloud-machine-is-gone}.ts
//! ```

/// Import the answer type of one Compute Engine call.
/// What:
///     `GcloudAnswer` holds the status,
/// both streams and the unanswered and timeout flags.
///     Its sibling is the program answer of the Beam and Podman runners.
/// Why:
///     The delete failure sentence names how the call ended and quotes its masked streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GcloudAnswer } from './runner.ts';
/// ```
use crate::gcloud_https_client::GcloudAnswer;

/// Import the prefix mvm gives every machine name.
/// What:
///     `VM_PREFIX` is the text `mvm-` that the sentence names the machine with.
///     Its sibling is the caller's unprefixed word.
/// Why:
///     The not-confirmed sentence names the full machine name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VM_PREFIX } from '../../config.ts';
/// ```
use crate::beam_list_reading::VM_PREFIX;

/// Import the masking of provider identifiers and the project id.
/// What:
///     `mask_gcloud_text` masks addresses,
/// identifiers and the project id and cuts long output.
///     Its sibling is the parser that keeps the provider's words.
/// Why:
///     A failed delete's words are quoted with the project id masked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { maskGcloudText } from './masking.ts';
/// ```
use crate::gcloud_text_masking::mask_gcloud_text;

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     Today's sentence quotes the command's streams after JavaScript trimmed them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: text.trim().
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Build today's sentence for a Google Cloud destroy that did not confirm its machine gone.
/// What:
///     `pub(crate) fn destroy_not_confirmed(name, reason) -> String` names the full machine name,
///     the reason and both commands today's sentence gives.
///     Its sibling is the Beam sentence in `destroy_text`.
/// Why:
///     A failed or unanswered delete and a listing wait that runs out print this exact sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function destroyNotConfirmedMessage({ name, reason }): string { return `the destroy of mvm-${name} did not confirm it gone: ${reason}. It may still stand and bill; check with \`mvm --backend gcloud list\` and end it with \`mvm --backend gcloud destroy ${name}\`.`; }
/// ```
pub(crate) fn destroy_not_confirmed(
    name: &str,
    reason: &str,
) -> String {
    return format!(
        "the destroy of {VM_PREFIX}{name} did not confirm it gone: {reason}. It may still stand and bill; check with `mvm --backend gcloud list` and end it with `mvm --backend gcloud destroy {name}`."
    );
}

/// Mask one answer's words as today's failure sentences quote them.
/// What:
///     `fn masked_answer_words(answer, project) -> String` joins both streams,
///     JavaScript-trims and masks them.
///     Its sibling is today's `maskGcloudText({ project: project.id, text: `${answer.stderr}${answer.stdout}`.trim() })`.
/// Why:
///     Instance and disk delete failures quote the same masked words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function maskedAnswerWords({ answer, project }): string { return maskGcloudText({ project: project.id, text: `${answer.stderr}${answer.stdout}`.trim() }); }
/// ```
fn masked_answer_words(
    answer: &GcloudAnswer,
    project: &str,
) -> String {
    // What: both streams joined in today's order and JavaScript-trimmed.
    // Why:  the sentence quotes the command's words masked.
    let combined: String = format!("{}{}", answer.stderr, answer.stdout);
    let trimmed: &str = trim_javascript(combined.as_str());
    return mask_gcloud_text(Some(project), trimmed);
}

/// Word why one Google Cloud instance delete did not confirm the deletion.
/// What:
///     `pub(crate) fn delete_failure_of(answer, project) -> String` builds the part after `gcloud compute instances delete `,
///     naming the timeout,
///     the unanswered call,
///     the signal or the exit status,
///     and quoting the masked streams when there are words.
///     Its sibling is today's `deleteFailureOf` in `destroy-and-list.ts`.
/// Why:
///     Both a failed and an unanswered delete print this exact clause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deleteFailureOf({ answer, project }): string { const said = maskedAnswerWords({ answer, project }); const how = answer.timedOut ? 'did not finish before its deadline' : answer.apiUnanswered === true ? 'got no answer' : answer.status === undefined ? 'ended by a signal' : `exited ${answer.status}`; return `gcloud compute instances delete ${how}${said === '' ? '' : `: ${said}`}`; }
/// ```
pub(crate) fn delete_failure_of(
    answer: &GcloudAnswer,
    project: &str,
) -> String {
    let said: String = masked_answer_words(answer, project);
    // What: how the command ended, in today's instance-delete words.
    // Why:  each of the unanswered, timeout, signal and exit states has its own phrase.
    let how: String = if answer.timed_out {
        String::from("did not finish before its deadline")
    } else if answer.api_unanswered {
        String::from("got no answer")
    } else {
        match answer.status {
            Some(code) => format!("exited {code}"),
            None => String::from("ended by a signal"),
        }
    };
    if said.is_empty() {
        return format!("gcloud compute instances delete {how}");
    }
    return format!("gcloud compute instances delete {how}: {said}");
}

/// Word why one Google Cloud disk delete failed.
/// What:
///     `pub(crate) fn delete_disk_failure_of(answer, project, disk_name, zone) -> String` builds today's sentence
///     naming the disk and zone and quoting the masked answer words.
///     Its sibling is today's `deleteGcloudRunCommitDisk` failure sentence.
/// Why:
///     A failed template disk delete prints this sentence before exiting status one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deleteDiskFailureOf({ answer, project, diskName, zone }): string { const said = maskedAnswerWords({ answer, project }); const how = answer.timedOut ? 'the gcloud command did not finish before its deadline' : answer.apiUnanswered === true ? 'the request got no answer' : answer.status === undefined ? 'the command ended by a signal' : `exited ${answer.status}`; return `deleting the Google Cloud disk ${diskName} in ${zone} failed: ${how}${said === '' ? '' : `: ${said}`}`; }
/// ```
pub(crate) fn delete_disk_failure_of(
    answer: &GcloudAnswer,
    project: &str,
    disk_name: &str,
    zone: &str,
) -> String {
    let said: String = masked_answer_words(answer, project);
    // What: how the command ended, in today's disk-delete words.
    // Why:  today's disk failure sentence prefixes the timeout and unanswered phrases with `the gcloud command` or `the request`.
    let how: String = if answer.timed_out {
        String::from("the gcloud command did not finish before its deadline")
    } else if answer.api_unanswered {
        String::from("the request got no answer")
    } else {
        match answer.status {
            Some(code) => format!("exited {code}"),
            None => String::from("the command ended by a signal"),
        }
    };
    if said.is_empty() {
        return format!("deleting the Google Cloud disk {disk_name} in {zone} failed: {how}");
    }
    return format!("deleting the Google Cloud disk {disk_name} in {zone} failed: {how}: {said}");
}

/// Controls for the failure sentences a timed-out delete prints.
#[cfg(test)]
mod tests {
    /// Import the answer type the sentence reads.
    use crate::gcloud_https_client::GcloudAnswer;

    /// Import the disk sentence under test.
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
}
