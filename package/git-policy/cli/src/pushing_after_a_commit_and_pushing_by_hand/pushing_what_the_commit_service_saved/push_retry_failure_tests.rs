//! Controls for what a failed push's own words mean:
//! the failures that are final,
//! the one that is counted,
//! and the words the person reads when it is.

use super::*;
/// The words a refusal writes when the upload plan could not be worked out,
/// and the refusal for a program that was found and would not start,
/// which the record must tell apart from a missing one.
use crate::uploading_large_files::deciding_when_a_push_uploads_and_reading_a_host_key_refusal::lfs_pre_push::{
    PLAN_NOT_WORKED_OUT,
    plan_failed_message,
    start_failed_message,
};
/// The marker the commit service puts on a push it runs,
/// which makes the refusal name the service's own list rather than a shell's.
use crate::uploading_large_files::running_the_large_file_upload_before_a_push::lfs_program_search::PUSH_FROM_SERVICE;
/// The LFS step's refusal of a push whose `PATH` holds no program,
/// read through the code that makes it rather than through words written here.
use crate::uploading_large_files::running_the_large_file_upload_before_a_push::lfs_push_precheck::lfs_refusal;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_pauses::pause_before;
use std::ffi::OsString;
use std::time::Duration;

/// Only a reported conflict needs the person;
/// a stall and a refused connection do not.
#[test]
fn only_a_conflict_needs_the_person() {
    assert!(needs_the_person(
        "monochromatic-git-policy-cli: auto-push: not published: merging origin/main into main conflicts in: a.txt, b.txt. Nothing was pushed"
    ));
    for output in [
        "monochromatic-git-policy-cli: git push made no progress for 30 seconds and was stopped (limit=stall, bytes_moved=0, elapsed_seconds=30)",
        "fatal: unable to access 'https://example.invalid/': Could not resolve host: example.invalid",
        "",
    ] {
        assert!(!needs_the_person(output), "{output}");
    }
}

// The texts below are Git 2.56.0's own words, captured by running `git push` from that release against fixtures on
// 2026-11-03 (a bare remote with a declining hook; a local HTTP server that answers 401 or 403; a loopback `sshd` that accepts no
// key; a port nothing listens on), and checked against its source at tag `v2.56.0`.

/// `builtin/receive-pack.c` `"pre-receive hook declined"`,
/// shown by `transport.c` `print_ref_status` as `[remote rejected]`;
/// the
/// `remote:` line is the hook's own output.
const PRE_RECEIVE_DECLINED: &str = "remote: protected: pushes to main need a review        \nTo /srv/remote.git\n ! [remote rejected] main -> main (pre-receive hook declined)\nerror: failed to push some refs to '/srv/remote.git'\n";

/// A `pre-receive` hook that printed nothing and refused,
/// captured by running `git push` from Git 2.56.1 against a bare repository whose hook exits 1 without a word:
/// the reason is the same one and no `remote:` line stands above it.
const A_DECLINE_WITH_NO_REMOTE_LINE: &str = "To /srv/remote.git\n ! [remote rejected] main -> main (pre-receive hook declined)\nerror: failed to push some refs to '/srv/remote.git'\n";

/// What:
///  GitHub's answer to a push it refused because it could not check the integrity of the Git LFS objects the push
///  references,
///  word for word,
///  with the rejection line Git prints below it.
/// Why:
///   This is the shape every recorded sighting of the cause arrived in:
/// GitHub writes its own message as `remote:` lines,
/// and Git prints the refusal of the reference below them.
/// Citation:
///  `doc/troubleshooting/github-lfs-integrity-rejection.md`,
///  the section "A refused push of `main` on 2026-11-27T17:43:56-05:00,
///  cleared by a push by hand",
///  whose record holds these three lines for
///  `0f69dbfe932f8c95605e5f523538ee80253b7e2b`,
///  and the same lines for the thirteen refusals of `2026-11-27T01:26:26-05:00`.
///  A bare repository's own `pre-receive` hook printing the same two lines gives this refusal's bytes back,
///  which is the shape the controls of `the_background_commit_helper/after_commit_work_of_the_service/service_push_retry_tests.rs` run.
const GITHUB_LFS_INTEGRITY: &str = "remote: error: GH009: Git LFS object integrity could not be checked. Please contact GitHub support.\nremote: pre-receive hook declined\n ! [remote rejected]       0f69dbfe932f8c95605e5f523538ee80253b7e2b -> main (pre-receive hook declined)\n";

