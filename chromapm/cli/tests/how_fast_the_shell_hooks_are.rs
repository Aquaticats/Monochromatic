//! What:
//! How much longer a prompt refresh and a `cd` take in bash,
//! zsh,
//! fish and pwsh with the hook than without it,
//! measured by turns between the two shells in the same run.
//! Why:
//! The hook runs on every prompt and every `cd`,
//! and a change that starts a program or reads with a worse shape would be felt by the person.
//! By turns means the control and the hook shell run in the same state of the computer,
//! with their order changed every round,
//! as the repository's speed rules ask.
//! The list is as long as the one of this repository,
//! because a short one hides work that grows with it.
//! On 2026-12-27 a list of one folder hid that a visit took bash a fifth of a second
//! and that zsh asked the system for every single character at every prompt.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how-fast-the-shell-hooks-are.test.ts
//! for (const shell of ['bash', 'zsh', 'fish', 'pwsh']) {
//!   const times = rounds.map(() => timeArm(false) + timeArm(true));
//!   expect(median(subject) / median(control)).toBeLessThanOrEqual(BOUND);
//! }
//! ```

use monochromatic_empty_home as _;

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
/// the four shells whose hooks are measured.
/// Why:
/// all four are promised to be fast enough not to slow a person down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHELLS = ['bash', 'zsh', 'fish', 'pwsh'];
/// ```
const SHELLS: [&str; 4] = ["bash", "zsh", "fish", "pwsh"];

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
/// how many times one turn goes into the checkout and out again.
/// Why:
/// the hook's work for one visit stands above the shell's start at this count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VISITS = 20;
/// ```
const VISITS: usize = 20;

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
/// The control reads the checkout list and its allowed copy each prompt as the hook does.
/// On GitHub a control that ran no file call gave bash 9.40 times on 2026-12-31:
/// 4.491 ms against 42.201 ms,
/// 377.1 us more per prompt,
/// while the same hook code passed an earlier run there.
/// Measured with the same-work control on a rented 4-processor machine on 2026-12-31:
/// bash took 2.31 times:
/// 17.352 ms control,
/// 40.025 ms hook,
/// 226.7 us more per prompt;
/// zsh took 2.24 times:
/// 21.277 ms control,
/// 47.704 ms hook,
/// 264.3 us more per prompt;
/// and fish took 1.00 times:
/// 273.154 ms control,
/// 274.176 ms hook,
/// 10.2 us more per prompt.
/// On a machine of GitHub's that day,
/// which has all four shells,
/// the same control gave bash 2.66,
/// zsh 2.16,
/// fish 1.00
/// and pwsh 1.01 times.
/// 8 leaves room for a loaded machine while catching a hook that starts a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROMPT_MOST_TIMES = 8.0;
/// ```
const PROMPT_MOST_TIMES: f64 = 8.0;

/// What:
/// The most times as long as a shell that does only what no hook can avoid the shell with the hook may take
/// for visits to a checkout.
/// Why:
/// A visit takes the hook through every folder of the list twice,
/// once to add it and once to take it away.
/// Measured with this test's own printout on 2026-12-27 on a computer with much else to do:
/// bash took 71 times as long (13.2 ms more for each visit),
/// zsh 35 times (5.5 ms more),
/// fish 37 times (14.5 ms more),
/// and pwsh 2.52 times (31.1 ms more).
/// The hook as it was in the morning took bash some 900 times as long,
/// because it walked through all of PATH once for each folder.
/// 200 lies well apart from both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VISIT_MOST_TIMES = 200.0;
/// ```
const VISIT_MOST_TIMES: f64 = 200.0;

/// What:
/// How many folders the list of the checkout names.
/// Why:
/// The list of this repository named as many on 2026-12-27,
/// one for each package with programs of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOLDERS_OF_A_LARGE_CHECKOUT = 98;
/// ```
const FOLDERS_OF_A_LARGE_CHECKOUT: usize = 98;

/// What:
/// Writes the list of a large checkout.
/// Why:
/// Its lines are as long as those of this repository,
/// about fifty characters each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listOfALargeCheckout = (): string => range(FOLDERS).map((n) => `package/category-${n}/…/.bin\n`).join('');
/// ```
fn list_of_a_large_checkout() -> String {
    let mut list: String = String::new();
    for number in 0..FOLDERS_OF_A_LARGE_CHECKOUT {
        list.push_str(&format!(
            "package/category-{number}/one-package/node_modules/.bin\n"
        ));
    }
    return list;
}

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

