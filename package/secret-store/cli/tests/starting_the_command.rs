//! What:
//! Starts the built `secret` program the way a person does.
//! Why:
//! The other tests call the library,
//! and none of them would notice a program that does not start.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('starting the command', () => {});
//! ```

/// What:
/// Starting another program and what it left behind.
/// Why:
/// The program under test is a separate process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};

/// There is no command yet.
/// The program says so where errors belong,
/// and its exit code is no success.
#[test]
fn without_a_command_it_fails_and_says_so() {
    let output: Output = Command::new(env!("CARGO_BIN_EXE_secret"))
        .output()
        .expect("the program starts");
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let words: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(words.starts_with("secret: no command"), "{words}");
}
