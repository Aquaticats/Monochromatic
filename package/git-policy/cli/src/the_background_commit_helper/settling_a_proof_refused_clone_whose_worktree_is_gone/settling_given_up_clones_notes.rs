//! What:
//!  The note beside a set-aside clone after a look at it,
//!  and the questions a later pass asks of that note.
//! Why:
//!  The note says who is looking and what the look came to,
//!  so a kept clone is not read again,
//!  a cut-off look is settled by the next pass,
//!  and `doctor` reads the reason from the note.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! noteTheLook(clone, attempt);
//! const kept = itWasKeptAlready(clone);
//! ```

/// Import the words a kept set-aside clone is told with.
/// What:
///     `the_words_about_a_kept_set_aside_clone` is the sentence `doctor` and the service print.
/// Why:
///     A kept clone's note and the line about it say the same reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theWordsAboutAKeptSetAsideClone } from './set-aside-clone-report';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::set_aside_clone_report::the_words_about_a_kept_set_aside_clone;
/// Import the way a try remembers what it came to.
/// What:
///     `Attempt` is who tried and what came of it,
///     `read_attempt` reads the note,
///     `write_attempt` writes it,
///     `what_the_records_say` one text that changes when the records or the release do,
///     and `the_named_owner_still_runs` says whether the process named still runs as itself.
/// Why:
///     A clone found to hold something is not read again on every pass,
///     and a note left by a killed look is recognised by its dead process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readAttempt, writeAttempt, whatTheRecordsSay, theNamedOwnerStillRuns } from './unfinished_add_attempt_record';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::{
    Attempt,
    AttemptState,
    GIVEN_UP_CLONE_LOOK_LIMIT,
    read_attempt,
    the_named_owner_still_runs,
    what_the_records_say,
    write_attempt,
};
/// Import the clones an add gave up.
/// What:
///     `GivenUpClone` is one clone's key,
///     folder and binding.
/// Why:
///     Every note is filed under the clone's key in its folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GivenUpClone } from './given_up_clone_records';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::given_up_clone_records::GivenUpClone;

/// What:
///     How many looks at this copy ended with the copy not compared.
/// Why:
///     Only an `Asked` note says a comparison could not be made;
///     every other state says the copy is kept or settled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const triesSoFar = (clone): number => readAttempt(...)?.state === 'asked' ? attempt.tries : 0;
/// ```
pub(super) fn tries_so_far(clone: &GivenUpClone) -> u32 {
    return read_attempt(
        clone.folder.as_path(),
        clone.key.as_str(),
        Some(clone.record.nonce.as_str()),
    )
    .filter(|attempt| return attempt.state == AttemptState::Asked)
    .map_or(0, |attempt| return attempt.tries);
}

/// What:
///     Whether this copy has spent the few looks it gets when its comparison cannot be made.
/// Why:
///     Reading a whole clone again on every pass was the slow computer issue 7300 was about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lookedAtEnough = (clone): boolean => triesSoFar(clone) >= GIVEN_UP_CLONE_LOOK_LIMIT;
/// ```
pub(super) fn it_was_looked_at_enough(clone: &GivenUpClone) -> bool {
    return tries_so_far(clone) >= GIVEN_UP_CLONE_LOOK_LIMIT;
}

/// What:
///     Whether an earlier pass found something in this clone and nothing about its records changed since.
/// Why:
///     Reading a large clone again on every pass would find the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function itWasKeptAlready(clone): boolean
/// ```
pub(super) fn it_was_kept_already(clone: &GivenUpClone) -> bool {
    return read_attempt(
        clone.folder.as_path(),
        clone.key.as_str(),
        Some(clone.record.nonce.as_str()),
    )
    .is_some_and(|attempt| {
        return attempt.state == AttemptState::Stays
            && attempt.seen
                == what_the_records_say(clone.folder.as_path(), clone.key.as_str(), &clone.record);
    });
}

/// What:
///     Replace a `running` note whose process no longer runs by an ended one.
/// Why:
///     A service killed during a look leaves its process number in the note,
///     and a later pass must not leave that note naming a look that ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settleAStaleRunningNote(clone): void
/// ```
pub(super) fn settle_a_stale_running_note(clone: &GivenUpClone) {
    let Some(attempt) = read_attempt(
        clone.folder.as_path(),
        clone.key.as_str(),
        Some(clone.record.nonce.as_str()),
    ) else {
        return;
    };
    if attempt.state != AttemptState::Running
        || the_named_owner_still_runs(clone.folder.as_path(), clone.key.as_str())
    {
        return;
    }
    let said: String = if attempt.said.is_empty() {
        String::from("the look's process stopped before the look ended")
    } else {
        attempt.said
    };
    note_the_look(
        clone,
        &Attempt {
            state: AttemptState::Done,
            pid: std::process::id(),
            seen: attempt.seen,
            said,
            tries: attempt.tries,
        },
    );
}

/// What:
///     Note that this look ended with a reason and without the clone taken away.
/// Why:
///     A record left `running` names a process that is not looking any more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteAnEndedLook(clone, state, said): void
/// ```
pub(super) fn note_an_ended_look(
    clone: &GivenUpClone,
    state: AttemptState,
    said: &str,
) {
    note_the_look(
        clone,
        &Attempt {
            state,
            pid: std::process::id(),
            seen: String::new(),
            said: String::from(said),
            tries: tries_so_far(clone),
        },
    );
}

/// What:
///  Note beside a set-aside clone what the look came to.
///  `&` lends the note.
/// Why:
///  A clone that is kept is not read again while nothing about it changed,
///  and the short line and `doctor` read the reason from the note.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteTheLook(clone: GivenUpClone, attempt: Attempt): void;
/// ```
pub(super) fn note_the_look(
    clone: &GivenUpClone,
    attempt: &Attempt,
) {
    // `let _` keeps nothing: a note that cannot be written makes the next pass look again.
    let _noted: std::io::Result<()> = write_attempt(
        clone.folder.as_path(),
        clone.key.as_str(),
        clone.record.nonce.as_str(),
        attempt,
    );
}

/// What:
///  Keep a set-aside clone:
///  note why,
///  and answer the words for the service's log.
/// Why:
///  What somebody wrote into it stays theirs until they remove it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepAndName(clone: GivenUpClone, why: string): string;
/// ```
pub(super) fn keep_and_name(
    clone: &GivenUpClone,
    why: &str,
) -> String {
    note_the_look(
        clone,
        &Attempt {
            state: AttemptState::Stays,
            pid: std::process::id(),
            seen: what_the_records_say(clone.folder.as_path(), clone.key.as_str(), &clone.record),
            said: String::from(why),
            tries: tries_so_far(clone),
        },
    );
    return the_words_about_a_kept_set_aside_clone(&clone.record, why);
}
