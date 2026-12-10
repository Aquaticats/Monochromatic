//! What:
//!  What a failed push's own words mean for the service's retry:
//! whether the failure can pass at all,
//! how many tries the one cause that
//!  is counted gets,
//! and the words the person's failure record carries.
//! Why:
//!  The retry plan and its pauses are `push_retry.rs`;
//! this file is the reading of one push's output,
//! which
//!  `service_work.rs` asks for the verdict of a push and the drain asks for the ending of a counted one.
//! Every rule here
//!  cites the words it reads,
//! so a release that meets a new cause can add it in one place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const cause = finalFailure(output); if (outOfTries(output, tryNumber)) fail(outOfTriesWords(first));
//! ```

use crate::uploading_large_files::deciding_when_a_push_uploads_and_reading_a_host_key_refusal::lfs_pre_push::PLAN_NOT_WORKED_OUT;
/// The sentence a refusal prints for a host key this machine does not know,
/// the reading that says OpenSSH's words are that refusal,
/// and the opening words that say the sentence is already there.
use crate::uploading_large_files::deciding_when_a_push_uploads_and_reading_a_host_key_refusal::lfs_pre_push_host_key_refusal::HOST_KEY_NOT_KNOWN_SENTENCE_OPENING;
use crate::uploading_large_files::deciding_when_a_push_uploads_and_reading_a_host_key_refusal::lfs_pre_push_host_key_refusal::{
    host_key_not_known_sentence,
    reads_as_unknown_host_key,
};
/// The words of the LFS step's refusal that say `git-lfs` was not found,
/// which the record below reads to tell that refusal from every other.
use crate::uploading_large_files::running_the_large_file_upload_before_a_push::lfs_program_search::LFS_PROGRAM_NOT_FOUND;
/// The failed attempt a push leaves,
/// whose exit code and signal are the whole cause of one that wrote nothing.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::PushAttempt;
/// The pause schedule of the plan,
/// which the words of a counted failure measure their span with.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_pauses::pause_before;
use std::time::Duration;

/// The words of the reconcile's report of a conflict,
/// the one failure that retrying cannot mend.
pub const CONFLICT_PHRASE: &str = " conflicts in: ";

/// Why a failed push cannot pass by itself.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FinalFailure {
    /// The reconcile reported a conflict.
    Conflict,
    /// The remote asked for a login the service does not have.
    Login,
    /// A hook on the server declined the push.
    Declined,
}

/// The mark of a line in which the server rejected one reference;
/// Git prints it for every refused reference
/// (`transport.c`,
/// `print_ref_status('!', "[remote rejected]", ...)`,
/// Git 2.56.0).
pub const REMOTE_REJECTED: &str = "[remote rejected]";

/// The words every hook decline of Git's own server side carries in the rejection's reason:
/// `"pre-receive hook declined"` and
/// `"push-to-checkout hook declined"` and `"hook declined"` (the update hook) in `builtin/receive-pack.c`,
/// Git 2.56.0;
/// a hosting
/// service's own reason that names a hook,
/// such as `protected branch hook declined`,
/// ends the same way.
/// The reason alone says nothing about which rule of the server refused the push,
/// and GitHub writes that same
///  reason for a protected-branch refusal it answers with `PROTECTED_BRANCH_REFUSAL`
/// and for its Git LFS integrity refusal,
/// which is `LFS_INTEGRITY_REFUSAL`;
/// both are retried;
/// a decline that carries neither of those codes stays final.
pub const HOOK_DECLINED: &str = "hook declined";

/// What:
///  The words GitHub's own server puts in the message of a push it refused because the update met the branch's
///  protection rules:
/// the code,
/// its own words for the refusal,
/// and the reference it refused.
/// Why:
///   These are the only part of the refusal that says which rule answered:
/// the reason beside it is
///  `protected branch hook declined`,
/// which the server writes for any of its own rules,
/// and what followed the code was empty in every refusal this repository recorded
///  (`doc/troubleshooting/github-protected-branch-refusal-that-cleared.md`).
/// The code alone is not matched,
/// because GitHub answers other refusals with codes of the same family
///  (`GH006 Cannot delete this branch` was recorded in `doc/audit/git-usage.2026-06-05.md`),
/// and a server's own hook
///  message can carry those letters for a reason of its own.
/// It is looked for anywhere in the push's output,
/// because a server's own message reaches the client as a
///  `remote:` line of its own,
/// apart from the rejection line Git prints.
pub const PROTECTED_BRANCH_REFUSAL: &str = "GH006: Protected branch update failed";

