//! Controls for putting a new answer into the stored rules,
//! in place of the answer already there for the same thing.

/// What:
///     `super::*` is the `answer_replacement` module under test:
///     `put_answer` and its private helpers for active ending rules.
/// Why:
///     The controls call the replacement and hiding functions directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as answerReplacement from './answer_replacement.ts';
/// ```
use super::*;
/// What:
///     `crate::rule::{ Action, Expiry, Limit, PortLimit, PortProtocol, Rule, Target }` are the
///     stored rule pieces the tests build.
/// Why:
///     The tests construct every target shape and limit an answer can carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, Limit, PortLimit, PortProtocol, Rule, Target } from '../rule.ts';
/// ```
use crate::rule::{
    Action,
    Expiry,
    Limit,
    PortLimit,
    PortProtocol,
    Rule,
    Target,
};
/// What:
///     `crate::windows_path::WindowsPath` is one Windows path stored as text whose equality ignores letter case.
/// Why:
///     Program and folder targets in these tests compare paths without regard to letter case,
///     as they do in the stored rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from '../windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;

/// Builds one forever program rule with a signer and optional limit.
fn program_rule(
    path: &str,
    signer: Option<&str>,
    limit: Option<Limit>,
    action: Action,
) -> Rule {
    return Rule::new(
        "T1",
        action,
        Target::Program {
            path: WindowsPath::new(path),
            signer: signer.map(|company: &str| return company.to_string()),
            limit,
        },
        Expiry::Forever,
    );
}

/// Builds one forever folder rule without a limit.
fn folder_rule(
    path: &str,
    action: Action,
) -> Rule {
    return Rule::new(
        "T1",
        action,
        Target::Folder {
            path: WindowsPath::new(path),
        },
        Expiry::Forever,
    );
}

/// Builds one forever port rule with its protocol.
fn port_rule(
    port: u16,
    protocol: PortProtocol,
    action: Action,
) -> Rule {
    return Rule::new(
        "T1",
        action,
        Target::Port {
            port,
            protocol,
        },
        Expiry::Forever,
    );
}

/// Builds the TCP port limit used by the program tests.
fn tcp_port_limit(port: u16) -> Limit {
    return Limit::Port {
        port: PortLimit {
            port,
            protocol: PortProtocol::Tcp,
        },
    };
}

/// Builds one replaced-rule record at its old list position.
fn replaced_at(
    index: usize,
    rule: Rule,
) -> ReplacedRule {
    return ReplacedRule {
        index,
        rule,
    };
}

/// Takes back one put_answer change the way undo does,
/// returning the answer that was inserted.
fn undo_put(
    rules: &mut Vec<Rule>,
    replacement: &AnswerReplacement,
) -> Rule {
    let inserted_answer: Rule = rules.remove(replacement.inserted_at);
    for replaced_rule in &replacement.replaced {
        rules.insert(replaced_rule.index, replaced_rule.rule.clone());
    }
    return inserted_answer;
}

/// A program answer with the same path and the same limit replaces the stored answer,
/// whatever the action or expiry,
/// and hands the old rule back.
#[test]
fn put_answer_replaces_program_with_same_path_and_limit() {
    let stored: Rule = Rule::new(
        "T1",
        Action::Allow,
        Target::Program {
            path: WindowsPath::new(r"C:\Games\a.exe"),
            signer: None,
            limit: Some(tcp_port_limit(443)),
        },
        Expiry::At {
            unix_seconds: 100,
        },
    );
    let incoming: Rule = program_rule(
        r"c:\games\A.EXE",
        None,
        Some(tcp_port_limit(443)),
        Action::Block,
    );
    // `vec!` builds the mutable stored list the function changes.
    let mut rules: Vec<Rule> = vec![stored.clone()];
    let replacement: AnswerReplacement = put_answer(&mut rules, incoming.clone());
    assert_eq!(replacement.inserted_at, 0);
    assert_eq!(replacement.replaced, vec![replaced_at(0, stored)]);
    assert_eq!(rules, vec![incoming]);
}

/// A program answer with another limit is a different thing and is added beside the stored one.
#[test]
fn put_answer_keeps_program_with_another_limit() {
    let limited: Rule = program_rule(
        r"C:\Games\a.exe",
        None,
        Some(tcp_port_limit(443)),
        Action::Allow,
    );
    let unlimited: Rule = program_rule(r"C:\Games\a.exe", None, None, Action::Allow);
    let mut rules: Vec<Rule> = vec![limited.clone()];
    let replacement: AnswerReplacement = put_answer(&mut rules, unlimited.clone());
    assert_eq!(replacement.inserted_at, 1);
    assert!(replacement.replaced.is_empty());
    assert_eq!(rules, vec![limited, unlimited]);
}

