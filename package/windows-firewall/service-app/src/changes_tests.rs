//! Controls for every changing request,
//! seen preconditions and undo.

/// What:
///     `super::*` brings `ServiceCore` and the changing methods of `changes.rs`
///     into this test file,
///     private names included.
/// Why:
///     The controls start a core and send changing requests through its methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as changes from './changes.ts';
/// ```
use super::*;
/// What:
///     `ServiceData` is the stored service state record:
///     answers,
///     undo,
///     stopped list,
///     present files,
///     wanted rules and signature cache.
/// Why:
///     The controls start a core from `ServiceData::new()` and look at the answers,
///     present rows and undo records the requests changed in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceData } from './data.ts';
/// ```
use crate::data::ServiceData;
/// What:
///     `firewall_rule_from_other` turns one other-rule message value into a plain
///     Windows firewall rule.
/// Why:
///     The other-rule controls compare the rule the change applied with
///     `firewall_rule_from_other(&seen)` and pass one as the existing Windows rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { firewallRuleFromOther } from './other_rule.ts';
/// ```
use crate::other_rule::firewall_rule_from_other;
/// What:
///     `FirewallPlan` holds the rule changes a reconcile computes:
///     rules to add and remove,
///     conflicts and the undo window.
/// Why:
///     The controls read `outcome.plan` as a `FirewallPlan` after each change
///     to check which rules it planned and which conflicts it reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallPlan } from './reconcile.ts';
/// ```
use crate::reconcile::FirewallPlan;
/// What:
///     `Action` is allow or block,
///     `Expiry` when an answer ends,
///     `PortProtocol` the port's protocol,
///     `PresentFile` one known program file,
///     `Rule` one stored answer,
///     `Signature` a signer state,
///     `Target` what an answer covers and `WindowsPath` a normalized Windows path.
/// Why:
///     The controls build program,
///     folder and port answer values and present rows
///     with `Signature::Unchecked` for the changing requests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, PortProtocol, PresentFile, Rule, Signature, Target, WindowsPath }
///   from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    PortProtocol,
    PresentFile,
    Rule,
    Signature,
    Target,
    WindowsPath,
};
/// What:
///     `Request` is a changing or read message,
///     `Reply` its answer,
///     `AnswersView` the answers list,
///     `OtherRule` another program's rule description,
///     `RefusalProtocol` a refusal's TCP or UDP
///     protocol,
///     and `SeenTarget` the observed state a change was made against.
/// Why:
///     The controls send `Request` values through the core,
///     read `Reply` and `AnswersView` results,
///     and build `OtherRule`,
///     `RefusalProtocol` and `SeenTarget` fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswersView, OtherRule, RefusalProtocol, Reply, Request, SeenTarget }
///   from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    AnswersView,
    OtherRule,
    RefusalProtocol,
    Reply,
    Request,
    SeenTarget,
};
/// What:
///     `FirewallRule` is the plain record of one Windows firewall rule.
/// Why:
///     The other-rule controls type both the applied rule and the existing rule
///     they hand to the change as `FirewallRule` values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule } from 'wfwc_windows_access';
/// ```
use wfwc_windows_access::FirewallRule;

/// Builds one program answer for the test file.
fn program_answer(id: &str) -> Rule {
    return Rule::new(
        id,
        Action::Block,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
}

/// Builds the seen value for the test program file.
fn seen_program(signer: Option<&str>) -> SeenTarget {
    return SeenTarget::Program {
        path: WindowsPath::new(r"C:\Apps\ace.exe"),
        signer: signer.map(|company| return company.to_string()),
    };
}

/// Builds the observation of the test program file.
fn observed_program(signer: Option<&str>) -> ObservedTarget {
    return ObservedTarget::File {
        real_path: WindowsPath::new(r"C:\Apps\ace.exe"),
        signer: signer.map(|company| return company.to_string()),
        size: 10,
        modified_seconds: 20,
    };
}

/// Putting a program answer stores it,
/// remembers present file and signer,
/// sets undo and plans a rule.
#[test]
fn put_program_answer_succeeds_and_plans_rule() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let answer: Rule = program_answer("answer-1");
    let outcome: ChangeOutcome = core.apply_change(
        &Request::PutAnswer {
            seen: seen_program(Some("Contoso")),
            answer,
        },
        &observed_program(Some("Contoso")),
        None,
        &[],
        100,
        1,
    );
    assert!(matches!(
        outcome.reply,
        Reply::Changed {
            undo_remaining_seconds: 60,
            conflicts: _,
            ..
        }
    ));
    assert_eq!(core.data.rules.len(), 1);
    assert_eq!(core.data.present.len(), 1);
    assert_eq!(core.data.present[0].signer.company(), Some("Contoso"));
    assert!(core.data.undo.is_some());
    match core.data.undo.as_ref().map(|record| return &record.action) {
        Some(crate::data::UndoAction::RulesEdit {
            after: crate::data::UndoEarlier::NobodyDecided,
            ..
        }) => {}
        other => panic!("expected nobody decided, got {other:?}"),
    }
    let plan: FirewallPlan = outcome.plan.expect("a plan exists");
    assert_eq!(plan.additions.len(), 2);
}