/// What:
///  How many tries of one push the plan makes in all when the server answers with `PROTECTED_BRANCH_REFUSAL`,
/// counting the first one,
/// before it stops and asks the person.
/// Why:
///   Such a refusal can clear by itself and can also refuse every try,
/// so it is neither final nor retried for ever.
/// The figure is the push's own try number and not a count of the refusals:
/// the plan names a try and no cause,
/// so a stall or an offline failure before the refusal spends tries too.
/// Citation:
///  the three refusals recorded in `doc/troubleshooting/github-protected-branch-refusal-that-cleared.md`:
/// the
///  push of `29bae9bb87` at `2026-11-09T23:30:11-05:00`,
/// which a plain push landed moments later;
/// the push of `1535eab9bf` at
///  `2026-11-10T02:24:59-05:00`,
/// every commit of it signed,
/// landed by hand minutes later;
/// and the auto-push of `main` at `2026-11-11T06:42-05:00`,
///  which a plain push landed two minutes later.
/// With the default first pause of `FIRST_PAUSE` the pauses before these five tries add up to 150 seconds,
/// so the
///  last try comes after the two minutes a recorded refusal took to clear,
/// with one try to spare;
/// and a branch whose rules refuse every push ends after about two and a half
///  minutes instead of never.
/// This figure counts tries and not pauses,
/// so a configured `RETRY_VARIABLE` moves the span and never the count.
pub const PROTECTED_BRANCH_TRIES: u32 = 5;

/// What:
///  The words GitHub's own server puts in the message of a push it refused because it could not check the integrity
///  of the Git LFS objects the push references:
/// its code and its sentence for that cause.
/// Why:
///   These are the only part of that refusal which says which check answered:
/// the reason beside them is `pre-receive hook declined`,
/// which the server writes for any of its own rules,
/// and the code alone is not matched,
/// for the reason `PROTECTED_BRANCH_REFUSAL` gives of its own.
/// It is looked for anywhere in the push's output,
/// because GitHub's message reaches the client as a `remote:` line of its own,
/// apart from the rejection line Git prints,
/// and a `remote:` line names no reference,
/// so the reading covers the push and not one of its references.
/// Citation:
///  the line every recorded refusal of this cause printed,
/// `remote: error: GH009: Git LFS object integrity could not be checked. Please contact GitHub support.`
/// (`doc/troubleshooting/github-lfs-integrity-rejection.md`,
/// the sightings of 2026-10-15,
/// of `2026-11-27T01:26:26-05:00` and of `2026-11-27T17:43:56-05:00`),
/// and the owner's answer of 2026-11-29,
/// "A push GitHub refuses with GH009:
/// keep trying".
pub(crate) const LFS_INTEGRITY_REFUSAL: &str =
    "GH009: Git LFS object integrity could not be checked";

/// The words with which Git and the programs it runs say that the remote wanted a login the push did not have,
/// each from a
/// fixture run of `git push` from Git 2.56.0 on 2026-11-03:
/// - `remote-curl.c` `die(_("Authentication failed for '%s'"))`:
///   a 401 and no usable password;
/// - `prompt.c` `die("could not read %s%s", prompt, "terminal prompts disabled")`:
///   a 401 with no user name and no prompt allowed;
/// - `http.c` `"The requested URL returned error: %ld"` with 401 or 403:
///   the server refused the login or the permission;
/// - OpenSSH's `Permission denied (publickey).`,
///   which Git relays when the key is refused.
pub const LOGIN_PHRASES: &[&str] = &[
    "Authentication failed for",
    "terminal prompts disabled",
    "returned error: 401",
    "returned error: 403",
    "Permission denied (",
];

/// The lines of an output in which the server rejected a reference.
fn rejection_lines(output: &str) -> Vec<&str> {
    let mut rejected: Vec<&str> = Vec::new();
    for line in output.lines() {
        let trimmed: &str = line.trim();
        if trimmed.contains(REMOTE_REJECTED) {
            rejected.push(trimmed);
        }
    }
    return rejected;
}

