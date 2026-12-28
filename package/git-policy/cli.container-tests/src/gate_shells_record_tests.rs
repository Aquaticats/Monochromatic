//! Tests of the gate record's shell list and its generated lines.

use super::{
    gate_shells_record_of,
    shells_record_lines_of,
    shells_verdict_lines_of,
};
/// Import the gate verdict that takes the shell record's acceptance as input.
use crate::remote_verdict_verdict::gate_verdict_with_shells_of;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

fn write_program(
    path: &Path,
    text: &str,
) {
    fs::write(path, text).expect("stand-in writes");
    let mut mode = fs::metadata(path).expect("metadata").permissions();
    mode.set_mode(0o700);
    fs::set_permissions(path, mode).expect("mode");
}

fn record_lines(versions: &[(&str, &str)]) -> String {
    let mut text: String = String::from("1798363021 GATE-SHELLS=asked\n");
    for (shell, version) in versions {
        text.push_str(&format!(
            "1798363021 GATE-SHELL={shell} VERSION={version}\n"
        ));
    }
    return text;
}

fn all_shells() -> Vec<(&'static str, &'static str)> {
    return vec![
        ("bash", "GNU bash, version 5.2.21(1)-release"),
        ("zsh", "zsh 5.9"),
        ("ksh", "version sh (AT&T Research) 93u+m"),
        ("fish", "fish, version 3.7.0"),
        ("pwsh", "PowerShell 7.7.1"),
    ];
}

#[test]
fn a_new_record_naming_every_shell_is_read_and_accepted() {
    let text: String = record_lines(all_shells().as_slice());
    let record = gate_shells_record_of(text.as_str())
        .expect("record reads")
        .expect("record present");
    assert_eq!(
        record.versions.get("pwsh").map(String::as_str),
        Some("PowerShell 7.7.1")
    );
    let (lines, accepted) = shells_verdict_lines_of(text.as_str());
    assert!(accepted, "{lines:?}");
    assert!(
        lines
            .iter()
            .any(|line| return line.contains("pwsh PowerShell 7.7.1"))
    );
}

#[test]
fn an_older_record_without_shell_lines_stays_readable() {
    let text: &str = "1798363021 GATE-SHELLS-ABSENT=not-here\n1798363022 GATE-GIT=2.98.0\n";
    assert_eq!(gate_shells_record_of(text), Ok(None));
    let (lines, accepted) = shells_verdict_lines_of(text);
    assert!(accepted, "{lines:?}");
    assert!(lines.is_empty());
}

#[test]
fn a_new_record_without_pwsh_is_refused_naming_it() {
    let mut shells: Vec<(&'static str, &'static str)> = all_shells();
    shells.retain(|(shell, _version)| return *shell != "pwsh");
    let text: String = record_lines(shells.as_slice());
    let (lines, accepted) = shells_verdict_lines_of(text.as_str());
    assert!(!accepted);
    assert!(lines[0].contains("pwsh"), "{lines:?}");
    assert_eq!(
        gate_verdict_with_shells_of(0, true, true, 0, true, accepted),
        1
    );
    assert_eq!(gate_verdict_with_shells_of(0, true, true, 0, true, true), 0);
}

#[test]
fn a_malformed_shell_line_is_refused() {
    let malformed: &str = "1798363021 GATE-SHELLS=asked\n1798363021 GATE-SHELL=only-a-name\n";
    assert!(gate_shells_record_of(malformed).is_err());
    let (lines, accepted) = shells_verdict_lines_of(malformed);
    assert!(!accepted);
    assert!(lines[0].contains("cannot be read"));
}

fn run_generator(
    prefix: &str,
    shells: &[&str],
) -> String {
    let base = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("gate-shells-record-tests");
    fs::create_dir_all(&base).expect("base");
    let scratch = tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(&base)
        .expect("scratch");
    let bin = scratch.path().join("bin");
    fs::create_dir_all(&bin).expect("bin");
    for shell in shells {
        let text: String = format!("#!/bin/sh\nprintf '%s 7.7.1\\n' '{shell}'\n");
        write_program(&bin.join(shell), text.as_str());
    }
    fs::copy("/bin/sh", bin.join("sh")).expect("own shell copy");
    write_program(
        &bin.join("awk"),
        r#"#!/bin/sh
while IFS= read -r line; do
  case "$line" in *[![:space:]]*) printf '%s\n' "$line"; exit 0;; esac
done
exit 0
"#,
    );
    write_program(&bin.join("date"), "#!/bin/sh\necho 1798363021\n");
    write_program(
        &bin.join("tee"),
        "#!/bin/sh\nappend=0\nif [ \"$1\" = \"--append\" ]; then append=1; shift; fi\nif [ \"$append\" = 1 ]; then cat >> \"$1\"; else cat > \"$1\"; fi\ncat \"$1\"\n",
    );
    let log_path = scratch.path().join("gate.log");
    let script: String = {
        let mut lines: Vec<String> = vec![String::from("set -eu")];
        lines.extend(shells_record_lines_of(log_path.to_string_lossy().as_ref()));
        lines.join("\n")
    };
    let path_value: String = bin.to_string_lossy().into_owned();
    let output = std::process::Command::new(bin.join("sh"))
        .arg("-c")
        .arg(script)
        .env("PATH", path_value)
        .output()
        .expect("shell runs");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    return fs::read_to_string(log_path).expect("log reads");
}

#[test]
fn the_generated_lines_write_every_present_shell_and_its_version() {
    let text: String = run_generator("gate-shells-all-", &["bash", "zsh", "ksh", "fish", "pwsh"]);
    let (lines, accepted) = shells_verdict_lines_of(text.as_str());
    assert!(accepted, "{lines:?}\n{text}");
    assert!(text.contains("GATE-SHELL=pwsh VERSION=pwsh 7.7.1"));
}

#[test]
fn the_generated_lines_without_pwsh_are_refused_by_the_verdict() {
    let text: String = run_generator("gate-shells-no-pwsh-", &["bash", "zsh", "ksh", "fish"]);
    let (lines, accepted) = shells_verdict_lines_of(text.as_str());
    assert!(!accepted, "{text}");
    assert!(lines[0].contains("pwsh"), "{lines:?}");
}
