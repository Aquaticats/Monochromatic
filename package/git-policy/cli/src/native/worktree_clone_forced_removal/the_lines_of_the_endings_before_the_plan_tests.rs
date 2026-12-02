//! What:
//!  The controls of the two lines one ending made before the plan leaves:
//!  the act's own sentence,
//!  the act's own `blocker-ended` line,
//!  and the two facts that make them one record of one ending:
//!  the read that found the holder and what became of it are in both.
//! Why:
//!  The words of an ending are the session's take from the act and not a round's choice,
//!  so a control here pins the act's own text rather than a copy of it:
//!  a second wording would read as a second sentence for one fact,
//!  which is what the record's second point exists to prevent.
//!  Nothing here signals,
//!  starts a child or reads this machine's processes:
//!  the holder is stated,
//!  and every value the two lines carry is the control's own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = theLinesOfTheEndingsBeforeThePlan({ holder, result: 'killed', dataset, nonce });
//! expect(lines[0]).toContain('(killed)');
//! expect(lines[1]).toContain("signals='TERM,KILL'");
//! ```

use super::AnEndingBeforeThePlan;
use super::the_lines_of_the_endings_before_the_plan;
use crate::foundation::the_holders_a_forced_removal_hands_over::AHeldMount;
use crate::worktree_clone_forced_removal::blocker_end::EndResult;
use crate::worktree_clone_forced_removal::holder_endings::HolderKind;
use crate::worktree_clone_forced_removal::holder_preflight::AHolderProvedEndable;
use crate::worktree_clone_forced_removal::the_tasks_a_holder_namespace_has::HowItHolds;
use crate::worktree_clone_forced_removal::the_weighing_the_act_makes::AHolderTheActWeighed;
use crate::worktree_clone_mount_protocol::request_nonce::RequestNonce;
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