/// The line in which the server refused the push because the update met its protected-branch rules,
/// or nothing.
pub fn protected_branch_refusal(output: &str) -> Option<&str> {
    for line in output.lines() {
        if line.contains(PROTECTED_BRANCH_REFUSAL) {
            return Some(line.trim());
        }
    }
    return None;
}

/// The line in which the server refused the push because it could not check the integrity of the Git LFS objects
/// the push references,
/// or nothing.
pub(crate) fn lfs_integrity_refusal(output: &str) -> Option<&str> {
    for line in output.lines() {
        if line.contains(LFS_INTEGRITY_REFUSAL) {
            return Some(line.trim());
        }
    }
    return None;
}

/// What:
///  The failure of a push that no retry can mend,
/// from Git's own words;
/// nothing for a failure that can pass (a stall,
/// the
///  network,
/// a held lock,
/// the server's protected-branch refusal,
/// its Git LFS integrity refusal) and for a rejection whose reason this release does not know.
/// Why:
///   A hook decline with no code of GitHub's is the server's rule as this release has always read it,
/// and the
///  owner's decision of 2026-11-03 keeps it out of the retry plan;
/// GitHub's protected-branch refusal says which rule answered,
/// and it is
///  retried within `PROTECTED_BRANCH_TRIES`,
/// so it is not read as final here.
///   A push whose address holds no repository is final too,
/// and it is not read here:
/// that answer needs the address the repository's own configuration gives as well as Git's words,
/// and it ends the plan through `push_address_that_cannot_be_a_remote`,
/// so the three causes this function reads stay the three it has always read.
///   GitHub's Git LFS integrity refusal is read as a retry for the same shape of reason:
///  it is one cause of GitHub's own,
/// it describes that moment and not the commit,
/// and every refusal of it this repository recorded cleared unchanged,
/// so the owner's answer of 2026-11-29 is that it takes the retry every unclassified refusal already gets
/// (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`).
///   The order of the readings is this function's old order,
/// so a conflict is still a conflict and a login the service does not have is still a login when one of those arrives
///  beside the Git LFS words.
///   A host key this machine does not know is not final either:
/// the service keeps its usual retry schedule,
/// so a person who adds the key later gets the push with no new commit
/// (the project's answer of 2026-11-20),
/// and `retried_failure_record` puts that promise and the way to add the key in the record.
pub fn final_failure(output: &str) -> Option<FinalFailure> {
    if output.contains(CONFLICT_PHRASE) {
        return Some(FinalFailure::Conflict);
    }
    let known_refusal: bool =
        protected_branch_refusal(output).is_some() || lfs_integrity_refusal(output).is_some();
    for line in rejection_lines(output) {
        if !known_refusal && line.contains(HOOK_DECLINED) {
            return Some(FinalFailure::Declined);
        }
    }
    for phrase in LOGIN_PHRASES {
        if output.contains(phrase) {
            return Some(FinalFailure::Login);
        }
    }
    return None;
}

/// What:
///  What a failed push that wrote nothing is reported with:
///  the status it ended with,
///  and the signal that ended it when one did.
/// Why:
///   The program's own lines are the record of why a push failed,
/// and a push that printed none leaves its status as the only evidence there is.
/// A record and a retry line built from the empty output named no cause at all:
/// the journal line of a gate on `2026-11-21` said `cause:`,
/// empty,
/// for the push of `refs/heads/other` of `lfs_hang::two_worktrees_committing_at_once_with_a_slow_upload_both_finish_without_waiting_for_each_other`,
/// so nobody could tell a killed push from a refused one
/// (`doc/troubleshooting/push-that-ended-with-no-words-names-its-status.md`).
///  `128 + N` is also a status a program can choose itself,
/// so the signal the attempt carries beside the code is what says which of the two happened,
/// as it does for an upload (`lfs_upload_explanations`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const silentFailureLine = (attempt) => attempt.signal === undefined
///   ? `... exited with status ${attempt.exitCode} and printed nothing ...`
///   : `... was ended by signal ${attempt.signal} (status ${attempt.exitCode}) and printed nothing ...`;
/// ```
pub(crate) fn silent_failure_line(attempt: &PushAttempt) -> String {
    let ending: String = match attempt.signal {
        Some(signal) => format!(
            "was ended by signal {signal} (status {})",
            attempt.exit_code
        ),
        None => format!("exited with status {}", attempt.exit_code),
    };
    return format!(
        "monochromatic-git-policy-cli: the push {ending} and printed nothing about why, so what the remote did is not known; the commit \
         is saved in this repository."
    );
}