/// `builtin/receive-pack.c` `ret = "hook declined"` for the update hook,
/// with `rp_error("hook declined to update %s")`.
const UPDATE_DECLINED: &str = "remote: update says no        \nremote: error: hook declined to update refs/heads/main        \nTo /srv/remote.git\n ! [remote rejected] main -> main (hook declined)\nerror: failed to push some refs to '/srv/remote.git'\n";

/// A hosting service's own reason in the same position,
/// which names a hook and carries no code of its own.
/// GitHub writes this reason with its own `GH006` line in front of it,
/// so a refusal without the code is one nothing says is the protected-branch rule of a hosting service.
const PROTECTED_BRANCH_DECLINED: &str =
    " ! [remote rejected] main -> main (protected branch hook declined)\n";

/// What:
///  A hook decline whose own words merely carry the refusal's code,
///  and GitHub's answer to a push that would delete a protected branch.
/// Why:
///   The code alone is not the refusal:
/// a server's hook can print anything,
/// and GitHub uses the same family for refusals of its own that a retry turns into a tighter rule each time
///  (`GH006 Cannot delete this branch` was recorded in `doc/audit/git-usage.2026-06-05.md`).
/// The marker is GitHub's words for a refused update,
/// so neither of these is read as one.
const A_DECLINE_NAMING_THE_CODE: &str = "remote: our rules are filed under GH00642        \nTo /srv/remote.git\n ! [remote rejected] main -> main (pre-receive hook declined)\nerror: failed to push some refs to '/srv/remote.git'\n";

/// GitHub's answer to a push that would delete a protected branch.
const A_DELETION_REFUSED_AS_PROTECTED: &str = "remote: error: GH006: Cannot delete this branch        \nTo https://github.com/Aquaticats/Monochromatic\n ! [remote rejected]       main -> main (protected branch hook declined)\nerror: failed to push some refs to 'https://github.com/Aquaticats/Monochromatic'\n";

/// What:
///  GitHub's answer to the commit service's auto-push of `main`,
///  word for word,
/// at `2026-11-11T06:42-05:00`.
/// Why:
///   The wrapper printed this refusal as a server hook's decline and stopped pushing the branch until the next commit,
/// and a plain `git push origin main` of the same commit two minutes later landed it
///  (`doc/troubleshooting/github-protected-branch-refusal-that-cleared.md`).
/// The `GH006` line is the only part of it that says the refusal is the hosting service's protected-branch rule:
/// the reason beside it is the
///  position where any server writes its own words,
/// and the reason after the code is empty.
const GITHUB_PROTECTED_BRANCH: &str = "remote: error: GH006: Protected branch update failed for refs/heads/main.\nremote: \nTo https://github.com/Aquaticats/Monochromatic\n ! [remote rejected]       main -> main (protected branch hook declined)\nerror: failed to push some refs to 'https://github.com/Aquaticats/Monochromatic'\n";

/// `remote-curl.c` `die(_("Authentication failed for '%s'"))`,
/// for a 401 with a user name and no usable password.
const AUTHENTICATION_FAILED: &str =
    "remote: login needed\nfatal: Authentication failed for 'http://127.0.0.1:39197/r.git/'\n";

/// `prompt.c` `die("could not read %s%s", prompt, "terminal prompts disabled")`,
/// for a 401 with no user name and prompts off.
const PROMPTS_DISABLED: &str =
    "fatal: could not read Username for 'http://127.0.0.1:39197': terminal prompts disabled\n";

/// `http.c` `"The requested URL returned error: %ld"`,
/// for a 403.
const FORBIDDEN: &str = "remote: forbidden\nfatal: unable to access 'http://127.0.0.1:39871/r.git/': The requested URL returned error: 403\n";

/// OpenSSH's refusal of a key,
/// which Git relays;
/// real `ssh` against a loopback `sshd` that accepts no key.
const SSH_REFUSED: &str = "user@127.0.0.1: Permission denied (publickey).\nfatal: Could not read from remote repository.\n\nPlease make sure you have the correct access rights\nand the repository exists.\n";

/// OpenSSH's refusal of a host key this machine does not know,
/// which Git relays:
/// `confirm` (`sshconnect.c` at `V_10_6_P2` lines 603 to 627) sends the yes/no question to the no-answer program,
/// and an empty answer is not "yes".
const HOST_KEY_NOT_KNOWN: &str = "Host key verification failed.\nfatal: Could not read from remote repository.\n\nPlease make sure you have the correct access rights\nand the repository exists.\n";

