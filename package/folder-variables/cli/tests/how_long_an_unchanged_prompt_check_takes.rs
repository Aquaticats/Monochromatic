//! What:
//! Compares the processor time of checks on an unchanged prompt,
//! in bash with starting the smallest program as often,
//! and in PowerShell with the same shell without the checks.
//! Why:
//! The design says a prompt without a change starts no program;
//! this measures that each check stays a few builtin tests and no program start.

use monochromatic_empty_home as _;

mod common;

use std::fs;
use std::path::PathBuf;
use std::process::{
    Command,
    Stdio,
};
use std::time::Duration;

use monochromatic_speed_comparison_in_turns::comparing_two_programs::{
    Rounds,
    Side,
    TimeASide,
    compare_two_programs,
};
use monochromatic_speed_comparison_in_turns::judging_the_turns::{
    Bounds,
    Figure,
};

use common::starting_the_smallest_program::{
    MOST_OF_A_PROGRAM_START,
    words_that_start_the_smallest_program,
};
use common::{
    World,
    folder,
    log_starts,
    pwsh_binary,
    world,
    write_project,
};
use folder_variables::shells::Shell;

const ALLOWED: &str = r#"{
  "allowed": [
    { "name": ["HCLOUD_LOCATION"], "value": ["[a-z]{3}[0-9]"], "in": ["~/work/.*"] }
  ]
}"#;

const CHECKS: usize = 100;

/// What:
/// Runs one shell's script and returns the processor time it and its children used.
/// Why:
/// Processor time is what a prompt check adds,
/// while the clock on a busy computer adds waits.
fn processor_time_of_a_turn(
    world: &World,
    shell: Shell,
    project: &PathBuf,
    with_checks: bool,
) -> Duration {
    let mut command: Command = match shell {
        Shell::Bash => {
            let repeat: String = if with_checks {
                "__folder_variables_ask".to_string()
            } else {
                words_that_start_the_smallest_program()
            };
            let script: String = format!(
                "eval \"$(folder-variables init bash)\"\nfor ((__i = 0; __i < {CHECKS}; __i++)); do {repeat}; done\n"
            );
            let mut command = Command::new("bash");
            command.arg("--noprofile");
            command.arg("--norc");
            command.arg("-c");
            command.arg(&script);
            command
        }
        Shell::Pwsh => {
            let repeat: &str = if with_checks {
                "$null = __folder_variables_ask"
            } else {
                "$null = 1"
            };
            let script: String = format!(
                "Invoke-Expression ((& folder-variables init pwsh) -join [Environment]::NewLine)\nfor ($__i = 0; $__i -lt {CHECKS}; $__i++) {{ {repeat} }}\n"
            );
            let mut command = Command::new(pwsh_binary());
            command.arg("-NoLogo");
            command.arg("-NoProfile");
            command.arg("-Command");
            command.arg(&script);
            command
        }
        other => panic!("the unchanged prompt speed test has no runner for {other:?}"),
    };
    command.current_dir(project);
    command.env_clear();
    command.env("HOME", &world.home);
    command.env("XDG_CONFIG_HOME", world.home.join(".config"));
    command.env("XDG_STATE_HOME", world.home.join("state"));
    command.env("PATH", format!("{}:/usr/bin:/bin", world.bin.display()));
    command.env("LANG", "C.UTF-8");
    command.env("POWERSHELL_TELEMETRY_OPTOUT", "1");
    command.env("POWERSHELL_UPDATECHECK", "Off");
    command.stdout(Stdio::null());
    command.stderr(Stdio::null());
    let mut child = command.spawn().expect("start one turn's shell");
    let pid: i32 = i32::try_from(child.id()).expect("process id fits");
    let mut status: libc::c_int = 0;
    let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
    let waited = unsafe { libc::wait4(pid, &mut status, 0, &mut usage) };
    assert_eq!(
        waited,
        pid,
        "wait4 failed: {}",
        std::io::Error::last_os_error()
    );
    assert!(
        libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0,
        "the shell ended with status {status}"
    );
    let _ = child.wait();
    let seconds: u64 = usage.ru_utime.tv_sec as u64 + usage.ru_stime.tv_sec as u64;
    let micros: i64 = usage.ru_utime.tv_usec + usage.ru_stime.tv_usec;
    let nanos: u32 = u32::try_from(micros * 1_000).expect("microseconds fit");
    return Duration::new(seconds, nanos);
}