/// What:
///  The words a push's record carries:
///  the line that names what held the branch back,
///  the program's own output when it printed any,
///  and,
///  for a push that failed without printing a word,
///  the status and the signal that ended it.
/// Why:
///   The record is what the person reads,
/// and its first line is the cause a retry's journal line names,
/// so a failed push that printed nothing is named by the only evidence there is rather than by nothing
/// (`silent_failure_line`).
/// The held-back line comes first,
/// because the commit it names is the one the push stopped before,
/// and Git's own words follow it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordWords = (attempt, heldBack, said, failed) => [heldBack, said].filter(Boolean).join('\n') || (failed ? silentFailureLine(attempt) : '');
/// ```
pub(crate) fn record_words(
    attempt: &PushAttempt,
    held_back: Option<&str>,
    said: &str,
    failed: bool,
) -> String {
    let mut shown: String = match (held_back, said.is_empty()) {
        (None, _) => said.to_owned(),
        (Some(line), true) => line.to_owned(),
        (Some(line), false) => format!("{line}\n{said}"),
    };
    if failed && shown.is_empty() {
        shown = silent_failure_line(attempt);
    }
    return shown;
}

/// What:
///  Whether a failed push's words are the LFS step's refusal,
///  because `git-lfs` is not in the folders the push searches,
///  or because the upload plan could not be worked out.
/// Why:
///   Neither cause is final (the session's choice of 2026-12-02,
///  open to the owner's veto),
///  and the person clears both without a commit,
///  so the record must say what is missing and that the service keeps its schedule.
/// The two readings are the words the two refusals write,
/// taken from the constants that write them,
/// so a program that was found and would not start is not read as a missing one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// output.includes(LFS_PROGRAM_NOT_FOUND) || output.includes(PLAN_NOT_WORKED_OUT)
/// ```
fn lfs_step_could_not_run(output: &str) -> bool {
    return output.contains(LFS_PROGRAM_NOT_FOUND) || output.contains(PLAN_NOT_WORKED_OUT);
}

/// What:
///  The record the person reads for a push the service keeps retrying:
///  the program's own words,
///  and,
///  when this machine does not know the remote's SSH host key,
///  the way to add it above those words with the promise the retry plan keeps,
///  or,
///  when the LFS step refused because `git-lfs` was not found or its upload plan could not be worked out,
///  that promise alone above those words.
/// Why:
///   No retry adds a host key,
///  so the failure is one the service cannot mend by itself,
///  and the project's answer of 2026-11-20 is that the service keeps its usual retry schedule rather than stopping:
///  a person who adds the key later gets the push with no new commit.
///  Saying only that the push failed would send the person to a push by hand the service is about to make;
///  saying that the service stopped would be false.
///  A missing program or an upload plan that cannot be worked out is the same shape,
///  and the session's choice of 2026-12-02 is that it keeps the same schedule;
///  the refusal below our sentence already names what is missing and where it was searched,
///  so only the promise is new.
///  `hosts_in` names the host a person's `ssh` should connect to when the words name one;
///  the remote is written as `ssh <host>` only when they name none.
///  A push's own words for this refusal name no host
///  (`Host key verification failed.`,
/// `fatal: Could not read from remote repository.`),
///  so the push's record writes the placeholder;
///  the upload's explanation names the host its destination or the program's words give.
///  A pre-push hook's own explanation of the same refusal travels inside the push's words,
///  and that one already names the host it read;
///  a record that printed the sentence again told one refusal twice,
///  with the placeholder above the host below it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lfsStepCouldNotRun(output) ? `${LFS_STEP_KEEPS_RETRYING}\n${output}` : readsAsUnknownHostKey(output) ? saidAlready(output) ? `${SERVICE_KEEPS_RETRYING}\n${output}` : `${hostKeyNotKnownSentence(undefined)} ${SERVICE_KEEPS_RETRYING}\n${output}` : output
/// ```
pub fn retried_failure_record(output: &str) -> String {
    if lfs_step_could_not_run(output) {
        return format!("{LFS_STEP_KEEPS_RETRYING_SENTENCE}\n{output}");
    }
    if !reads_as_unknown_host_key(output) {
        return output.to_string();
    }
    // The hook's explanation says the key is unknown and names the host it read, so only the promise is new.
    let folded: String = output.to_ascii_lowercase();
    if folded.contains(HOST_KEY_NOT_KNOWN_SENTENCE_OPENING) {
        return format!("{SERVICE_KEEPS_RETRYING_SENTENCE}\n{output}");
    }
    return format!(
        "{} {SERVICE_KEEPS_RETRYING_SENTENCE}\n{output}",
        host_key_not_known_sentence(None)
    );
}