/// `http.c` through curl,
/// for a port nothing listens on.
const CONNECTION_REFUSED: &str = "fatal: unable to access 'http://127.0.0.1:1/r.git/': Failed to connect to 127.0.0.1:1 after 0 ms: Could not connect to server\n";

/// curl,
/// for a name that does not resolve.
const UNRESOLVED: &str = "fatal: unable to access 'http://nonexistent.invalid/r.git/': Could not resolve host: nonexistent.invalid\n";

/// A login failure is final:
/// the service cannot log in,
/// and retrying only asks the remote again.
#[test]
fn an_authentication_failure_is_not_tried_again() {
    for output in [
        AUTHENTICATION_FAILED,
        PROMPTS_DISABLED,
        FORBIDDEN,
        SSH_REFUSED,
    ] {
        assert_eq!(final_failure(output), Some(FinalFailure::Login), "{output}");
        assert!(needs_the_person(output), "{output}");
    }
}

/// What:
///  A refusal GitHub answers with its protected-branch code is tried again,
///  and named by nothing as an unknown reason.
/// Why:
///   A protected-branch refusal is the server's answer at that moment,
///  never a property of the commit:
/// GitHub refused `29bae9bb87` with `GH006` at `2026-11-09T23:30:11-05:00` and took it unchanged moments later,
/// and refused the auto-push of `main` with it again at `2026-11-11T06:42-05:00`,
/// which a push by hand landed two minutes later
///  (`doc/troubleshooting/github-protected-branch-refusal-that-cleared.md`).
///   The owner's decision of 2026-11-11 is to retry it,
/// which the service's plan does within a fixed number of tries.
#[test]
fn a_github_protected_branch_refusal_is_tried_again() {
    assert_eq!(
        final_failure(GITHUB_PROTECTED_BRANCH),
        None,
        "{GITHUB_PROTECTED_BRANCH}"
    );
    assert!(
        !needs_the_person(GITHUB_PROTECTED_BRANCH),
        "the person is not sent to push by hand for it: {GITHUB_PROTECTED_BRANCH}"
    );
    assert_eq!(
        unrecognised_rejection(GITHUB_PROTECTED_BRANCH),
        None,
        "a refusal the release knows is not reported as a reason it does not: {GITHUB_PROTECTED_BRANCH}"
    );
}

/// What:
///  A host key this machine does not know leaves the retry scheduled,
///  and the record says which refusal it was,
///  how to add the key,
///  and that the service pushes the branch by itself once it knows the key.
/// Why:
///   The project's answer of 2026-11-20 is "Keep retrying":
///  no retry adds a host key,
///  but a person who adds it later gets the push with no new commit,
///  which a stop until the next commit would have cost them.
///  The refusal must not be a `FinalFailure`,
///  which is the reading the service stops on,
///  and the record must still say what to do:
///  the way out is the person's,
/// the waiting is the service's.
///  Plain `ssh` still asks its own question (`doc/troubleshooting/git-askpass-dialog-despite-terminal-prompt-off.md`).
#[test]
fn a_host_key_this_machine_does_not_know_is_retried_and_the_record_says_the_service_pushes_by_itself()
 {
    assert_eq!(
        final_failure(HOST_KEY_NOT_KNOWN),
        None,
        "the retry stays scheduled: {HOST_KEY_NOT_KNOWN}"
    );
    assert!(
        !needs_the_person(HOST_KEY_NOT_KNOWN),
        "nothing stops the retry for it: {HOST_KEY_NOT_KNOWN}"
    );
    let record: String = retried_failure_record(HOST_KEY_NOT_KNOWN);
    for said in [
        "plain `ssh <host>`",
        "`known_hosts`",
        "push again",
        "keeps its usual retry schedule",
        "pushes this branch by itself once this machine knows the key",
        "no new commit is needed",
    ] {
        assert!(record.contains(said), "{said} in {record}");
    }
    assert!(
        record.ends_with(HOST_KEY_NOT_KNOWN),
        "the program's own words stay below ours: {record}"
    );
    assert_eq!(
        unrecognised_rejection(HOST_KEY_NOT_KNOWN),
        None,
        "a refusal this release knows is not named as a reason it does not: {HOST_KEY_NOT_KNOWN}"
    );
}

