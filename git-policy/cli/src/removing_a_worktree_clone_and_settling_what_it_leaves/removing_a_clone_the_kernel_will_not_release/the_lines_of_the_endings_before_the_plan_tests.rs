//! What:
//!  The controls of the two lines one ending made before the plan leaves:
//!  the act's own sentence,
//!  the act's own `blocker-ended` line,
//!  the two facts that make them one record of one ending:
//!  the read that found the holder and what became of it are in both,
//!  and the one journal entry that ending files,
//!  whose fields are that line's.
//! Why:
//!  The words of an ending are the session's take from the act and not a round's choice,
//!  so a control here pins the act's own text rather than a copy of it:
//!  a second wording would read as a second sentence for one fact,
//!  which is what the record's second point exists to prevent.
//!  Nothing here signals,
//!  starts a child or reads this machine's processes:
//!  the holder is stated,
//!  and every value the two lines carry is the control's own,
//!  except the one control that reads an entry back from a socket of its own,
//!  whose body runs in a child of the test binary because a socket's name reaches a shipped call
//!  through this process's environment.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = theLinesOfTheEndingsBeforeThePlan({ holder, result: 'killed', dataset, nonce });
//! expect(lines[0]).toContain('(killed)');
//! expect(lines[1]).toContain("signals='TERM,KILL'");
//! ```

use super::AnEndingBeforeThePlan;
use super::the_lines_of_the_endings_before_the_plan;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::AHeldMount;
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::writing_to_the_system_journal::CLIENT_IDENTIFIER;
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::TEST_SOCKET_VARIABLE;
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::a_journal_socket_of_a_control::{
    THE_PROTOCOLS_OWN_FIELDS,
    a_socket_name,
    nothing_more_arrived,
    the_one_entry,
    the_pairs_of_a_blocker_line,
    the_socket_of_the_entry,
};
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_with_an_environment_of_its_own;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::blocker_end::EndResult;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_endings::HolderKind;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_preflight::AHolderProvedEndable;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::HowItHolds;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_weighing_the_act_makes::AHolderTheActWeighed;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::path::PathBuf;

///  The clone's own name in these controls.
const A_DATASET: &str = "pool/slots/fix-flaky-test";

///  The request the act answers,
///  which is the plan's own unmount nonce.
const THE_NONCE: &str = "00112233445566778899aabbccddeeff";

///  The namespace the stated holder stands in.
const A_NAMESPACE: &str = "mnt:[4026532001]";

///  The mount the stated holder's clone sits at.
const A_MOUNT: u64 = 47;

///  The number of the stated holder.
const A_HOLDER: i32 = 4242;

///  The start time the kernel recorded for the stated holder.
const A_STARTED: u64 = 900_001;

///  The session the stated holder belonged to.
const A_SESSION: i32 = 4100;

///  The command word the kernel printed for the stated holder.
const A_COMMAND: &str = "bash";

///  The unit a refusal would name for the half that spared a holder,
///  which no line of an ending reads and which these controls state whole.
const A_UNIT: &str = "/user.slice/user-1000.slice/run-1.scope";

///  One holder of the command's own namespace,
///  as the act weighed it.
fn a_holder(how: HowItHolds) -> AHolderTheActWeighed {
    return AHolderTheActWeighed {
        at: String::from("this command's own mount namespace holds the clone at /srv/slot"),
        namespace: String::from(A_NAMESPACE),
        mounts: vec![AHeldMount {
            mount_id: A_MOUNT,
            mount_point: PathBuf::from("/srv/slot"),
        }],
        proved: AHolderProvedEndable {
            kind: HolderKind::PathHolder,
            pid: A_HOLDER,
            started: A_STARTED,
        },
        command: String::from(A_COMMAND),
        session: A_SESSION,
        how,
        protected: false,
        spared: None,
        spared_by_group: String::from(A_UNIT),
    };
}

///  The request the two lines' record repeats.
fn the_nonce() -> RequestNonce {
    return RequestNonce::parse(THE_NONCE).expect("the control's nonce is canonical");
}

