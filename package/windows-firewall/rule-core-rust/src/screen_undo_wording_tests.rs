//! Controls that every undo confirmation reads as a full sentence.

/// Shared screen values and the plain renderer.
use super::fixture_support::*;
/// Everything visible through the screen module.
use super::*;

/// Builds one rule description with the fields the wording reads.
fn rule_choice(
    action: Action,
    direction: Direction,
    networks: Networks,
    port: u16,
    program: Option<&str>,
) -> RuleChoice {
    return RuleChoice {
        action,
        direction,
        networks,
        address: None,
        local_port: (direction == Direction::Incoming).then_some(port),
        remote_port: (direction == Direction::Outgoing).then_some(port),
        program_path: program.map(path),
        came_with_windows: false,
    };
}

/// Joins the rendered screen into one whitespace-normalized comparison line.
fn normalized(undo: &UndoConfirmation) -> String {
    let rendered: String = rendered_block(&undo_confirmation_screen(undo, NOW));
    return rendered.split_whitespace().collect::<Vec<&str>>().join(" ");
}

/// Every change kind names the subject and what undo will do in complete sentences,
/// with an older record printing a sentence true in every case.
#[test]
fn every_undo_change_renders_full_sentences() {
    let home: Networks = Networks {
        domain: false,
        private: true,
        public: false,
    };
    let public: Networks = Networks {
        domain: false,
        private: false,
        public: true,
    };
    let ace: &str = r"C:\Apps\ace.exe";
    let fallback: &str = "Your decision is taken back; then an earlier decision of yours applies, or nobody has decided and Windows decides as usual.";
    let cases: Vec<(UndoneChange, Vec<String>)> = vec![
        (
            UndoneChange::ProgramBlocked {
                path: path(ace),
            },
            vec![
                format!("  9 seconds ago you blocked ace.exe. {fallback}"),
                "  C:\\Apps\\ace.exe".to_string(),
            ],
        ),
        (
            UndoneChange::FolderAllowed {
                path: path(r"C:\Apps"),
            },
            vec![format!(
                "  9 seconds ago you allowed the folder C:\\Apps. {fallback}"
            )],
        ),
        (
            UndoneChange::FolderBlocked {
                path: path(r"C:\Apps"),
            },
            vec![format!(
                "  9 seconds ago you blocked the folder C:\\Apps. {fallback}"
            )],
        ),
        (
            UndoneChange::PortOpened {
                port: 25565,
                restored_rule_name: Some("Java block".to_string()),
            },
            vec![
                "  9 seconds ago you let in visitors on port 25565. They will be turned away again."
                    .to_string(),
                "  The rule \"Java block\" comes back.".to_string(),
            ],
        ),
        (
            UndoneChange::RuleDeleted {
                name: Some("Cast to Device".to_string()),
                rule: rule_choice(Action::Allow, Direction::Outgoing, public, 2177, Some(ace)),
            },
            vec![
                "  9 seconds ago you deleted the rule \"Cast to Device\", which lets ace.exe use the internet on port 2177. It comes back."
                    .to_string(),
            ],
        ),
        (
            UndoneChange::RuleDeleted {
                name: None,
                rule: rule_choice(Action::Allow, Direction::Incoming, public, 445, None),
            },
            vec![
                "  9 seconds ago you deleted a rule that lets in any public network on port 445. It comes back."
                    .to_string(),
            ],
        ),
        (
            UndoneChange::RuleChanged {
                name: Some("File sharing".to_string()),
                rule: rule_choice(Action::Block, Direction::Outgoing, home, 443, Some(ace)),
            },
            vec![
                "  9 seconds ago you changed the rule \"File sharing\", which keeps ace.exe off the internet on port 443. It goes back to what it did before."
                    .to_string(),
            ],
        ),
        (
            UndoneChange::RuleChanged {
                name: None,
                rule: rule_choice(Action::Allow, Direction::Incoming, home, 445, None),
            },
            vec![
                "  9 seconds ago you changed a rule that lets in your home network on port 445. It goes back to what it did before."
                    .to_string(),
            ],
        ),
    ];
    for (change, expected_lines) in cases {
        let undo: UndoConfirmation = UndoConfirmation {
            changed_at_unix_seconds: NOW - 9,
            change,
            after: UndoAfter::NotRecorded,
        };
        let rendered: String = rendered_block(&undo_confirmation_screen(&undo, NOW));
        let actual_words: String = rendered.split_whitespace().collect::<Vec<&str>>().join(" ");
        let joined_expected: String = expected_lines
            .join(" ")
            .split_whitespace()
            .collect::<Vec<&str>>()
            .join(" ");
        let expected_words: String =
            format!("{joined_expected} Type y to do it, or press Enter to leave it:");
        assert_eq!(actual_words, expected_words, "output: {rendered}");
    }
}