/// What:
///  A push the LFS step refused because `git-lfs` is not in the folders it searches stays scheduled,
///  and its record names the program and the list searched,
///  then says the push goes by itself at a later try once it is found.
/// Why:
///   The session's choice of 2026-12-02 keeps the retry for this cause,
///  which is the shape of the host key's answer of 2026-11-20,
///  because the person clears it without making a commit;
///  a record that named only the cause would send them to a push by hand the service is about to make.
///  The refusal comes from `lfs_refusal`,
///  which is what the push itself runs before anything starts,
///  so the words are the ones a push really leaves.
#[test]
fn a_push_whose_lfs_step_finds_no_git_lfs_stays_scheduled_and_its_record_says_the_service_pushes_by_itself()
 {
    let searched: OsString = OsString::from("/nonexistent/folder-this-push-searches");
    let environment: Vec<(OsString, OsString)> = vec![
        (OsString::from(PUSH_FROM_SERVICE), OsString::from("1")),
        (OsString::from("PATH"), searched.clone()),
    ];
    let region: Vec<OsString> = vec![OsString::from("origin"), OsString::from("main")];
    let refusal: String = lfs_refusal(
        &[],
        region.as_slice(),
        environment.as_slice(),
        std::path::Path::new("/"),
    )
    .expect("a PATH without the program refuses the push");
    assert_eq!(
        final_failure(refusal.as_str()),
        None,
        "the retry stays scheduled: {refusal}"
    );
    assert!(
        !needs_the_person(refusal.as_str()),
        "nothing stops the retry for it: {refusal}"
    );
    let record: String = retried_failure_record(refusal.as_str());
    for said in [
        "`git-lfs` was not found in the folders this push searches",
        "/nonexistent/folder-this-push-searches",
        "searched the commit service's own `PATH`",
        "keeps its usual retry schedule",
        "pushes this branch by itself at a later try",
        "no new commit is needed",
    ] {
        assert!(record.contains(said), "{said} in {record}");
    }
    assert!(
        record.ends_with(refusal.as_str()),
        "the refusal's own words stay below ours: {record}"
    );
}

/// What:
///  The promise is added to a refusal that says what was not found or could not be worked out,
///  and to no other refusal of the LFS step.
/// Why:
///  A program that is there and would not start is not a missing one,
///  so a promise to push once it is found would name a state the machine is not in,
///  and a plan that could not be worked out is the other cause the session's choice covers.
#[test]
fn the_promise_is_added_only_to_a_refusal_that_says_what_was_not_there() {
    let planned: String = plan_failed_message("git rev-parse exited with status 128");
    assert!(
        planned.contains(PLAN_NOT_WORKED_OUT),
        "the refusal says the plan could not be worked out: {planned}"
    );
    assert_eq!(
        final_failure(planned.as_str()),
        None,
        "the retry stays scheduled: {planned}"
    );
    let planned_record: String = retried_failure_record(planned.as_str());
    assert!(
        planned_record.contains("pushes this branch by itself at a later try"),
        "{planned_record}"
    );
    assert!(
        planned_record.ends_with(planned.as_str()),
        "{planned_record}"
    );
    let unstartable: String =
        start_failed_message("/opt/lfs/bin/git-lfs", "Permission denied (os error 13)");
    assert_eq!(
        retried_failure_record(unstartable.as_str()),
        unstartable,
        "a program that was found keeps its own words alone"
    );
}

/// What:
///  A failure whose words ask nothing of the person is recorded exactly as the program printed it.
/// Why:
///   The record is what the person reads beside the journal's warning about an unknown rejection,
///  and adding our words to a failure we know nothing about would label it as another cause.
#[test]
fn a_retried_failure_with_no_words_of_ours_keeps_the_programs_own() {
    assert_eq!(retried_failure_record(UNRESOLVED), UNRESOLVED);
}

