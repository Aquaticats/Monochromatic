//! Controls for joining the pop-up answer to the service:
//! application,
//! undo,
//! countdown marking,
//! failure quiet and the pending permission path.

/// What:
///     `super::*` brings the pop-up flow methods and types of `popup_flow.rs`
///     into this test file,
///     private names included.
/// Why:
///     The controls apply pop-up answers and confirm permission answers
///     through the core's pop-up flow methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as popupFlow from './popup_flow.ts';
/// ```
use super::*;
/// What:
///     `ChangeOutcome` is what one change produced:
///     its reply,
///     optional plan,
///     undo record and last-change values.
/// Why:
///     The controls read the `ChangeOutcome` that `apply_change` and
///     `confirm_pending_permission` return to check the stored answer and reply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeOutcome } from './changes_types.ts';
/// ```
use crate::changes_types::ChangeOutcome;
/// What:
///     `ServiceData` is the stored service state record,
///     `UndoAction` is what a change did
///     (rules edit or other rule),
///     and `UndoRecord` is one last change with its time and action.
/// Why:
///     The controls store an earlier person's `UndoRecord` with an `UndoAction` in `ServiceData`
///     and check that a countdown answer leaves that record alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceData, UndoAction, UndoRecord } from './data.ts';
/// ```
use crate::data::{
    ServiceData,
    UndoAction,
    UndoRecord,
};
/// What:
///     `RefusalOutcome` says what recording a refusal did (explained,
///     queued,
///     known or ignored),
///     and `remove_ended_rules` drops answers whose expiry passed.
/// Why:
///     The controls start from a real queued refusal through the core and check the outcome
///     and the answers left after `remove_ended_rules` runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RefusalOutcome, removeEndedRules } from '../refusals';
/// ```
use crate::refusals::{
    RefusalOutcome,
    remove_ended_rules,
};
/// What:
///     `Action` is allow or block,
///     `Expiry` when an answer ends,
///     `Rule` one stored answer,
///     `Target` what an answer covers and `WindowsPath` a normalized Windows path.
/// Why:
///     The controls build an earlier person's rules,
///     compare the exact rule a pop-up answer stored
///     and give a file stamp its program path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, Rule, Target, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    Rule,
    Target,
    WindowsPath,
};
/// What:
///     `DecidedBy` says whether a person or the countdown decided an answer,
///     `Reply` is a read or
///     change reply,
///     `Request` a read or change message,
///     `SeenTarget` the observed state a change
///     was made against,
///     and `UndecidedEvent` one refused connection waiting for a question.
/// Why:
///     The controls read `Reply::Changed` and the answers list,
///     send `Request` values to the core
///     and match the `DecidedBy` and `SeenTarget` values they expect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DecidedBy, Reply, Request, SeenTarget, UndecidedEvent } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    DecidedBy,
    Reply,
    Request,
    SeenTarget,
    UndecidedEvent,
};
/// What:
///     `RefusedConnection` is one logged refused connection with its program,
///     ports and protocol,
///     and `ConnectionProtocol` is TCP or UDP.
/// Why:
///     `refused` builds one outgoing refusal fixture with `ConnectionProtocol::Tcp`
///     that every question control starts from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConnectionProtocol, RefusedConnection } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::{
    ConnectionProtocol,
    RefusedConnection,
};

/// Builds one outgoing TCP refusal of `ace.exe` to port 443.
fn refused(
    program: &str,
    port: u16,
) -> RefusedConnection {
    return RefusedConnection {
        time: "2026-12-22T10:00:00Z".to_string(),
        program: program.to_string(),
        direction: wfwc_rule_core::Direction::Outgoing,
        local_port: 50000,
        remote_port: port,
        protocol: ConnectionProtocol::Tcp,
        remote_address: "203.0.113.5".to_string(),
        local_address: "10.0.2.15".to_string(),
        filter_origin: None,
    };
}

/// Builds the file stamp of an unchanged unsigned program.
fn stamp() -> PopupFileStamp {
    return PopupFileStamp {
        real_path: WindowsPath::new(r"C:\Apps\ace.exe"),
        size: 10,
        modified_seconds: 20,
        signer: None,
    };
}

