//! What:
//!  One timing record as the single line of JSON it is written as.
//! Why:
//!  One `write` call per line keeps lines of concurrent commits from interleaving,
//!  and a branch name with a quote or a newline is escaped,
//!  so the line stays one line whatever the worktree is called.
//!  Every figure the record holds is a field of that line,
//!  and the phase sums it states are read from the record itself,
//!  so a reader of the file never has to guess which stretch a number covers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! JSON.stringify(record) + '\n'
//! ```

/// The stretches of the build phase,
/// the preparation's own work,
/// the index builds,
/// the scratch step's facts,
/// the quiet ledger,
/// the steps and the stop reason,
/// each written as its own JSON field.
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_build_part_durations::build_parts_json;
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_index_builds::IndexBuild;
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_stop_reason::CommitStopReason;
/// The record this line is written from.
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_timing::{
    CommitTiming,
    TIMING_SCHEMA_VERSION,
};
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_timing_json_words::{
    landing_json,
    null_word,
};
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_timing_place::Place;
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::prepare_work_spans::spans_json;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
/// The quote and the string-array word the line's names are written with.
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::{
    quote,
    string_array,
};
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::longest_quiet_gaps::{
    longest_healthy,
    object_json,
};
/// The release this record names.
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::RELEASE;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::prepare_parts_json;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::scratch_steps_json;
use crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::transaction_step_durations::steps_json;
/// `Duration` is an elapsed stretch of time from the monotonic clock.
use std::time::Duration;

/// What:
///  The reason as the record states it,
/// or the JSON word for no value.
/// Why:
///  A commit that landed has no reason,
/// and the record says null rather than leaving the field out,
/// so a reader never tells an old record from a landed one by a missing key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stopJson = (reason) => reason === null ? 'null' : JSON.stringify(reason);
/// ```
pub fn stop_json(reason: Option<&CommitStopReason>) -> String {
    let Some(stated) = reason else {
        return String::from("null");
    };
    return stated.json();
}

/// What:
///  One build as a JSON object:
/// `{"kind":"first","statDataKept":true}`.
/// Why:
///   `index_builds_json` joins them into the record's list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify({ kind, statDataKept })
/// ```
fn build_json(build: &IndexBuild) -> String {
    return format!(
        "{{\"kind\":{},\"statDataKept\":{}}}",
        quote(build.kind.word()),
        build.stat_data_kept
    );
}

/// What:
///  The builds as a JSON array,
/// in the order given.
/// Why:
///   The client's timing record carries it under `indexBuilds`,
/// which is empty for a commit that never built an index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(builds)
/// ```
pub fn index_builds_json(builds: &[IndexBuild]) -> String {
    let members: Vec<String> = builds.iter().map(build_json).collect();
    return format!("[{}]", members.join(","));
}

impl CommitTiming {
    /// What:
    ///  The record as one line of JSON ending in a newline.
    /// Why:
    ///   One `write` call per line keeps lines of concurrent commits from interleaving;
    /// a branch name with a quote or a
    ///  newline is escaped by `quote`,
    /// so the line stays one line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// JSON.stringify(record) + '\n'
    /// ```
    pub fn line(
        &self,
        total: Duration,
        exit_code: i32,
    ) -> String {
        let place: Option<&Place> = self.place.as_ref();
        let branch: String = self.reference.as_deref().map_or_else(null_word, quote);
        let answered_by: String = self
            .submit
            .reach
            .answered_by
            .as_deref()
            .map_or_else(null_word, quote);
        let request: String = self.request.as_deref().map_or_else(null_word, quote);
        let level: &str = if self.outcome == "stopped" {
            "warn"
        } else {
            "info"
        };
        let positions: Vec<String> = self.submit.positions.iter().map(usize::to_string).collect();
        return format!(
            "{{\"schemaVersion\":{TIMING_SCHEMA_VERSION},\"time\":{},\"level\":\"{level}\",\"startMillis\":{},\"pid\":{},\"release\":{},\"instance\":{},\"gitDir\":{},\
             \"requestId\":{request},\"branch\":{branch},\"outcome\":{},\"exitCode\":{exit_code},\"stop\":{},\"totalMs\":{},\
             \"routeMs\":{},\"prepareMs\":{},\"attempts\":{},\"prepareSpans\":{},\"prepareSpansDropped\":{},\"indexBuilds\":{},\"scratchSteps\":{},\
             \"buildMs\":{},\"buildParts\":{},\"buildPartsDropped\":{},\"provisionMs\":{},\
             \"submitMs\":{},\"sends\":{},\"reachMs\":{},\"connectTries\":{},\"refusedConnects\":{},\"startWaitMs\":{},\
             \"updateRounds\":{},\"releasesSeen\":{},\"answeredByRelease\":{answered_by},\
             \"answerWaitMs\":{},\"positions\":[{}],\"waitingNotices\":{},\"lockHolderKind\":{},\"reconnects\":{},\
             \"afterLandingMs\":{},\"gateMs\":{},\"handoffMs\":{},\"closingMs\":{},\"otherMs\":{},\
             \"scratchRemovalMs\":{},\"removalsThatDidNotFinish\":{},\"stderrMs\":{},\
             \"prepareParts\":{},\"preparePartsDropped\":{},\
             \"longestQuietMs\":{},\"quietMs\":{},\"steps\":{},\"stepsDropped\":{},\"landing\":{}}}\n",
            quote(now_iso().as_str()),
            self.start_millis,
            std::process::id(),
            quote(RELEASE),
            place.map_or_else(null_word, Place::instance_json),
            place.map_or_else(null_word, Place::git_dir_json),
            quote(self.outcome),
            stop_json(self.stop.as_ref()),
            total.as_millis(),
            self.route.as_millis(),
            self.prepare.as_millis(),
            self.attempts,
            spans_json(self.prepare_spans.as_slice()),
            self.prepare_spans_dropped,
            index_builds_json(self.index_builds.as_slice()),
            scratch_steps_json(self.scratch_steps.as_slice()),
            self.build.as_millis(),
            build_parts_json(self.build_parts.as_slice()),
            self.build_parts_dropped,
            self.provision.as_millis(),
            self.submit.total.as_millis(),
            self.submit.sends,
            self.submit.reach.elapsed.as_millis(),
            self.submit.reach.tries,
            self.submit.reach.refused,
            self.submit.reach.start_waited.as_millis(),
            self.submit.reach.retires_sent,
            string_array(self.submit.reach.releases_seen.as_slice()),
            self.submit.answer_wait.as_millis(),
            positions.join(","),
            self.submit.waiting_notices,
            self.submit.holder_kind.map_or_else(null_word, quote),
            self.submit.reconnects,
            self.after_landing.as_millis(),
            self.gate.as_millis(),
            self.handoff.as_millis(),
            self.closing.as_millis(),
            self.other(total).as_millis(),
            self.outside.scratch_removal.as_millis(),
            self.outside.removals_that_did_not_finish,
            self.outside.standard_error.as_millis(),
            prepare_parts_json(self.prepare_parts.as_slice()),
            self.prepare_parts_dropped,
            longest_healthy(self.quiet.as_slice()),
            object_json(self.quiet.as_slice()),
            steps_json(self.steps.as_slice()),
            self.steps_dropped,
            landing_json(self.submit.landing.as_ref()),
        );
    }
}