/// What:
///  A push whose pre-push hook already printed the upload's explanation of an unknown host key gets that explanation
///  once,
/// with the promise above it and no second sentence.
/// Why:
///   An LFS upload inside the push is refused for the same unknown key,
///  and the explanation it prints already says the key is unknown and names the host its destination gives;
///  a record that put the sentence above it told one refusal twice,
///  and its copy wrote `ssh <host>` where the words below named the machine.
#[test]
fn a_record_of_a_push_whose_hook_already_said_the_sentence_keeps_it_once_and_adds_the_promise() {
    let explained: String = crate::uploading_large_files::running_the_large_file_upload_before_a_push::lfs_upload_explanations::explanation_after_failure(
        "exited with status 2",
        std::ffi::OsStr::new("ssh://git@git.example.invalid/owner/repo.git"),
        b"Host key verification failed.\nfatal: Could not read from remote repository.",
    );
    let pushed: String = format!(
        "Host key verification failed.\nfatal: Could not read from remote repository.\n{explained}error: failed to push some refs\n"
    );
    assert_eq!(
        final_failure(pushed.as_str()),
        None,
        "the upload's own sentence is no final failure: {pushed}"
    );
    let record: String = retried_failure_record(pushed.as_str());
    assert_eq!(
        record.matches("does not know the SSH host key").count(),
        1,
        "one refusal is told once: {record}"
    );
    assert!(
        record.contains("`ssh git.example.invalid`"),
        "the host the upload named is still named: {record}"
    );
    assert!(
        record.contains("keeps its usual retry schedule"),
        "the promise the plan keeps is added: {record}"
    );
    assert!(
        record.ends_with(pushed.as_str()),
        "the program's own words stay below ours: {record}"
    );
}

/// What:
///  A push refused for an unknown host key gets the sentence and the promise
///  even when the remote's URL names a certificate.
/// Why:
///   Git ends a push its hook refused with `failed to push some refs to '<url>'`,
///  so a remote named for a certificate puts that word in the push's words;
///  the word is the remote's name and not a refusal's,
///  and the person still needs the way to add the key,
///  with the promise that the service keeps trying.
#[test]
fn a_record_of_a_push_refused_for_an_unknown_key_whose_remote_names_a_certificate_gets_both() {
    let pushed: &str = "Host key verification failed.\nfatal: Could not read from remote repository.\n\
                        error: failed to push some refs to 'git@github.com:acme/certificate-manager.git'\n";
    let record: String = retried_failure_record(pushed);
    assert!(
        record.contains("does not know the SSH host key"),
        "{record}"
    );
    assert!(
        record.contains("Connect once with plain `ssh <host>`"),
        "{record}"
    );
    assert!(
        record.contains("keeps its usual retry schedule"),
        "{record}"
    );
    assert!(
        record.ends_with(pushed),
        "the program's own words stay below ours: {record}"
    );
    assert_eq!(
        final_failure(pushed),
        None,
        "the service keeps retrying this one: {pushed}"
    );
}

/// What:
///  A server hook whose own message prints OpenSSH's words for a host key this machine does not know stays a hook's
///  decline.
/// Why:
///   A hook that reaches another host over SSH can print those words about its own connection,
///  and the push's cause is then the server's refusal and not this machine's `known_hosts`;
///  the reading of those words must not answer before the hook's decline,
///  as `main` orders its readings,
///  so the person is told the cause that is theirs and not a key this machine does know or cannot add.
#[test]
fn a_hook_that_prints_the_unknown_host_key_words_is_still_a_decline() {
    let output: &str = "remote: Host key verification failed.\nTo /srv/remote.git\n ! [remote rejected] main -> main (pre-receive hook declined)\nerror: failed to push some refs to '/srv/remote.git'\n";
    assert_eq!(
        final_failure(output),
        Some(FinalFailure::Declined),
        "the hook's echoed words decide nothing: {output}"
    );
}

/// A server hook's decline is final,
/// whichever hook declined and whoever wrote its reason,
/// as long as neither the words GitHub answers with nor a protected-branch update's refusal is there.
#[test]
fn a_server_hook_decline_is_not_tried_again() {
    for output in [
        PRE_RECEIVE_DECLINED,
        UPDATE_DECLINED,
        PROTECTED_BRANCH_DECLINED,
        A_DECLINE_NAMING_THE_CODE,
        A_DELETION_REFUSED_AS_PROTECTED,
    ] {
        assert_eq!(
            final_failure(output),
            Some(FinalFailure::Declined),
            "{output}"
        );
        assert_eq!(
            protected_branch_refusal(output),
            None,
            "nothing here is an update a retry can wait out: {output}"
        );
    }
}