/// A program or folder undo says whether an earlier decision returns,
/// what it was,
/// how long it holds again,
/// or what Windows does when nobody has decided on this PC.
#[test]
fn undo_names_restored_decision_or_windows_default() {
    let ace: &str = r"C:\Apps\ace.exe";
    let cases: Vec<(UndoneChange, UndoAfter, &str)> = vec![
        (
            UndoneChange::ProgramBlocked {
                path: path(ace),
            },
            UndoAfter::EarlierDecision {
                action: Action::Block,
                expiry: Some(Expiry::Forever),
            },
            "  9 seconds ago you blocked ace.exe. Your earlier decision comes back: it will be blocked again until you change it.\n  C:\\Apps\\ace.exe",
        ),
        (
            UndoneChange::ProgramAllowed {
                path: path(ace),
            },
            UndoAfter::EarlierDecision {
                action: Action::Allow,
                expiry: Some(Expiry::At {
                    unix_seconds: NOW + 720,
                }),
            },
            "  9 seconds ago you allowed ace.exe. Your earlier decision comes back: it will be allowed again for 12 more minutes.\n  C:\\Apps\\ace.exe",
        ),
        (
            UndoneChange::ProgramBlocked {
                path: path(ace),
            },
            UndoAfter::EarlierDecision {
                action: Action::Allow,
                expiry: Some(Expiry::UntilRestart {
                    boot_id: 4,
                }),
            },
            "  9 seconds ago you blocked ace.exe. Your earlier decision comes back: it will be allowed again until the PC restarts.\n  C:\\Apps\\ace.exe",
        ),
        (
            UndoneChange::ProgramBlocked {
                path: path(ace),
            },
            UndoAfter::NobodyDecided {
                windows_allows: false,
            },
            "  9 seconds ago you blocked ace.exe. After this, nobody has decided about it, and Windows blocks programs from going out by default on this PC.\n  C:\\Apps\\ace.exe",
        ),
        (
            UndoneChange::ProgramBlocked {
                path: path(ace),
            },
            UndoAfter::NobodyDecided {
                windows_allows: true,
            },
            "  9 seconds ago you blocked ace.exe. After this, nobody has decided about it, and Windows lets programs go out by default on this PC.\n  C:\\Apps\\ace.exe",
        ),
        (
            UndoneChange::FolderAllowed {
                path: path(r"C:\Apps"),
            },
            UndoAfter::EarlierDecision {
                action: Action::Block,
                expiry: Some(Expiry::Forever),
            },
            "  9 seconds ago you allowed the folder C:\\Apps. Your earlier decision comes back: its programs will be blocked again until you change it.",
        ),
        (
            UndoneChange::FolderBlocked {
                path: path(r"C:\Apps"),
            },
            UndoAfter::NobodyDecided {
                windows_allows: false,
            },
            "  9 seconds ago you blocked the folder C:\\Apps. After this, nobody has decided about it, and Windows blocks programs from going out by default on this PC.",
        ),
    ];
    for (change, after, expected) in cases {
        let undo: UndoConfirmation = UndoConfirmation {
            changed_at_unix_seconds: NOW - 9,
            change,
            after,
        };
        let expected_words: String = expected.split_whitespace().collect::<Vec<&str>>().join(" ");
        let full_expected: String =
            format!("{expected_words} Type y to do it, or press Enter to leave it:");
        assert_eq!(normalized(&undo), full_expected);
    }
}