/// Putting a program answer inside a blocked folder records that folder's earlier decision.
#[test]
fn put_program_answer_records_folder_decision() {
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(Rule::new(
        "folder-1",
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(r"C:\Apps"),
        },
        Expiry::Forever,
    ));
    let mut core: ServiceCore = ServiceCore::new(data);
    let answer: Rule = Rule::new(
        "answer-1",
        Action::Allow,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
    let _outcome: ChangeOutcome = core.apply_change(
        &Request::PutAnswer {
            seen: seen_program(None),
            answer,
        },
        &observed_program(None),
        None,
        &[],
        100,
        1,
    );
    match core.data.undo.as_ref().map(|record| return &record.action) {
        Some(crate::data::UndoAction::RulesEdit {
            after:
                crate::data::UndoEarlier::EarlierDecision {
                    action: Action::Block,
                    expiry: Expiry::Forever,
                },
            ..
        }) => {}
        other => panic!("expected folder block, got {other:?}"),
    }
}

/// A file whose signer changed since the person saw it is refused as not as seen.
#[test]
fn changed_signer_is_not_as_seen() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let outcome: ChangeOutcome = core.apply_change(
        &Request::PutAnswer {
            seen: seen_program(Some("Contoso")),
            answer: program_answer("answer-1"),
        },
        &observed_program(Some("Other")),
        None,
        &[],
        100,
        1,
    );
    assert!(matches!(outcome.reply, Reply::NotAsSeen { .. }));
    assert!(core.data.rules.is_empty());
    assert!(outcome.plan.is_none());
}

/// A missing file is refused as not as seen.
#[test]
fn missing_file_is_not_as_seen() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let outcome: ChangeOutcome = core.apply_change(
        &Request::PutAnswer {
            seen: seen_program(None),
            answer: program_answer("answer-1"),
        },
        &ObservedTarget::Missing,
        None,
        &[],
        100,
        1,
    );
    assert!(matches!(outcome.reply, Reply::NotAsSeen { .. }));
}

/// An answer without an id or for another target is refused.
#[test]
fn empty_id_or_wrong_target_is_refused() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let no_id: Rule = program_answer(" ");
    let outcome: ChangeOutcome = core.apply_change(
        &Request::PutAnswer {
            seen: seen_program(None),
            answer: no_id,
        },
        &observed_program(None),
        None,
        &[],
        100,
        1,
    );
    assert!(matches!(outcome.reply, Reply::Refused { .. }));
    let wrong: Rule = Rule::new(
        "answer-1",
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(r"C:\Other"),
        },
        Expiry::Forever,
    );
    let wrong_outcome: ChangeOutcome = core.apply_change(
        &Request::PutAnswer {
            seen: seen_program(None),
            answer: wrong,
        },
        &observed_program(None),
        None,
        &[],
        100,
        1,
    );
    assert!(matches!(wrong_outcome.reply, Reply::Refused { .. }));
}

/// Putting a folder answer scans its programs once and reports how many it holds.
#[test]
fn put_folder_answer_scans_and_counts_programs() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let answer: Rule = Rule::new(
        "folder-1",
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(r"C:\Apps"),
        },
        Expiry::Forever,
    );
    let scan: Vec<PresentFile> = vec![PresentFile {
        path: WindowsPath::new(r"C:\Apps\one.exe"),
        real_path: WindowsPath::new(r"C:\Apps\one.exe"),
        signer: Signature::Unchecked,
    }];
    let outcome: ChangeOutcome = core.apply_change(
        &Request::PutAnswer {
            seen: SeenTarget::Folder {
                path: WindowsPath::new(r"C:\Apps"),
            },
            answer,
        },
        &ObservedTarget::Folder {
            unreadable: Vec::new(),
        },
        Some(scan),
        &[],
        100,
        1,
    );
    assert!(matches!(outcome.reply, Reply::Changed { .. }));
    let view: AnswersView = core.answers_view(100, 1);
    assert_eq!(view.answers[0].folder_program_count, Some(1));
}

/// Opening a port needs an allow answer for that exact port and protocol.
#[test]
fn open_port_checks_action_and_seen_port() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let block: Rule = Rule::new(
        "port-1",
        Action::Block,
        Target::Port {
            port: 25565,
            protocol: PortProtocol::Tcp,
        },
        Expiry::Forever,
    );
    let refused: ChangeOutcome = core.apply_change(
        &Request::OpenPort {
            seen: SeenTarget::Port {
                port: 25565,
                protocol: PortProtocol::Tcp,
            },
            answer: block,
        },
        &ObservedTarget::Port {
            listeners: Vec::new(),
        },
        None,
        &[],
        100,
        1,
    );
    assert!(matches!(refused.reply, Reply::Refused { .. }));
    let allow: Rule = Rule::new(
        "port-1",
        Action::Allow,
        Target::Port {
            port: 25565,
            protocol: PortProtocol::Tcp,
        },
        Expiry::Forever,
    );
    let ok: ChangeOutcome = core.apply_change(
        &Request::OpenPort {
            seen: SeenTarget::Port {
                port: 25565,
                protocol: PortProtocol::Tcp,
            },
            answer: allow,
        },
        &ObservedTarget::Port {
            listeners: Vec::new(),
        },
        None,
        &[],
        100,
        1,
    );
    assert!(matches!(ok.reply, Reply::Changed { .. }));
    assert_eq!(core.data.rules.len(), 1);
    let plan: FirewallPlan = ok.plan.expect("a plan exists");
    assert_eq!(plan.additions.len(), 1);
}

