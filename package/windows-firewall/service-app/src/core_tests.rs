//! Controls for the read replies,
//! signature cache and plan state of the core.

/// What:
///     `super::*` brings `ServiceCore` and every name of `core.rs` into this test file,
///     private names included.
/// Why:
///     The controls build a `ServiceCore` and call its read,
///     cache and plan methods directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as core from './core.ts';
/// ```
use super::*;
/// What:
///     `Action`,
///     `Expiry`,
///     `PortProtocol`,
///     `ProgramFile`,
///     `Rule`,
///     `Signature` and `Target` are
///     the stored answer values,
///     and `LookupInput`,
///     `PresentFile` and `ProgramFile` feed
///     present-file and word lookups.
/// Why:
///     The controls build stored answers,
///     present rows and lookup sources as these rule-core values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, LookupInput, PortProtocol, PresentFile, ProgramFile, Rule,
///   Signature, Target } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    LookupInput,
    PortProtocol,
    PresentFile,
    ProgramFile,
    Rule,
    Signature,
    Target,
};
/// What:
///     `Request` is a read or change message,
///     `SeenTarget` the observed state a change was made against,
///     and `KeptFolderView`,
///     `KeptRuleView` and `TakeoverKeptView` are the read-channel values
///     for taken-over items left alone.
/// Why:
///     The controls send `Request` values through the core and store takeover-kept views on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KeptFolderView, KeptRuleView, Request, SeenTarget, TakeoverKeptView }
///   from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    KeptFolderView,
    KeptRuleView,
    Request,
    SeenTarget,
    TakeoverKeptView,
};

/// Builds one folder answer over the test folder.
fn folder_rule(
    id: &str,
    expiry: Expiry,
) -> Rule {
    return Rule::new(
        id,
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(r"C:\Apps"),
        },
        expiry,
    );
}

/// A state reply reports counts,
/// folder count and older rules.
#[test]
fn state_reply_reports_counts() {
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(folder_rule("a1", Expiry::Forever));
    data.older_rule_count = 2;
    data.recording = true;
    let mut core: ServiceCore = ServiceCore::new(data);
    let reply: Reply = core.read_request(&Request::ReadState, LookupInput::default(), 100, 7, None);
    let Reply::ServiceState {
        state,
    } = reply
    else {
        panic!("expected a state reply");
    };
    assert!(state.service_running);
    assert!(state.recording);
    assert_eq!(state.answer_count, 1);
    assert_eq!(state.folder_count, 1);
    assert_eq!(state.older_rule_count, 2);
    assert_eq!(state.watched_folder_count, 1);
    assert_eq!(state.boot_id, 7);
}

/// The read channel returns the stored left-alone reasons and empty ones before any take-over.
#[test]
fn read_takeover_kept_reports_stored_reasons_and_defaults_empty() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let first_reply = core.read_request(
        &Request::ReadTakeoverKept,
        LookupInput::default(),
        100,
        7,
        None,
    );
    let Reply::TakeoverKept {
        list: first_list,
    } = first_reply
    else {
        panic!("expected a takeover kept reply");
    };
    assert!(first_list.rules.is_empty());
    assert!(first_list.folders.is_empty());
    core.takeover_kept = TakeoverKeptView {
        rules: vec![KeptRuleView {
            name: "wfwc bbbb old.exe".to_string(),
            program: r"C:\Tools\old.exe".to_string(),
            reason: wfwc_rule_core::left_alone::LeftAloneReason::ServiceTied,
            rule: None,
        }],
        folders: vec![KeptFolderView {
            id: "aaaaaaaaaaaa".to_string(),
            root: r"C:\Old".to_string(),
            reason: wfwc_rule_core::left_alone::LeftAloneReason::FolderExceptions,
        }],
    };
    let second_reply = core.read_request(
        &Request::ReadTakeoverKept,
        LookupInput::default(),
        100,
        7,
        None,
    );
    let Reply::TakeoverKept {
        list: second_list,
    } = second_reply
    else {
        panic!("expected a takeover kept reply");
    };
    assert_eq!(second_list.rules.len(), 1);
    assert_eq!(second_list.folders.len(), 1);
}

/// Answers report seconds,
/// until-restart and forever,
/// and folder program counts.
#[test]
fn answers_report_remaining_and_folder_count() {
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(folder_rule(
        "a1",
        Expiry::At {
            unix_seconds: 160,
        },
    ));
    data.rules.push(folder_rule(
        "a2",
        Expiry::UntilRestart {
            boot_id: 3,
        },
    ));
    data.rules.push(folder_rule("a3", Expiry::Forever));
    data.present.push(PresentFile {
        path: WindowsPath::new(r"C:\Apps\one.exe"),
        real_path: WindowsPath::new(r"C:\Apps\one.exe"),
        signer: Signature::Unchecked,
    });
    data.present.push(PresentFile {
        path: WindowsPath::new(r"C:\Apps\two.exe"),
        real_path: WindowsPath::new(r"C:\Apps\two.exe"),
        signer: Signature::Unchecked,
    });
    data.present.push(PresentFile {
        path: WindowsPath::new(r"C:\Elsewhere\three.exe"),
        real_path: WindowsPath::new(r"C:\Elsewhere\three.exe"),
        signer: Signature::Unchecked,
    });
    let core: ServiceCore = ServiceCore::new(data);
    let view: AnswersView = core.answers_view(100, 3);
    assert_eq!(view.now_unix_seconds, 100);
    assert_eq!(
        view.answers[0].remaining,
        Remaining::Seconds {
            seconds: 60
        }
    );
    assert_eq!(view.answers[1].remaining, Remaining::UntilRestart);
    assert_eq!(view.answers[2].remaining, Remaining::Forever);
    assert_eq!(view.answers[0].folder_program_count, Some(2));
    assert_eq!(view.answers[1].folder_program_count, Some(2));
}

