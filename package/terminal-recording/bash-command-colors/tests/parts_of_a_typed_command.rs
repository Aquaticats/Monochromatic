//! What:
//! Checks which parts of typed bash commands are named,
//! and that no text a person can type stops the program.

use monochromatic_empty_home as _;

use bash_command_colors::{
    PartKind,
    parts_of_command,
};

/// What:
/// Returns each part of a command as its kind and its text.
/// Why:
/// A test that shows the text needs no counted places.
fn named_parts(command: &str) -> Vec<(PartKind, String)> {
    let characters: Vec<char> = command.chars().collect();
    return parts_of_command(command)
        .iter()
        .map(|part| {
            return (
                part.kind,
                characters[part.start..part.end].iter().collect(),
            );
        })
        .collect();
}

/// The command,
/// its options and its quoted text are named,
/// and plain arguments are not.
#[test]
fn a_commit_has_a_command_options_and_a_string() {
    assert_eq!(
        named_parts("git commit --quiet --message \"Tidy notes\" -- notes.txt"),
        vec![
            (PartKind::Command, String::from("git")),
            (PartKind::Option, String::from("--quiet")),
            (PartKind::Option, String::from("--message")),
            (PartKind::String, String::from("\"Tidy notes\"")),
            (PartKind::Option, String::from("--")),
        ]
    );
}

/// Every command of a line is named,
/// with what joins them.
#[test]
fn each_command_of_a_line_is_named() {
    assert_eq!(
        named_parts("cd project && sort notes.txt | head -n 2"),
        vec![
            (PartKind::Command, String::from("cd")),
            (PartKind::Operator, String::from("&&")),
            (PartKind::Command, String::from("sort")),
            (PartKind::Operator, String::from("|")),
            (PartKind::Command, String::from("head")),
            (PartKind::Option, String::from("-n")),
        ]
    );
}

/// A variable in front of a command is named,
/// and the command behind it still is one.
#[test]
fn a_variable_in_front_of_a_command_is_named() {
    assert_eq!(
        named_parts("EDITOR=nano edit"),
        vec![
            (PartKind::Variable, String::from("EDITOR")),
            (PartKind::Command, String::from("edit")),
        ]
    );
}

/// Places count characters,
/// so letters of several bytes in front of a part do not move it.
#[test]
fn letters_of_several_bytes_do_not_move_a_part() {
    assert_eq!(
        named_parts("echo \"☕ é\" --plain"),
        vec![
            (PartKind::Command, String::from("echo")),
            (PartKind::String, String::from("\"☕ é\"")),
            (PartKind::Option, String::from("--plain")),
        ]
    );
}

/// A command over several lines keeps its parts on the later lines.
#[test]
fn a_command_over_several_lines_keeps_its_parts() {
    assert_eq!(
        named_parts("tool --first one \\\n  --second two"),
        vec![
            (PartKind::Command, String::from("tool")),
            (PartKind::Option, String::from("--first")),
            (PartKind::Option, String::from("--second")),
        ]
    );
}

/// Unfinished and broken text gives parts inside the text,
/// in order and without overlap.
#[test]
fn unfinished_and_broken_text_gives_parts_within_the_text() {
    for command in [
        "",
        " ",
        "\n",
        "echo \"open",
        "echo 'open",
        "( cd project",
        "if true; then",
        "cat << END",
        "$(",
        "${",
        "\\",
        "echo \u{1b}[31m",
        "| | &&",
        "echo \u{0}",
    ] {
        let length: usize = command.chars().count();
        let mut reached: usize = 0;
        for part in parts_of_command(command) {
            assert!(
                reached <= part.start && part.start < part.end && part.end <= length,
                "{part:?} must follow the part before it and stay inside {command:?}"
            );
            reached = part.end;
        }
    }
}