/// Parses one answer line for the flow tests.
fn answer(line: &str) -> crate::popup_answer::PopupAnswer {
    return crate::popup_answer::parse_answer_line(line).expect("the test answer parses");
}

/// Queues one refusal and returns its event and assigned number.
fn queued(
    core: &mut ServiceCore,
    now: i64,
) -> (UndecidedEvent, u64) {
    let outcome: RefusalOutcome =
        core.record_refusal(&refused(r"C:\Apps\ace.exe", 443), "2026-12-22", now, 1);
    assert_eq!(outcome, RefusalOutcome::Queued);
    let event: UndecidedEvent = core.question().expect("one question is open").clone();
    return (event, core.open_question_number);
}

/// A queued refusal gets the next question number and closing clears it.
#[test]
fn queued_questions_get_increasing_numbers() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let (_first, first_number) = queued(&mut core, 100);
    assert_eq!(first_number, 1);
    assert_eq!(core.data.last_question_number, 1);
    assert!(core.close_question().is_some());
    assert_eq!(core.open_question_number, 0);
    let (_second, second_number) = queued(&mut core, 101);
    assert_eq!(second_number, 2);
}

/// A person's answer is applied at once and can be undone for one minute.
#[test]
fn person_answer_applies_and_undoes() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let (event, number) = queued(&mut core, 100);
    let parsed: crate::popup_answer::PopupAnswer = answer(
        r#"{"decision":"allow","duration":"forever","scope":{"kind":"program"},"answered_by":"person"}"#,
    );
    let outcome: PopupApplyOutcome = core.apply_popup_answer(
        number,
        &event,
        &parsed,
        None,
        &stamp(),
        &stamp(),
        &[],
        100,
        1,
    );
    assert!(!outcome.needs_permission);
    assert!(matches!(
        outcome.change.reply,
        Reply::Changed {
            undo_remaining_seconds: 60,
            ..
        }
    ));
    assert!(outcome.change.plan.is_some());
    assert_eq!(core.data.rules.len(), 1);
    assert_eq!(core.data.rules[0].id, "popup-1");
    assert_eq!(core.data.rules[0].action, Action::Allow);
    assert_eq!(
        core.data.rules[0].target,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            limit: None,
        }
    );
    assert_eq!(core.data.rules[0].expiry, Expiry::Forever);
    assert!(core.data.undo.is_some());
    let last = core
        .state_view(101, 1, Some(false))
        .last_change
        .expect("a last change exists");
    assert_eq!(
        last.after,
        wfwc_rule_core::screen::UndoAfter::NobodyDecided {
            windows_allows: false,
        },
    );
    assert!(core.question().is_none());
    assert_eq!(core.open_question_number, 0);
    let view = core.answers_view(100, 1);
    assert_eq!(view.answers[0].decided_by, DecidedBy::Person);
    let undo: ChangeOutcome = core.apply_change(
        &Request::Undo {
            asked_at_unix_seconds: 105,
            seen_made_at_unix_seconds: 100,
        },
        &crate::changes_types::ObservedTarget::Missing,
        None,
        &[],
        110,
        1,
    );
    assert!(matches!(undo.reply, Reply::Undone));
    assert!(core.data.rules.is_empty());
    assert!(core.answers_view(110, 1).answers.is_empty());
    let asked_again: RefusalOutcome =
        core.record_refusal(&refused(r"C:\Apps\ace.exe", 443), "2026-12-22", 120, 1);
    assert_eq!(asked_again, RefusalOutcome::Queued);
    assert!(core.question().is_some());
}

