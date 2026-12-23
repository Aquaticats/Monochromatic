//! Controls for forgetting one of the person's own answers.

/// Builders and fixture parsers shared by the screen test files.
use super::fixture_support::*;
/// Everything visible through the screen module.
use super::*;

/// The five added deletion screens match their further fixture sections as whole text.
#[test]
fn added_own_answer_deletion_screens_match_the_file() {
    let cargo_path: &str =
        r"C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe";
    let acrobat_path: &str = r"C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe";
    let stopped_program: OwnAnswerDeletion = OwnAnswerDeletion::Program {
        path: path(cargo_path),
        programs_without_answer_may_use_internet: false,
        wider_folder_action: None,
    };
    assert_wrapped_screen_matches_section(
        &delete_own_answer_confirmation_screen(&stopped_program),
        "Delete your own answer for a program (programs without an answer are stopped on this PC)",
    );
    let default_allow_program: OwnAnswerDeletion = OwnAnswerDeletion::Program {
        path: path(cargo_path),
        programs_without_answer_may_use_internet: true,
        wider_folder_action: None,
    };
    assert_wrapped_screen_matches_section(
        &delete_own_answer_confirmation_screen(&default_allow_program),
        "The same, where programs without an answer may use the internet",
    );
    let folder: OwnAnswerDeletion = OwnAnswerDeletion::Folder {
        path: path(r"C:\Program Files\Adobe"),
        program_count: 267,
        programs_without_answer_may_use_internet: false,
    };
    assert_wrapped_screen_matches_section(
        &delete_own_answer_confirmation_screen(&folder),
        "Delete your own answer for a folder",
    );
    let port: OwnAnswerDeletion = OwnAnswerDeletion::Port {
        port: 25565,
    };
    assert_wrapped_screen_matches_section(
        &delete_own_answer_confirmation_screen(&port),
        "Delete your own answer for a port",
    );
    let wider: OwnAnswerDeletion = OwnAnswerDeletion::Program {
        path: path(acrobat_path),
        programs_without_answer_may_use_internet: false,
        wider_folder_action: Some(Action::Block),
    };
    assert_wrapped_screen_matches_section(
        &delete_own_answer_confirmation_screen(&wider),
        "Delete an answer when a wider one takes over",
    );
    let one_stopped: OwnAnswerDeletion = OwnAnswerDeletion::Folder {
        path: path(r"C:\Apps"),
        program_count: 1,
        programs_without_answer_may_use_internet: false,
    };
    assert_wrapped_screen_matches_section(
        &delete_own_answer_confirmation_screen(&one_stopped),
        "Delete your own answer for a folder with one program (programs without an answer are stopped on this PC)",
    );
    let one_allowed: OwnAnswerDeletion = OwnAnswerDeletion::Folder {
        path: path(r"C:\Apps"),
        program_count: 1,
        programs_without_answer_may_use_internet: true,
    };
    assert_wrapped_screen_matches_section(
        &delete_own_answer_confirmation_screen(&one_allowed),
        "Delete your own answer for a folder with one program (programs without an answer may use the internet)",
    );
}

/// A folder on a PC where programs without an answer may use the internet says so.
#[test]
fn folder_deletion_uses_the_second_wording_where_unanswered_programs_may_use_the_internet() {
    let folder: OwnAnswerDeletion = OwnAnswerDeletion::Folder {
        path: path(r"C:\Program Files\Adobe"),
        program_count: 267,
        programs_without_answer_may_use_internet: true,
    };
    let expected: String = [
        "  This forgets your answer for C:\\Program Files\\Adobe and the 267 programs in it.",
        "  Unanswered programs in it can use the internet, like any program you did not decide on.",
        "",
        "  Type y to do it, or press Enter to leave it: ",
    ]
    .join("\n");
    assert_eq!(
        rendered_block(&delete_own_answer_confirmation_screen(&folder)),
        expected
    );
}

/// A wider folder allow is also named as the answer that decides again.
#[test]
fn wider_folder_allow_says_allowed_again() {
    let wider: OwnAnswerDeletion = OwnAnswerDeletion::Program {
        path: path(r"C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe"),
        programs_without_answer_may_use_internet: false,
        wider_folder_action: Some(Action::Allow),
    };
    let expected: String = [
        "  This forgets your answer for Acrobat.exe. Your answer for its folder decides again:",
        "  allowed.",
        "  C:\\Program Files\\Adobe\\Acrobat DC\\Acrobat\\Acrobat.exe",
        "",
        "  Type y to do it, or press Enter to leave it: ",
    ]
    .join("\n");
    assert_eq!(
        rendered_block(&delete_own_answer_confirmation_screen(&wider)),
        expected
    );
}