/// A program answer replaces the stored answer for an older version the rule follows.
#[test]
fn put_answer_replaces_followed_older_version() {
    let stored: Rule = program_rule(
        r"C:\Users\user\AppData\Local\Programs\Junie\versions\4231.2\junie\junie.exe",
        Some("JetBrains"),
        None,
        Action::Allow,
    );
    let incoming: Rule = program_rule(
        r"C:\Users\user\AppData\Local\Programs\Junie\versions\4327.10\junie\junie.exe",
        Some("JetBrains"),
        None,
        Action::Block,
    );
    let mut rules: Vec<Rule> = vec![stored.clone()];
    let replacement: AnswerReplacement = put_answer(&mut rules, incoming.clone());
    assert_eq!(replacement.inserted_at, 0);
    assert_eq!(replacement.replaced, vec![replaced_at(0, stored)]);
    assert_eq!(rules, vec![incoming]);
}

/// An older version without the same valid signer is not the same thing.
#[test]
fn put_answer_keeps_older_version_without_same_signer() {
    let unsigned_old: Rule = program_rule(
        r"C:\Users\user\AppData\Local\Programs\Junie\versions\4231.2\junie\junie.exe",
        None,
        None,
        Action::Allow,
    );
    let signed_new: Rule = program_rule(
        r"C:\Users\user\AppData\Local\Programs\Junie\versions\4327.10\junie\junie.exe",
        Some("JetBrains"),
        None,
        Action::Allow,
    );
    let mut rules: Vec<Rule> = vec![unsigned_old.clone()];
    let replacement: AnswerReplacement = put_answer(&mut rules, signed_new.clone());
    assert_eq!(replacement.inserted_at, 1);
    assert!(replacement.replaced.is_empty());
    assert_eq!(rules, vec![unsigned_old, signed_new]);
}

/// Folder and port answers replace the stored rule for the same folder or the same port and protocol.
#[test]
fn put_answer_replaces_same_folder_and_same_port() {
    let stored_folder: Rule = folder_rule(r"C:\Games", Action::Block);
    let incoming_folder: Rule = folder_rule(r"c:\games", Action::Allow);
    let mut folder_rules: Vec<Rule> = vec![stored_folder.clone()];
    let folder_replacement: AnswerReplacement =
        put_answer(&mut folder_rules, incoming_folder.clone());
    assert_eq!(folder_replacement.inserted_at, 0);
    assert_eq!(
        folder_replacement.replaced,
        vec![replaced_at(0, stored_folder)]
    );
    assert_eq!(folder_rules, vec![incoming_folder]);

    let stored_port: Rule = port_rule(25565, PortProtocol::Tcp, Action::Allow);
    let incoming_port: Rule = port_rule(25565, PortProtocol::Tcp, Action::Block);
    let mut port_rules: Vec<Rule> = vec![stored_port.clone()];
    let port_replacement: AnswerReplacement = put_answer(&mut port_rules, incoming_port.clone());
    assert_eq!(port_replacement.inserted_at, 0);
    assert_eq!(port_replacement.replaced, vec![replaced_at(0, stored_port)]);
    assert_eq!(port_rules, vec![incoming_port]);
}

/// A folder with another path,
/// a port with another protocol and a port with another number are other things.
#[test]
fn put_answer_keeps_folder_and_port_with_other_values() {
    let stored_folder: Rule = folder_rule(r"C:\Games", Action::Block);
    let other_folder: Rule = folder_rule(r"C:\Games\Other", Action::Allow);
    let mut folder_rules: Vec<Rule> = vec![stored_folder.clone()];
    let folder_replacement: AnswerReplacement = put_answer(&mut folder_rules, other_folder.clone());
    assert_eq!(folder_replacement.inserted_at, 1);
    assert!(folder_replacement.replaced.is_empty());
    assert_eq!(folder_rules, vec![stored_folder, other_folder]);

    let stored_port: Rule = port_rule(25565, PortProtocol::Tcp, Action::Allow);
    let other_protocol: Rule = port_rule(25565, PortProtocol::Udp, Action::Allow);
    let mut protocol_rules: Vec<Rule> = vec![stored_port.clone()];
    let protocol_replacement: AnswerReplacement =
        put_answer(&mut protocol_rules, other_protocol.clone());
    assert_eq!(protocol_replacement.inserted_at, 1);
    assert!(protocol_replacement.replaced.is_empty());
    assert_eq!(protocol_rules, vec![stored_port, other_protocol]);

    let stored_number: Rule = port_rule(25565, PortProtocol::Tcp, Action::Allow);
    let other_number: Rule = port_rule(25566, PortProtocol::Tcp, Action::Allow);
    let mut number_rules: Vec<Rule> = vec![stored_number.clone()];
    let number_replacement: AnswerReplacement = put_answer(&mut number_rules, other_number.clone());
    assert_eq!(number_replacement.inserted_at, 1);
    assert!(number_replacement.replaced.is_empty());
    assert_eq!(number_rules, vec![stored_number, other_number]);
}