/// Deleting an answer removes it only when it still equals what the person saw,
/// and undo restores the list.
#[test]
fn delete_answer_and_undo_restores_exact_list() {
    let mut data: ServiceData = ServiceData::new();
    let answer: Rule = program_answer("answer-1");
    data.rules.push(answer.clone());
    data.present.push(PresentFile {
        path: WindowsPath::new(r"C:\Apps\ace.exe"),
        real_path: WindowsPath::new(r"C:\Apps\ace.exe"),
        signer: Signature::Unchecked,
    });
    let mut core: ServiceCore = ServiceCore::new(data);
    let mut changed: Rule = answer.clone();
    changed.action = Action::Allow;
    let mismatch: ChangeOutcome = core.apply_change(
        &Request::DeleteAnswer {
            seen: changed,
        },
        &ObservedTarget::Missing,
        None,
        &[],
        100,
        1,
    );
    assert!(matches!(mismatch.reply, Reply::NotAsSeen { .. }));
    let ok: ChangeOutcome = core.apply_change(
        &Request::DeleteAnswer {
            seen: answer.clone(),
        },
        &ObservedTarget::Missing,
        None,
        &[],
        100,
        1,
    );
    assert!(matches!(ok.reply, Reply::Changed { .. }));
    assert!(core.data.rules.is_empty());
    match core.data.undo.as_ref().map(|record| return &record.action) {
        Some(crate::data::UndoAction::RulesEdit {
            after:
                crate::data::UndoEarlier::EarlierDecision {
                    action: Action::Block,
                    expiry: Expiry::Forever,
                },
            ..
        }) => {}
        other => panic!("expected earlier block, got {other:?}"),
    }
    let undo: ChangeOutcome = core.apply_change(
        &Request::Undo {
            asked_at_unix_seconds: 120,
            seen_made_at_unix_seconds: 100,
        },
        &ObservedTarget::Missing,
        None,
        &[],
        130,
        1,
    );
    assert!(matches!(undo.reply, Reply::Undone));
    assert_eq!(core.data.rules, vec![answer]);
}

/// When `wfwc undo` says that a deleted decision is back,
/// its rule goes to Windows with the same change and not after the next look at the disk.
/// Otherwise a program that was blocked could go out in between.
#[test]
fn undoing_a_deletion_brings_the_windows_rules_back_at_once() {
    let program: Rule = program_answer("answer-1");
    let mut folder: Rule = program_answer("answer-2");
    folder.target = Target::Folder {
        path: WindowsPath::new(r"C:\Apps"),
    };
    for answer in [program, folder] {
        let mut data: ServiceData = ServiceData::new();
        data.rules.push(answer.clone());
        data.present.push(PresentFile {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            real_path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: Signature::Unchecked,
        });
        let mut core: ServiceCore = ServiceCore::new(data);
        // With no rule in Windows yet, the plan adds every rule this answer needs.
        let needed: Vec<FirewallRule> = core.reconcile_plan(&[], 100, 1).additions;
        assert!(!needed.is_empty(), "{answer:?}");
        let deleted: ChangeOutcome = core.apply_change(
            &Request::DeleteAnswer {
                seen: answer.clone(),
            },
            &ObservedTarget::Missing,
            None,
            &[],
            100,
            1,
        );
        // The service finishes every change this way after Windows took the rules.
        core.finish_plan(&deleted.plan.expect("deleting changes the rules"));
        let undone: ChangeOutcome = core.apply_change(
            &Request::Undo {
                asked_at_unix_seconds: 120,
                seen_made_at_unix_seconds: 100,
            },
            &ObservedTarget::Missing,
            None,
            &[],
            130,
            1,
        );
        let plan: FirewallPlan = undone.plan.expect("undoing changes the rules");
        assert_eq!(plan.additions, needed);
    }
}

/// A program that no decision covers and undo cannot bring back is forgotten.
#[test]
fn a_program_is_forgotten_when_undo_is_no_longer_possible() {
    let answer: Rule = program_answer("answer-1");
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(answer.clone());
    data.present.push(PresentFile {
        path: WindowsPath::new(r"C:\Apps\ace.exe"),
        real_path: WindowsPath::new(r"C:\Apps\ace.exe"),
        signer: Signature::Unchecked,
    });
    let mut core: ServiceCore = ServiceCore::new(data);
    let deleted: ChangeOutcome = core.apply_change(
        &Request::DeleteAnswer {
            seen: answer,
        },
        &ObservedTarget::Missing,
        None,
        &[],
        100,
        1,
    );
    core.data.undo = None;
    core.finish_plan(&deleted.plan.expect("deleting changes the rules"));
    assert!(core.data.present.is_empty());
}

/// Changing an answer keeps its id and replaces the old rule.
#[test]
fn change_answer_keeps_id_and_replaces() {
    let mut data: ServiceData = ServiceData::new();
    let answer: Rule = program_answer("answer-1");
    data.rules.push(answer.clone());
    data.present.push(PresentFile {
        path: WindowsPath::new(r"C:\Apps\ace.exe"),
        real_path: WindowsPath::new(r"C:\Apps\ace.exe"),
        signer: Signature::Unchecked,
    });
    let mut core: ServiceCore = ServiceCore::new(data);
    let mut replacement: Rule = answer.clone();
    replacement.id = String::new();
    replacement.action = Action::Allow;
    let outcome: ChangeOutcome = core.apply_change(
        &Request::ChangeAnswer {
            seen: answer,
            replacement,
        },
        &ObservedTarget::Missing,
        None,
        &[],
        100,
        1,
    );
    assert!(matches!(outcome.reply, Reply::Changed { .. }));
    assert_eq!(core.data.rules.len(), 1);
    assert_eq!(core.data.rules[0].id, "answer-1");
    assert_eq!(core.data.rules[0].action, Action::Allow);
    match core.data.undo.as_ref().map(|record| return &record.action) {
        Some(crate::data::UndoAction::RulesEdit {
            after:
                crate::data::UndoEarlier::EarlierDecision {
                    action: Action::Block,
                    expiry: Expiry::Forever,
                },
            ..
        }) => {}
        other => panic!("expected earlier block, got {other:?}"),
    }
}