/// The countdown applies a block,
/// is listed as decided by nobody answering and leaves the person's undo alone.
#[test]
fn countdown_answer_blocks_and_keeps_persons_undo() {
    let mut data: ServiceData = ServiceData::new();
    let earlier: UndoRecord = UndoRecord {
        made_at_unix_seconds: 90,
        action: UndoAction::RulesEdit {
            added: None,
            removed: Vec::new(),
            after: crate::data::UndoEarlier::NotRecorded,
        },
    };
    data.undo = Some(earlier.clone());
    let mut core: ServiceCore = ServiceCore::new(data);
    let (event, number) = queued(&mut core, 100);
    let parsed: crate::popup_answer::PopupAnswer = answer(
        r#"{"decision":"block","duration":"30-seconds","scope":{"kind":"program"},"answered_by":"countdown"}"#,
    );
    let outcome: PopupApplyOutcome = core.apply_popup_answer(
        number,
        &event,
        &parsed,
        None,
        &stamp(),
        &stamp(),
        &[],
        100,
        1,
    );
    assert!(!outcome.needs_permission);
    assert!(matches!(
        outcome.change.reply,
        Reply::Changed {
            undo_remaining_seconds: 0,
            ..
        }
    ));
    assert_eq!(core.data.rules.len(), 1);
    assert_eq!(core.data.rules[0].action, Action::Block);
    assert_eq!(
        core.data.rules[0].expiry,
        Expiry::At {
            unix_seconds: 130,
        }
    );
    assert_eq!(core.data.undo, Some(earlier));
    assert_eq!(
        core.answers_view(100, 1).answers[0].decided_by,
        DecidedBy::Countdown
    );
    assert!(core.question().is_none());
    assert_eq!(core.data.countdown_rule_ids.len(), 1);
    assert_eq!(core.data.countdown_rule_ids[0], "popup-1");
}

/// An answer narrowed to another port or address decides nothing.
#[test]
fn mismatched_scope_or_number_decides_nothing() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let (event, number) = queued(&mut core, 100);
    let other_port: crate::popup_answer::PopupAnswer = answer(
        r#"{"decision":"allow","duration":"forever","scope":{"kind":"program-port","port":80,"protocol":"tcp"},"answered_by":"person"}"#,
    );
    let outcome: PopupApplyOutcome = core.apply_popup_answer(
        number,
        &event,
        &other_port,
        None,
        &stamp(),
        &stamp(),
        &[],
        100,
        1,
    );
    assert!(matches!(outcome.change.reply, Reply::Refused { .. }));
    assert!(outcome.change.plan.is_none());
    assert!(core.data.rules.is_empty());
    assert!(core.data.undo.is_none());
    let valid: crate::popup_answer::PopupAnswer = answer(
        r#"{"decision":"allow","duration":"forever","scope":{"kind":"program"},"answered_by":"person"}"#,
    );
    let wrong_number: PopupApplyOutcome = core.apply_popup_answer(
        number + 1,
        &event,
        &valid,
        None,
        &stamp(),
        &stamp(),
        &[],
        100,
        1,
    );
    assert!(wrong_number.change.plan.is_none());
    assert!(core.data.rules.is_empty());
}

/// A file that changed while the window stood gets nothing applied.
#[test]
fn changed_file_decides_nothing() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let (event, number) = queued(&mut core, 100);
    let valid: crate::popup_answer::PopupAnswer = answer(
        r#"{"decision":"allow","duration":"forever","scope":{"kind":"program"},"answered_by":"person"}"#,
    );
    let mut changed: PopupFileStamp = stamp();
    changed.size = 11;
    let outcome: PopupApplyOutcome = core.apply_popup_answer(
        number,
        &event,
        &valid,
        None,
        &stamp(),
        &changed,
        &[],
        100,
        1,
    );
    assert!(outcome.change.plan.is_none());
    assert!(matches!(outcome.change.reply, Reply::Refused { .. }));
    assert!(core.data.rules.is_empty());
    assert!(core.data.undo.is_none());
}

/// A countdown block,
/// like any answer,
/// keeps the same refusal from asking again until it ends.
#[test]
fn answer_keeps_refusals_quiet_until_it_ends() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let (event, number) = queued(&mut core, 100);
    let block: crate::popup_answer::PopupAnswer = answer(
        r#"{"decision":"block","duration":"30-seconds","scope":{"kind":"program"},"answered_by":"countdown"}"#,
    );
    let _outcome: PopupApplyOutcome = core.apply_popup_answer(
        number,
        &event,
        &block,
        None,
        &stamp(),
        &stamp(),
        &[],
        100,
        1,
    );
    let repeated: RefusalOutcome =
        core.record_refusal(&refused(r"C:\Apps\ace.exe", 443), "2026-12-22", 110, 1);
    assert!(repeated != RefusalOutcome::Queued);
    assert!(core.question().is_none());
    assert!(remove_ended_rules(&mut core, 131, 1));
    let later: RefusalOutcome =
        core.record_refusal(&refused(r"C:\Apps\ace.exe", 443), "2026-12-22", 131, 1);
    assert_eq!(later, RefusalOutcome::Queued);
}

