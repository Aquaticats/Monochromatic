//! Controls for the outcome the last-change view carries after an answer edit.

/// What:
///     `super::*` brings `last_change_view` from `undo_view.rs`
///     into this test file,
///     private names included.
/// Why:
///     The controls build undo records and call `last_change_view` to check what the view
///     says undo brings back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as undoView from './undo_view.ts';
/// ```
use super::*;
/// What:
///     `UndoRecord` is one last change with its time and action,
///     `UndoAction` is what the change
///     did (here a `RulesEdit` with added,
///     removed and earlier decisions),
///     and `UndoEarlier` is what had applied before the edit.
/// Why:
///     `record_with_after` builds an `UndoRecord` with an `UndoAction::RulesEdit`
///     that carries each `UndoEarlier` value the controls pass through `last_change_view`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UndoAction, UndoEarlier, UndoRecord } from './data.ts';
/// ```
use crate::data::{
    UndoAction,
    UndoEarlier,
    UndoRecord,
};
/// What:
///     `UndoAfter` is the read-channel answer to what undo brings back:
///     an earlier decision,
///     a Windows default with a flag,
///     or `NotRecorded`.
/// Why:
///     The controls compare the `after` field of the view against these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UndoAfter } from 'wfwc_rule_core/screen';
/// ```
use wfwc_rule_core::screen::UndoAfter;
/// What:
///     `Action` is allow or block,
///     `Expiry` when an answer ends,
///     `Rule` one stored answer,
///     `Target` what an answer covers and `WindowsPath` a normalized Windows path.
/// Why:
///     `program_rule` builds the added rule of the undo record and the earlier decisions
///     end `Forever` or at a set time.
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

/// Builds one program rule at the test path.
fn program_rule(
    id: &str,
    action: Action,
) -> Rule {
    return Rule::new(
        id,
        action,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
}

/// Builds one answer-edit record with the given earlier outcome.
fn record_with_after(after: UndoEarlier) -> UndoRecord {
    return UndoRecord {
        made_at_unix_seconds: 100,
        action: UndoAction::RulesEdit {
            added: Some(program_rule("a1", Action::Block)),
            removed: Vec::new(),
            after,
        },
    };
}

/// An active earlier decision comes back with its action and stored end.
#[test]
fn answer_edit_names_earlier_decision_and_duration() {
    let record: UndoRecord = record_with_after(UndoEarlier::EarlierDecision {
        action: Action::Allow,
        expiry: Expiry::At {
            unix_seconds: 820,
        },
    });
    let view: LastChangeView = last_change_view(&record, 100, 1, Some(false)).expect("a view");
    assert_eq!(
        view.after,
        UndoAfter::EarlierDecision {
            action: Action::Allow,
            expiry: Some(Expiry::At {
                unix_seconds: 820,
            }),
        },
    );
}

/// An earlier decision that ended before undo leaves the Windows default on this PC.
#[test]
fn ended_earlier_decision_uses_windows_default_or_fallback() {
    let record: UndoRecord = record_with_after(UndoEarlier::EarlierDecision {
        action: Action::Allow,
        expiry: Expiry::At {
            unix_seconds: 50,
        },
    });
    let blocked: LastChangeView = last_change_view(&record, 100, 1, Some(false)).expect("a view");
    assert_eq!(
        blocked.after,
        UndoAfter::NobodyDecided {
            windows_allows: false,
        },
    );
    let unknown: LastChangeView = last_change_view(&record, 100, 1, None).expect("a view");
    assert_eq!(unknown.after, UndoAfter::NotRecorded);
}

/// Nobody's earlier decision names what Windows does on this PC,
/// or falls back when Windows' policy could not be read.
#[test]
fn nobody_decided_uses_windows_default_or_fallback() {
    let record: UndoRecord = record_with_after(UndoEarlier::NobodyDecided);
    let allows: LastChangeView = last_change_view(&record, 100, 1, Some(true)).expect("a view");
    assert_eq!(
        allows.after,
        UndoAfter::NobodyDecided {
            windows_allows: true,
        },
    );
    let blocks: LastChangeView = last_change_view(&record, 100, 1, Some(false)).expect("a view");
    assert_eq!(
        blocks.after,
        UndoAfter::NobodyDecided {
            windows_allows: false,
        },
    );
    let unknown: LastChangeView = last_change_view(&record, 100, 1, None).expect("a view");
    assert_eq!(unknown.after, UndoAfter::NotRecorded);
}

/// An older stored answer-edit record without the outcome still deserializes
/// and gives the sentence true in every case.
#[test]
fn old_record_without_after_gives_generic_sentence() {
    let original: UndoRecord = record_with_after(UndoEarlier::NobodyDecided);
    let mut value = serde_json::to_value(&original).expect("record serializes");
    match value
        .get_mut("action")
        .and_then(|action| return action.as_object_mut())
    {
        Some(action) => {
            action.remove("after");
        }
        None => panic!("action is an object"),
    }
    let record: UndoRecord = serde_json::from_value(value).expect("old record deserializes");
    assert_eq!(record, record_with_after(UndoEarlier::NotRecorded),);
    let view: LastChangeView = last_change_view(&record, 100, 1, Some(false)).expect("a view");
    assert_eq!(view.after, UndoAfter::NotRecorded);
}