/// Changing a duration records the earlier end and undo restores it,
/// so the undo sentence can speak its length again.
#[test]
fn change_duration_undo_restores_earlier_expiry() {
    let old_expiry: Expiry = Expiry::At {
        unix_seconds: 400,
    };
    let earlier: Rule = Rule::new(
        "answer-1",
        Action::Block,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            limit: None,
        },
        old_expiry,
    );
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(earlier.clone());
    let mut core: ServiceCore = ServiceCore::new(data);
    let mut replacement: Rule = earlier.clone();
    replacement.expiry = Expiry::Forever;
    let changed: ChangeOutcome = core.apply_change(
        &Request::ChangeAnswer {
            seen: earlier,
            replacement,
        },
        &ObservedTarget::Missing,
        None,
        &[],
        100,
        1,
    );
    assert!(matches!(changed.reply, Reply::Changed { .. }));
    match core.data.undo.as_ref().map(|record| return &record.action) {
        Some(crate::data::UndoAction::RulesEdit {
            after:
                crate::data::UndoEarlier::EarlierDecision {
                    action: Action::Block,
                    expiry:
                        Expiry::At {
                            unix_seconds: 400,
                        },
                },
            ..
        }) => {}
        other => panic!("expected earlier duration, got {other:?}"),
    }
    let view = core
        .state_view(110, 1, Some(false))
        .last_change
        .expect("a last change exists");
    assert_eq!(
        view.after,
        wfwc_rule_core::screen::UndoAfter::EarlierDecision {
            action: Action::Block,
            expiry: Some(Expiry::At {
                unix_seconds: 400,
            }),
        },
    );
    let undone: ChangeOutcome = core.apply_change(
        &Request::Undo {
            asked_at_unix_seconds: 120,
            seen_made_at_unix_seconds: 100,
        },
        &ObservedTarget::Missing,
        None,
        &[],
        120,
        1,
    );
    assert!(matches!(undone.reply, Reply::Undone));
    assert_eq!(core.data.rules[0].expiry, old_expiry);
}

/// Undo before any change says nothing to undo.
#[test]
fn undo_missing_says_nothing_to_undo() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let none: ChangeOutcome = core.apply_change(
        &Request::Undo {
            asked_at_unix_seconds: 100,
            seen_made_at_unix_seconds: 100,
        },
        &ObservedTarget::Missing,
        None,
        &[],
        100,
        1,
    );
    assert!(matches!(none.reply, Reply::NothingToUndo));
}

/// Builds the undo core with one added rule and an undo record made at second 100.
fn undo_core() -> (ServiceCore, Rule) {
    let answer: Rule = program_answer("answer-1");
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(answer.clone());
    data.undo = Some(crate::data::UndoRecord {
        made_at_unix_seconds: 100,
        action: crate::data::UndoAction::RulesEdit {
            added: Some(answer.clone()),
            removed: Vec::new(),
            after: crate::data::UndoEarlier::NobodyDecided,
        },
    });
    return (ServiceCore::new(data), answer);
}

/// The typed moment inside the minute is accepted even after the service clock passed it.
#[test]
fn undo_accepts_typed_moment_inside_minute_after_permission_wait() {
    let (mut core, _answer) = undo_core();
    let outcome: ChangeOutcome = core.apply_change(
        &Request::Undo {
            asked_at_unix_seconds: 159,
            seen_made_at_unix_seconds: 100,
        },
        &ObservedTarget::Missing,
        None,
        &[],
        200,
        1,
    );
    assert!(matches!(outcome.reply, Reply::Undone));
    assert!(core.data.rules.is_empty());
}

/// The edge at exactly sixty seconds after the change is still inside the minute.
#[test]
fn undo_accepts_exactly_sixty_seconds_after_change() {
    let (mut core, _answer) = undo_core();
    let outcome: ChangeOutcome = core.apply_change(
        &Request::Undo {
            asked_at_unix_seconds: 160,
            seen_made_at_unix_seconds: 100,
        },
        &ObservedTarget::Missing,
        None,
        &[],
        160,
        1,
    );
    assert!(matches!(outcome.reply, Reply::Undone));
}

/// A typed moment in the future is refused as too late.
#[test]
fn undo_refuses_typed_moment_in_future() {
    let (mut core, _answer) = undo_core();
    let outcome: ChangeOutcome = core.apply_change(
        &Request::Undo {
            asked_at_unix_seconds: 161,
            seen_made_at_unix_seconds: 100,
        },
        &ObservedTarget::Missing,
        None,
        &[],
        160,
        1,
    );
    assert!(matches!(outcome.reply, Reply::UndoTooLate));
    assert!(core.data.undo.is_some());
}

/// A typed moment before the change is refused.
#[test]
fn undo_refuses_typed_moment_before_change() {
    let (mut core, _answer) = undo_core();
    let outcome: ChangeOutcome = core.apply_change(
        &Request::Undo {
            asked_at_unix_seconds: 99,
            seen_made_at_unix_seconds: 100,
        },
        &ObservedTarget::Missing,
        None,
        &[],
        110,
        1,
    );
    assert!(matches!(outcome.reply, Reply::UndoTooLate));
    assert!(core.data.undo.is_some());
}