/// The word a control writes once it has read both files whole and found them equal.
/// Why:
/// A control that breaks off half way is quicker than the hook for the wrong reason,
/// so every timed control run is asked for this word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READ_BOTH = 'control read-both';
/// ```
const READ_BOTH: &str = "control read-both";

/// The line both shells run last,
/// which prints [`READ_BOTH`] in a control that did its work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ASK_THE_CONTROL = 'echo "control $__speed_control"\n';
/// ```
const ASK_THE_CONTROL: &str = "echo \"control $__speed_control\"\n";

/// Bash's control:
/// what the hook's read of the list and its allowed copy cannot avoid.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BASH_CONTROL = '…';
/// ```
const BASH_CONTROL: &str = r#"
__speed_prompt_control() {
  local list_text='' allowed_text=''
  [[ -f '@LIST@' ]] && IFS= read -r -d '' list_text < '@LIST@'
  [[ -f '@ALLOWED@' ]] && IFS= read -r -d '' allowed_text < '@ALLOWED@'
  [[ -n $list_text && $list_text == "$allowed_text" ]] && __speed_control=read-both
}
PROMPT_COMMAND=__speed_prompt_control
"#;

/// Zsh's control,
/// with the same large reads as the hook.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ZSH_CONTROL = '…';
/// ```
const ZSH_CONTROL: &str = r#"
zmodload zsh/system
__speed_read_whole() {
  local piece='' read_status=0
  REPLY=''
  while (( read_status == 0 )); do
    sysread -s 65536 piece
    read_status=$?
    if (( read_status == 0 )); then REPLY+=$piece; fi
  done
}
__speed_prompt_control() {
  emulate -L zsh
  local list_text='' allowed_text='' REPLY=''
  if [[ -f '@LIST@' ]]; then __speed_read_whole < '@LIST@'; list_text=$REPLY; fi
  if [[ -f '@ALLOWED@' ]]; then __speed_read_whole < '@ALLOWED@'; allowed_text=$REPLY; fi
  if [[ -n $list_text && $list_text == "$allowed_text" ]]; then typeset -g __speed_control=read-both; fi
}
autoload -Uz add-zsh-hook
add-zsh-hook preexec __speed_prompt_control
"#;

/// Fish's control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FISH_CONTROL = '…';
/// ```
const FISH_CONTROL: &str = r#"
function __speed_prompt_control --on-event fish_preexec
    set --local list_text ''
    set --local list_rest ''
    set --local allowed_text ''
    set --local allowed_rest ''
    if test -f '@LIST@'
        begin
            read -z list_text
            read -z list_rest
        end < '@LIST@'
    end
    if test -f '@ALLOWED@'
        begin
            read -z allowed_text
            read -z allowed_rest
        end < '@ALLOWED@'
    end
    if test -n "$list_text"; and test "x$list_text" = "x$allowed_text"
        set --global __speed_control read-both
    end
end
"#;

/// PowerShell's control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PWSH_CONTROL = '…';
/// ```
const PWSH_CONTROL: &str = r#"
function global:__speed_read_whole([string]$file) {
  $bytes = [System.IO.File]::ReadAllBytes($file)
  if ([System.Array]::IndexOf($bytes, [byte]0) -ge 0) { return '' }
  $null = [System.Text.Encoding]::UTF8.GetString($bytes)
  return [System.Convert]::ToBase64String($bytes)
}
function global:prompt {
  $list_key = ''
  $allowed_key = ''
  if ([System.IO.File]::Exists('@LIST@')) { $list_key = __speed_read_whole '@LIST@' }
  if ([System.IO.File]::Exists('@ALLOWED@')) { $allowed_key = __speed_read_whole '@ALLOWED@' }
  if ($list_key -ne '' -and $list_key -ceq $allowed_key) { $global:__speed_control = 'read-both' }
  return ''
}
"#;

/// What:
/// The start-file text of a control shell that does the same file work a prompt refresh cannot avoid:
/// it checks the checkout's list and its allowed copy and reads both in one piece with the shell's own builtins,
/// as the hook's read of them does.
/// Why:
/// A control that only runs typed no-op lines pays no file call,
/// so a machine where file calls cost more than on the measuring computer made the hook's ratio rise
/// with no change to the hook.
/// Giving the control the same file calls keeps the ratio about the hook's own work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function promptControl(fixture: Fixture, shell: string): string { ... }
/// ```
fn prompt_control(
    fixture: &shell_hooks::Fixture,
    shell: &str,
) -> String {
    let list: String = fixture
        .project
        .join(".chromapm")
        .join("environment.list")
        .display()
        .to_string();
    let allowed: String = shell_hooks::allowed_file(&fixture.state, &fixture.project)
        .display()
        .to_string();
    let template: &str = match shell {
        "bash" => BASH_CONTROL,
        "zsh" => ZSH_CONTROL,
        "fish" => FISH_CONTROL,
        _ => PWSH_CONTROL,
    };
    return template
        .replace("@LIST@", &list)
        .replace("@ALLOWED@", &allowed);
}

