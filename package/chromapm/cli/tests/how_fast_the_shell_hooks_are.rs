//! What:
//! How much longer a prompt refresh and a `cd` take in bash,
//! zsh and fish with the hook than without it,
//! measured by turns between the two shells in the same run.
//! Why:
//! The hook runs on every prompt and every `cd`,
//! and a change that starts a program or reads with a worse shape would be felt by the person.
//! By turns means the control and the hook shell run in the same state of the computer,
//! with their order changed every round,
//! as the repository's speed rules ask.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how-fast-the-shell-hooks-are.test.ts
//! for (const shell of ['bash', 'zsh', 'fish']) {
//!   const times = rounds.map(() => timeArm(false) + timeArm(true));
//!   expect(median(subject) / median(control)).toBeLessThanOrEqual(BOUND);
//! }
//! ```

/// What:
/// the fixture and shell runner beside this test.
/// Why:
/// the same disposable checkout and the same start file give the control and the hook shell one shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as shellHooks from './shell_hooks/mod.ts';
/// ```
#[path = "shell_hooks/mod.rs"]
mod shell_hooks;

/// What:
/// `fs` writes the two script files of the non-interactive `cd` measurement.
/// Why:
/// A script file holds the hook text and the repeated `cd` commands the shell runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
/// `PathBuf` is an owned path.
/// Why:
/// The speed test keeps its script and fixture paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are plain strings in TS.
/// ```
use std::path::PathBuf;
/// What:
/// `Command` starts the non-interactive shell for the `cd` measurement.
/// Why:
/// A `cd` without a prompt isolates the folder change's own cost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;
/// What:
/// `Duration` and `Instant` read the clock around one arm.
/// Why:
/// The test compares how long two shells take rather than any fixed time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `performance.now()`.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
/// the three shells whose hooks are measured.
/// Why:
/// all three are promised to be fast enough not to slow a person down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHELLS = ['bash', 'zsh', 'fish'];
/// ```
const SHELLS: [&str; 3] = ["bash", "zsh", "fish"];

/// What:
/// how many times one turn of `:` is typed for the prompt measurement.
/// Why:
/// one prompt is too short to read above the shell's start,
/// and a hundred show the difference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROMPT_LINES = 100;
/// ```
const PROMPT_LINES: usize = 100;

/// What:
/// how many `cd` commands one turn types into the non-interactive shell.
/// Why:
/// the hook's work per folder change stands above the shell's start at this count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CD_STEPS = 100;
/// ```
const CD_STEPS: usize = 100;

/// What:
/// how many rounds of alternating turns are timed.
/// Why:
/// turns with the control in the same state of the computer remove a busy moment from the comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROUNDS = 5;
/// ```
const ROUNDS: usize = 5;

/// What:
/// The most times as long as the shell without the hook the shell with it may take on a prompt refresh.
/// Why:
/// Measured with this test's own printout on 2026-12-27 on this machine:
/// bash took 1.91 times the control (125 us more per prompt),
/// zsh took 4.57 times (162 us more per prompt),
/// and fish took 1.01 times (15 us more per prompt).
/// zsh's control is only 4.5 ms for a hundred prompts,
/// so its ratio is the one that sets the bound.
/// 8 leaves room for a loaded machine while catching a hook that starts a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROMPT_MOST_TIMES = 8.0;
/// ```
const PROMPT_MOST_TIMES: f64 = 8.0;

/// What:
/// The most times as long as the shell without the hook the shell with it may take on repeated `cd` commands.
/// Why:
/// A `cd` without a hook is almost free,
/// so a ratio near one is impossible while two files are read.
/// Measured with this test's own printout on 2026-12-27 on this machine:
/// bash took 21.98 times the control (483 us more per cd),
/// zsh took 14.07 times (393 us more per cd),
/// and fish took 11.83 times (678 us more per cd).
/// 40 leaves room for a loaded machine while catching a hook that starts a program on `cd`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CD_MOST_TIMES = 40.0;
/// ```
const CD_MOST_TIMES: f64 = 40.0;

/// What:
/// The middle time of a list of measured turns.
/// Why:
/// One turn disturbed by another program does not move the middle as it moves the mean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function median(times: Duration[]): Duration { ... }
/// ```
fn median(times: &[Duration]) -> Duration {
    let mut sorted: Vec<Duration> = times.to_vec();
    sorted.sort();
    return sorted[sorted.len() / 2];
}

/// What:
/// Times the interactive shell with and without the hook on the same typed lines,
/// in alternating order.
/// Why:
/// The prompt refresh's cost is the difference between the two totals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function promptTimes(fixture: Fixture, shell: string): { control: Duration; hook: Duration } {
///   for (let round = 0; round < ROUNDS; round++) { ... }
/// }
/// ```
fn prompt_times(
    fixture: &shell_hooks::Fixture,
    shell: &str,
) -> (Duration, Duration) {
    let commands: String = ":\n".repeat(PROMPT_LINES);
    let mut control_times: Vec<Duration> = Vec::new();
    let mut hook_times: Vec<Duration> = Vec::new();
    for round in 0..ROUNDS {
        let control_first: bool = round % 2 == 0;
        if control_first {
            let started = Instant::now();
            let _ = shell_hooks::run_shell_arm(fixture, shell, &[], "", &commands, false);
            control_times.push(started.elapsed());
            let started_hook = Instant::now();
            let _ = shell_hooks::run_shell_arm(fixture, shell, &[], "", &commands, true);
            hook_times.push(started_hook.elapsed());
        } else {
            let started_hook = Instant::now();
            let _ = shell_hooks::run_shell_arm(fixture, shell, &[], "", &commands, true);
            hook_times.push(started_hook.elapsed());
            let started = Instant::now();
            let _ = shell_hooks::run_shell_arm(fixture, shell, &[], "", &commands, false);
            control_times.push(started.elapsed());
        }
    }
    return (median(&control_times), median(&hook_times));
}

