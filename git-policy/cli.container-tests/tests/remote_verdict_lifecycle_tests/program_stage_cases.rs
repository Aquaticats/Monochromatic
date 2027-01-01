//! The rented gate's stages that run beside each other:
//! they end in every order,
//! each is printed in one piece,
//! and a red one,
//! one that never began and one that never ended each make the gate red.

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::mpsc::{
    Receiver,
    Sender,
    channel,
};
use std::time::Duration;

use git_policy_cli_container_tests::remote_verdict_error::RemoteVerdictError;
use git_policy_cli_container_tests::remote_verdict_program::{
    GateProgramEnvironment,
    run_the_gate_program,
};
use git_policy_cli_container_tests::remote_verdict_stages::StageEnd;

use crate::remote_verdict_support::{
    FakeProgram,
    RecordingConsole,
    StageScript,
    answered,
    scratch_dir,
};

/// How long a stand-in stage waits to be let go before it gives up,
/// which only a gate that runs its stages one after another reaches.
const HELD_STAGE_DEADLINE: Duration = Duration::from_secs(10);

/// The three stages that run on threads,
/// as the stand-ins and the stage lines name them.
const ROLES: [(&str, &str); 3] = [
    ("controls", "pid-namespace controls"),
    ("suite", "suite"),
    ("clippy", "clippy"),
];

fn run_program(
    program: &FakeProgram,
    console: &mut RecordingConsole,
) -> Result<i32, RemoteVerdictError> {
    let scratch = scratch_dir("program-stages");
    let environment = GateProgramEnvironment {
        image_tag: None,
        suite_partition: None,
        suite_test_list_file: None,
        run_pid_namespace_controls: true,
        run_suite: true,
        run_clippy: true,
    };
    let crate_directory = scratch_dir("program-stages-crate");
    return run_the_gate_program(
        program,
        &environment,
        crate_directory.path(),
        scratch.path(),
        console,
    );
}

fn new_console() -> RecordingConsole {
    return RecordingConsole::new(Vec::new(), 0);
}

/// Where in the printed lines one line stands.
fn place_of(
    console: &RecordingConsole,
    wanted: &str,
) -> usize {
    return console
        .stdout
        .iter()
        .position(|line| return line == wanted)
        .unwrap_or_else(|| panic!("no line {wanted:?} in {:#?}", console.stdout));
}

/// Stand-ins that end in the order given:
/// each is let go when the gate has printed the stage line of the one before it,
/// so a stage can only end first when it really runs while the others are still running.
fn stages_ending_in(order: [usize; 3]) -> (StageScript, RecordingConsole) {
    let mut releases: Vec<Sender<()>> = Vec::new();
    let mut held: Vec<Mutex<Receiver<()>>> = Vec::new();
    for _role in ROLES {
        let (release, waiting) = channel::<()>();
        releases.push(release);
        held.push(Mutex::new(waiting));
    }
    releases[order[0]]
        .send(())
        .expect("the first stage is let go");
    let script: StageScript = Arc::new(move |role: &'static str| {
        let at: usize = ROLES
            .iter()
            .position(|(known, _)| return *known == role)
            .expect("a known stage");
        let let_go = held[at]
            .lock()
            .expect("one stand-in per stage")
            .recv_timeout(HELD_STAGE_DEADLINE);
        let end: StageEnd = match let_go {
            Ok(()) => StageEnd::Status(0),
            Err(_) => StageEnd::NoStatus(String::from("never let go")),
        };
        // Each stage takes its own time: two, three and four seconds.
        let milliseconds: i64 = 2_000 + 1_000 * i64::try_from(at).expect("small");
        return answered(
            end,
            format!("{role} first line\n{role} failing test name\n").as_str(),
            format!("{role} on standard error\n").as_str(),
            milliseconds,
        );
    });
    let mut console: RecordingConsole = new_console();
    let mut printed: usize = 0;
    console.on_line = Some(Box::new(move |line: &str| {
        if printed + 1 >= order.len() {
            return;
        }
        if line.starts_with(format!("stage {}:", ROLES[order[printed]].1).as_str()) {
            printed += 1;
            releases[order[printed]]
                .send(())
                .expect("the next stage is let go");
        }
    }));
    return (script, console);
}

