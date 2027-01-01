//! What:
//! What a person sees in a real bash while before-enter asks about a line,
//! and afterwards.
//! Why:
//! bash takes the line off the screen before it calls a hook,
//! so until 2027-01-01 a blank row stood above the question
//! ([issue 7212](https://github.com/Aquaticats/Monochromatic/issues/7212)),
//! and only the rows of a screen show that.

#![cfg(unix)]

use monochromatic_empty_home as _;

mod common;

/// What:
/// A list of pairs that is kept in order.
/// Why:
/// The shell gets exactly these variables.
use std::collections::BTreeMap;

/// What:
/// Text of the system that can hold bytes that are no text.
/// Why:
/// Variables are made of it.
use std::ffi::OsString;

/// What:
/// The functions for files.
/// Why:
/// Each test has a start file of its own.
use std::fs;

/// What:
/// A span of time.
/// Why:
/// A test that waits for a screen ends at some point.
use std::time::Duration;

/// What:
/// Starts a shell on an emulated terminal and reads its rows.
/// Why:
/// The raw output does not say what is left on the screen.
use monochromatic_reading_a_shells_screen::{
    ScreenSession,
    ScreenSnapshot,
    ShellToStart,
    start_shell,
};

/// What:
/// Where bash is installed.
/// Why:
/// A computer without it passes these tests over.
use crate::common::hooks::{
    shell_path,
    skip_message,
};
use before_enter::reading_shell_text::shell_names::Shell;

/// A test on a loaded computer waits this long before it gives up.
const WAIT_LIMIT: Duration = Duration::from_secs(30);

/// The last row of a question.
const KEYS: &str = "Esc/Ctrl+C drop";

/// Holds `touch` and offers another name.
const RULES: &str = r#"{"rules":[{"name":"held","when":"^touch","rewrite":{"replace":"typed","with":"changed"},"warn":"asks first","hold":true}]}"#;

/// A bash with the hook and a prompt of the test.
struct Shown {
    /// The home,
    /// which goes when the test ends.
    home: tempfile::TempDir,
    /// The shell and its screen.
    session: ScreenSession,
}

/// What:
/// Starts bash and waits for its prompt.
/// Why:
/// Every test begins at a prompt that is ready.
fn start(
    prompt: &str,
    columns: u16,
    rows: u16,
    case: &str,
) -> Option<Shown> {
    let Some(program) = shell_path(Shell::Bash) else {
        println!("{}", skip_message(Shell::Bash, case));
        return None;
    };
    let (home, _rules) = common::home_with_rules(&[("r.jsonc", RULES)]);
    fs::write(
        home.path().join(".bashrc"),
        format!("PS1='{prompt}'\nPS2='more> '\neval \"$(before-enter init bash)\"\n"),
    )
    .expect("write the start file");
    let binary = std::path::Path::new(env!("CARGO_BIN_EXE_before-enter"));
    let environment: BTreeMap<OsString, OsString> = [
        ("HOME", home.path().display().to_string()),
        (
            "XDG_CONFIG_HOME",
            home.path().join("config").display().to_string(),
        ),
        (
            "XDG_STATE_HOME",
            home.path().join("state").display().to_string(),
        ),
        (
            "PATH",
            format!(
                "{}:/usr/bin:/bin",
                binary.parent().expect("its folder").display()
            ),
        ),
        ("TERM", String::from("xterm-256color")),
        ("LANG", String::from("C.UTF-8")),
    ]
    .into_iter()
    .map(|(name, value)| return (OsString::from(name), OsString::from(value)))
    .collect();
    let mut session: ScreenSession = start_shell(ShellToStart {
        program,
        arguments: vec![String::from("-i")],
        environment,
        working_folder: home.path().to_path_buf(),
        columns,
        rows,
    });
    session.wait_for_screen("the first prompt", WAIT_LIMIT, |screen| {
        return screen.rows[screen.cursor_row].starts_with("ps>");
    });
    return Some(Shown {
        home,
        session,
    });
}

/// The rows from the top down to the last one that is not empty.
fn rows_in_use(screen: &ScreenSnapshot) -> Vec<String> {
    let mut rows: Vec<String> = screen
        .rows
        .iter()
        .map(|row| return row.trim_end().to_string())
        .collect();
    while rows.last().is_some_and(String::is_empty) {
        rows.pop();
    }
    return rows;
}

/// Waits for the question and gives its screen.
fn question(session: &mut ScreenSession) -> ScreenSnapshot {
    return session.wait_for_screen("the question", WAIT_LIMIT, |screen| {
        return screen.text().contains(KEYS);
    });
}

/// Waits until the question is gone and a prompt is ready again.
fn prompt_again(session: &mut ScreenSession) -> ScreenSnapshot {
    return session.wait_for_screen("the next prompt", WAIT_LIMIT, |screen| {
        return !screen.text().contains(KEYS) && screen.rows[screen.cursor_row].trim_end() == "ps>";
    });
}

