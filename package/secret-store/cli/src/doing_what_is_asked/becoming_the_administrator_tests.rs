//! What:
//! Handing a value to a program that is started for it.
//! Why:
//! A new secret takes this way.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('handing over a value', () => {});
//! ```

/// What:
/// Another program.
/// Why:
/// A small shell script takes the place of `sudo`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// What:
/// The function under test.
/// Why:
/// Every test starts one program with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startWithInput } from './becoming_the_administrator.ts';
/// ```
use super::start_with_input;

/// The program gets exactly the value and then the end of its input.
/// Its exit code comes back.
#[test]
fn a_value_arrives_whole() {
    for (script, expected) in [
        ("test \"$(cat)\" = 'a b'", 0),
        ("test \"$(cat)\" = 'a'", 1),
        ("cat > /dev/null; exit 7", 7),
    ] {
        let code = start_with_input(Command::new("sh").args(["-c", script]), b"a b");
        assert_eq!(code, Ok(expected), "{script}");
    }
}

/// Without a confirmation `sudo` ends and reads nothing.
/// The value is larger than what a pipe can hold,
/// so writing it does fail.
#[test]
fn a_program_that_reads_nothing_is_no_second_mistake() {
    let large: Vec<u8> = vec![b'a'; 1 << 20];
    let code = start_with_input(Command::new("sh").args(["-c", "exit 1"]), &large);
    assert_eq!(code, Ok(1));
}

/// A program that cannot be started is named as the reason.
#[test]
fn a_missing_program_is_said() {
    let problem = start_with_input(&mut Command::new("/there/is/no/such/program"), b"a")
        .expect_err("cannot start");
    assert!(problem.contains("sudo cannot be started"), "{problem}");
}
