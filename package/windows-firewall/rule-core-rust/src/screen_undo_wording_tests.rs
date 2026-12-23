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

/// Every change kind names the subject and what undo will do in complete sentences.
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
    let cases: Vec<(UndoneChange, Vec<&str>)> = vec![
        (
            UndoneChange::ProgramBlocked {
                path: path(ace),
            },
            vec![
                "  9 seconds ago you blocked ace.exe. It will be allowed again.",
                "  C:\\Apps\\ace.exe",
            ],
        ),
        (
            UndoneChange::FolderAllowed {
                path: path(r"C:\Apps"),
            },
            vec!["  9 seconds ago you allowed the folder C:\\Apps. It will be blocked again."],
        ),
        (
            UndoneChange::FolderBlocked {
                path: path(r"C:\Apps"),
            },
            vec!["  9 seconds ago you blocked the folder C:\\Apps. It will be allowed again."],
        ),
        (
            UndoneChange::PortOpened {
                port: 25565,
                restored_rule_name: Some("Java block".to_string()),
            },
            vec![
                "  9 seconds ago you let in visitors on port 25565. They will be turned away again.",
                "  The rule \"Java block\" comes back.",
            ],
        ),
        (
            UndoneChange::RuleDeleted {
                name: Some("Cast to Device".to_string()),
                rule: rule_choice(Action::Allow, Direction::Outgoing, public, 2177, Some(ace)),
            },
            vec![
                "  9 seconds ago you deleted the rule \"Cast to Device\", which lets ace.exe use the internet on port 2177. It comes back.",
            ],
        ),
        (
            UndoneChange::RuleDeleted {
                name: None,
                rule: rule_choice(Action::Allow, Direction::Incoming, public, 445, None),
            },
            vec![
                "  9 seconds ago you deleted a rule that lets in any public network on port 445. It comes back.",
            ],
        ),
        (
            UndoneChange::RuleChanged {
                name: Some("File sharing".to_string()),
                rule: rule_choice(Action::Block, Direction::Outgoing, home, 443, Some(ace)),
            },
            vec![
                "  9 seconds ago you changed the rule \"File sharing\", which keeps ace.exe off the internet on port 443. It goes back to what it did before.",
            ],
        ),
        (
            UndoneChange::RuleChanged {
                name: None,
                rule: rule_choice(Action::Allow, Direction::Incoming, home, 445, None),
            },
            vec![
                "  9 seconds ago you changed a rule that lets in your home network on port 445. It goes back to what it did before.",
            ],
        ),
    ];
    for (change, expected_lines) in cases {
        let undo: UndoConfirmation = UndoConfirmation {
            changed_at_unix_seconds: NOW - 9,
            change,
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