/// Undoing a changed or deleted own answer says how long that restored decision holds again.
#[test]
fn undo_of_own_rule_names_restored_duration() {
    let home: Networks = Networks {
        domain: false,
        private: true,
        public: false,
    };
    let ace: &str = r"C:\Apps\ace.exe";
    let changed: UndoneChange = UndoneChange::RuleChanged {
        name: None,
        rule: rule_choice(Action::Allow, Direction::Outgoing, home, 443, Some(ace)),
    };
    let changed_undo: UndoConfirmation = UndoConfirmation {
        changed_at_unix_seconds: NOW - 9,
        change: changed,
        after: UndoAfter::EarlierDecision {
            action: Action::Allow,
            expiry: Some(Expiry::At {
                unix_seconds: NOW + 720,
            }),
        },
    };
    assert_eq!(
        normalized(&changed_undo),
        "9 seconds ago you changed a rule that lets ace.exe use the internet on port 443. It goes back to what it did before for 12 more minutes. Type y to do it, or press Enter to leave it:",
    );
    let deleted: UndoneChange = UndoneChange::RuleDeleted {
        name: None,
        rule: rule_choice(Action::Allow, Direction::Outgoing, home, 443, Some(ace)),
    };
    let deleted_undo: UndoConfirmation = UndoConfirmation {
        changed_at_unix_seconds: NOW - 9,
        change: deleted,
        after: UndoAfter::EarlierDecision {
            action: Action::Allow,
            expiry: Some(Expiry::Forever),
        },
    };
    assert_eq!(
        normalized(&deleted_undo),
        "9 seconds ago you deleted a rule that lets ace.exe use the internet on port 443. It comes back and stays until you change it. Type y to do it, or press Enter to leave it:",
    );
}

/// The new undo sentences appear in the fixture file as whole wrapped screens.
#[test]
fn undo_sentences_match_further_sections() {
    let cases: Vec<(UndoConfirmation, &str)> = vec![
        (
            UndoConfirmation {
                changed_at_unix_seconds: NOW - 9,
                change: UndoneChange::ProgramBlocked {
                    path: path(r"C:\Apps\app5.exe"),
                },
                after: UndoAfter::NobodyDecided {
                    windows_allows: false,
                },
            },
            "Undo a blocked program where nobody decided and Windows blocks",
        ),
        (
            UndoConfirmation {
                changed_at_unix_seconds: NOW - 9,
                change: UndoneChange::ProgramBlocked {
                    path: path(r"C:\Apps\app5.exe"),
                },
                after: UndoAfter::NobodyDecided {
                    windows_allows: true,
                },
            },
            "Undo a blocked program where nobody decided and Windows allows",
        ),
        (
            UndoConfirmation {
                changed_at_unix_seconds: NOW - 9,
                change: UndoneChange::ProgramBlocked {
                    path: path(r"C:\Apps\ace.exe"),
                },
                after: UndoAfter::EarlierDecision {
                    action: Action::Allow,
                    expiry: Some(Expiry::At {
                        unix_seconds: NOW + 720,
                    }),
                },
            },
            "Undo a blocked program with an earlier decision for 12 more minutes",
        ),
        (
            UndoConfirmation {
                changed_at_unix_seconds: NOW - 9,
                change: UndoneChange::ProgramBlocked {
                    path: path(r"C:\Apps\ace.exe"),
                },
                after: UndoAfter::NotRecorded,
            },
            "Undo an older record without the outcome part",
        ),
        (
            UndoConfirmation {
                changed_at_unix_seconds: NOW - 9,
                change: UndoneChange::RuleChanged {
                    name: None,
                    rule: rule_choice(
                        Action::Allow,
                        Direction::Outgoing,
                        Networks {
                            domain: false,
                            private: true,
                            public: false,
                        },
                        443,
                        Some(r"C:\Apps\ace.exe"),
                    ),
                },
                after: UndoAfter::EarlierDecision {
                    action: Action::Allow,
                    expiry: Some(Expiry::At {
                        unix_seconds: NOW + 720,
                    }),
                },
            },
            "Undo a changed answer with its restored duration",
        ),
    ];
    for (undo, section_name) in cases {
        assert_wrapped_screen_matches_section(&undo_confirmation_screen(&undo, NOW), section_name);
    }
}
