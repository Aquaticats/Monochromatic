//! Controls for joining the pop-up answer to the service:
//! application,
//! undo,
//! countdown marking,
//! failure quiet and the pending permission path.

/// Everything in the file under test,
/// its private names included.
use super::*;
/// What:
///     `crate::data::{ UndoAction, UndoRecord }` build an earlier person's undo record.
/// Why:
///     The countdown test proves it leaves that record alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UndoAction, UndoRecord } from '../data';
/// ```
use crate::changes_types::ChangeOutcome;
/// What:
///     `wfwc_rule_core::{ Action, Expiry, Rule, Target }` inspect stored answers.
/// Why:
///     The tests check the exact rule a pop-up answer stored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, Rule, Target } from 'wfwc_rule_core';
/// ```
use crate::data::{
    ServiceData,
    UndoAction,
    UndoRecord,
};
/// What:
///     `crate::refusals::{ RefusalOutcome, remove_ended_rules }` record refusals and expire answers.
/// Why:
///     The flow tests start from a real queued refusal and check when it asks again.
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
///     `wfwc_rule_core::{ Action, Expiry, Rule, Target, WindowsPath }` are the stored rule types.
/// Why:
///     The tests compare stored answers and build earlier person rules.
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
///     `wfwc_service_messages::{ DecidedBy, Reply, Request, SeenTarget, UndecidedEvent }` inspect replies.
/// Why:
///     The tests read the reply and answers list values the read channel sends.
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
///     `wfwc_windows_access::{ ConnectionProtocol, RefusedConnection }` build refusal fixtures.
/// Why:
///     Every question starts from one refused outgoing connection.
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
    assert!(core.question().is_none());
    assert_eq!(core.open_question_number, 0);
    let view = core.answers_view(100, 1);
    assert_eq!(view.answers[0].decided_by, DecidedBy::Person);
    let undo: ChangeOutcome = core.apply_change(
        &Request::Undo,
        &crate::changes_types::ObservedTarget::Missing,
        None,
        &[],
        110,
        1,
    );
    assert!(matches!(undo.reply, Reply::Undone));
    assert!(core.data.rules.is_empty());
}

/// The countdown applies a block,
/// is listed as decided by nobody answering and leaves the person's undo alone.
#[test]
fn countdown_answer_blocks_and_keeps_persons_undo() {
    let mut data: ServiceData = ServiceData::new();
    let earlier: UndoRecord = UndoRecord {
        made_at_unix_seconds: 90,
        action: UndoAction::RestoreRules {
            rules: Vec::new(),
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