/// A typed moment more than sixty seconds after the change is refused,
/// and the record is kept for a later delayed request.
#[test]
fn undo_refuses_typed_moment_after_minute_and_keeps_record() {
    let (mut core, _answer) = undo_core();
    let late: ChangeOutcome = core.apply_change(
        &Request::Undo {
            asked_at_unix_seconds: 161,
            seen_made_at_unix_seconds: 100,
        },
        &ObservedTarget::Missing,
        None,
        &[],
        161,
        1,
    );
    assert!(matches!(late.reply, Reply::UndoTooLate));
    assert!(core.data.undo.is_some());
    let delayed: ChangeOutcome = core.apply_change(
        &Request::Undo {
            asked_at_unix_seconds: 159,
            seen_made_at_unix_seconds: 100,
        },
        &ObservedTarget::Missing,
        None,
        &[],
        200,
        1,
    );
    assert!(matches!(delayed.reply, Reply::Undone));
}

/// A typed moment older than five minutes is refused and the record is dropped only past six minutes.
#[test]
fn undo_refuses_typed_moment_older_than_five_minutes_and_keeps_record_until_lifetime() {
    let (mut core, _answer) = undo_core();
    let too_old: ChangeOutcome = core.apply_change(
        &Request::Undo {
            asked_at_unix_seconds: 159,
            seen_made_at_unix_seconds: 100,
        },
        &ObservedTarget::Missing,
        None,
        &[],
        460,
        1,
    );
    assert!(matches!(too_old.reply, Reply::UndoTooLate));
    assert!(core.data.undo.is_some());
    let after_lifetime: ChangeOutcome = core.apply_change(
        &Request::Undo {
            asked_at_unix_seconds: 159,
            seen_made_at_unix_seconds: 100,
        },
        &ObservedTarget::Missing,
        None,
        &[],
        461,
        1,
    );
    assert!(matches!(after_lifetime.reply, Reply::UndoTooLate));
    assert!(core.data.undo.is_none());
}

/// A request that names another change than the last one is not as seen.
#[test]
fn undo_refuses_change_that_is_not_the_last_one() {
    let (mut core, _answer) = undo_core();
    let outcome: ChangeOutcome = core.apply_change(
        &Request::Undo {
            asked_at_unix_seconds: 105,
            seen_made_at_unix_seconds: 90,
        },
        &ObservedTarget::Missing,
        None,
        &[],
        110,
        1,
    );
    assert!(matches!(outcome.reply, Reply::NotAsSeen { .. }));
    assert!(core.data.undo.is_some());
    assert_eq!(core.data.rules.len(), 1);
}

/// Builds one other rule with all properties at simple values.
fn other_rule(name: &str) -> OtherRule {
    return OtherRule {
        name: name.to_string(),
        description: String::new(),
        grouping: "Windows".to_string(),
        managed: false,
        application_name: r"C:\Apps\other.exe".to_string(),
        service_name: String::new(),
        protocol: 6,
        local_ports: String::new(),
        remote_ports: "25565".to_string(),
        local_addresses: "*".to_string(),
        remote_addresses: "*".to_string(),
        icmp_types_and_codes: String::new(),
        interface_types: "All".to_string(),
        interfaces: Vec::new(),
        direction: wfwc_rule_core::Direction::Outgoing,
        action: Action::Allow,
        networks: wfwc_rule_core::Networks::ALL,
        enabled: true,
        edge_traversal: false,
        edge_traversal_options: 0,
        package_id: String::new(),
        user_owner: String::new(),
        user_authorized: String::new(),
        remote_users_authorized: String::new(),
        remote_machines_authorized: String::new(),
        secure_flags: 0,
    };
}

/// Deleting another program's rule checks every property,
/// plans one removal and undo restores it.
#[test]
fn delete_other_rule_and_undo() {
    let seen: OtherRule = other_rule("Java");
    let plain: FirewallRule = firewall_rule_from_other(&seen);
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let missing: ChangeOutcome = core.apply_change(
        &Request::DeleteOtherRule {
            seen: Box::new(seen.clone()),
        },
        &ObservedTarget::Missing,
        None,
        &[],
        100,
        1,
    );
    assert!(matches!(missing.reply, Reply::NotAsSeen { .. }));
    let ok: ChangeOutcome = core.apply_change(
        &Request::DeleteOtherRule {
            seen: Box::new(seen.clone()),
        },
        &ObservedTarget::Missing,
        None,
        std::slice::from_ref(&plain),
        100,
        1,
    );
    assert!(matches!(ok.reply, Reply::Changed { .. }));
    let plan: FirewallPlan = ok.plan.expect("a plan exists");
    assert_eq!(plan.removals, vec![plain]);
    assert!(plan.additions.is_empty());
    let undo: ChangeOutcome = core.apply_change(
        &Request::Undo {
            asked_at_unix_seconds: 105,
            seen_made_at_unix_seconds: 100,
        },
        &ObservedTarget::Missing,
        None,
        &[],
        110,
        1,
    );
    assert!(matches!(undo.reply, Reply::Undone));
    let undo_plan: FirewallPlan = undo.plan.expect("a plan exists");
    assert_eq!(undo_plan.additions.len(), 1);
}