/// A window that failed or was not shown quietens the same destination for one minute.
#[test]
fn failed_question_quiets_only_the_same_destination() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let (_event, _number) = queued(&mut core, 100);
    core.finish_question_without_answer(100);
    assert!(core.question().is_none());
    let soon: RefusalOutcome =
        core.record_refusal(&refused(r"C:\Apps\ace.exe", 443), "2026-12-22", 159, 1);
    assert_ne!(soon, RefusalOutcome::Queued);
    assert!(core.question().is_none());
    let other_port: RefusalOutcome =
        core.record_refusal(&refused(r"C:\Apps\ace.exe", 80), "2026-12-22", 101, 1);
    assert_eq!(other_port, RefusalOutcome::Queued);
    assert!(core.close_question().is_some());
    let later: RefusalOutcome =
        core.record_refusal(&refused(r"C:\Apps\ace.exe", 443), "2026-12-22", 160, 1);
    assert_eq!(later, RefusalOutcome::Queued);
    assert_eq!(core.open_question_number, 3);
}

/// A non-person answer waits for permission,
/// applies nothing yet and applies as a person's answer after confirmation.
#[test]
fn needs_permission_waits_and_then_applies_as_person() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let (event, number) = queued(&mut core, 100);
    let parsed: crate::popup_answer::PopupAnswer = answer(
        r#"{"decision":"allow","duration":"forever","scope":{"kind":"program"},"answered_by":"needs_permission"}"#,
    );
    let outcome: PopupApplyOutcome = core.apply_popup_answer(
        number,
        &event,
        &parsed,
        None,
        &stamp(),
        &stamp(),
        &[],
        100,
        1,
    );
    assert!(outcome.needs_permission);
    assert!(outcome.change.plan.is_none());
    assert!(core.data.rules.is_empty());
    assert!(core.data.undo.is_none());
    assert!(core.pending_permission.is_some());
    assert!(core.question().is_some());
    let confirmed: ChangeOutcome = core.confirm_pending_permission(number, &stamp(), &[], 120, 1);
    assert!(matches!(confirmed.reply, Reply::Changed { .. }));
    assert!(confirmed.plan.is_some());
    assert_eq!(core.data.rules.len(), 1);
    assert_eq!(core.data.rules[0].action, Action::Allow);
    assert!(core.data.undo.is_some());
    assert!(core.pending_permission.is_none());
    assert!(core.question().is_none());
}

/// A denied or closed permission window decides nothing and starts the quiet minute.
#[test]
fn denied_permission_decides_nothing() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let (event, number) = queued(&mut core, 100);
    let parsed: crate::popup_answer::PopupAnswer = answer(
        r#"{"decision":"allow","duration":"forever","scope":{"kind":"program"},"answered_by":"needs_permission"}"#,
    );
    let _outcome: PopupApplyOutcome = core.apply_popup_answer(
        number,
        &event,
        &parsed,
        None,
        &stamp(),
        &stamp(),
        &[],
        100,
        1,
    );
    core.finish_pending_permission_without_answer(110);
    assert!(core.pending_permission.is_none());
    assert!(core.question().is_none());
    assert!(core.data.rules.is_empty());
    let again: RefusalOutcome =
        core.record_refusal(&refused(r"C:\Apps\ace.exe", 443), "2026-12-22", 120, 1);
    assert_ne!(again, RefusalOutcome::Queued);
    let missing: ChangeOutcome = core.confirm_pending_permission(number, &stamp(), &[], 120, 1);
    assert!(matches!(missing.reply, Reply::Refused { .. }));
    assert!(missing.plan.is_none());
}

/// Confirming a permission whose file changed applies nothing and ends the waiting.
#[test]
fn changed_file_after_permission_decides_nothing() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let (event, number) = queued(&mut core, 100);
    let parsed: crate::popup_answer::PopupAnswer = answer(
        r#"{"decision":"allow","duration":"forever","scope":{"kind":"program"},"answered_by":"needs_permission"}"#,
    );
    let _outcome: PopupApplyOutcome = core.apply_popup_answer(
        number,
        &event,
        &parsed,
        None,
        &stamp(),
        &stamp(),
        &[],
        100,
        1,
    );
    let mut changed: PopupFileStamp = stamp();
    changed.modified_seconds = 21;
    let confirmed: ChangeOutcome = core.confirm_pending_permission(number, &changed, &[], 120, 1);
    assert!(confirmed.plan.is_none());
    assert!(matches!(confirmed.reply, Reply::Refused { .. }));
    assert!(core.data.rules.is_empty());
    assert!(core.data.undo.is_none());
    assert!(core.pending_permission.is_none());
    assert!(core.question().is_none());
}