#[test]
fn stages_that_end_in_every_order_are_each_printed_in_one_piece() {
    let orders: [[usize; 3]; 6] = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    for order in orders {
        let (script, mut console) = stages_ending_in(order);
        let program = FakeProgram {
            stages: Some(script),
            ..Default::default()
        };
        let status: i32 = run_program(&program, &mut console).expect("program returns");
        assert_eq!(status, 0, "{order:?}: {:#?}", console.stdout);
        let mut last_stage_line: usize = 0;
        for at in order {
            let (role, name) = ROLES[at];
            let stage_line: String = format!("stage {name}: {} s, status 0", 2 + at);
            let stage_at: usize = place_of(&console, stage_line.as_str());
            let first: usize = place_of(&console, format!("{role} first line").as_str());
            assert_eq!(
                console.stdout[first + 1],
                format!("{role} failing test name"),
                "{order:?}"
            );
            assert_eq!(first + 2, stage_at, "{order:?}: {:#?}", console.stdout);
            assert!(
                stage_at > last_stage_line,
                "{order:?}: {:#?}",
                console.stdout
            );
            last_stage_line = stage_at;
            assert!(
                console
                    .stderr
                    .contains(&format!("{role} on standard error"))
            );
        }
    }
}

#[test]
fn the_controls_run_while_the_test_image_is_built() {
    let (tell_started, seen) = channel::<()>();
    let started: Mutex<Sender<()>> = Mutex::new(tell_started);
    let script: StageScript = Arc::new(move |role: &'static str| {
        if role == "controls" {
            let _told = started.lock().expect("one controls stage").send(());
        }
        return answered(StageEnd::Status(0), "", "", 1_000);
    });
    let began: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::default();
    let noted = std::rc::Rc::clone(&began);
    let program = FakeProgram {
        stages: Some(script),
        while_building: Some(Box::new(move || {
            noted.set(seen.recv_timeout(HELD_STAGE_DEADLINE).is_ok());
        })),
        ..Default::default()
    };
    let mut console: RecordingConsole = new_console();
    let status: i32 = run_program(&program, &mut console).expect("program returns");
    assert_eq!(status, 0);
    assert!(
        began.get(),
        "the controls did not start before the image was built"
    );
}

/// Stand-ins of which one ends as given and the others pass.
fn one_stage_ending(
    chosen: &'static str,
    end: StageEnd,
) -> StageScript {
    return Arc::new(move |role: &'static str| {
        let ended: StageEnd = if role == chosen {
            end.clone()
        } else {
            StageEnd::Status(0)
        };
        return answered(ended, "", "", 1_000);
    });
}

#[test]
fn one_red_stage_makes_the_gate_red_and_every_stage_still_prints() {
    for (chosen, chosen_name) in ROLES {
        let program = FakeProgram {
            stages: Some(one_stage_ending(chosen, StageEnd::Status(3))),
            ..Default::default()
        };
        let mut console: RecordingConsole = new_console();
        let status: i32 = run_program(&program, &mut console).expect("program returns");
        assert_eq!(status, 1, "{chosen}");
        for (_role, name) in ROLES {
            let ended: i32 = if name == chosen_name { 3 } else { 0 };
            place_of(
                &console,
                format!("stage {name}: 1 s, status {ended}").as_str(),
            );
        }
    }
}

#[test]
fn a_stage_that_never_ends_makes_the_gate_red_with_a_sentence() {
    for (chosen, chosen_name) in ROLES {
        let program = FakeProgram {
            stages: Some(one_stage_ending(
                chosen,
                StageEnd::NoStatus(String::from("it was still running after its bound")),
            )),
            ..Default::default()
        };
        let mut console: RecordingConsole = new_console();
        let status: i32 = run_program(&program, &mut console).expect("program returns");
        assert_eq!(status, 1, "{chosen}");
        place_of(
            &console,
            format!(
                "stage {chosen_name}: 1 s, no status, so this gate is not green: it was still running after its bound"
            )
            .as_str(),
        );
    }
}

#[test]
fn a_stage_whose_thread_panics_is_red_and_does_not_hold_the_gate() {
    let script: StageScript = Arc::new(|role: &'static str| {
        assert!(role != "suite", "a planted panic of the stand-in suite");
        return answered(StageEnd::Status(0), "", "", 1_000);
    });
    let program = FakeProgram {
        stages: Some(script),
        ..Default::default()
    };
    let mut console: RecordingConsole = new_console();
    let status: i32 = run_program(&program, &mut console).expect("program returns");
    assert_eq!(status, 1);
    place_of(
        &console,
        "stage suite: 0 s, no status, so this gate is not green: its thread panicked, and the panic's own message stands on standard error",
    );
    place_of(&console, "stage clippy: 1 s, status 0");
}

