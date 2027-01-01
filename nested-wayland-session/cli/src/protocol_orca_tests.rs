//! Unit tests for the `orca` control command parser.

/// Imports the protocol types under test.
use crate::protocol::{
    Command,
    OrcaCommand,
    parse_command,
};

/// The documented commands parse into their typed Orca calls.
#[test]
fn the_orca_commands_parse() {
    assert_eq!(
        parse_command("orca speak hello world"),
        Ok(Command::Orca(OrcaCommand::Speak {
            message: "hello world".to_string(),
        }))
    );
    assert_eq!(
        parse_command("orca present  spaced message"),
        Ok(Command::Orca(OrcaCommand::Present {
            message: " spaced message".to_string(),
        }))
    );
    assert_eq!(
        parse_command("orca version"),
        Ok(Command::Orca(OrcaCommand::Version))
    );
    assert_eq!(
        parse_command("orca atspi-version\r\n"),
        Ok(Command::Orca(OrcaCommand::AtspiVersion))
    );
    assert_eq!(
        parse_command("orca quit"),
        Ok(Command::Orca(OrcaCommand::Quit))
    );
    assert_eq!(
        parse_command("orca command SpeechPresenter ToggleVerbosity"),
        Ok(Command::Orca(OrcaCommand::Module {
            module: "SpeechPresenter".to_string(),
            command: "ToggleVerbosity".to_string(),
            notify_user: true,
        }))
    );
    assert_eq!(
        parse_command("orca command CommandManager ToggleKeyboardLayout notify-user=false"),
        Ok(Command::Orca(OrcaCommand::Module {
            module: "CommandManager".to_string(),
            command: "ToggleKeyboardLayout".to_string(),
            notify_user: false,
        }))
    );
}

/// Missing messages,
/// missing module parts,
/// invalid components,
/// and stray tokens fail whole.
#[test]
fn malformed_orca_commands_are_rejected() {
    for (line, expected) in [
        ("orca", "requires a command"),
        ("orca speak", "requires a message"),
        ("orca present ", "requires a message"),
        ("orca version extra", "takes no arguments"),
        ("orca atspi-version extra", "takes no arguments"),
        ("orca quit extra", "takes no arguments"),
        ("orca command", "requires MODULE COMMAND"),
        ("orca command SpeechPresenter", "requires MODULE COMMAND"),
        ("orca command Bad.Module Command", "letters and digits"),
        ("orca command Module Bad-Command", "letters and digits"),
        (
            "orca command Module Command notify-user=maybe",
            "notify-user=true or notify-user=false",
        ),
        (
            "orca command Module Command notify-user=true extra",
            "at most a notify-user option",
        ),
        ("orca frobnicate", "does not take frobnicate"),
    ] {
        let error = parse_command(line).expect_err(line);
        assert!(error.contains(expected), "{line}: {error}");
    }
}