/// What:
/// Times the interactive shell with and without the hook on the same typed lines,
/// in alternating order,
/// starting in the checkout.
/// Why:
/// The prompt refresh's cost is the difference between the two totals,
/// and the control does the same list and allowed-copy file reads the hook cannot avoid.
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
    let mut commands: String = format!("{}\n", shell_hooks::noop_line(shell)).repeat(PROMPT_LINES);
    commands.push_str(ASK_THE_CONTROL);
    let control: String = prompt_control(fixture, shell);
    let mut control_times: Vec<Duration> = Vec::new();
    let mut hook_times: Vec<Duration> = Vec::new();
    for round in 0..ROUNDS {
        let arms: [bool; 2] = if round % 2 == 0 {
            [false, true]
        } else {
            [true, false]
        };
        for with_hook in arms {
            let prelude: &str = if with_hook { "" } else { &control };
            let started = Instant::now();
            let output: String = shell_hooks::run_shell_arm_from(
                fixture,
                shell,
                &fixture.project,
                &[],
                prelude,
                &commands,
                with_hook,
            );
            let took: Duration = started.elapsed();
            if with_hook {
                hook_times.push(took);
                continue;
            }
            assert!(
                output.contains(READ_BOTH),
                "{shell}'s control did not read the list and its allowed copy whole:\n{output}"
            );
            control_times.push(took);
        }
    }
    return (median(&control_times), median(&hook_times));
}

/// What:
/// Writes what no hook can avoid on a visit,
/// in the words of one shell:
/// it goes in,
/// reads the list and its allowed copy in one piece each,
/// sets the PATH worked out before,
/// and on the way out sets the old one.
/// Why:
/// A bare `cd` takes some millionths of a second,
/// so a comparison with it says nothing about how well the hook does its work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unavoidable(fixture: Fixture, shell: string): string {
///   return `long=…\nshort=$PATH\n` + `cd project; read list; read allowed; PATH=$long; cd outside; PATH=$short\n`.repeat(VISITS);
/// }
/// ```
fn unavoidable(
    fixture: &shell_hooks::Fixture,
    shell: &str,
) -> String {
    let project: String = fixture.project.display().to_string();
    let outside: String = fixture.outside.display().to_string();
    let list: String = format!("{project}/.chromapm/environment.list");
    let allowed: String = shell_hooks::allowed_file(&fixture.state, &fixture.project)
        .display()
        .to_string();
    let mut long: String = shell_hooks::base_path(fixture);
    for line in list_of_a_large_checkout().lines() {
        long.push_str(&format!(":{project}/{line}"));
    }
    let (start, read_both, set_long, set_short): (String, String, &str, &str) = match shell {
        "bash" => (
            format!("long='{long}'\nshort=$PATH\n"),
            format!("IFS= read -r -d '' one < '{list}'\nIFS= read -r -d '' two < '{allowed}'\n"),
            "PATH=$long\n",
            "PATH=$short\n",
        ),
        "zsh" => (
            format!("zmodload zsh/system\nlong='{long}'\nshort=$PATH\n"),
            format!("sysread -s 65536 one < '{list}'\nsysread -s 65536 two < '{allowed}'\n"),
            "PATH=$long\n",
            "PATH=$short\n",
        ),
        "pwsh" => (
            format!("$long = '{long}'\n$short = $env:PATH\n"),
            format!(
                "$null = [System.IO.File]::ReadAllBytes('{list}')\n$null = [System.IO.File]::ReadAllBytes('{allowed}')\n"
            ),
            "$env:PATH = $long\n",
            "$env:PATH = $short\n",
        ),
        _ => (
            format!("set --global long (string split : -- '{long}')\nset --global short $PATH\n"),
            format!("read -z one < '{list}'\nread -z two < '{allowed}'\n"),
            "set --global --export PATH $long\n",
            "set --global --export PATH $short\n",
        ),
    };
    let visit: String = format!("cd '{project}'\n{read_both}{set_long}cd '{outside}'\n{set_short}");
    return format!("{start}{}true\n", visit.repeat(VISITS));
}