#[test]
fn a_clippy_that_cannot_start_is_red_and_the_suite_still_runs() {
    let program = FakeProgram {
        toolchain_refusal: Some(String::from("no locked toolchain")),
        ..Default::default()
    };
    let mut console: RecordingConsole = new_console();
    let status: i32 = run_program(&program, &mut console).expect("program returns");
    assert_eq!(status, 1);
    place_of(&console, "stage suite: 1 s, status 0");
    place_of(
        &console,
        "stage clippy: never began, so this gate is not green: no locked toolchain",
    );
}

#[test]
fn a_prerequisite_that_refuses_still_prints_the_controls_and_names_what_never_began() {
    let program = FakeProgram {
        pull_refusal: Some(String::from("the registry did not answer")),
        ..Default::default()
    };
    let mut console: RecordingConsole = new_console();
    let refusal: RemoteVerdictError =
        run_program(&program, &mut console).expect_err("the refusal is passed on");
    assert_eq!(refusal.message(), "the registry did not answer");
    place_of(&console, "stage pid-namespace controls: 1 s, status 0");
    for name in ["base image", "compile", "suite", "clippy"] {
        place_of(
            &console,
            format!(
                "stage {name}: never began, so this gate is not green: the gate was refused before it: the registry did not answer"
            )
            .as_str(),
        );
    }
}

#[test]
fn a_refused_base_image_is_named_and_so_is_every_stage_after_it() {
    let program = FakeProgram {
        base_refusal: Some(String::from("the base did not build")),
        ..Default::default()
    };
    let mut console: RecordingConsole = new_console();
    let refusal: RemoteVerdictError =
        run_program(&program, &mut console).expect_err("the refusal is passed on");
    assert_eq!(refusal.message(), "the base did not build");
    place_of(
        &console,
        "stage base image: left no base image, so this gate is not green: the base did not build",
    );
    for name in ["compile", "suite", "clippy"] {
        place_of(
            &console,
            format!(
                "stage {name}: never began, so this gate is not green: the gate was refused before it: the base did not build"
            )
            .as_str(),
        );
    }
}

/// The stage a container's job was created for,
/// in the order the jobs were created.
fn jobs_of(program: &FakeProgram) -> Vec<String> {
    return program
        .calls
        .borrow()
        .order
        .iter()
        .filter(|word| return word.ends_with("-job"))
        .cloned()
        .collect();
}

#[test]
fn clippy_waits_for_the_suite_on_a_machine_that_does_not_hold_both() {
    // The stand-in bounds are 4g and 8g.
    for memory in [Some(12 * 1024 * 1024 * 1024 - 1), None] {
        let (release, held) = channel::<()>();
        let waiting: Mutex<Receiver<()>> = Mutex::new(held);
        let ran: Arc<Mutex<Vec<&'static str>>> = Arc::default();
        let noted = Arc::clone(&ran);
        let script: StageScript = Arc::new(move |role: &'static str| {
            if role == "suite" {
                // Held a moment, so that a Clippy started beside it would be noted first.
                let _timeout = waiting
                    .lock()
                    .expect("one suite")
                    .recv_timeout(Duration::from_millis(200));
            }
            noted.lock().expect("the order").push(role);
            return answered(StageEnd::Status(0), "", "", 1_000);
        });
        let program = FakeProgram {
            stages: Some(script),
            memory,
            ..Default::default()
        };
        let mut console: RecordingConsole = new_console();
        let status: i32 = run_program(&program, &mut console).expect("program returns");
        drop(release);
        assert_eq!(status, 0);
        let order: Vec<&str> = ran.lock().expect("the order").clone();
        let suite_at = order.iter().position(|role| return *role == "suite");
        let clippy_at = order.iter().position(|role| return *role == "clippy");
        assert!(suite_at < clippy_at, "{memory:?}: {order:?}");
        assert!(
            console
                .stdout
                .iter()
                .any(|line| return line
                    .ends_with("so Clippy runs after the suite and not beside it")),
            "{:#?}",
            console.stdout
        );
        assert_eq!(
            jobs_of(&program),
            ["pid-controls-job", "suite-job", "clippy-job"]
        );
    }
}