/// What:
/// Times one non-interactive shell running a script of repeated `cd` commands with and without the hook,
/// in alternating order.
/// Why:
/// Without a prompt the measurement is the folder change's own cost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cdTimes(fixture: Fixture, shell: string): { control: Duration; hook: Duration } { ... }
/// ```
fn cd_times(
    fixture: &shell_hooks::Fixture,
    shell: &str,
) -> (Duration, Duration) {
    let project: String = fixture.project.display().to_string();
    let outside: String = fixture.outside.display().to_string();
    let mut body: String = String::new();
    for _ in 0..CD_STEPS {
        body.push_str(&format!("cd '{project}'\ncd '{outside}'\n"));
    }
    let hook_text: String = shell_hooks::hook_text(shell);
    let hook_script: PathBuf = fixture.directory.path().join(format!("cd-hook.{shell}"));
    let control_script: PathBuf = fixture.directory.path().join(format!("cd-control.{shell}"));
    fs::write(&hook_script, format!("{hook_text}\n{body}")).expect("write the hook script");
    fs::write(&control_script, &body).expect("write the control script");
    let shell_program: String = shell_hooks::program_path(shell);
    let path_value: String = shell_hooks::base_path(fixture);
    let run = |script: &PathBuf| -> Duration {
        let started = Instant::now();
        let (program, arguments): (&str, Vec<String>) = match shell {
            "bash" => (
                &shell_program,
                vec![
                    "--noprofile".to_string(),
                    "--norc".to_string(),
                    script.display().to_string(),
                ],
            ),
            "zsh" => (
                &shell_program,
                vec!["-f".to_string(), script.display().to_string()],
            ),
            _ => (
                &shell_program,
                vec!["--no-config".to_string(), script.display().to_string()],
            ),
        };
        let answer = Command::new(program)
            .env_clear()
            .env("HOME", &fixture.home)
            .env("XDG_STATE_HOME", &fixture.state)
            .env("PATH", &path_value)
            .env("TERM", "dumb")
            .args(arguments)
            .current_dir(&fixture.outside)
            .output()
            .expect("run the cd script");
        assert!(
            answer.status.success(),
            "{shell} cd script failed: {}",
            String::from_utf8_lossy(&answer.stderr)
        );
        return started.elapsed();
    };
    let mut control_times: Vec<Duration> = Vec::new();
    let mut hook_times: Vec<Duration> = Vec::new();
    for round in 0..ROUNDS {
        if round % 2 == 0 {
            control_times.push(run(&control_script));
            hook_times.push(run(&hook_script));
        } else {
            hook_times.push(run(&hook_script));
            control_times.push(run(&control_script));
        }
    }
    return (median(&control_times), median(&hook_times));
}

/// What:
/// Every shell's hook stays within its bound on a prompt refresh and on a `cd`.
/// Why:
/// A hook that secretly started a program would fail its own speed check on an ordinary prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const shell of SHELLS) {
///   const [pc, ph] = promptTimes(fixture, shell);
///   expect(ph / pc).toBeLessThanOrEqual(PROMPT_MOST_TIMES);
///   const [cc, ch] = cdTimes(fixture, shell);
///   expect(ch / cc).toBeLessThanOrEqual(CD_MOST_TIMES);
/// }
/// ```
#[test]
fn the_hooks_stay_fast_on_a_prompt_and_a_cd() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    for shell in SHELLS {
        let (prompt_control, prompt_hook): (Duration, Duration) = prompt_times(&fixture, shell);
        let prompt_ratio: f64 =
            prompt_hook.as_secs_f64() / prompt_control.as_secs_f64().max(f64::EPSILON);
        let prompt_extra_microseconds: f64 =
            (prompt_hook.as_secs_f64() - prompt_control.as_secs_f64()) * 1_000_000.0
                / PROMPT_LINES as f64;
        let (cd_control, cd_hook): (Duration, Duration) = cd_times(&fixture, shell);
        let cd_ratio: f64 = cd_hook.as_secs_f64() / cd_control.as_secs_f64().max(f64::EPSILON);
        let cd_extra_microseconds: f64 = (cd_hook.as_secs_f64() - cd_control.as_secs_f64())
            * 1_000_000.0
            / (CD_STEPS * 2) as f64;
        println!(
            "SPEED {shell}: prompt control {:.3} ms, hook {:.3} ms, extra {:.1} us per prompt, ratio {:.2}; cd control {:.3} ms, hook {:.3} ms, extra {:.1} us per cd, ratio {:.2}",
            prompt_control.as_secs_f64() * 1000.0,
            prompt_hook.as_secs_f64() * 1000.0,
            prompt_extra_microseconds,
            prompt_ratio,
            cd_control.as_secs_f64() * 1000.0,
            cd_hook.as_secs_f64() * 1000.0,
            cd_extra_microseconds,
            cd_ratio,
        );
        assert!(
            prompt_ratio <= PROMPT_MOST_TIMES,
            "{shell}: prompt with hook took {prompt_ratio:.2} times the control"
        );
        assert!(
            cd_ratio <= CD_MOST_TIMES,
            "{shell}: repeated cd with hook took {cd_ratio:.2} times the control"
        );
    }
}