/// Changing another program's rule plans an addition and removal,
/// and refuses a wfwc rule.
#[test]
fn change_other_rule_and_refuse_owned() {
    let seen: OtherRule = other_rule("Java");
    let mut replacement: OtherRule = seen.clone();
    replacement.action = Action::Block;
    let plain_seen: FirewallRule = firewall_rule_from_other(&seen);
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let ok: ChangeOutcome = core.apply_change(
        &Request::ChangeOtherRule {
            seen: Box::new(seen.clone()),
            replacement: Box::new(replacement.clone()),
        },
        &ObservedTarget::Missing,
        None,
        std::slice::from_ref(&plain_seen),
        100,
        1,
    );
    assert!(matches!(ok.reply, Reply::Changed { .. }));
    let plan: FirewallPlan = ok.plan.expect("a plan exists");
    assert_eq!(plan.additions.len(), 1);
    assert_eq!(plan.removals, vec![plain_seen]);
    let mut owned: OtherRule = seen;
    owned.grouping = wfwc_windows_access::WFWC_GROUP.to_string();
    let refused: ChangeOutcome = core.apply_change(
        &Request::DeleteOtherRule {
            seen: Box::new(owned.clone()),
        },
        &ObservedTarget::Missing,
        None,
        &[firewall_rule_from_other(&owned)],
        100,
        1,
    );
    assert!(matches!(refused.reply, Reply::Refused { .. }));
    let _protocol: RefusalProtocol = RefusalProtocol::Tcp;
}

/// A folder whose first search failed is refused instead of stored.
#[test]
fn folder_answer_without_scan_is_refused() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let answer: Rule = Rule::new(
        "folder-fail",
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(r"C:\Apps"),
        },
        Expiry::Forever,
    );
    let outcome: ChangeOutcome = core.apply_change(
        &Request::PutAnswer {
            seen: SeenTarget::Folder {
                path: WindowsPath::new(r"C:\Apps"),
            },
            answer,
        },
        &ObservedTarget::Folder {
            unreadable: Vec::new(),
        },
        None,
        &[],
        100,
        1,
    );
    assert!(matches!(outcome.reply, Reply::Refused { .. }));
    assert!(core.data.rules.is_empty());
}

/// Opening a port a blocked program listens on succeeds and reports the block as a conflict.
#[test]
fn open_port_with_blocked_listener_reports_conflict() {
    let mut data: ServiceData = ServiceData::new();
    let block: Rule = Rule::new(
        "block-1",
        Action::Block,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\server.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
    data.rules.push(block.clone());
    let mut core: ServiceCore = ServiceCore::new(data);
    let allow: Rule = Rule::new(
        "port-1",
        Action::Allow,
        Target::Port {
            port: 25565,
            protocol: PortProtocol::Tcp,
        },
        Expiry::Forever,
    );
    let outcome: ChangeOutcome = core.apply_change(
        &Request::OpenPort {
            seen: SeenTarget::Port {
                port: 25565,
                protocol: PortProtocol::Tcp,
            },
            answer: allow.clone(),
        },
        &ObservedTarget::Port {
            listeners: vec![WindowsPath::new(r"C:\Apps\server.exe")],
        },
        None,
        &[],
        100,
        1,
    );
    let plan: FirewallPlan = outcome.plan.expect("a plan exists");
    assert_eq!(plan.conflicts.len(), 1);
    assert_eq!(plan.conflicts[0].block, block);
    assert_eq!(plan.conflicts[0].allow, allow);
    match outcome.reply {
        Reply::Changed {
            conflicts,
            ..
        } => {
            assert_eq!(conflicts.len(), 1);
            assert_eq!(
                conflicts[0].program,
                WindowsPath::new(r"C:\Apps\server.exe")
            );
        }
        other => panic!("unexpected reply {other:?}"),
    }
}

/// Opening a port over a wfwc blocking rule is one change and undo restores the block.
#[test]
fn open_port_over_rule_undo_restores_block_and_removes_port() {
    let data: ServiceData = ServiceData::new();
    let blocker: OtherRule = other_rule("Windows block");
    let mut core: ServiceCore = ServiceCore::new(data);
    let answer: Rule = Rule::new(
        "port-1",
        Action::Allow,
        Target::Port {
            port: 25565,
            protocol: PortProtocol::Tcp,
        },
        Expiry::Forever,
    );
    let outcome: ChangeOutcome = core.apply_change(
        &Request::OpenPortOverRule {
            seen: SeenTarget::Port {
                port: 25565,
                protocol: PortProtocol::Tcp,
            },
            answer: answer.clone(),
            blocking_rule: Box::new(blocker.clone()),
        },
        &ObservedTarget::Port {
            listeners: Vec::new(),
        },
        None,
        &[firewall_rule_from_other(&blocker)],
        100,
        1,
    );
    let plan: FirewallPlan = outcome.plan.expect("a plan exists");
    let answer_name: String = wfwc_rule_core::windows_rule_name(&answer);
    assert!(
        plan.additions
            .iter()
            .any(|rule| return rule.name == answer_name)
    );
    assert!(
        plan.removals
            .iter()
            .any(|rule| return rule.name == "Windows block")
    );
    assert!(matches!(outcome.reply, Reply::Changed { .. }));
    core.finish_plan(&plan);
    let state = core.state_view(110, 1, None);
    let last = state.last_change.expect("a last change exists");
    assert!(last.can_undo);
    assert_eq!(
        last.change,
        wfwc_rule_core::screen::UndoneChange::PortOpened {
            port: 25565,
            restored_rule_name: Some("Windows block".to_string()),
        }
    );
    let desired = wfwc_rule_core::compute_windows_rules(std::slice::from_ref(&answer), &[], 110, 1);
    let existing_answer =
        wfwc_windows_access::firewall_rule_from_windows_rule(&desired.rules[0], "");
    let undo: ChangeOutcome = core.apply_change(
        &Request::Undo {
            asked_at_unix_seconds: 160,
            seen_made_at_unix_seconds: 100,
        },
        &ObservedTarget::Port {
            listeners: Vec::new(),
        },
        None,
        &[existing_answer],
        161,
        1,
    );
    let undo_plan: FirewallPlan = undo.plan.expect("undo has a plan");
    assert!(
        undo_plan
            .removals
            .iter()
            .any(|rule| return rule.name == answer_name)
    );
    assert!(
        undo_plan
            .additions
            .iter()
            .any(|rule| return rule.name == "Windows block")
    );
    assert!(matches!(undo.reply, Reply::Undone));
    assert!(core.data.undo.is_none());
    assert!(core.state_view(162, 1, None).last_change.is_none());
}

/// Changing a countdown answer's duration makes it the person's own decision.
#[test]
fn changing_a_countdown_answer_makes_it_the_persons_decision() {
    let countdown: Rule = Rule::new(
        "countdown-1",
        Action::Block,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            limit: None,
        },
        Expiry::UntilRestart {
            boot_id: 1,
        },
    );
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(countdown.clone());
    data.countdown_rule_ids.push(countdown.id.clone());
    let mut core: ServiceCore = ServiceCore::new(data);
    let mut replacement: Rule = countdown.clone();
    replacement.expiry = Expiry::Forever;
    let outcome: ChangeOutcome = core.apply_change(
        &Request::ChangeAnswer {
            seen: countdown,
            replacement,
        },
        &ObservedTarget::Missing,
        None,
        &[],
        100,
        1,
    );
    assert!(matches!(outcome.reply, Reply::Changed { .. }));
    let answers: AnswersView = core.answers_view(100, 1);
    assert_eq!(answers.answers.len(), 1);
    assert_eq!(
        answers.answers[0].decided_by,
        wfwc_service_messages::DecidedBy::Person
    );
    assert!(core.data.countdown_rule_ids.is_empty());
}

