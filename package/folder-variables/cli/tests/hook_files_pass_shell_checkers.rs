//! What:
//! Runs each shell's own syntax checker over the hook it prints.
//! Why:
//! The hooks are files with their own extension,
//! and the shell that loads one parses it first.

use monochromatic_empty_home as _;

mod common;

use std::io::Write;
use std::process::{
    Command,
    Stdio,
};

fn hook_output(shell: &str) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_folder-variables"))
        .arg("init")
        .arg(shell)
        .output()
        .expect("run folder-variables init");
    assert!(
        output.status.success(),
        "{shell}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    return String::from_utf8(output.stdout).expect("hook is text");
}

#[test]
fn each_shells_checker_reads_its_hook() {
    let pwsh_program: String = common::pwsh_binary().display().to_string();
    let pwsh_checker: String = String::from(
        "$errors = $null; $tokens = $null; [void][System.Management.Automation.Language.Parser]::ParseInput([Console]::In.ReadToEnd(), [ref]$tokens, [ref]$errors); if ($errors.Count -gt 0) { $errors | ForEach-Object { [Console]::Error.WriteLine($_.Message) }; exit 1 }",
    );
    for (shell, program, arguments) in [
        ("bash", String::from("bash"), vec![String::from("-n")]),
        ("zsh", String::from("zsh"), vec![String::from("-n")]),
        (
            "fish",
            String::from("fish"),
            vec![String::from("--no-execute")],
        ),
        (
            "pwsh",
            pwsh_program,
            vec![
                String::from("-NoLogo"),
                String::from("-NoProfile"),
                String::from("-Command"),
                pwsh_checker,
            ],
        ),
    ] {
        let text: String = hook_output(shell);
        for forbidden in ["=~", "--regex", "grep ", "sed ", "awk ", "stat "] {
            assert!(
                !text.contains(forbidden),
                "{shell} hook contains {forbidden:?}"
            );
        }
        let mut child = Command::new(&program)
            .args(&arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("start the shell checker");
        child
            .stdin
            .as_mut()
            .expect("stdin pipe")
            .write_all(text.as_bytes())
            .expect("write hook");
        let output = child.wait_with_output().expect("wait for checker");
        assert!(
            output.status.success(),
            "{shell} checker refused the hook: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
