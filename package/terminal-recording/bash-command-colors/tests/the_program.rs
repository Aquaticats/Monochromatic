//! What:
//! Starts the built program the way the terminal recorder does.

use monochromatic_empty_home as _;

use std::io::Write;
use std::process::{
    Command,
    Output,
    Stdio,
};

/// What:
/// Starts the program with a text on its standard input and returns what it printed.
/// Why:
/// Both tests need it.
fn run_with_input(input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_bash-command-colors"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the built program must start");
    child
        .stdin
        .take()
        .expect("standard input was asked for")
        .write_all(input.as_bytes())
        .expect("the program must read its standard input");
    return child
        .wait_with_output()
        .expect("the program must end");
}

/// The answer has one list for each command,
/// in their order.
#[test]
fn the_answer_has_one_list_for_each_command() {
    let output: Output = run_with_input(r#"["exit", "plain-command --flag", ""]"#);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        concat!(
            r#"[[{"start":0,"end":4,"kind":"command"}],"#,
            r#"[{"start":0,"end":13,"kind":"command"},{"start":14,"end":20,"kind":"option"}],"#,
            "[]]\n"
        )
    );
}

/// Input of another shape is refused with a message that says what was expected.
#[test]
fn input_of_another_shape_is_refused() {
    let output: Output = run_with_input("git status");
    assert!(!output.status.success(), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("must be a JSON list of texts"),
        "{output:?}"
    );
}
