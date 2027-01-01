//! Controls of the bounds a built-file task runs under.
use super::*;

const LARGE_TIME: Duration = Duration::from_secs(10);
const LARGE_MEMORY: u64 = 8 * 1024 * 1024 * 1024;
const LARGE_PROCESSES: usize = 256;

fn python_command(code: &str) -> Command {
    let mut command = Command::new("python3");
    command.arg("-c").arg(code);
    return command;
}

#[test]
fn a_task_that_ends_successfully_is_accepted() {
    let mut command = Command::new("true");
    let outcome = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(run_task_under_bounds(
            &mut command,
            TaskBounds {
                time: LARGE_TIME,
                memory_bytes: LARGE_MEMORY,
                processes: LARGE_PROCESSES,
            },
        ));
    assert_eq!(outcome, Ok(()));
}

#[test]
fn a_task_that_outlasts_its_time_bound_is_stopped_and_named() {
    let mut command = python_command("import time\ntime.sleep(5)\n");
    let began = std::time::Instant::now();
    let outcome = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(run_task_under_bounds(
            &mut command,
            TaskBounds {
                time: Duration::from_millis(150),
                memory_bytes: LARGE_MEMORY,
                processes: LARGE_PROCESSES,
            },
        ));
    let reason = outcome.expect_err("the time bound stops the task");
    assert!(reason.contains("did not end within"), "{reason}");
    assert!(
        began.elapsed() < Duration::from_secs(4),
        "it was stopped promptly"
    );
}

#[test]
fn a_task_that_passes_its_memory_bound_is_stopped_and_named() {
    let mut command =
        python_command("import time\na = bytearray(80 * 1024 * 1024)\ntime.sleep(5)\n");
    let outcome = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(run_task_under_bounds(
            &mut command,
            TaskBounds {
                time: LARGE_TIME,
                memory_bytes: 16 * 1024 * 1024,
                processes: LARGE_PROCESSES,
            },
        ));
    let reason = outcome.expect_err("the memory bound stops the task");
    assert!(reason.contains("resident memory"), "{reason}");
}

#[test]
fn a_task_that_passes_its_process_bound_is_stopped_and_named() {
    let mut command = python_command(
        "import subprocess, time\nchildren = [subprocess.Popen(['sleep', '5']) for _ in range(4)]\ntime.sleep(5)\n",
    );
    let outcome = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(run_task_under_bounds(
            &mut command,
            TaskBounds {
                time: LARGE_TIME,
                memory_bytes: LARGE_MEMORY,
                processes: 3,
            },
        ));
    let reason = outcome.expect_err("the process bound stops the task");
    assert!(reason.contains("processes"), "{reason}");
}

#[test]
fn a_task_that_cannot_start_is_named() {
    let mut command = Command::new("/nonexistent/pants-that-is-not-there");
    let outcome = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(run_task_under_bounds(
            &mut command,
            TaskBounds {
                time: LARGE_TIME,
                memory_bytes: LARGE_MEMORY,
                processes: LARGE_PROCESSES,
            },
        ));
    let reason = outcome.expect_err("a missing program cannot start");
    assert!(reason.contains("could not be started"), "{reason}");
}

/// Processor ticks this test process has used,
/// read from `/proc/self/stat`.
fn own_processor_ticks() -> u64 {
    let text = std::fs::read_to_string("/proc/self/stat").expect("own stat");
    let after = text
        .get(text.rfind(')').expect("closing parenthesis") + 2..)
        .expect("after name");
    let fields: Vec<&str> = after.split(' ').collect();
    let utime: u64 = fields
        .get(11)
        .expect("utime")
        .parse()
        .expect("utime number");
    let stime: u64 = fields
        .get(12)
        .expect("stime")
        .parse()
        .expect("stime number");
    return utime + stime;
}

/// Milliseconds one processor tick of this system is.
fn milliseconds_per_tick() -> f64 {
    // SAFETY: `sysconf` reads a constant of the system and writes no memory.
    let ticks = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    assert!(ticks > 0, "the system reports its processor clock ticks");
    return 1000.0 / f64::from(i32::try_from(ticks).expect("tick count fits in i32"));
}

#[test]
fn a_task_running_between_looks_costs_the_wrapper_little_processor_time() {
    let mut command = python_command("import time\ntime.sleep(0.8)\n");
    let before: u64 = own_processor_ticks();
    let outcome = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(run_task_under_bounds(
            &mut command,
            TaskBounds {
                time: LARGE_TIME,
                memory_bytes: LARGE_MEMORY,
                processes: LARGE_PROCESSES,
            },
        ));
    let after: u64 = own_processor_ticks();
    assert_eq!(outcome, Ok(()));
    let used_ms: f64 = f64::from(u32::try_from(after - before).expect("small tick count"))
        * milliseconds_per_tick();
    assert!(
        used_ms < 100.0,
        "watching a task that runs 800 ms used {used_ms:.1} ms of the wrapper's processor time"
    );
}