/// The promise the service's record adds for a host key this machine does not know,
/// which is what the plan does with the failure the program's words describe.
const SERVICE_KEEPS_RETRYING_SENTENCE: &str = "The commit service keeps its usual retry schedule, so it pushes this branch \
 by itself once this machine knows the key: no new commit is needed, and adding the key is enough.";

/// What:
///  The promise the service's record adds for a push the LFS step refused because what it needs was not there.
/// Why:
///   No retry installs a program or works out a plan that cannot be worked out,
///  so the failure is one the service cannot mend by itself;
///  the session's choice of 2026-12-02 is that the service keeps its usual retry schedule rather
///  than stopping (the shape of the host key's answer of 2026-11-20,
///  "Keep retrying"),
///  and this sentence is what tells the person that a commit already made publishes itself.
/// It names both causes the one sentence covers,
/// because the refusal above it already names the one that happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LFS_STEP_KEEPS_RETRYING_SENTENCE = 'The commit service keeps its usual retry schedule, ...';
/// ```
const LFS_STEP_KEEPS_RETRYING_SENTENCE: &str = "The commit service keeps its usual retry schedule, so it pushes this branch \
 by itself at a later try once `git-lfs` is found or the upload plan can be worked out: no new commit is needed.";

/// What:
///  Whether the push that failed with these words has used up every try the service gives it,
/// `try_number` being the number of the try that just ended
///  (the push of a new commit is one).
/// Why:
///   The owner asked on 2026-11-11 that the wrapper retry GitHub's `GH006`,
/// and the standing rules "nothing should ever wait forever or indefinitely" and "Commits should never fail"
/// pull against
///  each other,
/// so the retry is bounded:
/// a refusal that keeps coming back is the person's to fix,
/// and this is where the service stops
///  trying it.
/// Every other retried failure is tried until it passes and has no count of its own,
/// so the answer depends on the words
///  and not on the count alone.
pub fn out_of_tries(
    output: &str,
    try_number: u32,
) -> bool {
    return protected_branch_refusal(output).is_some() && try_number >= PROTECTED_BRANCH_TRIES;
}

/// The first line in which the server rejected the push for a reason this release does not know,
/// or nothing:
/// a push with such a
/// line stays retried,
/// and the journal names the line so that the reason can be learned.
pub fn unrecognised_rejection(output: &str) -> Option<String> {
    // A refusal the release knows is named as what it is, whether or not it is final.
    if final_failure(output).is_some()
        || protected_branch_refusal(output).is_some()
        || lfs_integrity_refusal(output).is_some()
    {
        return None;
    }
    let rejected: Vec<&str> = rejection_lines(output);
    if let Some(line) = rejected.first() {
        return Some((*line).to_string());
    }
    return None;
}

/// What:
///  The plain words the person's failure record starts with for a failure that stops the retry,
/// or nothing for a conflict,
/// whose
///  report already says what to do.
/// Why:
///   The owner's decision is that a login failure and a server hook's decline stop until the next commit
///  ("Offline is retried,
/// but auth and server hook declines stop until your next commit.");
/// the person is told which one it was,
///  in words,
/// above Git's own.
///  A host key this machine does not know is not worded here:
/// the service keeps retrying it,
/// and `retried_failure_record` is where its words and that promise are written.
///  A decline is the server's answer at that moment and nothing about a later try,
/// so its words promise no outcome and say that a push by hand may succeed
///  (GitHub refused a push of `main` with `GH006` at `2026-11-09T23:30:11-05:00` and a plain `git push` of the same commit then succeeded:
/// `doc/troubleshooting/github-protected-branch-refusal-that-cleared.md`).
/// A protected-branch refusal is not worded here:
/// the service retries it (`PROTECTED_BRANCH_TRIES`),
/// and its words come from `out_of_tries_words` when the tries run out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plainWords(cause) // 'monochromatic-git-policy-cli: the remote wants a login ...'
/// ```
pub fn plain_words(cause: FinalFailure) -> Option<&'static str> {
    return match cause {
        FinalFailure::Conflict => None,
        FinalFailure::Login => Some(
            "monochromatic-git-policy-cli: the remote refused this push because it wants a login that the commit service does not have, or because the login it has lacks \
             permission, so the commit service stops pushing this branch until your next commit. Log in in a way the service can use (a credential \
             helper, or an SSH key without a passphrase that its environment reaches; an agent in the service's environment with \
             the key loaded by `ssh-add` does as well) and make sure that login may push, then push by hand or commit again.",
        ),
        FinalFailure::Declined => Some(
            "monochromatic-git-policy-cli: the server refused this push: a hook on the server (a check the server runs before it accepts a push) declined it, with the message shown below. The commit service stops pushing this branch \
             until your next commit. A push by hand may succeed if the cause has cleared: fix what the message names, or wait, then push by hand or commit again.",
        ),
    };
}