/// Every stored copy of the same thing is replaced,
/// the new answer goes at the end and the removed copies come back in their old order.
#[test]
fn put_answer_returns_every_replaced_copy_and_appends_new_answer() {
    let unrelated: Rule = port_rule(53, PortProtocol::Udp, Action::Allow);
    let first_old: Rule = folder_rule(r"C:\Games", Action::Block);
    let second_old: Rule = folder_rule(r"C:\Games", Action::Allow);
    let incoming: Rule = folder_rule(r"C:\Games", Action::Block);
    let mut rules: Vec<Rule> = vec![unrelated.clone(), first_old.clone(), second_old.clone()];
    let replacement: AnswerReplacement = put_answer(&mut rules, incoming.clone());
    assert_eq!(replacement.inserted_at, 1);
    assert_eq!(
        replacement.replaced,
        vec![replaced_at(1, first_old), replaced_at(2, second_old)]
    );
    assert_eq!(rules, vec![unrelated, incoming]);
}

/// An answer with an end keeps the lasting answer for the same thing beside it,
/// for a program,
/// a folder and a port,
/// with a timed end or an end at restart.
#[test]
fn ending_answer_keeps_lasting_answer_beside_it() {
    let targets: Vec<Target> = vec![
        Target::Program {
            path: WindowsPath::new(r"C:\Games\a.exe"),
            signer: None,
            limit: Some(tcp_port_limit(443)),
        },
        Target::Folder {
            path: WindowsPath::new(r"C:\Games"),
        },
        Target::Port {
            port: 25565,
            protocol: PortProtocol::Tcp,
        },
    ];
    let endings: Vec<Expiry> = vec![
        Expiry::At {
            unix_seconds: 100,
        },
        Expiry::UntilRestart {
            boot_id: 4,
        },
    ];
    for target in targets {
        for expiry in &endings {
            let lasting: Rule = Rule::new("T1", Action::Block, target.clone(), Expiry::Forever);
            let ending: Rule = Rule::new("T1", Action::Allow, target.clone(), *expiry);
            let mut rules: Vec<Rule> = vec![lasting.clone()];
            let replacement: AnswerReplacement = put_answer(&mut rules, ending.clone());
            assert_eq!(replacement.inserted_at, 1);
            assert!(replacement.replaced.is_empty());
            assert_eq!(rules, vec![lasting, ending]);
        }
    }
}

/// A lasting answer replaces both earlier answers for the same thing,
/// lasting or ending.
#[test]
fn lasting_answer_replaces_ending_and_lasting_answers() {
    let target: Target = Target::Folder {
        path: WindowsPath::new(r"C:\Games"),
    };
    let old_ending: Rule = Rule::new(
        "T1",
        Action::Allow,
        target.clone(),
        Expiry::At {
            unix_seconds: 100,
        },
    );
    let old_lasting: Rule = Rule::new("T1", Action::Block, target.clone(), Expiry::Forever);
    let incoming: Rule = Rule::new("T1", Action::Block, target, Expiry::Forever);
    let mut rules: Vec<Rule> = vec![old_ending.clone(), old_lasting.clone()];
    let replacement: AnswerReplacement = put_answer(&mut rules, incoming.clone());
    assert_eq!(replacement.inserted_at, 0);
    assert_eq!(
        replacement.replaced,
        vec![replaced_at(0, old_ending), replaced_at(1, old_lasting)]
    );
    assert_eq!(rules, vec![incoming]);
}