/// The question is about this line,
/// and once it is answered the screen looks as if only the chosen line had been typed.
#[test]
fn the_typed_line_stands_above_the_question() {
    // The colors take no room, and `$?` is how the last command ended.
    let Some(mut shown) = start(
        "top row\\n\\[\\e[32m\\]ps> $? \\[\\e[0m\\]",
        80,
        20,
        "the_typed_line_stands_above_the_question",
    ) else {
        return;
    };
    shown.session.send("(exit 3)\r");
    shown
        .session
        .wait_for_screen("the code of the last command", WAIT_LIMIT, |screen| {
            return screen.rows[screen.cursor_row].starts_with("ps> 3");
        });
    shown.session.send("touch typed\r");
    let asked: Vec<String> = rows_in_use(&question(&mut shown.session));
    assert_eq!(
        asked[..6],
        [
            "top row",
            "ps> 0 (exit 3)",
            "top row",
            "ps> 3 touch typed",
            "  before-enter: rule \"held\": asks first",
            "> 1  touch changed   held",
        ],
        "{asked:#?}"
    );
    shown.session.send("\r");
    let after: ScreenSnapshot =
        shown
            .session
            .wait_for_screen("the next prompt", WAIT_LIMIT, |screen| {
                return !screen.text().contains(KEYS)
                    && screen.rows[screen.cursor_row].starts_with("ps> 0");
            });
    assert_eq!(
        rows_in_use(&after),
        [
            "top row",
            "ps> 0 (exit 3)",
            "top row",
            "ps> 3 touch changed",
            "top row",
            "ps> 0"
        ]
    );
    assert!(shown.home.path().join("changed").exists());
    let _ = shown.session.finish();
}

/// A dropped line leaves an empty prompt in its place,
/// and an edited one stands there with the changed text.
#[test]
fn the_line_goes_with_the_question_when_it_is_dropped_or_edited() {
    let case: &str = "the_line_goes_with_the_question_when_it_is_dropped_or_edited";
    let Some(mut shown) = start("ps> ", 80, 20, case) else {
        return;
    };
    shown.session.send("touch typed\r");
    question(&mut shown.session);
    shown.session.send("\u{1b}");
    assert_eq!(rows_in_use(&prompt_again(&mut shown.session)), ["ps>"]);
    shown.session.send("touch typed\r");
    question(&mut shown.session);
    shown.session.send("\t");
    let edited: ScreenSnapshot =
        shown
            .session
            .wait_for_screen("the line to edit", WAIT_LIMIT, |screen| {
                return !screen.text().contains(KEYS) && screen.text().contains("touch changed");
            });
    assert_eq!(rows_in_use(&edited), ["ps> touch changed"]);
    let _ = shown.session.finish();
}

/// A long line takes several rows,
/// and at the bottom of the screen all of them move up first.
#[test]
fn a_long_line_at_the_bottom_of_the_screen_is_drawn_and_taken_away_whole() {
    let case: &str = "a_long_line_at_the_bottom_of_the_screen_is_drawn_and_taken_away_whole";
    let Some(mut shown) = start("ps> ", 40, 16, case) else {
        return;
    };
    shown.session.send("for i in {1..30}; do echo fill; done\r");
    prompt_again(&mut shown.session);
    // With the prompt this is exactly two rows and a bit, so a wrong count would show.
    let name: String = "a".repeat(70);
    shown.session.send(&format!("touch typed {name}\r"));
    let asked: ScreenSnapshot = question(&mut shown.session);
    let above: String = asked.text_with_wrapped_rows_joined();
    assert!(
        above.contains(&format!("ps> touch typed {name}")),
        "{}",
        asked.text()
    );
    shown.session.send("\u{1b}");
    let after: Vec<String> = rows_in_use(&prompt_again(&mut shown.session));
    assert_eq!(
        after
            .iter()
            .filter(|row| return row.contains("touch"))
            .count(),
        0,
        "{after:#?}"
    );
    assert!(
        after[..after.len() - 1]
            .iter()
            .all(|row| return row == "fill"),
        "{after:#?}"
    );
    let _ = shown.session.finish();
}

/// The lines before are still on the screen then,
/// and the new one stands behind the other prompt.
#[test]
fn an_unfinished_command_is_drawn_behind_its_own_prompt() {
    let case: &str = "an_unfinished_command_is_drawn_behind_its_own_prompt";
    let Some(mut shown) = start("ps> ", 80, 20, case) else {
        return;
    };
    shown.session.send("for i in 1; do\r");
    shown
        .session
        .wait_for_screen("the other prompt", WAIT_LIMIT, |screen| {
            return screen.rows[screen.cursor_row].starts_with("more>");
        });
    shown.session.send("touch typed\r");
    let asked: Vec<String> = rows_in_use(&question(&mut shown.session));
    assert_eq!(
        asked[..2],
        ["ps> for i in 1; do", "more> touch typed"],
        "{asked:#?}"
    );
    shown.session.send("\u{3}");
    let _ = shown.session.finish();
}
