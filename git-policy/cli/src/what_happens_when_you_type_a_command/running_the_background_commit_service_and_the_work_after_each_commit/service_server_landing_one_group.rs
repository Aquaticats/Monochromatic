//! What:
//!  One group of a batch,
//! landed:
//!  its trees,
//!  its admission to the landing board,
//!  the landing itself,
//!  the removal of its trees,
//!  and the marker of the next batch.
//! Why:
//!   A group is what lands as one commit on one branch,
//!   and everything around that landing belongs to it:
//!   what the shutdown must wait for,
//!   which requests a client took back while this thread was stuck in a write,
//!   which answer each of them gets,
//!   and when a tree may be removed.
//!  The shutdown can refuse a landing that would begin after the stop,
//!  which is the one answer that ends the whole loop instead of this group,
//!  so the call answers which of the two happened.
//!  A group that is empty once the withdrawn requests are dropped lands nothing,
//!  takes its trees away and leaves the loop to the next group.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const group of groups) if (landTheGroup(group) === 'the-stop-began') break;
//! ```
use crate::the_background_commit_helper::landing_commits::service_captures::CaptureMemory;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::marker_of_the_next_batch::start as start_prestage;
use crate::the_background_commit_helper::landing_commits::service_land_context::LandContext;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::begin_unfinished_work;
use crate::the_background_commit_helper::landing_commits::service_busy::LandingBoard;
use crate::the_background_commit_helper::landing_commits::service_busy_answers_and_name_checks::GroupAdmission;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    FailureCode,
    ServiceMessage,
};
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_land_group::land_group;
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_queue_types_and_send::{
    Queued,
    id_of_queued,
    index_of_queued,
};
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_scratch_trees_of_a_group::{
    remove_the_trees,
    the_trees_a_group_names,
};
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_shadow_draw::DrawnShadows;
use std::collections::{
    HashMap,
    HashSet,
};
use std::sync::Arc;
use std::time::Duration;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::error;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;

/// What one group's landing ended in.
/// Why:
///  The shutdown waits for a landing and refuses one that would begin after the stop,
///  which is the only answer that ends the loop rather than the group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheGroupLanding = 'landed' | 'the-stop-began';
/// ```
pub(super) enum TheGroupLanding {
    /// The group was landed or dropped,
    /// and the loop goes on with the next group.
    Landed,
    /// The shutdown began,
    /// so nothing more lands.
    TheStopBegan,
}

