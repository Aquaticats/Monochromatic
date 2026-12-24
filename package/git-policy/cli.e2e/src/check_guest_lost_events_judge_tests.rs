//! What:
//!  The lines that find the guest's own name before the judge starts its test,
//!  run in a shell on this machine.
//! Why:
//!  The recorded cases compare the script's text.
//!  A line that asked for the size of a file in `/proc` matched its recording and ended every judge without a word,
//!  because such a file has no size.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(execFileSync('/bin/sh', ['-c', linesBeforeTheTest]).toString()).toBe(hostname());
//! ```

use super::{
    GUEST_VARIABLE,
    judge_arguments,
};
use std::process::Output;

#[test]
fn the_judge_finds_the_name_of_the_machine_it_runs_on() {
    let script: String = judge_arguments();
    // What: every line up to the one that reads which program to test.
    // Why:  the program stands only in a guest,
    //  and the lines before it need nothing but a shell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = lines.slice(0, lines.findIndex(line => line.startsWith('built=')));
    // ```
    let before_the_program: Vec<&str> = script
        .lines()
        .take_while(|line| return !line.starts_with("built="))
        .collect();
    assert!(
        before_the_program.len() < script.lines().count(),
        "the script names its program"
    );
    let asked: String = format!(
        "{}\nprintf '%s' \"${GUEST_VARIABLE}\"",
        before_the_program.join("\n")
    );
    let answer: Output = std::process::Command::new("/bin/sh")
        .args(["-c", asked.as_str()])
        .output()
        .expect("the shell starts");
    let name: String =
        std::fs::read_to_string("/proc/sys/kernel/hostname").expect("this machine has a name");
    assert!(answer.status.success(), "{answer:?}");
    assert_eq!(
        String::from_utf8_lossy(answer.stdout.as_slice()),
        name.trim()
    );
}
