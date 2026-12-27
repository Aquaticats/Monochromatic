//! What:
//! How much time an unchanged PowerShell renewal adds beside a control loop.
//! Why:
//! The hook runs before every command and must start no program while nothing changed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('how fast the pwsh hook is',
//! () => {});
//! ```

/// Import the file functions.
/// What:
/// `fs` writes the measurement script and reads its output in one piece.
/// Why:
/// The timings and the calls log are read once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync,
/// writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import starting another program.
/// What:
/// `Command` starts pwsh with the fixture's own environment.
/// Why:
/// The measurement runs inside one real pwsh without the account's variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the path types.
/// What:
/// `Path` borrows a path and `PathBuf` owns one.
/// Why:
/// The fixture and the measurement script are named by path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the fixture under test.
/// What:
/// `Fixture` makes the home,
/// hook and stand-in command.
/// Why:
/// The speed test must not touch the account's home or the installed service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Fixture } from './a_fixture_for_a_pwsh_hook_test.ts';
/// ```
use super::a_fixture_for_a_pwsh_hook_test::Fixture;

/// Import the pwsh finder.
/// What:
/// `pwsh_binary` finds the installed PowerShell 7 program.
/// Why:
/// The measurement runs a real pwsh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pwshBinary } from './a_pwsh_terminal_for_a_test.ts';
/// ```
use super::a_pwsh_terminal_for_a_test::pwsh_binary;

/// What:
/// How many renewals one arm does in a round.
/// Why:
/// One call is too short to read above the loop's own work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CALLS = 200;
/// ```
const CALLS: usize = 200;

/// What:
/// How many alternating rounds are timed.
/// Why:
/// Alternating turns in one shell remove a busy moment from the comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROUNDS: usize = 5;
/// ```
const ROUNDS: usize = 5;

/// What:
/// The most times the hook may take what its control takes.
/// Why:
/// Measured on 2026-12-27 on this machine under host load over three runs:
/// the hook took between 4.13 and 4.63 times the control,
/// about 40 to 67 us more per call.
/// A hook that started a program on each call takes hundreds of times as long.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_TIMES = 20.0;
/// ```
const MOST_TIMES: f64 = 20.0;

/// What:
/// The script that runs both arms in one pwsh and prints their times.
/// Why:
/// A shell inside the same pwsh sees the same computer state in each round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function measurementScript(hook: string,
/// calls: number,
/// rounds: number): string
/// ```
fn measurement_script(
    hook: &Path,
    calls: usize,
    rounds: usize,
) -> String {
    let hook_path: String = format!("'{}'", hook.to_string_lossy().replace('\'', "''"));
    let mut text: String = String::new();
    text.push_str(&format!(". {hook_path}\n"));
    text.push_str("function __control { return $global:__secret_control_value }\n");
    text.push_str("$global:__secret_control_value = 1\n");
    text.push_str("__secret_renew\n");
    text.push_str(&format!("$count = {calls}\n"));
    text.push_str(&format!(
        "for ($round = 0; $round -lt {rounds}; $round++) {{\n"
    ));
    text.push_str("  if ($round % 2 -eq 0) {\n");
    text.push_str("    $control = [System.Diagnostics.Stopwatch]::StartNew()\n");
    text.push_str("    for ($i = 0; $i -lt $count; $i++) { $null = __control }\n");
    text.push_str("    $control.Stop()\n");
    text.push_str("    $hook = [System.Diagnostics.Stopwatch]::StartNew()\n");
    text.push_str("    for ($i = 0; $i -lt $count; $i++) { __secret_renew }\n");
    text.push_str("    $hook.Stop()\n");
    text.push_str("  } else {\n");
    text.push_str("    $hook = [System.Diagnostics.Stopwatch]::StartNew()\n");
    text.push_str("    for ($i = 0; $i -lt $count; $i++) { __secret_renew }\n");
    text.push_str("    $hook.Stop()\n");
    text.push_str("    $control = [System.Diagnostics.Stopwatch]::StartNew()\n");
    text.push_str("    for ($i = 0; $i -lt $count; $i++) { $null = __control }\n");
    text.push_str("    $control.Stop()\n");
    text.push_str("  }\n");
    text.push_str("  $invariant = [System.Globalization.CultureInfo]::InvariantCulture\n");
    text.push_str("  Write-Output ('TIME ' + $control.Elapsed.TotalMilliseconds.ToString($invariant) + ' ' + $hook.Elapsed.TotalMilliseconds.ToString($invariant))\n");
    text.push_str("}\n");
    return text;
}