/// An ending answer replaces only an earlier ending answer,
/// leaving another lasting answer alone.
#[test]
fn ending_answer_replaces_only_earlier_ending_answer() {
    let target: Target = Target::Folder {
        path: WindowsPath::new(r"C:\Games"),
    };
    let lasting: Rule = Rule::new("T1", Action::Block, target.clone(), Expiry::Forever);
    let old_ending: Rule = Rule::new(
        "T1",
        Action::Allow,
        target.clone(),
        Expiry::At {
            unix_seconds: 100,
        },
    );
    let new_ending: Rule = Rule::new(
        "T1",
        Action::Allow,
        target,
        Expiry::At {
            unix_seconds: 200,
        },
    );
    let mut rules: Vec<Rule> = vec![lasting.clone(), old_ending.clone()];
    let replacement: AnswerReplacement = put_answer(&mut rules, new_ending.clone());
    assert_eq!(replacement.inserted_at, 1);
    assert_eq!(replacement.replaced, vec![replaced_at(1, old_ending)]);
    assert_eq!(rules, vec![lasting, new_ending]);
}

/// Answers of different target kinds never replace each other.
#[test]
fn put_answer_never_replaces_another_target_kind() {
    let folder: Rule = folder_rule(r"C:\Games", Action::Block);
    let program: Rule = program_rule(r"C:\Games\a.exe", None, None, Action::Allow);
    let mut rules: Vec<Rule> = vec![folder.clone()];
    let replacement: AnswerReplacement = put_answer(&mut rules, program.clone());
    assert_eq!(replacement.inserted_at, 1);
    assert!(replacement.replaced.is_empty());
    assert_eq!(rules, vec![folder, program]);

    let stored_program: Rule = program_rule(r"C:\Games\a.exe", None, None, Action::Allow);
    let incoming_folder: Rule = folder_rule(r"C:\Games", Action::Block);
    let mut reverse_rules: Vec<Rule> = vec![stored_program.clone()];
    let reverse_replacement: AnswerReplacement =
        put_answer(&mut reverse_rules, incoming_folder.clone());
    assert_eq!(reverse_replacement.inserted_at, 1);
    assert!(reverse_replacement.replaced.is_empty());
    assert_eq!(reverse_rules, vec![stored_program, incoming_folder]);
}

/// Undo removes the inserted answer and puts every replaced rule back at its old index,
/// restoring the earlier list exactly after a lasting answer and after an ending answer.
#[test]
fn answer_replacement_restores_earlier_state_exactly() {
    let folder: Target = Target::Folder {
        path: WindowsPath::new(r"C:\Games"),
    };
    let unrelated: Rule = port_rule(53, PortProtocol::Udp, Action::Allow);
    let old_ending: Rule = Rule::new(
        "T1",
        Action::Allow,
        folder.clone(),
        Expiry::At {
            unix_seconds: 100,
        },
    );
    let old_lasting: Rule = Rule::new("T1", Action::Block, folder.clone(), Expiry::Forever);
    let original_lasting_to_ending: Vec<Rule> =
        vec![old_ending.clone(), unrelated.clone(), old_lasting.clone()];
    let mut lasting_rules: Vec<Rule> = original_lasting_to_ending.clone();
    let incoming_lasting: Rule = Rule::new("T1", Action::Block, folder.clone(), Expiry::Forever);
    let lasting_replacement: AnswerReplacement =
        put_answer(&mut lasting_rules, incoming_lasting.clone());
    let removed_lasting_answer: Rule = undo_put(&mut lasting_rules, &lasting_replacement);
    assert_eq!(removed_lasting_answer, incoming_lasting);
    assert_eq!(lasting_rules, original_lasting_to_ending);

    let original_ending_to_ending: Vec<Rule> = vec![old_ending.clone(), unrelated, old_lasting];
    let mut ending_rules: Vec<Rule> = original_ending_to_ending.clone();
    let incoming_ending: Rule = Rule::new(
        "T1",
        Action::Block,
        folder,
        Expiry::At {
            unix_seconds: 200,
        },
    );
    let ending_replacement: AnswerReplacement =
        put_answer(&mut ending_rules, incoming_ending.clone());
    let removed_ending_answer: Rule = undo_put(&mut ending_rules, &ending_replacement);
    assert_eq!(removed_ending_answer, incoming_ending);
    assert_eq!(ending_rules, original_ending_to_ending);
}

/// Changing an answer's action keeps the caller-given id on the stored answer.
#[test]
fn changed_answer_keeps_the_caller_given_id() {
    let old: Rule = Rule::new(
        "KEEP",
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(r"C:\Games"),
        },
        Expiry::Forever,
    );
    let changed: Rule = Rule::new(
        "KEEP",
        Action::Allow,
        Target::Folder {
            path: WindowsPath::new(r"C:\Games"),
        },
        Expiry::Forever,
    );
    let mut rules: Vec<Rule> = vec![old];
    let _replacement = put_answer(&mut rules, changed);
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].id, "KEEP");
    assert_eq!(rules[0].action, Action::Allow);
}