/// What:
///  A push GitHub refused because it could not check the integrity of the Git LFS objects it references is not a hook
///  decline:
///  the retry plan takes it,
///  it is given no count of tries,
///  and it is not named as a reason this release does not know.
/// Why:
///   Every such refusal this repository recorded cleared with no change to the commit,
/// so the server's answer was that moment's and nothing about a later try
/// (`doc/troubleshooting/github-lfs-integrity-rejection.md`);
/// the owner's answer of 2026-11-29 is that this one refusal stops being read as a decline and takes the schedule every
///  unclassified refusal already gets,
/// while every other hook decline stays final
/// (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
/// "A push GitHub refuses with GH009:
/// keep trying";
/// option C of
/// `doc/planning/cli-git-push-refused-by-the-server-with-gh009.md`).
///   The words it is matched on are GitHub's own code and sentence for it:
/// the reason beside them,
///  `pre-receive hook declined`,
/// is where that server writes any of its own rules,
/// and the code family alone also covers refusals nobody has read.
#[test]
fn a_github_lfs_integrity_refusal_is_not_a_decline_and_is_tried_again() {
    assert_eq!(
        final_failure(GITHUB_LFS_INTEGRITY),
        None,
        "the retry plan takes this refusal: {GITHUB_LFS_INTEGRITY}"
    );
    assert!(
        !needs_the_person(GITHUB_LFS_INTEGRITY),
        "nothing stops the retry for it: {GITHUB_LFS_INTEGRITY}"
    );
    assert_eq!(
        unrecognised_rejection(GITHUB_LFS_INTEGRITY),
        None,
        "a refusal this release knows is not named as a reason it does not: {GITHUB_LFS_INTEGRITY}"
    );
    assert!(
        !out_of_tries(GITHUB_LFS_INTEGRITY, 1_000),
        "no count of tries is given it: it takes the schedule that has none"
    );
}

/// What:
///  Every other hook decline stays final:
///  a `pre-receive` decline whose only words are the hook's own,
///  the same reason with no `remote:` line at all,
///  an update hook's decline,
///  a hosting service's own reason that names a hook,
///  and GitHub's answer to a push that would delete a protected branch;
///  and the one GitHub code that is retried keeps the count it is retried by.
/// Why:
///   The owner's answer of 2026-11-29 amends the decision of 2026-11-03 for one refusal and no other,
/// and the refusal is matched on GitHub's words for it.
/// A decline with no such words is the server's rule as this release has always read it,
/// so it stops the retry until the person's next commit
/// (`doc/troubleshooting/github-lfs-integrity-rejection.md`,
/// which holds this cause beside refusals of other causes for that reason).
#[test]
fn every_other_hook_decline_stays_final_beside_that_one() {
    for output in [
        PRE_RECEIVE_DECLINED,
        A_DECLINE_WITH_NO_REMOTE_LINE,
        UPDATE_DECLINED,
        PROTECTED_BRANCH_DECLINED,
        A_DECLINE_NAMING_THE_CODE,
        A_DELETION_REFUSED_AS_PROTECTED,
    ] {
        assert_eq!(
            final_failure(output),
            Some(FinalFailure::Declined),
            "a decline with no `GH009` words is final: {output}"
        );
        assert!(
            !out_of_tries(output, 1_000),
            "a final decline reaches no count of tries either: {output}"
        );
    }
    assert_eq!(
        final_failure(GITHUB_PROTECTED_BRANCH),
        None,
        "GitHub's protected-branch code is still retried, not read as a decline: {GITHUB_PROTECTED_BRANCH}"
    );
    assert!(
        out_of_tries(GITHUB_PROTECTED_BRANCH, PROTECTED_BRANCH_TRIES),
        "and it keeps the count of tries it is retried by: {GITHUB_PROTECTED_BRANCH}"
    );
}

/// What:
///  A push whose output holds the `GH009` words beside another cause is read in the order this release has always
///  read causes in,
///  and the refusal of one reference exempts the decline of every reference of that push,
///  because GitHub's code names no reference.
/// Why:
///   The reading asks for a conflict first,
/// then for a decline,
/// then for a login;
/// the `GH009` words only keep the decline reading from answering,
/// so a conflict is still a conflict and a login is still a login.
///   The protected-branch code already exempts the decline of the whole push in one reading
/// (`protected_branch_refusal` over the whole output),
/// and the `GH009` words do the same for the same reason:
/// GitHub writes them on a `remote:` line of their own,
/// which names no reference,
/// so nothing in the push's output ties them to one refusal.
#[test]
fn a_lfs_refusal_beside_another_cause_is_read_in_the_order_the_release_has() {
    let with_a_conflict: String = format!(
        "monochromatic-git-policy-cli: auto-push: not published: merging origin/main into main conflicts in: a.txt\n{GITHUB_LFS_INTEGRITY}"
    );
    assert_eq!(
        final_failure(with_a_conflict.as_str()),
        Some(FinalFailure::Conflict),
        "a conflict is read before anything else: {with_a_conflict}"
    );
    let with_a_login: String = format!("{GITHUB_LFS_INTEGRITY}{AUTHENTICATION_FAILED}");
    assert_eq!(
        final_failure(with_a_login.as_str()),
        Some(FinalFailure::Login),
        "a login the service does not have is read after the decline and before the retry: {with_a_login}"
    );
    let with_another_refs_decline: String = format!("{GITHUB_LFS_INTEGRITY}{UPDATE_DECLINED}");
    assert_eq!(
        final_failure(with_another_refs_decline.as_str()),
        None,
        "the `GH009` words exempt the decline of every reference of the push, as the protected-branch code does: {with_another_refs_decline}"
    );
}

