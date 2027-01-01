//! What:
//!  The words a waiting push record is named with:
//! that the push has not been made,
//! how long the record has waited when that is long,
//! and what was looked at to say who will make it.
//! Why:
//!   They are the only place a person learns whether anything is looking at the record,
//! so each sentence says what was looked at and no more.
//! A long wait proves nothing about a service:
//! one busy with an earlier push of the same branch leaves the record waiting.
//! The line is read from the record itself
//! (`queued_push_notices` in `service_handoff_queued_push_notices.rs`),
//! so a command that wrote nothing cannot leave a stale one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! queuedPushLine(branchRef, commit, waited, found); waitedWords(waited)
//! ```

/// What:
///  What was looked at about who makes a queued push.
///  An `enum` is one of these cases,
///  like a TypeScript discriminated union.
/// Why:
///   Each case reads differently and tells the person something else to do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Found = 'released' | 'read' | { behind: string } | { notRead: string } | { noService: string } | 'no-way';
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Found {
    /// This command released the record from its hold and wakes the service for it.
    Released,
    /// A running service holds the push of an earlier commit.
    Behind {
        /// The commit being pushed.
        commit: String,
        /// The branch being pushed.
        branch: String,
        /// When the service last renewed its claim on that push:
        /// a sign of life,
        /// and not the start of the push.
        last_sign: std::time::SystemTime,
    },
    /// A service read this command's wake.
    Read,
    /// A service of this worktree is running without this command having woken it.
    RunningService,
    /// A service was reached and did not take the wake.
    NotRead {
        /// What it did instead.
        why: String,
    },
    /// No service could be reached or started.
    NoService {
        /// What the attempt met.
        why: String,
    },
    /// The command has no way to reach a service.
    NoWayToAsk,
}

/// What:
///  The one sentence the worktree says about a push that is queued and has not been made.
///  `unjudged` is the commit of a claimed push whose holder cannot be judged,
///  if there is one.
/// Why:
///   The record is queued,
///  so the push needs no further commit in every case;
///  the rest is only what `found` shows.
///  A wait longer than `LOOK_AGAIN_AFTER` is named as a number and nothing is concluded from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// queuedPushLine(branchRef, commit, waited, found, unjudged)
/// ```
pub(crate) fn queued_push_line(
    reference: &str,
    commit: &str,
    waited: std::time::Duration,
    found: &Found,
    unjudged: Option<&str>,
) -> String {
    // What: `match` on `bool` picks one of two texts, like a ternary.
    // Why:  A record that could not be read names no branch.
    let (from, by_hand): (String, String) = match reference.is_empty() {
        true => (
            String::new(),
            String::from("a push you make yourself sends it"),
        ),
        false => (
            format!(" from {reference}"),
            format!("a push you make of {reference} sends it"),
        ),
    };
    let long: String = match waited > crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LOOK_AGAIN_AFTER {
        true => format!(", and this record has waited {}", waited_words(waited)),
        false => String::new(),
    };
    let who: String = match found {
        Found::Released => String::from(
            "this command released it and wakes the commit service for it, so the push needs no further commit",
        ),
        Found::Behind {
            commit: earlier,
            branch,
            last_sign,
        } => {
            let branch_clause: String = match branch.is_empty() {
                true => String::new(),
                false => format!(" from {branch}"),
            };
            let last_sign_of_life: String = moment_words(*last_sign);
            format!(
                "it waits behind the push of {earlier}{branch_clause}, which a running commit service of this worktree has in hand (its last sign of life: {last_sign_of_life}) and takes this one after, so the push needs no further commit and there is nothing to do"
            )
        }
        Found::Read => String::from(
            "a running commit service has just read this command's wake for this worktree and has not taken it up yet, so the push needs no further commit and there is nothing to do",
        ),
        Found::RunningService => String::from(
            "a commit service of this worktree is running and has not taken it up yet, so the push needs no further commit and there is nothing to do",
        ),
        Found::NotRead {
            why,
        } => format!(
            "a commit service of this worktree is running and has not taken it up yet, but whether it takes the push cannot be told ({why}); {by_hand}"
        ),
        Found::NoService {
            why,
        } => format!(
            "no service has looked at this repository since the record was written: no commit service took it, the next command asks again, and {by_hand}; what the attempt met: {why}; run `git monochromatic-git-policy-cli service status` to see whether the commit service of this worktree answers"
        ),
        Found::NoWayToAsk => format!(
            "the push needs no further commit, but whether a commit service runs cannot be told, because this command has no way to reach one; {by_hand}"
        ),
    };
    // What: `match` on an `Option`: the present commit, or nothing to add.
    // Why:  A claim nobody can judge may be the push this one waits behind.
    let doubt: String = match unjudged {
        Some(earlier) => format!(
            "; whether the push of {earlier} is being made cannot be told: it is claimed, and nothing shows whether its claimant runs"
        ),
        None => String::new(),
    };
    return format!(
        "the commit {commit} is queued for its push{from}: the push has not been made yet{long}; {who}{doubt}"
    );
}

/// What:
///  A moment as an ISO 8601 UTC stamp with milliseconds.
/// Why:
///  A running push names the last sign of life of its service in a form a person can compare with a clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const momentWords = (time: Date) => time.toISOString();
/// ```
fn moment_words(moment: std::time::SystemTime) -> String {
    let millis: i64 = moment
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| {
            return i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX);
        });
    return crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::format_iso_milliseconds(millis);
}

/// What:
///  A wait in the words a person reads.
/// Why:
///   `age_words` is written for days and hours of a kept reference and prints `0 minutes` for a wait of seconds,
/// which says nothing here;
/// a wait this line names is one from fifteen seconds to hours,
/// so seconds are said as seconds and anything longer reads as `age_words` prints it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const waitedWords = (waited) => waited < 2 * 60_000 ? `${Math.floor(waited / 1000)} seconds` : ageWords(waited);
/// ```
fn waited_words(waited: std::time::Duration) -> String {
    if waited.as_secs() < 120 {
        return format!(
            "{} {}",
            waited.as_secs(),
            crate::a_hidden_copy_of_git_data_for_preparing_commits::the_references_kept_for_unlanded_commits::kept_reference_words::counted(
                u128::from(waited.as_secs()),
                "second"
            )
        );
    }
    return crate::a_hidden_copy_of_git_data_for_preparing_commits::the_references_kept_for_unlanded_commits::kept_reference_words::age_words(waited.as_millis());
}