/// What:
/// The two sides that take turns.
/// Why:
/// The subject repeats the unchanged prompt check.
/// The control starts the smallest program as often in bash,
/// and only loops in PowerShell.
struct WithAndWithoutChecks {
    /// The world both arms run in.
    world: World,
    /// The shell whose script both arms run.
    shell: Shell,
    /// The project folder both arms stand in.
    project: PathBuf,
}

impl TimeASide for WithAndWithoutChecks {
    /// Runs one arm of the comparison.
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        return processor_time_of_a_turn(
            &self.world,
            self.shell,
            &self.project,
            side == Side::Subject,
        );
    }
}

#[test]
fn an_unchanged_prompt_check_costs_less_than_starting_a_program() {
    let world: World = world(Some(ALLOWED));
    let project: PathBuf = folder(&world, "work/proj");
    write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
    let log: PathBuf = log_starts(&world);
    let positive = Command::new("bash")
        .arg("--noprofile")
        .arg("--norc")
        .arg("-c")
        .arg("eval \"$(folder-variables init bash)\"; __folder_variables_ask")
        .current_dir(&project)
        .env_clear()
        .env("HOME", &world.home)
        .env("XDG_CONFIG_HOME", world.home.join(".config"))
        .env("XDG_STATE_HOME", world.home.join("state"))
        .env("PATH", format!("{}:/usr/bin:/bin", world.bin.display()))
        .status()
        .expect("run the positive control");
    assert!(positive.success());
    let started_once: usize = fs::read_to_string(&log)
        .map(|text| return text.lines().count())
        .unwrap_or(0);
    assert!(
        started_once >= 2,
        "the hook and its first apply did not start the program: {started_once}"
    );
    let mut programs = WithAndWithoutChecks {
        world,
        shell: Shell::Bash,
        project,
    };
    let judged = compare_two_programs(
        &mut programs,
        Rounds {
            warm_up: 1,
            at_least: 5,
            at_most: 15,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times: MOST_OF_A_PROGRAM_START,
            most_control_spread: 1.5,
        },
    );
    judged.expect_within("unchanged prompt check in bash");
}

#[test]
fn an_unchanged_prompt_check_costs_little_beside_a_plain_shell_loop_in_pwsh() {
    let world: World = world(Some(ALLOWED));
    let project: PathBuf = folder(&world, "work/proj");
    write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
    let log: PathBuf = log_starts(&world);
    let positive = Command::new(pwsh_binary())
        .arg("-NoLogo")
        .arg("-NoProfile")
        .arg("-Command")
        .arg("Invoke-Expression ((& folder-variables init pwsh) -join [Environment]::NewLine); $null = __folder_variables_ask")
        .current_dir(&project)
        .env_clear()
        .env("HOME", &world.home)
        .env("XDG_CONFIG_HOME", world.home.join(".config"))
        .env("XDG_STATE_HOME", world.home.join("state"))
        .env("PATH", format!("{}:/usr/bin:/bin", world.bin.display()))
        .env("LANG", "C.UTF-8")
        .env("POWERSHELL_TELEMETRY_OPTOUT", "1")
        .env("POWERSHELL_UPDATECHECK", "Off")
        .status()
        .expect("run the positive control in pwsh");
    assert!(positive.success());
    let started_once: usize = std::fs::read_to_string(&log)
        .map(|text| return text.lines().count())
        .unwrap_or(0);
    assert!(
        started_once >= 2,
        "the pwsh hook and its first apply did not start the program: {started_once}"
    );
    let mut programs = WithAndWithoutChecks {
        world,
        shell: Shell::Pwsh,
        project,
    };
    let judged = compare_two_programs(
        &mut programs,
        Rounds {
            warm_up: 1,
            at_least: 5,
            at_most: 15,
        },
        Bounds {
            figure: Figure::NearFastest,
            // Measured on 2026-12-27 on this machine under host load: the subject took 1.14 times the control.
            most_times: 1.7,
            most_control_spread: 1.5,
        },
    );
    judged.expect_within("unchanged prompt check in pwsh");
}
