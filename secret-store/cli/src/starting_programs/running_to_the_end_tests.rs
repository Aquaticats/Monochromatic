//! What:
//! Ending the way a program did.
//! Why:
//! Scripts look at the exit code.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('running to the end', () => {});
//! ```

/// What:
/// Starting a program.
/// Why:
/// The tests start a shell that ends in different ways.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
};

/// What:
/// The function under test.
/// Why:
/// Every test waits with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runToTheEnd } from './running_to_the_end.ts';
/// ```
use super::run_to_the_end;

/// The exit code is that of the program.
/// A signal counts as 128 and its number,
/// as in every shell.
#[tokio::test]
async fn the_exit_code_is_passed_on() {
    for (script, expected) in [
        ("exit 0", 0),
        ("exit 3", 3),
        ("kill -TERM $$", 128 + 15),
        ("kill -KILL $$", 128 + 9),
    ] {
        let program: Child = Command::new("sh")
            .args(["-c", script])
            .spawn()
            .expect("can be started");
        assert_eq!(
            run_to_the_end(program).await.expect("can wait"),
            expected,
            "{script}"
        );
    }
}