/// What:
/// Times one non-interactive shell that visits the checkout with the hook,
/// and one that does only what no hook can avoid,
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
    for _ in 0..VISITS {
        body.push_str(&format!("cd '{project}'\ncd '{outside}'\n"));
    }
    let hook_text: String = shell_hooks::hook_text(shell);
    let extension: &str = if shell == "pwsh" { "ps1" } else { shell };
    let hook_script: PathBuf = fixture
        .directory
        .path()
        .join(format!("cd-hook.{extension}"));
    let control_script: PathBuf = fixture
        .directory
        .path()
        .join(format!("cd-control.{extension}"));
    fs::write(&hook_script, format!("{hook_text}\n{body}")).expect("write the hook script");
    fs::write(&control_script, unavoidable(fixture, shell)).expect("write the control script");
    let shell_program: String = if shell == "pwsh" {
        shell_hooks::pwsh_binary()
    } else {
        shell_hooks::program_path(shell)
    };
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
            "pwsh" => (
                &shell_program,
                vec![
                    "-NoLogo".to_string(),
                    "-NoProfile".to_string(),
                    "-File".to_string(),
                    script.display().to_string(),
                ],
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
///   expect(ch / cc).toBeLessThanOrEqual(VISIT_MOST_TIMES);
/// }
/// ```
#[test]
fn the_hooks_stay_fast_on_a_prompt_and_a_cd() {
    let fixture = shell_hooks::fixture(&list_of_a_large_checkout(), true);
    for shell in SHELLS {
        let (prompt_control, prompt_hook): (Duration, Duration) = prompt_times(&fixture, shell);
        let prompt_ratio: f64 =
            prompt_hook.as_secs_f64() / prompt_control.as_secs_f64().max(f64::EPSILON);
        let prompt_extra_microseconds: f64 =
            (prompt_hook.as_secs_f64() - prompt_control.as_secs_f64()) * 1_000_000.0
                / PROMPT_LINES as f64;
        let (cd_control, cd_hook): (Duration, Duration) = cd_times(&fixture, shell);
        let cd_ratio: f64 = cd_hook.as_secs_f64() / cd_control.as_secs_f64().max(f64::EPSILON);
        let cd_extra_microseconds: f64 =
            (cd_hook.as_secs_f64() - cd_control.as_secs_f64()) * 1_000_000.0 / VISITS as f64;
        println!(
            "SPEED {shell}: prompt control {:.3} ms, hook {:.3} ms, extra {:.1} us per prompt, ratio {:.2}; visits without what can be avoided {:.3} ms, hook {:.3} ms, extra {:.1} us per visit, ratio {:.2}",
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
            cd_ratio <= VISIT_MOST_TIMES,
            "{shell}: visits with the hook took {cd_ratio:.2} times what no hook can avoid"
        );
    }
}

/// What:
/// Visits to a checkout start no other process in bash and zsh.
/// `times` is built into both and prints two lines:
/// how long the shell itself worked,
/// and how long everything it started did.
/// Why:
/// Even a copy of the shell itself takes longer than all the rest of a visit to a small checkout,
/// and a comparison of times is too coarse to see one.
/// fish has no `times`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [, before, , after] = run(shell, `${hook}\ntimes\n${visits}times\n`).split('\n');
/// expect(after).toBe(before);
/// ```
#[test]
fn a_visit_starts_no_other_process() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    let project: String = fs::canonicalize(&fixture.project)
        .expect("resolve the checkout")
        .display()
        .to_string();
    let outside: String = fixture.outside.display().to_string();
    let visits: String = format!("cd '{project}'\ncd '{outside}'\n").repeat(VISITS * 5);
    for (shell, option) in [("bash", "--norc"), ("zsh", "-f")] {
        let script: PathBuf = fixture.directory.path().join(format!("no-process.{shell}"));
        let hook: String = shell_hooks::hook_text(shell);
        fs::write(&script, format!("{hook}\ntimes\n{visits}times\n")).expect("write the script");
        let answer = Command::new(shell_hooks::program_path(shell))
            .env_clear()
            .env("HOME", &fixture.home)
            .env("XDG_STATE_HOME", &fixture.state)
            .env("PATH", shell_hooks::base_path(&fixture))
            .arg(option)
            .arg(&script)
            .current_dir(&fixture.outside)
            .output()
            .expect("run the visits");
        let printed: String = String::from_utf8_lossy(&answer.stdout).into_owned();
        let lines: Vec<&str> = printed.lines().collect();
        assert_eq!(
            lines.len(),
            4,
            "{shell}: times printed something else:\n{printed}"
        );
        assert_eq!(
            lines[1], lines[3],
            "{shell}: the visits started something that took time:\n{printed}"
        );
    }
}