/// What:
///  The two lines name one holder,
///  one read and one ending,
///  in the act's own order:
///  the sentence first,
///  the record's line second.
/// Why:
///  A person reads what happened before the record of it,
///  and a reader that compared the two must find the same process,
///  the same read and the same ending in both.
#[test]
fn the_two_lines_name_one_holder_one_read_and_one_ending() {
    let holder: AHolderTheActWeighed = a_holder(HowItHolds::OpenFile);
    let lines: Vec<String> = the_lines_of_the_endings_before_the_plan(&AnEndingBeforeThePlan {
        holder: &holder,
        result: EndResult::ExitedAfterTheAsk,
        dataset: A_DATASET,
        nonce: &the_nonce(),
    });
    assert_eq!(
        lines.len(),
        2,
        "one ending leaves the sentence and the record's line"
    );
    assert_eq!(
        lines[0],
        format!(
            "two forces were given, so this removal ended process {A_HOLDER} ({A_COMMAND}) in mount namespace {A_NAMESPACE}, which held the clone at /srv/slot through an open file (exited-after-the-ask)"
        ),
        "the sentence is the act's own, with the read that found the holder in it"
    );
    assert_eq!(
        lines[1],
        format!(
            "forced-removal blocker-ended dataset='{A_DATASET}' nonce='{THE_NONCE}' namespace='{A_NAMESPACE}' mount={A_MOUNT} pid={A_HOLDER} started={A_STARTED} session={A_SESSION} found-by='open-file' signals='TERM' result=exited-after-the-ask"
        ),
        "the record's line is the act's own, with the same read and the same ending"
    );
}

/// What:
///  A holder the kill ended carries both signals in the record,
///  and the sentence says the kill ended it.
/// Why:
///  `signals` is the field a reader searches to tell an ending on the ask from one on the kill,
///  and the two must never disagree with the sentence beside them.
#[test]
fn a_holder_the_kill_ended_says_both_signals_in_the_record() {
    let holder: AHolderTheActWeighed = a_holder(HowItHolds::Socket);
    let lines: Vec<String> = the_lines_of_the_endings_before_the_plan(&AnEndingBeforeThePlan {
        holder: &holder,
        result: EndResult::Killed,
        dataset: A_DATASET,
        nonce: &the_nonce(),
    });
    assert!(
        lines[0].ends_with("through a bound socket (killed)"),
        "the sentence names the read and the ending: {}",
        lines[0]
    );
    assert!(
        lines[1].contains("found-by='socket' signals='TERM,KILL' result=killed"),
        "the record names the read, both signals and the ending: {}",
        lines[1]
    );
}

/// What:
///  A holder the kernel reported gone was sent no signal,
///  and the record says so.
/// Why:
///  An empty `signals` list is the only field that tells a person that nothing was sent,
///  and a record that claimed an ask for such a holder would credit this removal with a signal it never made.
#[test]
fn a_holder_that_had_gone_says_no_signal_was_sent() {
    let holder: AHolderTheActWeighed = a_holder(HowItHolds::Mapping);
    let lines: Vec<String> = the_lines_of_the_endings_before_the_plan(&AnEndingBeforeThePlan {
        holder: &holder,
        result: EndResult::Gone,
        dataset: A_DATASET,
        nonce: &the_nonce(),
    });
    assert!(
        lines[1].contains("signals='' result=gone"),
        "a holder that had gone was sent nothing: {}",
        lines[1]
    );
}

/// What:
///  The field the journal entry carries each fact of the `blocker-ended` line under,
///  one line of this list per fact.
/// Why:
///  The project's answer is that the account's journal is the record of who a forced removal ended,
///  and an ending made before the plan is an ending like any other,
///  so the entry and the line a person reads have to say the same thing about it;
///  one list names both of every fact,
///  and the control below compares the two by it,
///  so a fact the line prints and the entry does not carry fails here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FIELDS_THE_LINE_HAS: [string, string][] = [['dataset', 'CLI_GIT_FORCED_DATASET'], /* … */];
/// ```
const THE_FIELDS_THE_LINE_HAS: &[(&str, &str)] = &[
    ("dataset", "CLI_GIT_FORCED_DATASET"),
    ("nonce", "CLI_GIT_FORCED_NONCE"),
    ("namespace", "CLI_GIT_FORCED_NAMESPACE"),
    ("mount", "CLI_GIT_FORCED_MOUNT"),
    ("pid", "CLI_GIT_FORCED_PID"),
    ("started", "CLI_GIT_FORCED_STARTED"),
    ("session", "CLI_GIT_FORCED_SESSION"),
    ("found-by", "CLI_GIT_FORCED_FOUND_BY"),
    ("signals", "CLI_GIT_FORCED_SIGNALS"),
    ("result", "CLI_GIT_FORCED_RESULT"),
];