/// Being offline is not a login failure and not a decline:
/// it is tried again,
/// as is a stall.
#[test]
fn an_offline_failure_is_still_tried_again() {
    for output in [
        CONNECTION_REFUSED,
        UNRESOLVED,
        "monochromatic-git-policy-cli: git push made no progress for 30 seconds and was stopped (limit=stall, bytes_moved=0, elapsed_seconds=30)",
    ] {
        assert_eq!(final_failure(output), None, "{output}");
    }
}

/// An HTTP 5xx answer of the LFS server is outside our control,
/// like a network that is down:
/// the push that met it ends with the
///  program's words and the wrapper's explanation,
/// and no final failure is read from them,
/// so the plan tries the push again by
///  itself (pick 12 of the shipped-limits audit,
/// the coordinator's under the owner's delegation,
/// open to the owner's veto).
#[test]
fn an_lfs_server_error_is_tried_again_by_the_plan() {
    for status in ["500", "502", "503", "504"] {
        let program_words: String = format!(
            "batch response: Fatal error: Server error https://<credentials>@lfs.example.invalid/objects/batch from HTTP {status}"
        );
        let output: String = format!(
            "{program_words}\n{}",
            crate::uploading_large_files::deciding_when_a_push_uploads_and_reading_a_host_key_refusal::lfs_pre_push::failed_message("exited with status 2")
        );
        assert_eq!(final_failure(output.as_str()), None, "{output}");
        assert_eq!(
            unrecognised_rejection(output.as_str()),
            None,
            "a failure that is not a rejection names nothing: {output}"
        );
    }
}

/// What:
///  The plain words of a failure that stops the retry say what is known,
///  and nothing the wrapper cannot know.
/// Why:
///   GitHub refused a push of `main` at `2026-11-09T23:30:11-05:00` with
///  GitHub's own words `GH006: Protected branch update failed for refs/heads/main.`,
///  the wrapper said that trying again would be refused the same way,
///  and a plain `git push origin main` moments later succeeded
///  (`doc/troubleshooting/github-protected-branch-refusal-that-cleared.md`).
/// The owner's decision keeps the retry's behaviour,
/// so the words say the decline,
///  that this branch waits for the next commit,
///  and that a push by hand may still land.
#[test]
fn the_words_of_a_final_failure_say_what_is_known_and_promise_no_outcome() {
    assert_eq!(
        plain_words(FinalFailure::Conflict),
        None,
        "a conflict's report already says what to do"
    );
    let login: &str = plain_words(FinalFailure::Login).expect("a login failure is worded");
    assert!(
        login.contains("wants a login") && login.contains("until your next commit"),
        "{login}"
    );
    let declined: &str = plain_words(FinalFailure::Declined).expect("a decline is worded");
    for said in [
        "a hook on the server",
        "declined it",
        "until your next commit",
        "may succeed",
    ] {
        assert!(declined.contains(said), "{said} in {declined}");
    }
    for absent in ["refused the same way", "would be refused"] {
        assert!(!declined.contains(absent), "{absent} in {declined}");
    }
}