/// A permission confirmation after its five minutes decides nothing.
#[test]
fn expired_permission_decides_nothing() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let (event, number) = queued(&mut core, 100);
    let parsed: crate::popup_answer::PopupAnswer = answer(
        r#"{"decision":"allow","duration":"forever","scope":{"kind":"program"},"answered_by":"needs_permission"}"#,
    );
    let _outcome: PopupApplyOutcome = core.apply_popup_answer(
        number,
        &event,
        &parsed,
        None,
        &stamp(),
        &stamp(),
        &[],
        100,
        1,
    );
    let late: ChangeOutcome = core.confirm_pending_permission(number, &stamp(), &[], 401, 1);
    assert!(late.plan.is_none());
    assert!(core.data.rules.is_empty());
    assert!(core.pending_permission.is_none());
}

/// A refusal over another IP protocol opens no question.
#[test]
fn other_protocol_opens_no_question() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let mut connection: RefusedConnection = refused(r"C:\Apps\ping.exe", 443);
    connection.protocol = ConnectionProtocol::Other(1);
    let outcome: RefusalOutcome = core.record_refusal(&connection, "2026-12-22", 100, 1);
    assert_ne!(outcome, RefusalOutcome::Queued);
    assert!(core.question().is_none());
}

/// Silence an unused import when the flow tests grow;
/// `SeenTarget` is used by the flow's own target builder.
#[test]
fn seen_target_names_the_asked_file() {
    let event: UndecidedEvent = UndecidedEvent {
        program: WindowsPath::new(r"C:\Apps\ace.exe"),
        direction: wfwc_rule_core::Direction::Outgoing,
        port: 443,
        protocol: wfwc_service_messages::RefusalProtocol::Tcp,
        remote_address: "203.0.113.5".to_string(),
        local: wfwc_service_messages::ConnectionEnd {
            address: "10.0.2.15".to_string(),
            port: 50000,
        },
        time: "2026-12-22T10:00:00Z".to_string(),
    };
    assert_eq!(
        crate::popup_answer::seen_target_for_question(&event, None),
        SeenTarget::Program {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
        }
    );
    let _rule: Rule = Rule::new(
        "x",
        Action::Block,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
}

/// Queues one refusal of another program and returns its event and number.
fn queued_other(
    core: &mut ServiceCore,
    now: i64,
) -> (UndecidedEvent, u64) {
    let outcome: RefusalOutcome =
        core.record_refusal(&refused(r"C:\Apps\other.exe", 443), "2026-12-22", now, 1);
    assert_eq!(outcome, RefusalOutcome::Queued);
    let event: UndecidedEvent = core.question().expect("one question is open").clone();
    return (event, core.open_question_number);
}

/// A person changes A,
/// then the countdown blocks B,
/// and undo takes back A only and leaves B.
#[test]
fn undo_of_person_answer_keeps_later_countdown_block() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let (event_a, number_a) = queued(&mut core, 100);
    let allow_a: crate::popup_answer::PopupAnswer = answer(
        r#"{"decision":"allow","duration":"forever","scope":{"kind":"program"},"answered_by":"person"}"#,
    );
    let _ = core.apply_popup_answer(
        number_a,
        &event_a,
        &allow_a,
        None,
        &stamp(),
        &stamp(),
        &[],
        100,
        1,
    );
    let (event_b, number_b) = queued_other(&mut core, 110);
    let block_b: crate::popup_answer::PopupAnswer = answer(
        r#"{"decision":"block","duration":"30-seconds","scope":{"kind":"program"},"answered_by":"countdown"}"#,
    );
    let _ = core.apply_popup_answer(
        number_b,
        &event_b,
        &block_b,
        None,
        &stamp(),
        &stamp(),
        &[],
        110,
        1,
    );
    assert_eq!(core.data.rules.len(), 2);
    let undo: ChangeOutcome = core.apply_change(
        &Request::Undo {
            asked_at_unix_seconds: 115,
            seen_made_at_unix_seconds: 100,
        },
        &crate::changes_types::ObservedTarget::Missing,
        None,
        &[],
        120,
        1,
    );
    assert!(matches!(undo.reply, Reply::Undone));
    assert_eq!(core.data.rules.len(), 1);
    assert_eq!(core.data.rules[0].id, format!("popup-{number_b}"));
    assert_eq!(core.data.rules[0].action, Action::Block);
    assert_eq!(
        core.answers_view(120, 1).answers[0].decided_by,
        DecidedBy::Countdown
    );
}

