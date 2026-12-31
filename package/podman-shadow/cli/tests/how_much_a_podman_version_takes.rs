//! What:
//! Measures one ordinary `podman --version` and one `podman run` that can leave something behind through the shadow
//! against the same fake podman without it,
//! in turns of the processor time each run and its waited-for children use.
//! Why:
//! The brief asks how much longer an ordinary call gets;
//! the comparison takes turns so host load moves both arms together.

use monochromatic_empty_home as _;

#[path = "support/world.rs"]
mod world;

use std::process::Command;
use std::process::Stdio;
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

use crate::world::{
    World,
    make_world,
    shadow_command,
};

const TURNS: usize = 20;
const TURNS_AT_MOST: usize = 60;
const MOST_SPREAD_OF_CONTROL: f64 = 1.25;
/// One and a half times the highest of three measured ratios,
/// rounded up to a hundredth.
/// Measured on 2026-12-27 on this machine under host load,
/// in turns of processor time:
/// 1.680,
/// 1.817 and 1.738 for the shadowed `podman --version` against the same fake podman without it.
const MOST_TIMES_WITH_SHADOW: f64 = 2.73;
/// One and a half times the highest ratio measured on unchanged code for a call that can leave something behind,
/// rounded up to a hundredth.
/// Measured 2026-12-27 on this machine under host load,
/// in turns of processor time:
/// 2.896,
/// 3.163 and 2.997 for the shadowed `podman run` against the same fake podman without it.
const MOST_TIMES_WITH_SHADOW_FOR_A_RUN: f64 = 4.75;
/// The arguments of a `podman` call that can leave a container behind.
const RUN_ARGUMENTS: [&str; 3] = ["run", "alpine", "true"];

/// Starts one program,
/// waits for it and answers the processor time it used.
fn processor_time_of_a_turn(command: &mut Command) -> Duration {
    let mut child = command
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start a turn's program");
    let pid: i32 = i32::try_from(child.id()).expect("the process number fits a C integer");
    let mut status: libc::c_int = 0;
    let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
    let waited = unsafe { libc::wait4(pid, &mut status, 0, &mut usage) };
    assert_eq!(
        waited,
        pid,
        "wait4 failed: {}",
        std::io::Error::last_os_error()
    );
    let succeeded: bool = libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0;
    assert!(succeeded, "the program ended with status {status}");
    let _ = child.wait();
    let seconds: u64 = usage.ru_utime.tv_sec as u64 + usage.ru_stime.tv_sec as u64;
    let microseconds: i64 = usage.ru_utime.tv_usec + usage.ru_stime.tv_usec;
    let nanoseconds: u32 =
        u32::try_from(microseconds * 1_000).expect("microseconds fit in a u32 of nanoseconds");
    return Duration::new(seconds, nanoseconds);
}

/// The two sides that take turns:
/// the shadowed call and the fake podman itself.
struct WithAndWithoutShadow {
    world: World,
    arguments: &'static [&'static str],
}

impl TimeASide for WithAndWithoutShadow {
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        if side == Side::Subject {
            let mut command: Command = shadow_command(&self.world, self.arguments);
            return processor_time_of_a_turn(&mut command);
        }
        let mut command: Command = Command::new(self.world.fake_directory.join("podman"));
        command.args(self.arguments);
        command.current_dir(&self.world.workspace);
        command.env_clear();
        command.env("PATH", world::search_path(&self.world));
        command.env("HOME", &self.world.home);
        command.env("XDG_RUNTIME_DIR", &self.world.runtime);
        return processor_time_of_a_turn(&mut command);
    }
}

#[test]
fn an_ordinary_podman_version_costs_little_beside_the_real_program() {
    let world: World = make_world();
    let positive = shadow_command(&world, &["--version"])
        .output()
        .expect("start the shadow once");
    assert_eq!(positive.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&positive.stdout).starts_with(world::FAKE_MARKER),
        "positive control did not reach the fake podman"
    );
    let mut programs: WithAndWithoutShadow = WithAndWithoutShadow {
        world,
        arguments: &["--version"],
    };
    compare_two_programs(
        &mut programs,
        Rounds {
            warm_up: 2,
            at_least: TURNS,
            at_most: TURNS_AT_MOST,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times: MOST_TIMES_WITH_SHADOW,
            most_control_spread: MOST_SPREAD_OF_CONTROL,
        },
    )
    .expect_within("speed: podman --version through the shadow against podman without it");
}

#[test]
fn a_podman_run_that_can_leave_something_behind_costs_little_beside_the_real_program() {
    let world: World = make_world();
    let positive = shadow_command(&world, &RUN_ARGUMENTS)
        .output()
        .expect("start the shadow once");
    assert_eq!(positive.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&positive.stdout).starts_with(world::FAKE_MARKER),
        "positive control did not reach the fake podman"
    );
    let mut programs: WithAndWithoutShadow = WithAndWithoutShadow {
        world,
        arguments: &RUN_ARGUMENTS,
    };
    compare_two_programs(
        &mut programs,
        Rounds {
            warm_up: 2,
            at_least: TURNS,
            at_most: TURNS_AT_MOST,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times: MOST_TIMES_WITH_SHADOW_FOR_A_RUN,
            most_control_spread: MOST_SPREAD_OF_CONTROL,
        },
    )
    .expect_within("speed: podman run through the shadow against podman without it");
}