/// What:
/// The middle of a list of numbers.
/// Why:
/// One disturbed round does not move the middle as it moves the mean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function median(values: number[]): number { ...
/// }
/// ```
fn median(values: &mut [f64]) -> f64 {
    values.sort_by(|left, right| return left.partial_cmp(right).expect("is a number"));
    return values[values.len() / 2];
}

/// An unchanged renewal stays close to its control and starts no program.
#[test]
fn an_unchanged_renewal_costs_little_in_pwsh() {
    let fixture: Fixture = Fixture::new("pwsh-speed");
    fixture.install_hook(&super::test_script());
    fixture.set_response("__secret_put KEEP \"yes\"");
    let script: PathBuf = fixture.folder().join("measure.ps1");
    fs::write(&script, measurement_script(&fixture.hook, CALLS, ROUNDS))
        .expect("write measurement script");
    let before: usize = fixture.init_calls().len();
    let answer = Command::new(pwsh_binary())
        .arg("-NoLogo")
        .arg("-NoProfile")
        .arg("-NonInteractive")
        .arg("-File")
        .arg(&script)
        .env_clear()
        .env("HOME", &fixture.home)
        .env("XDG_CONFIG_HOME", fixture.home.join(".config"))
        .env("XDG_STATE_HOME", fixture.home.join(".local").join("state"))
        .env("XDG_RUNTIME_DIR", fixture.home.join("runtime"))
        .env("PATH", "/usr/bin:/bin")
        .env("TERM", "dumb")
        .env("LANG", "C.UTF-8")
        .output()
        .expect("start pwsh for the speed test");
    assert!(
        answer.status.success(),
        "pwsh failed: {}",
        String::from_utf8_lossy(&answer.stderr)
    );
    let output: String = String::from_utf8_lossy(&answer.stdout).into_owned();
    let mut controls: Vec<f64> = Vec::new();
    let mut hooks: Vec<f64> = Vec::new();
    for line in output.lines() {
        if !line.starts_with("TIME ") {
            continue;
        }
        let pieces: Vec<&str> = line.split_whitespace().collect();
        controls.push(pieces[1].parse::<f64>().expect("control time"));
        hooks.push(pieces[2].parse::<f64>().expect("hook time"));
    }
    assert_eq!(controls.len(), ROUNDS, "{output}");
    let after: usize = fixture.init_calls().len();
    assert_eq!(after, before + 1, "the first renewal asked once: {output}");
    let control: f64 = median(&mut controls);
    let hook: f64 = median(&mut hooks);
    let times: f64 = hook / control.max(f64::EPSILON);
    let microseconds: f64 = (hook - control) * 1000.0 / CALLS as f64;
    println!(
        "SPEED pwsh: control {control:.3} ms, hook {hook:.3} ms, extra {microseconds:.1} us per call, ratio {times:.2}"
    );
    assert!(
        times <= MOST_TIMES,
        "ratio {times:.2} over {MOST_TIMES}: {output}"
    );
    fixture.touch_rules();
    let proof_script: PathBuf = fixture.folder().join("proof.ps1");
    let proof: String = format!(
        ". {}\n__secret_renew\n",
        super::quote_for_pwsh(&fixture.hook.to_string_lossy())
    );
    fs::write(&proof_script, proof).expect("write proof script");
    let proof_answer = Command::new(pwsh_binary())
        .arg("-NoLogo")
        .arg("-NoProfile")
        .arg("-NonInteractive")
        .arg("-File")
        .arg(&proof_script)
        .env_clear()
        .env("HOME", &fixture.home)
        .env("XDG_CONFIG_HOME", fixture.home.join(".config"))
        .env("XDG_STATE_HOME", fixture.home.join(".local").join("state"))
        .env("XDG_RUNTIME_DIR", fixture.home.join("runtime"))
        .env("PATH", "/usr/bin:/bin")
        .env("TERM", "dumb")
        .env("LANG", "C.UTF-8")
        .output()
        .expect("start pwsh for the proof");
    assert!(
        proof_answer.status.success(),
        "proof pwsh failed: {}",
        String::from_utf8_lossy(&proof_answer.stderr)
    );
    assert_eq!(
        fixture.init_calls().len(),
        after + 1,
        "a changed rule asks again"
    );
}