/// A word typed as a running program name resolves through the passed-in sources.
#[test]
fn resolve_word_uses_passed_sources() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let mut input: LookupInput = LookupInput::default();
    input.running.push(ProgramFile {
        path: WindowsPath::new(r"C:\Apps\ace.exe"),
        product_name: None,
        signer: None,
    });
    let reply: Reply = core.read_request(
        &Request::ResolveWord {
            word: "ace".to_string(),
            last_shown: Vec::new(),
        },
        input,
        100,
        1,
        None,
    );
    let Reply::Resolved {
        resolved,
    } = reply
    else {
        panic!("expected a resolved reply");
    };
    assert!(matches!(resolved, ResolvedWord::Program { .. }));
}

/// The waiting-program read names Windows in its core refusal instead of claiming it is not a read request.
#[test]
fn waiting_program_read_needs_windows_in_the_pure_core() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let reply: Reply = core.read_request(
        &Request::ReadWaitingProgram {
            port: 135,
            protocol: PortProtocol::Tcp,
        },
        LookupInput::default(),
        100,
        7,
        None,
    );
    // `match` reads the refused reason the pure core gives.
    match reply {
        Reply::Refused {
            reason,
        } => assert_eq!(reason, "listing waiting programs needs Windows"),
        other => panic!("expected a refusal, got {other:?}"),
    }
}

/// A changing request sent on the read path is refused.
#[test]
fn non_read_request_on_read_path_is_refused() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let reply: Reply = core.read_request(
        &Request::Undo {
            asked_at_unix_seconds: 99,
            seen_made_at_unix_seconds: 90,
        },
        LookupInput::default(),
        100,
        1,
        None,
    );
    assert!(matches!(reply, Reply::Refused { .. }));
}

/// A signature is remembered for one path,
/// size and change time and missed when any differs.
#[test]
fn signature_cache_matches_path_size_and_time() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    let path: WindowsPath = WindowsPath::new(r"C:\Apps\ace.exe");
    core.store_signature(
        &path,
        10,
        20,
        Signature::Signed {
            company: "Contoso".to_string(),
        },
    );
    assert_eq!(
        core.cached_signature(&path, 10, 20),
        Some(Signature::Signed {
            company: "Contoso".to_string()
        })
    );
    assert_eq!(core.cached_signature(&path, 11, 20), None);
    assert_eq!(core.cached_signature(&path, 10, 21), None);
    core.store_signature(&path, 11, 20, Signature::Unsigned);
    assert_eq!(
        core.cached_signature(&path, 11, 20),
        Some(Signature::Unsigned)
    );
    assert_eq!(core.signer_for_present(&path), None);
}

/// Preparing a plan keeps old names,
/// and finishing forgets names no longer wanted.
#[test]
fn plan_prepare_and_finish_manage_owned_names() {
    let mut data: ServiceData = ServiceData::new();
    data.managed_rule_names = vec!["old".to_string()];
    let mut core: ServiceCore = ServiceCore::new(data);
    let plan = FirewallPlan {
        additions: Vec::new(),
        removals: Vec::new(),
        desired_rules: Vec::new(),
        managed_rule_names_after: vec!["new".to_string()],
        older_rule_count: 4,
        answer_rules: true,
        conflicts: Vec::new(),
    };
    core.data.present.push(PresentFile {
        path: WindowsPath::new(r"C:\Other\gone.exe"),
        real_path: WindowsPath::new(r"C:\Other\gone.exe"),
        signer: Signature::Unchecked,
    });
    core.prepare_plan(&plan);
    assert_eq!(core.data.managed_rule_names, vec!["new", "old"]);
    assert_eq!(core.data.older_rule_count, 4);
    core.finish_plan(&plan);
    assert_eq!(core.data.managed_rule_names, vec!["new"]);
    assert!(core.data.present.is_empty());
}

/// Setting recording updates the state reply.
#[test]
fn recording_setting_is_reported() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    core.set_recording(true);
    let view: ServiceStateView = core.state_view(100, 1, None);
    assert!(view.recording);
    let path: WindowsPath = WindowsPath::new(r"C:\Apps");
    core.record_folder_checked(&path, 50);
    assert_eq!(core.last_folder_check(&path), Some(50));
    let _unused: SeenTarget = SeenTarget::Port {
        port: 80,
        protocol: PortProtocol::Tcp,
    };
}
