//! What:
//!  Runs the rented checks script's own check lines with a stand-in `pants`,
//!  where one check fails at once and another is still running.
//! Why:
//!  one Pants command cancels its other processes when one of them fails,
//!  so a red suite took the result of a slower one with it on 2026-12-24.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! spawnSync('bash', ['-c', checkLinesWithStandInPants(checksScriptOf(...))]);
//! ```

use monochromatic_empty_home as _;

/// Import the builder of the rented checks script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checksScriptOf } from './remote_prepare_gate_scripts.ts';
/// ```
use git_policy_cli_container_tests::remote_prepare_gate_scripts::checks_script_of;
/// Import the reader that turns the checks log into the gate's answer lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checksAnswerLinesOf } from './remote_verdict_verdict.ts';
/// ```
use git_policy_cli_container_tests::remote_verdict_verdict::checks_answer_lines_of;
/// Import the module that reads and writes files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;
/// Import the type that starts a program,
/// here the shell that runs the script lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// The stand-in for `pants export-codegen <target>`.
///
/// What:
///  a shell program in a raw string (`r#"…"#`,
///  where a backslash stays a backslash).
///  `test.unit` is one Pants command over four targets:
///  when one of them fails,
///  Pants cancels the others,
///  which the `kill` here does.
/// Why:
///  only a stand-in that cancels as Pants does can show which grouping of targets loses a result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAND_IN_PANTS = `...`;
/// ```
const STAND_IN_PANTS: &str = r#"
set -u
folder=$(dirname "$0")
run_target() {
  case "$1" in
    //package/git-policy/cli.container-tests:test) echo 'stand-in: two tests failed'; return 100 ;;
    //package/git-policy/cli.mutation:test) sleep 1; : > "$folder/mutation-ran-to-its-end" ;;
  esac
}
if [[ $1 != //package/git-policy/cli:test.unit ]]; then
  run_target "$1"
  exit
fi
parts=()
for part in cli:format.rust.check cli.container-tests:test cli.e2e:test cli.mutation:test; do
  run_target "//package/git-policy/$part" &
  parts+=("$!")
done
for _ in "${parts[@]}"; do
  if ! wait -n; then
    kill "${parts[@]}" 2>/dev/null
    exit 1
  fi
done
"#;

/// What:
///  one early red check leaves a slower one to end and be named,
///  and the script and the verdict stay red.
/// Why:
///  a release needs every check's own result from one run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a red check of the gate stops no other check', () => { ... });
/// ```
#[test]
fn a_check_that_fails_early_leaves_a_slower_check_to_end_and_be_named() {
    // What:     `env!` pastes the crate's folder in while the test is built; `.join` adds a path part.
    //           `.expect(...)` unwraps a success and stops the test with that sentence on a failure.
    // Why:      the fixture stays under the crate's ignored `target` folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = join(packageRoot, 'target', 'red-check-tests');
    // fs.mkdirSync(base, { recursive: true });
    // ```
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/red-check-tests");
    fs::create_dir_all(base.as_path()).expect("scratch base is made");
    // What:     `TempDir` is a folder that removes itself when this variable goes out of scope.
    //           `&base` only lends the path.
    // Why:      a marker of an earlier run must not answer for this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scratch = mkdtempDisposable(base);
    // ```
    let scratch = tempfile::TempDir::new_in(&base).expect("scratch folder is made");
    let pants = scratch.path().join("pants");
    let log = scratch.path().join("checks.log");
    fs::write(&pants, STAND_IN_PANTS).expect("stand-in writes");
    // The real checks script,
    // whose check lines and verdict lines run here.
    let script = checks_script_of("/mnt/shared/gate-subject.tar.gz", 900, None);
    // What:     `.split`, `.filter` and `.collect` are `split`, `filter` and "make the array";
    //           `|line| …` is an arrow function, and `Vec<&str>` an array of borrowed pieces of `script`
    //           (not `String`, which would copy each line).
    // Why:      the machine's preparation steps cannot run here; only the checks' own lines do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept = script.split('\n').filter((line) => isACheckLine(line));
    // ```
    let kept: Vec<&str> = script
        .split('\n')
        .filter(|line| {
            return [
                ": > ",
                "checks_process=''",
                "( set -o pipefail",
                "for checks_pid in ",
                "checks_failed=",
                "if ! grep --quiet",
                "exit \"$checks_failed\"",
            ]
            .iter()
            .any(|start| return line.starts_with(start));
        })
        .collect();
    // What:     `format!` is a template string; `.replace` swaps text, `.display()` renders a path.
    // Why:      the words up to the target name start the stand-in in place of the account and Pants,
    //           and the log lies in the scratch folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = kept.join('\n').replaceAll(machineWords, `bash '${pants}' `);
    // ```
    let text = kept
        .join("\n")
        .replace(
            "runuser --user ubuntu -- env PATH=/home/ubuntu/git-policy-cli-rented/repository/node_modules/.bin:\"$PATH\" timeout 900 'pants' '--no-pantsd' 'export-codegen' ",
            &format!("timeout 900 bash '{}' ", pants.display()),
        )
        .replace("cd '/home/ubuntu/git-policy-cli-rented/repository'", "cd .")
        .replace(
            "/home/ubuntu/git-policy-cli-rented/rented-checks.log",
            &log.display().to_string(),
        );
    assert!(
        !text.contains("runuser"),
        "every check runs the stand-in: {text}"
    );
    // What:     `Command::new(...).args(...).status()` runs a program and waits for its exit status.
    // Why:      the script's exit is the checks' own red or green.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = spawnSync('bash', ['-c', text]).status;
    // ```
    let status = Command::new("bash")
        .args(["-c", text.as_str()])
        .status()
        .expect("shell starts");
    let written = fs::read_to_string(&log).expect("checks log reads");
    let answered = checks_answer_lines_of(written.as_str(), 900.0);
    assert!(
        scratch.path().join("mutation-ran-to-its-end").exists(),
        "the slower check was canceled: {:?}",
        answered.lines
    );
    for line in [
        "check test.unit: exit 100, so this gate is not green",
        "check format.rust.check: exit 0",
        "check cli.container-tests.test: exit 100, so this gate is not green",
        "check cli.e2e.test: exit 0",
        "check cli.mutation.test: exit 0",
        "check lint.types: exit 0",
    ] {
        assert!(
            answered.lines.iter().any(|answer| return answer == line),
            "no line {line:?} in {:?}",
            answered.lines
        );
    }
    assert!(!answered.every_check_passed);
    assert_eq!(status.code(), Some(1));
}

/// What:
///  `test.unit` sums up its checks and not the type check:
///  a part with no mark leaves it unanswered,
///  and a red part outweighs a missing one.
/// Why:
///  a `check test.unit: exit 0` must mean every one of its checks ran and passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.each(cases)('test.unit sums up its checks', ({ marks, line }) => { ... });
/// ```
#[test]
fn the_test_unit_line_sums_up_every_check_but_the_type_check() {
    // What:     `[(A, &str); 3]` is a fixed list of three tuples: the status of the two marks that vary
    //           (`Option<&str>`: `Some` status or `None` for no mark) and the line expected.
    // Why:      the other marks are green in every case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cases: [e2e: string | undefined, mutation: string, lintTypes: string, line: string][] = [...];
    // ```
    let cases: [(Option<&str>, &str, &str, &str); 3] = [
        (
            None,
            "0",
            "0",
            "check test.unit: left no answer in the checks' log, so this gate is not green",
        ),
        (
            None,
            "7",
            "0",
            "check test.unit: exit 7, so this gate is not green",
        ),
        (Some("0"), "0", "1", "check test.unit: exit 0"),
    ];
    // What:     `for (a, b, c, d) in …` takes each tuple apart, as `for (const [a, b, c, d] of …)`.
    // Why:      one log per case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [e2e, mutation, lintTypes, line] of cases) {
    // ```
    for (e2e, mutation, lint_types, line) in cases {
        let mut marks = format!(
            "1 CHECKS-END: format.rust.check 0\n1 CHECKS-END: cli.container-tests.test 0\n\
             1 CHECKS-END: cli.mutation.test {mutation}\n1 CHECKS-END: lint.types {lint_types}\n"
        );
        // What:     `if let Some(status) = e2e` runs only when there is a status; `push_str` appends.
        // Why:      a missing mark is the fault two cases name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (e2e !== undefined) marks += `1 CHECKS-END: cli.e2e.test ${e2e}\n`;
        // ```
        if let Some(status) = e2e {
            marks.push_str(&format!("1 CHECKS-END: cli.e2e.test {status}\n"));
        }
        let answered = checks_answer_lines_of(&marks, 900.0);
        assert_eq!(answered.lines[0], line);
    }
}