/// What:
///  A protected-branch refusal is given a fixed number of tries and no more,
///  while a plain hook decline never reaches a count of its own.
/// Why:
///   The owner asked on 2026-11-11 that the wrapper retry GitHub's `GH006`,
/// and "nothing should ever wait forever or indefinitely" means the retry ends;
/// the count is at least two because the first failure of a push always plans its next try,
/// so a bound of one would leave the service planning a try it must not make.
#[test]
fn a_protected_branch_refusal_is_given_a_fixed_number_of_tries() {
    // The first failure of a push always plans its next try, so a bound below two would leave the service planning a try it must not
    //  make: the figure is checked where it is compiled, not where the control runs.
    const _: () = assert!(PROTECTED_BRANCH_TRIES >= 2);
    for try_number in 1..PROTECTED_BRANCH_TRIES {
        assert!(
            !out_of_tries(GITHUB_PROTECTED_BRANCH, try_number),
            "try {try_number} is not the last one"
        );
    }
    for try_number in [PROTECTED_BRANCH_TRIES, PROTECTED_BRANCH_TRIES + 1, 1_000] {
        assert!(
            out_of_tries(GITHUB_PROTECTED_BRANCH, try_number),
            "try {try_number} is past the bound"
        );
    }
    for output in [
        PRE_RECEIVE_DECLINED,
        UPDATE_DECLINED,
        PROTECTED_BRANCH_DECLINED,
        A_DECLINE_NAMING_THE_CODE,
        A_DELETION_REFUSED_AS_PROTECTED,
    ] {
        assert!(
            !out_of_tries(output, 1_000),
            "a refusal that is not an update this release reads is final and never counted: {output}"
        );
    }
    for output in [CONNECTION_REFUSED, UNRESOLVED] {
        assert!(
            !out_of_tries(output, 1_000),
            "a cause that can pass is retried until it passes and has no count: {output}"
        );
    }
}

/// What:
///  The words of a protected-branch refusal that outlasted its tries name what the server did,
///  the number of tries,
///  how long their pauses covered,
///  and both ways out;
///  and they promise no try that is not coming.
/// Why:
///   The person has to know that the service gave up and when,
/// otherwise the quiet branch looks like a push that is still being tried.
#[test]
fn the_words_of_a_refusal_that_outlasted_its_tries_name_the_tries_and_the_time() {
    let first: Duration = Duration::from_secs(10);
    let span: Duration = (1..PROTECTED_BRANCH_TRIES)
        .map(|try_number| {
            return pause_before(try_number, first);
        })
        .fold(Duration::ZERO, |sum, pause| {
            return sum + pause;
        });
    let words: String = out_of_tries_words(first);
    let tries_phrase: String = format!("after {PROTECTED_BRANCH_TRIES} tries over");
    let span_phrase: String = format!(
        "{} minutes and {} seconds",
        span.as_secs() / 60,
        span.as_secs() % 60
    );
    for said in [
        "the server refused the last try of this push as an update to a protected branch",
        "stopped trying this branch",
        "signed commits",
        "commit again",
        "`git push` by hand",
        tries_phrase.as_str(),
        span_phrase.as_str(),
    ] {
        assert!(words.contains(said), "{said} in {words}");
    }
    // The count is the push's own, so the words never claim that every try met the refusal.
    for absent in ["until the push lands", "keeps trying", "tried it"] {
        assert!(!words.contains(absent), "{absent} in {words}");
    }
    // A plan whose pauses add up to less than a minute says seconds, and one that adds up to none says so.
    let short: Duration = Duration::from_secs(1);
    let short_span: u64 = (1..PROTECTED_BRANCH_TRIES)
        .map(|try_number| {
            return pause_before(try_number, short).as_secs();
        })
        .sum();
    let short_words: String = out_of_tries_words(short);
    assert!(
        short_words.contains(&format!("{short_span} seconds")),
        "{short_words}"
    );
    assert!(
        !short_words.contains("minutes"),
        "a span under a minute names no minutes: {short_words}"
    );
    let tiny_words: String = out_of_tries_words(Duration::from_millis(1));
    assert!(tiny_words.contains("less than a second"), "{tiny_words}");
}

/// A rejection by the server whose reason this release does not know stays retried,
/// and is found so the journal can name it.
#[test]
fn a_rejection_nobody_knows_is_retried_and_named() {
    let output: &str = "To /srv/remote.git\n ! [remote rejected] main -> main (prohibited by the review system)\nerror: failed to push some refs\n";
    assert_eq!(final_failure(output), None);
    assert_eq!(
        unrecognised_rejection(output).as_deref(),
        Some("! [remote rejected] main -> main (prohibited by the review system)")
    );
    assert_eq!(
        unrecognised_rejection(CONNECTION_REFUSED),
        None,
        "a failure that is not a rejection names nothing"
    );
}