/// What:
///  Lands one group of a batch and answers every client of it.
/// Why:
///   The trees are read before the landing and removed after it,
///   the requests their clients withdrew in the meantime are dropped and remembered,
///   and a request the landing board could not admit is answered with a failure rather than landed.
///  The marker of the next batch is made and flushed here,
///  while the service is idle,
///  so the next commit only places it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// landTheGroup(context, instance, seq, group, landed, captures, placeAfter, noteCeiling, drawn, board) // 'landed' | 'the-stop-began'
/// ```
pub(super) fn land_the_group(
    context: &LandContext,
    instance: Option<&str>,
    own_git_dir: Option<&std::path::Path>,
    seq: &mut u64,
    queued_group: Vec<Queued>,
    landed: &mut HashMap<String, String>,
    captures: &mut CaptureMemory,
    place_after: Duration,
    note_ceiling: Duration,
    drawn: &Arc<DrawnShadows>,
    board: &Arc<LandingBoard>,
) -> TheGroupLanding {
    let trees: Vec<(String, std::path::PathBuf)> = the_trees_a_group_names(queued_group.as_slice());
    // What: The landing thread took this group of requests, which is the step every wait for an answer ends its queue in.
    // Why:  A control reads the distance from a client's written request to this step as the wait in the queue, and the
    //        distance from here to the answer as the landing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // step(board.directory, 'service/group-began');
    // ```
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(board.directory.as_path(), "service/group-began");
    // The shutdown waits for this landing and refuses one that would begin after the stop.
    let Ok(_landing_in_flight) = begin_unfinished_work(false, "a landing") else {
        return TheGroupLanding::TheStopBegan;
    };
    let index: Option<std::path::PathBuf> = queued_group.first().map(index_of_queued);
    // A request whose client was answered "withdrawn" while this thread was stuck in a write is dropped here, and the
    //  rest are marked as being landed, under one lock (`service_busy.rs`).
    let ids: Vec<String> = queued_group.iter().map(id_of_queued).collect();
    let admission: GroupAdmission = board.begin_group(ids.as_slice());
    for id in &admission.dropped {
        log(format!(
            "dropped the request {id} that its client withdrew while the service was stuck in a write"
        ).as_str());
    }
    // What: `refusal` is one request the group could not admit, with what its record met.
    // Why:  the line names the request and the answer its write returned, and the answer is the whole of what a person
    //       repairs: a full file system, a permission, a read-only mount, a quota or a folder that is not there.
    for refusal in &admission.unavailable {
        error(format!(
            "the request {} could not be admitted to its group ({}), so it is answered with a failure and not landed",
            refusal.id,
            refusal.why
        ).as_str());
    }
    // What: `unavailable` holds each request the group could not admit beside the cause its client is told.
    // Why:  the cause is what the group's admission already worked out, so the answer is built from it and needs no
    //       second look for the same request.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unavailable: [Queued, string | undefined][] = [];
    // ```
    let mut unavailable: Vec<(Queued, Option<String>)> = Vec::new();
    let mut admitted: Vec<Queued> = Vec::new();
    for queued in queued_group {
        if admission.dropped.contains(&queued.0.id) {
            continue;
        }
        // What: the refusal of this request, where the group could not admit it.
        // Why:  the same refusal names the journal line above and the sentence the client reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const refusal = admission.unavailable.find((one) => one.id === queued[0].id);
        // ```
        let mut refusal = None;
        for candidate in &admission.unavailable {
            if candidate.id == queued.0.id {
                refusal = Some(candidate);
                break;
            }
        }
        match refusal {
            Some(refused) => unavailable.push((queued, refused.cause.clone())),
            None => admitted.push(queued),
        }
    }
    for ((request, stream, _), cause) in &unavailable {
        stream.send(&ServiceMessage::Failed {
            id: request.id.clone(),
            code: FailureCode::Unavailable,
            // What: the sentence this request's client prints in place of the words its code always had.
            // Why:  the service knows the folder and the system's answer, and the client can only say them if they
            //       travel in this answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // cause,
            // ```
            cause: cause.clone(),
        });
    }
    let group: Vec<Queued> = admitted;
    if group.is_empty() {
        board.end_group(ids.as_slice());
        remove_the_trees(trees.as_slice(), &HashSet::new());
        return TheGroupLanding::Landed;
    }
    let mut handed_back: HashSet<String> = HashSet::new();
    land_group(
        context,
        instance,
        own_git_dir,
        seq,
        group,
        landed,
        captures,
        place_after,
        note_ceiling,
        &mut handed_back,
        drawn,
    );
    board.end_group(ids.as_slice());
    // The requests are landed and answered, so no landing reads these any more; each removal runs beside this loop, bounded,
    //  and says so in the journal when it cannot finish (`service_scratch_release_removal.rs`).
    remove_the_trees(trees.as_slice(), &handed_back);
    // The batch after this one is numbered one more and lands on this index (a worktree has one), so its marker is
    //  made and flushed now, while the service is idle, and the next commit only places it.
    if let Some(next_index) = index {
        start_prestage(next_index.as_path(), *seq + 1);
    }
    return TheGroupLanding::Landed;
}

/// The line a group writes for a request it could not admit is a control's subject.
#[cfg(test)]
#[path = "service_server_landing_one_group_tests.rs"]
mod tests;