/// The countdown's lasting block replaces an earlier answer that had an end while undo is open,
/// and undo leaves that countdown block in place.
#[test]
fn countdown_block_replacement_survives_persons_undo() {
    let earlier: Rule = Rule::new(
        "earlier-b",
        Action::Allow,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\other.exe"),
            signer: None,
            limit: None,
        },
        Expiry::At {
            unix_seconds: 500,
        },
    );
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let (event_a, number_a) = queued(&mut core, 100);
    let allow_a: crate::popup_answer::PopupAnswer = answer(
        r#"{"decision":"allow","duration":"forever","scope":{"kind":"program"},"answered_by":"person"}"#,
    );
    let _ = core.apply_popup_answer(
        number_a,
        &event_a,
        &allow_a,
        None,
        &stamp(),
        &stamp(),
        &[],
        100,
        1,
    );
    let (event_b, number_b) = queued_other(&mut core, 109);
    core.data.rules.push(earlier);
    let block_b: crate::popup_answer::PopupAnswer = answer(
        r#"{"decision":"block","duration":"forever","scope":{"kind":"program"},"answered_by":"countdown"}"#,
    );
    let _ = core.apply_popup_answer(
        number_b,
        &event_b,
        &block_b,
        None,
        &stamp(),
        &stamp(),
        &[],
        110,
        1,
    );
    assert_eq!(core.data.rules.len(), 2);
    let undo: ChangeOutcome = core.apply_change(
        &Request::Undo {
            asked_at_unix_seconds: 115,
            seen_made_at_unix_seconds: 100,
        },
        &crate::changes_types::ObservedTarget::Missing,
        None,
        &[],
        120,
        1,
    );
    assert!(matches!(undo.reply, Reply::Undone));
    assert_eq!(core.data.rules.len(), 1);
    assert_eq!(core.data.rules[0].id, format!("popup-{number_b}"));
    assert_eq!(core.data.rules[0].action, Action::Block);
    assert_eq!(core.data.rules[0].expiry, Expiry::Forever);
}

