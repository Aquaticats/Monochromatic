//! What:
//! Compares the processor time of cds inside a project and outside of it with the same cds and no check.
//! Why:
//! The design says a prompt without a change starts no program,
//! and a cd inside a project or outside of every project asks nothing.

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

use common::{
    World,
    folder,
    world,
    write_project,
};

const ALLOWED: &str = r#"{
  "allowed": [
    { "name": ["HCLOUD_LOCATION"], "value": ["[a-z]{3}[0-9]"], "in": ["~/work/.*"] }
  ]
}"#;

const CHECKS: usize = 100;

/// What:
/// Runs one bash script and returns the processor time it and its children used.
/// Why:
/// Processor time is what the cd check adds,
/// while the clock on a busy computer adds waits.
fn processor_time_of_a_script(
    world: &World,
    script: &str,
) -> Duration {
    let mut command = Command::new("bash");
    command.arg("--noprofile");
    command.arg("--norc");
    command.arg("-c");
    command.arg(script);
    command.current_dir(&world.home);
    command.env_clear();
    command.env("HOME", &world.home);
    command.env("XDG_CONFIG_HOME", world.home.join(".config"));
    command.env("XDG_STATE_HOME", world.home.join("state"));
    command.env("PATH", format!("{}:/usr/bin:/bin", world.bin.display()));
    command.env("LANG", "C.UTF-8");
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
/// The subject runs the hook's check and the control does the same cds without it.
struct WithAndWithoutChecks<'a> {
    /// The world both arms run in.
    world: &'a World,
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
        return processor_time_of_a_script(self.world, script);
    }
}

/// What:
/// The two scripts for cds between two folders.
/// Why:
/// Both arms load the hook and start the program once,
/// and the control replaces the folder and file check with a refusal to ask.
fn scripts_between(
    first: &Path,
    second: &Path,
) -> (String, String) {
    let first_text: String = first.display().to_string();
    let second_text: String = second.display().to_string();
    let subject: String = format!(
        "eval \"$(folder-variables hook bash)\"\ncd {first_text} || exit 1\nfor ((__i = 0; __i < {CHECKS}; __i++)); do cd {second_text} || exit 1; cd {first_text} || exit 1; done\n"
    );
    let control: String = format!(
        "eval \"$(folder-variables hook bash)\"\n__folder_variables_changed() {{ return 1; }}\ncommand folder-variables apply --shell=bash --folder \"$PWD\" > /dev/null 2>&1\nfor ((__i = 0; __i < {CHECKS}; __i++)); do cd {second_text} || exit 1; cd {first_text} || exit 1; done\n"
    );
    return (subject, control);
}

#[test]
fn a_cd_inside_and_outside_a_project_costs_little_beside_the_same_cds_without_checks() {
    let world: World = world(Some(ALLOWED));
    let project: PathBuf = folder(&world, "work/proj");
    write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
    let project_first: PathBuf = folder(&world, "work/proj/first");
    let project_second: PathBuf = folder(&world, "work/proj/second");
    let outside_first: PathBuf = folder(&world, "elsewhere/first");
    let outside_second: PathBuf = folder(&world, "elsewhere/second");
    let (inside_subject, inside_control) = scripts_between(&project_first, &project_second);
    let (outside_subject, outside_control) = scripts_between(&outside_first, &outside_second);
    for (name, subject, control, most) in [
        (
            "cd between two folders inside a project in bash",
            inside_subject,
            inside_control,
            4.5,
        ),
        (
            "cd between two folders outside every project in bash",
            outside_subject,
            outside_control,
            4.5,
        ),
    ] {
        let mut programs = WithAndWithoutChecks {
            world: &world,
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
                // Measured on 2026-12-27 on this machine under host load: inside a project the subject took 2.961 times the control, outside every project 3.144 times.
                most_times: most,
                most_control_spread: 1.5,
            },
        );
        judged.expect_within(name);
    }
}
