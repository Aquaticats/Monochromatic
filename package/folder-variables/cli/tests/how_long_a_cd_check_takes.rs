//! What:
//! Compares the processor time of cds inside a project and outside of it with the same cds and no check:
//! in bash the control starts the smallest program in place of the check,
//! in PowerShell it does nothing there.
//! Why:
//! The design says a prompt without a change starts no program,
//! and a cd inside a project or outside of every project asks nothing.

use monochromatic_empty_home as _;

mod common;

use std::path::{
    Path,
    PathBuf,
};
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
    pwsh_binary,
    pwsh_quote,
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
/// Processor time is what the cd check adds,
/// while the clock on a busy computer adds waits.
fn processor_time_of_a_script(
    world: &World,
    shell: Shell,
    script: &str,
) -> Duration {
    let mut command: Command = match shell {
        Shell::Bash => {
            let mut command = Command::new("bash");
            command.arg("--noprofile");
            command.arg("--norc");
            command.arg("-c");
            command.arg(script);
            command
        }
        Shell::Pwsh => {
            let mut command = Command::new(pwsh_binary());
            command.arg("-NoLogo");
            command.arg("-NoProfile");
            command.arg("-Command");
            command.arg(script);
            command
        }
        other => panic!("the cd check speed test has no runner for {other:?}"),
    };
    command.current_dir(&world.home);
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
/// One side of a comparison.
/// Why:
/// The subject runs the hook's check,
/// and the control does the same cds without it.
struct WithAndWithoutChecks<'a> {
    /// The world both arms run in.
    world: &'a World,
    /// The shell whose scripts both arms run.
    shell: Shell,
    /// The script the subject runs.
    subject: String,
    /// The script the control runs.
    control: String,
}

impl TimeASide for WithAndWithoutChecks<'_> {
    /// Runs one arm of the comparison.
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        let script: &str = if side == Side::Subject {
            &self.subject
        } else {
            &self.control
        };
        return processor_time_of_a_script(self.world, self.shell, script);
    }
}

/// What:
/// The two scripts for cds between two folders in a shell.
/// Why:
/// Both arms load the hook and start the program once,
/// and the control replaces the folder and file check with a refusal to ask,
/// which in bash starts the smallest program first.
fn scripts_between(
    shell: Shell,
    first: &Path,
    second: &Path,
) -> (String, String) {
    let first_text: String = first.display().to_string();
    let second_text: String = second.display().to_string();
    return match shell {
        Shell::Bash => {
            let subject: String = format!(
                "eval \"$(folder-variables init bash)\"\ncd {first_text} || exit 1\nfor ((__i = 0; __i < {CHECKS}; __i++)); do cd {second_text} || exit 1; cd {first_text} || exit 1; done\n"
            );
            let start: String = words_that_start_the_smallest_program();
            let control: String = format!(
                "eval \"$(folder-variables init bash)\"\n__folder_variables_changed() {{ {start}; return 1; }}\ncommand folder-variables apply --shell=bash --folder \"$PWD\" > /dev/null 2>&1\nfor ((__i = 0; __i < {CHECKS}; __i++)); do cd {second_text} || exit 1; cd {first_text} || exit 1; done\n"
            );
            (subject, control)
        }
        Shell::Pwsh => {
            let first_quoted: String = pwsh_quote(&first_text);
            let second_quoted: String = pwsh_quote(&second_text);
            let subject: String = format!(
                "Invoke-Expression ((& folder-variables init pwsh) -join [Environment]::NewLine)\nSet-Location {first_quoted}\nfor ($__i = 0; $__i -lt {CHECKS}; $__i++) {{ Set-Location {second_quoted}; Set-Location {first_quoted} }}\n"
            );
            let control: String = format!(
                "Invoke-Expression ((& folder-variables init pwsh) -join [Environment]::NewLine)\nfunction global:__folder_variables_changed {{ return $false }}\nSet-Location {first_quoted}\n& folder-variables apply --shell pwsh --folder \"$PWD\" > $null 2>&1\nfor ($__i = 0; $__i -lt {CHECKS}; $__i++) {{ Set-Location {second_quoted}; Set-Location {first_quoted} }}\n"
            );
            (subject, control)
        }
        other => panic!("the cd check speed test has no scripts for {other:?}"),
    };
}

/// What:
/// The folders two cds go between,
/// inside a project and outside of every project.
/// Why:
/// Each shell's test does the same cds.
struct PlacesToCdBetween {
    /// Two folders of one project.
    inside: (PathBuf, PathBuf),
    /// Two folders with no project file above them.
    outside: (PathBuf, PathBuf),
}

/// What:
/// Makes the project and the four folders.
/// Why:
/// The hook looks for a project file upwards from each of them.
fn places_to_cd_between(world: &World) -> PlacesToCdBetween {
    let project: PathBuf = folder(world, "work/proj");
    write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
    return PlacesToCdBetween {
        inside: (
            folder(world, "work/proj/first"),
            folder(world, "work/proj/second"),
        ),
        outside: (
            folder(world, "elsewhere/first"),
            folder(world, "elsewhere/second"),
        ),
    };
}

/// What:
/// Times the cds between two folders with the check in turns with their control,
/// and stops the test when they take more than `most_times` what the control takes.
/// Why:
/// Both shells and both places are judged in the same way.
fn expect_cds_within(
    world: &World,
    shell: Shell,
    between: &(PathBuf, PathBuf),
    most_times: f64,
    what: &str,
) {
    let (subject, control) = scripts_between(shell, &between.0, &between.1);
    let mut programs = WithAndWithoutChecks {
        world,
        shell,
        subject,
        control,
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
            most_times,
            most_control_spread: 1.5,
        },
    );
    judged.expect_within(what);
}

#[test]
fn the_check_of_a_cd_costs_less_than_starting_a_program() {
    let world: World = world(Some(ALLOWED));
    let places: PlacesToCdBetween = places_to_cd_between(&world);
    expect_cds_within(
        &world,
        Shell::Bash,
        &places.inside,
        MOST_OF_A_PROGRAM_START,
        "cd between two folders inside a project in bash",
    );
    expect_cds_within(
        &world,
        Shell::Bash,
        &places.outside,
        MOST_OF_A_PROGRAM_START,
        "cd between two folders outside every project in bash",
    );
}

#[test]
fn a_cd_costs_little_beside_the_same_cd_without_the_check_in_pwsh() {
    let world: World = world(Some(ALLOWED));
    let places: PlacesToCdBetween = places_to_cd_between(&world);
    expect_cds_within(
        &world,
        Shell::Pwsh,
        &places.inside,
        // Measured on 2026-12-27 on this machine under host load: the subject took 1.14 to 1.18 times the control.
        1.7,
        "cd between two folders inside a project in pwsh",
    );
    expect_cds_within(
        &world,
        Shell::Pwsh,
        &places.outside,
        // Measured on 2026-12-27 on this machine under host load: the subject took 1.06 times the control.
        1.7,
        "cd between two folders outside every project in pwsh",
    );
}