/// A countdown id disappears when its rule ends,
/// is deleted,
/// or is replaced by a person's answer.
#[test]
fn countdown_rule_ids_follow_live_rules() {
    let mut ended: ServiceCore = ServiceCore::new(ServiceData::new());
    let (event, number) = queued(&mut ended, 100);
    let timed: crate::popup_answer::PopupAnswer = answer(
        r#"{"decision":"block","duration":"30-seconds","scope":{"kind":"program"},"answered_by":"countdown"}"#,
    );
    let _ = ended.apply_popup_answer(
        number,
        &event,
        &timed,
        None,
        &stamp(),
        &stamp(),
        &[],
        100,
        1,
    );
    assert_eq!(ended.data.countdown_rule_ids.len(), 1);
    assert!(remove_ended_rules(&mut ended, 131, 1));
    assert!(ended.data.countdown_rule_ids.is_empty());

    let mut deleted: ServiceCore = ServiceCore::new(ServiceData::new());
    let (event_d, number_d) = queued(&mut deleted, 100);
    let lasting: crate::popup_answer::PopupAnswer = answer(
        r#"{"decision":"block","duration":"forever","scope":{"kind":"program"},"answered_by":"countdown"}"#,
    );
    let _ = deleted.apply_popup_answer(
        number_d,
        &event_d,
        &lasting,
        None,
        &stamp(),
        &stamp(),
        &[],
        100,
        1,
    );
    let seen_rule: Rule = deleted.data.rules[0].clone();
    let removed: ChangeOutcome = deleted.apply_change(
        &Request::DeleteAnswer {
            seen: seen_rule,
        },
        &crate::changes_types::ObservedTarget::Missing,
        None,
        &[],
        110,
        1,
    );
    assert!(matches!(removed.reply, Reply::Changed { .. }));
    assert!(deleted.data.countdown_rule_ids.is_empty());

    let mut replaced: ServiceCore = ServiceCore::new(ServiceData::new());
    let (event_r, number_r) = queued(&mut replaced, 100);
    let countdown_rule: crate::popup_answer::PopupAnswer = answer(
        r#"{"decision":"block","duration":"forever","scope":{"kind":"program"},"answered_by":"countdown"}"#,
    );
    let _ = replaced.apply_popup_answer(
        number_r,
        &event_r,
        &countdown_rule,
        None,
        &stamp(),
        &stamp(),
        &[],
        100,
        1,
    );
    let replacement: Rule = Rule::new(
        "person-1",
        Action::Allow,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
    let changed: ChangeOutcome = replaced.apply_change(
        &Request::PutAnswer {
            seen: SeenTarget::Program {
                path: WindowsPath::new(r"C:\Apps\ace.exe"),
                signer: None,
            },
            answer: replacement,
        },
        &crate::changes_types::ObservedTarget::File {
            real_path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            size: 10,
            modified_seconds: 20,
        },
        None,
        &[],
        110,
        1,
    );
    assert!(matches!(changed.reply, Reply::Changed { .. }));
    assert!(replaced.data.countdown_rule_ids.is_empty());
}

/// The hidden word and exit codes of `wfwc.exe` map to answered,
/// declined or failed.
#[test]
fn permission_launcher_exit_codes_map_to_answered_declined_or_failed() {
    assert_eq!(CONFIRM_POPUP_QUESTION_FLAG, "--confirm-popup-question");
    assert_eq!(
        permission_launcher_end(PERMISSION_EXIT_ANSWERED),
        PermissionLauncherEnd::Answered
    );
    assert_eq!(
        permission_launcher_end(PERMISSION_EXIT_DECLINED),
        PermissionLauncherEnd::Declined
    );
    assert!(matches!(
        permission_launcher_end(PERMISSION_EXIT_FAILED),
        PermissionLauncherEnd::Failed { .. }
    ));
    assert!(matches!(
        permission_launcher_end(1),
        PermissionLauncherEnd::Failed { .. }
    ));
}

/// A rule added while the pop-up was open stops the countdown from storing any decision.
#[test]
fn countdown_stores_nothing_when_a_rule_was_added_while_the_window_was_open() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let (event, number) = queued(&mut core, 100);
    let data: &str = r"v2.33|Action=Block|Active=TRUE|Dir=Out|App=C:\Apps\ace.exe|Protocol=6|RPort=443|Name=late-block|";
    let rule = wfwc_windows_access::firewall_registry_rule::blocking_rule_from_registry_data(
        "late-block",
        data,
        false,
    );
    core.refusal.rules = std::sync::Arc::new(vec![rule]);
    let parsed: crate::popup_answer::PopupAnswer = answer(
        r#"{"decision":"block","duration":"30-seconds","scope":{"kind":"program"},"answered_by":"countdown"}"#,
    );
    let outcome: PopupApplyOutcome = core.apply_popup_answer(
        number,
        &event,
        &parsed,
        None,
        &stamp(),
        &stamp(),
        &[],
        100,
        1,
    );
    assert!(outcome.superseded_by_rule);
    assert!(outcome.change.plan.is_none());
    assert!(core.data.rules.is_empty());
    assert!(core.data.undo.is_none());
    assert!(core.question().is_none());
}

/// The countdown still stores its block when the new rule is limited to another port.
#[test]
fn countdown_stores_its_block_when_the_new_rule_is_for_another_port() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let (event, number) = queued(&mut core, 100);
    let data: &str = r"v2.33|Action=Block|Active=TRUE|Dir=Out|App=C:\Apps\ace.exe|Protocol=6|RPort=80|Name=other-port|";
    let rule = wfwc_windows_access::firewall_registry_rule::blocking_rule_from_registry_data(
        "other-port",
        data,
        false,
    );
    core.refusal.rules = std::sync::Arc::new(vec![rule]);
    let parsed: crate::popup_answer::PopupAnswer = answer(
        r#"{"decision":"block","duration":"30-seconds","scope":{"kind":"program"},"answered_by":"countdown"}"#,
    );
    let outcome: PopupApplyOutcome = core.apply_popup_answer(
        number,
        &event,
        &parsed,
        None,
        &stamp(),
        &stamp(),
        &[],
        100,
        1,
    );
    assert!(!outcome.superseded_by_rule);
    assert_eq!(core.data.rules.len(), 1);
}