/// Whether a failed push's output says something stopped it that only the person can resolve.
pub fn needs_the_person(output: &str) -> bool {
    return final_failure(output).is_some();
}

/// One count and the unit that follows it.
fn count_words(
    count: u64,
    unit: &str,
) -> String {
    return if count == 1 {
        format!("1 {unit}")
    } else {
        format!("{count} {unit}s")
    };
}

/// What:
///  A span of time as a person reads it:
/// whole minutes and seconds,
/// seconds alone below a minute,
/// and "less than a second" for a span of whole seconds that rounds to none.
/// Why:
///   The figure the words carry is a value a person compares with the wait they made,
/// so it is said in the units they count in
///  and never as a number of milliseconds.
fn span_words(span: Duration) -> String {
    let seconds: u64 = span.as_secs();
    if seconds == 0 {
        return String::from("less than a second");
    }
    let minutes: u64 = seconds / 60;
    let rest: u64 = seconds % 60;
    if minutes == 0 {
        return count_words(rest, "second");
    }
    if rest == 0 {
        return count_words(minutes, "minute");
    }
    return format!(
        "{} and {}",
        count_words(minutes, "minute"),
        count_words(rest, "second")
    );
}

/// The pauses the plan asks between the tries of a failure it gives `PROTECTED_BRANCH_TRIES` of:
/// the first pause and each doubling after it,
/// with none after the last try.
fn pauses_before_the_last_try(first: Duration) -> Duration {
    let mut span: Duration = Duration::ZERO;
    for try_number in 1..PROTECTED_BRANCH_TRIES {
        span = span.saturating_add(pause_before(try_number, first));
    }
    return span;
}

/// What:
///  The plain words the person's failure record starts with when a protected-branch refusal outlasted every try
///  `first` is the pause before the first new try.
/// Why:
///   The person is told what happened,
/// that the service tried it again,
/// how long the tries covered,
/// and what to do,
/// and
///  GitHub's own words follow them in the record;
/// the figure for the time is the pauses the plan asked between those tries,
/// because that is what
///  the service knows,
/// and the push runs themselves are measured by nobody.
/// The figure is the push's own count of tries and not a count of refusals,
/// so the words say that the last try was
///  refused and never that every try was.
/// The words name the two shapes the refusal has:
/// a branch rule that
///  refuses every try,
/// which needs the commit or the rule changed,
/// and a delay of the server's own,
/// which a plain push may pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// outOfTriesWords(firstPauseMs) // 'monochromatic-git-policy-cli: ... stopped ... after 5 tries over 2 minutes and 30 seconds ...'
/// ```
pub fn out_of_tries_words(first: Duration) -> String {
    return format!(
        "monochromatic-git-policy-cli: the server refused the last try of this push as an update to a protected branch, and the commit service has stopped trying this branch, after {PROTECTED_BRANCH_TRIES} tries over {span}. \
         What the server said on the last try is below. \
         A rule of the branch that refuses this commit every time (a branch that requires signed commits refuses a commit that is not signed) needs the commit or the rule changed: fix what the message names, then commit again. \
         When nothing in the message names something you can change, the refusal was the server's answer at that moment, and running `git push` by hand may land this commit unchanged.",
        span = span_words(pauses_before_the_last_try(first))
    );
}

/// The reading of a failed push's words is controlled beside it.
#[cfg(test)]
#[path = "push_retry_failure_tests.rs"]
mod tests;