/// Putting an answer for System works without a file and adds a present row naming System.
#[test]
fn put_system_answer_stores_present_row_and_plans_windows_rule() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let answer: Rule = Rule::new(
        "system-1",
        Action::Allow,
        Target::Program {
            path: WindowsPath::new("System"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
    let outcome: ChangeOutcome = core.apply_change(
        &Request::PutAnswer {
            seen: SeenTarget::Program {
                path: WindowsPath::new("System"),
                signer: None,
            },
            answer,
        },
        &ObservedTarget::WindowsItself,
        None,
        &[],
        100,
        1,
    );
    assert!(matches!(outcome.reply, Reply::Changed { .. }));
    assert_eq!(core.data.rules.len(), 1);
    assert_eq!(core.data.present.len(), 1);
    assert_eq!(core.data.present[0].path.as_str(), "System");
    assert_eq!(core.data.present[0].real_path.as_str(), "System");
    assert_eq!(core.data.present[0].signer, Signature::Unsigned);
    let plan: FirewallPlan = outcome.plan.expect("a plan exists");
    assert_eq!(plan.additions.len(), 1);
    assert_eq!(plan.additions[0].application_name, "System");
}

/// System is not seen as a file,
/// so a missing observation still refuses the change.
#[test]
fn system_answer_with_missing_observation_is_not_as_seen() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let answer: Rule = Rule::new(
        "system-1",
        Action::Block,
        Target::Program {
            path: WindowsPath::new("System"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
    let outcome: ChangeOutcome = core.apply_change(
        &Request::PutAnswer {
            seen: SeenTarget::Program {
                path: WindowsPath::new("System"),
                signer: None,
            },
            answer,
        },
        &ObservedTarget::Missing,
        None,
        &[],
        100,
        1,
    );
    assert!(matches!(outcome.reply, Reply::NotAsSeen { .. }));
    assert!(core.data.rules.is_empty());
}

/// Builds one whole-program outgoing block rule for the allow-over-rules controls.
fn blocking_other(
    name: &str,
    managed: bool,
) -> OtherRule {
    let mut rule: OtherRule = other_rule(name);
    rule.action = Action::Block;
    rule.managed = managed;
    rule.remote_ports = String::new();
    rule.application_name = r"C:\Apps\ace.exe".to_string();
    return rule;
}

/// Allowing a program over two blocking rules stores one change and undo brings all of it back.
#[test]
fn allow_program_over_two_rules_undo_restores_rules_and_earlier_answer() {
    let first: OtherRule = blocking_other("Block One", false);
    let second: OtherRule = blocking_other("Block Two", false);
    let plain_first: FirewallRule = firewall_rule_from_other(&first);
    let plain_second: FirewallRule = firewall_rule_from_other(&second);
    let mut data: ServiceData = ServiceData::new();
    let earlier: Rule = Rule::new(
        "earlier-block",
        Action::Block,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
    data.rules.push(earlier.clone());
    let mut core: ServiceCore = ServiceCore::new(data);
    let allow: Rule = Rule::new(
        "allow-1",
        Action::Allow,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
    let outcome: ChangeOutcome = core.apply_change(
        &Request::PutAnswerOverRules {
            seen: seen_program(Some("Contoso")),
            answer: allow.clone(),
            blocking_rules: vec![first.clone(), second.clone()],
        },
        &observed_program(Some("Contoso")),
        None,
        &[plain_first.clone(), plain_second.clone()],
        100,
        1,
    );
    assert!(matches!(outcome.reply, Reply::Changed { .. }));
    let plan: FirewallPlan = outcome.plan.expect("a plan exists");
    assert!(plan.removals.contains(&plain_first));
    assert!(plan.removals.contains(&plain_second));
    assert!(
        !core
            .data
            .rules
            .iter()
            .any(|rule| return rule.id == "earlier-block")
    );
    core.finish_plan(&plan);
    let state = core.state_view(110, 1, Some(true));
    let last = state.last_change.expect("a last change exists");
    assert!(last.can_undo);
    assert_eq!(
        last.change,
        wfwc_rule_core::screen::UndoneChange::ProgramAllowed {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            restored_rule_names: vec!["Block One".to_string(), "Block Two".to_string()],
        }
    );
    assert_eq!(
        last.after,
        wfwc_rule_core::screen::UndoAfter::EarlierDecision {
            action: Action::Block,
            expiry: Some(Expiry::Forever),
        }
    );
    let desired = wfwc_rule_core::compute_windows_rules(
        std::slice::from_ref(&allow),
        core.data.present.as_slice(),
        110,
        1,
    );
    let existing_answer = wfwc_windows_access::firewall_rule_from_windows_rule(
        desired.rules.first().expect("the allow rule exists"),
        "",
    );
    let undo: ChangeOutcome = core.apply_change(
        &Request::Undo {
            asked_at_unix_seconds: 150,
            seen_made_at_unix_seconds: 100,
        },
        &ObservedTarget::Missing,
        None,
        &[existing_answer],
        151,
        1,
    );
    assert!(matches!(undo.reply, Reply::Undone));
    let undo_plan: FirewallPlan = undo.plan.expect("undo has a plan");
    assert!(undo_plan.additions.contains(&plain_first));
    assert!(undo_plan.additions.contains(&plain_second));
    assert!(
        core.data
            .rules
            .iter()
            .any(|rule| return rule.id == "earlier-block")
    );
}

/// One changed blocking rule stops the whole change and stores nothing.
#[test]
fn allow_program_over_changed_rule_changes_nothing() {
    let first: OtherRule = blocking_other("Block One", false);
    let second: OtherRule = blocking_other("Block Two", false);
    let plain_first: FirewallRule = firewall_rule_from_other(&first);
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let allow: Rule = Rule::new(
        "allow-1",
        Action::Allow,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
    let outcome: ChangeOutcome = core.apply_change(
        &Request::PutAnswerOverRules {
            seen: seen_program(Some("Contoso")),
            answer: allow,
            blocking_rules: vec![first, second],
        },
        &observed_program(Some("Contoso")),
        None,
        &[plain_first],
        100,
        1,
    );
    assert!(matches!(outcome.reply, Reply::NotAsSeen { .. }));
    assert!(outcome.plan.is_none());
    assert!(core.data.rules.is_empty());
    assert!(core.data.undo.is_none());
}

/// A policy blocking rule is refused and deleting or changing one is refused too.
#[test]
fn policy_rule_cannot_be_deleted_or_allowed_over() {
    let managed_rule: OtherRule = blocking_other("policy-block", true);
    let plain: FirewallRule = firewall_rule_from_other(&managed_rule);
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let allow: Rule = Rule::new(
        "allow-1",
        Action::Allow,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
    let over: ChangeOutcome = core.apply_change(
        &Request::PutAnswerOverRules {
            seen: seen_program(Some("Contoso")),
            answer: allow,
            blocking_rules: vec![managed_rule.clone()],
        },
        &observed_program(Some("Contoso")),
        None,
        std::slice::from_ref(&plain),
        100,
        1,
    );
    assert!(matches!(over.reply, Reply::Refused { .. }));
    let delete: ChangeOutcome = core.apply_change(
        &Request::DeleteOtherRule {
            seen: Box::new(managed_rule.clone()),
        },
        &ObservedTarget::Missing,
        None,
        std::slice::from_ref(&plain),
        100,
        1,
    );
    assert!(matches!(delete.reply, Reply::Refused { .. }));
    assert!(core.data.rules.is_empty());
}

/// A refused allow over rules leaves the whole service state exactly as it was.
#[test]
fn refused_allow_over_rules_keeps_whole_service_state() {
    let blocker: OtherRule = blocking_other("Block One", false);
    let plain: FirewallRule = firewall_rule_from_other(&blocker);
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(Rule::new(
        "old-block",
        Action::Block,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    ));
    let mut core: ServiceCore = ServiceCore::new(data);
    let before: ServiceData = core.data.clone();
    let allow: Rule = Rule::new(
        "",
        Action::Allow,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
    let outcome: ChangeOutcome = core.apply_change(
        &Request::PutAnswerOverRules {
            seen: seen_program(Some("Contoso")),
            answer: allow,
            blocking_rules: vec![blocker],
        },
        &observed_program(Some("Contoso")),
        None,
        std::slice::from_ref(&plain),
        100,
        1,
    );
    assert!(matches!(outcome.reply, Reply::Refused { .. }));
    assert!(outcome.plan.is_none());
    assert_eq!(core.data, before);
}

/// A stale observed signer refuses the allow over rules without changing any state.
#[test]
fn stale_seen_allow_over_rules_keeps_whole_service_state() {
    let blocker: OtherRule = blocking_other("Block One", false);
    let plain: FirewallRule = firewall_rule_from_other(&blocker);
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let before: ServiceData = core.data.clone();
    let allow: Rule = Rule::new(
        "allow-1",
        Action::Allow,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
    let outcome: ChangeOutcome = core.apply_change(
        &Request::PutAnswerOverRules {
            seen: seen_program(Some("Contoso")),
            answer: allow,
            blocking_rules: vec![blocker],
        },
        &observed_program(Some("Other")),
        None,
        std::slice::from_ref(&plain),
        100,
        1,
    );
    assert!(matches!(outcome.reply, Reply::NotAsSeen { .. }));
    assert!(outcome.plan.is_none());
    assert_eq!(core.data, before);
}