/// Lets the question about `ace.exe` end without an answer.
fn end_the_question_unanswered(core: &mut ServiceCore) {
    let (event, number) = queued(core, 100);
    let nobody: crate::popup_answer::PopupAnswer = answer(
        r#"{"decision":"block","duration":"until-restart","scope":{"kind":"program"},"answered_by":"countdown"}"#,
    );
    let outcome: PopupApplyOutcome = core.apply_popup_answer(
        number,
        &event,
        &nobody,
        None,
        &stamp(),
        &stamp(),
        &[],
        100,
        1,
    );
    assert!(matches!(outcome.change.reply, Reply::Changed { .. }));
}

/// Reads today's list the way plain `wfwc` does.
fn listed(
    core: &mut ServiceCore,
    now: i64,
    boot: u32,
) -> Vec<wfwc_service_messages::StoppedEntry> {
    let input = wfwc_rule_core::LookupInput::default();
    let reply: Reply = core.read_request(&Request::ReadStopped, input, now, boot, None);
    let Reply::Stopped {
        list,
    } = reply
    else {
        panic!("reading the list gives the list");
    };
    return list.entries;
}

/// Nobody decided about this program,
/// so it stays listed with the reason and is not asked about again.
/// After a restart the block is gone and the question comes back.
#[test]
fn a_program_nobody_answered_about_stays_listed() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    end_the_question_unanswered(&mut core);
    let before = listed(&mut core, 101, 1);
    assert_eq!(before.len(), 1);
    assert!(before[0].nobody_answered);

    let again: RefusalOutcome =
        core.record_refusal(&refused(r"C:\Apps\ace.exe", 443), "2026-12-22", 110, 1);
    assert_eq!(again, RefusalOutcome::Known);
    let after = listed(&mut core, 111, 1);
    assert_eq!(after[0].refused_count, 2);
    assert!(after[0].nobody_answered);
    assert_eq!(after[0].blocked_by_rule, None);

    // Another boot number is another start of the PC.
    assert!(remove_ended_rules(&mut core, 120, 2));
    let restarted = listed(&mut core, 121, 2);
    assert_eq!(restarted.len(), 1);
    assert!(!restarted[0].nobody_answered);
    let asked: RefusalOutcome =
        core.record_refusal(&refused(r"C:\Apps\ace.exe", 443), "2026-12-22", 122, 2);
    assert_eq!(asked, RefusalOutcome::Queued);
}

/// A person's decision takes the program off the list,
/// whichever it is,
/// and an allow holds against the block nobody decided.
#[test]
fn deciding_after_an_unanswered_question_takes_the_program_off_the_list() {
    for action in [Action::Allow, Action::Block] {
        let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
        end_the_question_unanswered(&mut core);
        let program: WindowsPath = WindowsPath::new(r"C:\Apps\ace.exe");
        let decided: ChangeOutcome = core.apply_change(
            &Request::PutAnswer {
                seen: SeenTarget::Program {
                    path: program.clone(),
                    signer: None,
                },
                answer: Rule::new(
                    "person-1",
                    action,
                    Target::Program {
                        path: program.clone(),
                        signer: None,
                        limit: None,
                    },
                    Expiry::Forever,
                ),
            },
            &crate::changes_types::ObservedTarget::File {
                real_path: program.clone(),
                signer: None,
                size: 10,
                modified_seconds: 20,
            },
            None,
            &[],
            130,
            1,
        );
        assert!(matches!(decided.reply, Reply::Changed { .. }));
        let plan = decided.plan.expect("the decision changes Windows");
        assert!(
            plan.additions
                .iter()
                .all(|rule| return rule.action == action),
            "only the person's decision reaches Windows"
        );
        assert!(listed(&mut core, 131, 1).is_empty(), "{action:?}");
    }
}