/// What:
///  An ending made before the plan files exactly one journal entry under the wrapper's own identifier,
///  its message is the `blocker-ended` line the report prints,
///  and every fact that line has is a field of the entry with that line's value.
/// Why:
///  The two acts of a removal that ends holders build the same line,
///  and the one that runs before the plan is the one a two-force removal reaches first,
///  so an ending it made has to be in the record the project chose just as an ending after the plan is;
///  a member of this act that printed the line and filed nothing would leave the record with a hole.
///  The body runs in a child of this test binary because the socket's name reaches a shipped call through
///  this process's environment,
///  which no control of a threaded run may set in the run's own process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runTheBodyWithAnEnvironmentOfItsOwn(module, 'an_ending_before_the_plan_files_one_entry_of_its_line', [[SOCKET_SWITCH, '@name']], [], () => {
///   const socket = bind(name);
///   const lines = theLinesOfTheEndingsBeforeThePlan({ holder, result, dataset, nonce });
///   const entry = theOneEntry(socket);
///   expect(entry.get('MESSAGE')).toBe(lines[1]);
/// });
/// ```
#[test]
fn an_ending_before_the_plan_files_one_entry_of_its_line() {
    let named: String = a_socket_name("one-ending-before-the-plan");
    run_the_body_with_an_environment_of_its_own(
        module_path!(),
        "an_ending_before_the_plan_files_one_entry_of_its_line",
        &[(TEST_SOCKET_VARIABLE, OsStr::new(named.as_str()))],
        &[],
        || {
            let socket = the_socket_of_the_entry();
            let holder: AHolderTheActWeighed = a_holder(HowItHolds::OpenFile);
            let lines: Vec<String> =
                the_lines_of_the_endings_before_the_plan(&AnEndingBeforeThePlan {
                    holder: &holder,
                    result: EndResult::Killed,
                    dataset: A_DATASET,
                    nonce: &the_nonce(),
                });
            let entry: BTreeMap<String, String> = the_one_entry(&socket);
            assert!(
                nothing_more_arrived(&socket),
                "one ending files one entry and no second one: {entry:?}"
            );
            assert_eq!(
                entry.get("SYSLOG_IDENTIFIER").map(String::as_str),
                Some(CLIENT_IDENTIFIER),
                "the entry is the wrapper's own, and a person finds it under that identifier: {entry:?}"
            );
            assert_eq!(
                entry.get("MESSAGE").map(String::as_str),
                Some(lines[1].as_str()),
                "the entry's message is the line the report prints: {entry:?} against {}",
                lines[1]
            );
            let printed: BTreeMap<String, String> = the_pairs_of_a_blocker_line(lines[1].as_str());
            assert_eq!(
                printed.len(),
                THE_FIELDS_THE_LINE_HAS.len(),
                "the line prints one fact per entry of the list: {printed:?}"
            );
            assert_eq!(
                entry.len(),
                THE_FIELDS_THE_LINE_HAS.len() + THE_PROTOCOLS_OWN_FIELDS,
                "the entry carries one field per fact of the line and the protocol's own three: {entry:?}"
            );
            for (key, field) in THE_FIELDS_THE_LINE_HAS {
                assert_eq!(
                    entry.get(*field),
                    printed.get(*key),
                    "the entry's {field} is the line's own {key}, and the line reads {}",
                    lines[1]
                );
            }
            assert_eq!(
                printed.get("result").map(String::as_str),
                Some("killed"),
                "the entry and the line name the ending the act made: {printed:?}"
            );
        },
    );
}
