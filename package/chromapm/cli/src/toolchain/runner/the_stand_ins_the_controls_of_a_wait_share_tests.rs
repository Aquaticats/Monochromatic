//! What:
//! The stand-ins the controls of a wait share:
//! the sink that records the one line a wait prints,
//! the shell a control starts the way the real runner starts a program,
//! the same shell waited for with a bound the control chooses,
//! and a clock that moves itself forward by a figure the control chooses,
//! so a control can say "this wait passed its bound" without sleeping for it,
//! and the two programs the real runner's controls start in a process of their own,
//! with the script each one runs and the name a control filters it by.
//! Why:
//! The line a long wait prints goes to standard error,
//! which a test cannot read from its own process,
//! so the sink is handed in and the fixture runs as a child whose standard error the control reads;
//! the shipped bound is two seconds,
//! so a control that had to wait it out would cost the suite two seconds a test;
//! and a fixture's filtered name is a module path,
//! so it is written once beside the program it names rather than in every control that starts it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-stand-ins-the-controls-of-a-wait-share.ts
//! export function theLinesSaid(): { said: string[]; say: (line: string) => void };
//! export function startAShell(script: string): Child;
//! export function waitForAShell(script: string, bound: number, say: (line: string) => void): { output: Output; request: RunRequest };
//! export function aClockThatJumpsBy(by: number): () => Instant;
//! export function theFixtureWithStandardErrorOn(stderr: Stdio): Output;
//! export function assertTheFixtureRan(output: Output): void;
//! ```

/// Imports the wait that reads a shell's answer,
/// which the file that declares it holds.
use super::waiting_for_a_program::wait_for_the_program;
/// Imports what the two fixtures start:
/// the real runner,
/// the seam whose method it calls,
/// and the request a shell is started as.
use super::{
    ProcessRunner,
    RunRequest,
    Runner,
};

/// What:
/// How a control reads the lines the wait for a program prints,
/// without writing them to the test's own standard error.
/// Why:
/// The one line a long wait prints is the behaviour under test,
/// so a control has to see it,
/// and the shipped call's sink writes to standard error rather than to anything a test can read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said: string[] = [];
/// const say = (line: string) => { said.push(line); };
/// ```
pub(super) fn the_lines_said() -> (std::rc::Rc<std::cell::RefCell<Vec<String>>>, impl Fn(&str)) {
    let said: std::rc::Rc<std::cell::RefCell<Vec<String>>> =
        std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let sink = std::rc::Rc::clone(&said);
    let say = move |line: &str| {
        sink.borrow_mut().push(line.to_string());
    };
    return (said, say);
}

/// Starts `sh -c <script>` and waits for it as the real runner does,
/// with a bound a control can wait out and a sink the control can read,
/// and with the machine's own clock.
pub(super) fn wait_for_a_shell(
    script: &str,
    bound: std::time::Duration,
    say: &dyn Fn(&str),
) -> (std::process::Output, RunRequest) {
    let request = RunRequest::new("sh", &["-c", script]);
    let answer = wait_for_the_program(
        start_a_shell(script),
        &request,
        bound,
        say,
        &std::time::Instant::now,
    )
    .expect("read the stand-in's answer");
    assert!(
        !answer.end.the_deadline_ended_it(),
        "this request carries no deadline, so nothing ended it"
    );
    return (answer.output, request);
}

/// What:
/// The stand-in every wait control below starts:
/// `sh -c <script>` with both pipes captured and nothing on its standard input,
/// which is how `ProcessRunner` starts a program.
/// Why:
/// The controls differ in what the script does and in which clock and bound they pass,
/// so the start itself is one function.
/// In TS you'd write (pseudocode):
/// ```ts
/// function startAShell(script: string): Child { return spawn('sh', ['-c', script], { stdio: ['ignore', 'pipe', 'pipe'] }); }
/// ```
pub(super) fn start_a_shell(script: &str) -> std::process::Child {
    return std::process::Command::new("sh")
        .arg("-c")
        .arg(script)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("start the stand-in");
}

/// What:
/// A clock that moves itself forward by a microsecond on every reading
/// and counts how many readings it gave,
/// so a control can say how often the wait looked at the clock.
/// Why:
/// The asking loop reads the clock once on every pass,
/// and the blocking wait reads it once at the start and once when it asks whether a deadline has passed,
/// so the number of readings is what tells the two paths apart;
/// nothing else either of them does is observable from outside the wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aClockThatCountsItsReadings(): [Readonly<{ value: number }>, () => Instant] { const base = Instant.now(); const readings = { value: 0 }; return [readings, () => { readings.value += 1; return base.add(readings.value * 1_000); }]; }
/// ```
pub(super) fn a_clock_that_counts_its_readings() -> (
    std::rc::Rc<std::cell::Cell<u32>>,
    impl Fn() -> std::time::Instant,
) {
    // What:
    // how many readings this clock has given,
    // shared with the control rather than copied into each reading.
    // Why:
    // The closure owns the clock and the control reads the count after the wait,
    // so the two have to share one cell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readings = { value: 0 };
    // ```
    let readings: std::rc::Rc<std::cell::Cell<u32>> = std::rc::Rc::new(std::cell::Cell::new(0));
    // What:
    // the moment this clock began,
    // and a second handle on that same cell for the closure to count into.
    // Why:
    // Every reading has to be later than the one before it,
    // and the count has to outlive the closure that moves it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = Instant.now(); const counted = readings;
    // ```
    let base: std::time::Instant = std::time::Instant::now();
    let counted: std::rc::Rc<std::cell::Cell<u32>> = std::rc::Rc::clone(&readings);
    let clock = move || {
        let next: u32 = counted.get() + 1;
        counted.set(next);
        return base + std::time::Duration::from_micros(u64::from(next));
    };
    return (readings, clock);
}

/// What:
/// A clock that moves itself forward by `by` on every reading,
/// so a control can say "this question took longer than the bound" without waiting for it.
/// Why:
/// The wait asks the clock once at the start and then again whenever the process has a figure to name,
/// so a clock that advances per reading is what makes the second reading outside the bound while the process itself is instant.
/// In TS you'd write (pseudocode):
/// ```ts
/// function aClockThatJumpsBy(by: number): () => Instant { let elapsed = 0; const base = Instant.now(); return () => { elapsed += by; return base.add(elapsed); }; }
/// ```
pub(super) fn a_clock_that_jumps_by(by: std::time::Duration) -> impl Fn() -> std::time::Instant {
    // What:
    // the moment this clock began,
    // and how far it has moved since.
    // Why:
    // Every reading has to be later than the one before it,
    // and `Instant` cannot be built from a number on this machine's standard library.
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = Instant.now(); let elapsed = 0;
    // ```
    let base: std::time::Instant = std::time::Instant::now();
    let elapsed: std::cell::Cell<std::time::Duration> =
        std::cell::Cell::new(std::time::Duration::ZERO);
    return move || {
        let next: std::time::Duration = elapsed.get() + by;
        elapsed.set(next);
        return base + next;
    };
}

/// What:
/// The script the fixture below runs:
/// it sleeps past the shipped bound and then answers.
/// Why:
/// The control has to see the line the shipped runner prints,
/// which only a wait longer than
/// `A_WAIT_LONGER_THAN_ORDINARY` reaches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_PROGRAM_THAT_DOES_NOT_ANSWER_IN_TIME = 'sleep 2.4; echo answered';
/// ```
pub(super) const A_PROGRAM_THAT_DOES_NOT_ANSWER_IN_TIME: &str = "sleep 2.4; echo answered";

/// What:
/// A program the shipped runner waits for,
/// started in a process of its own.
/// Why:
/// The line the wait prints goes to standard error of whichever process waits,
/// and a test cannot read its own standard error,
/// so the fixture runs in a child whose standard error the control reads.
/// The child runs with `--nocapture`,
/// because the test harness otherwise captures what the fixture's own thread writes
/// and the control would read nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the program that does not answer in time', () => { const outcome = ProcessRunner.run(sh(A_PROGRAM_THAT_DOES_NOT_ANSWER_IN_TIME)); expect(outcome.stdout).toBe('answered\n'); });
/// ```
#[test]
#[ignore = "a fixture a control starts: it waits for a program past the shipped bound"]
fn the_program_that_does_not_answer_in_time() {
    let outcome = ProcessRunner.run(&RunRequest::new(
        "sh",
        &["-c", A_PROGRAM_THAT_DOES_NOT_ANSWER_IN_TIME],
    ));
    assert_eq!(outcome.stdout, "answered\n", "{outcome:?}");
    assert_eq!(outcome.code, 0, "{outcome:?}");
}

/// The name this fixture is filtered by,
/// the way the control below starts it.
pub(super) const THE_PROGRAM_THAT_DOES_NOT_ANSWER_IN_TIME: &str = "toolchain::runner::the_stand_ins_the_controls_of_a_wait_share_tests::the_program_that_does_not_answer_in_time";

/// What:
/// Starts the fixture above with the standard error the caller gives it,
/// and answers what the fixture's process did.
/// Why:
/// The line the wait prints goes to the fixture's standard error,
/// so the only way to hold what happens when that stream refuses the line is to give the fixture
/// a stream that refuses it,
/// and the fixture is the shipped runner started with nothing changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theFixtureWith(stderr: Stdio): { status: string; stdout: string; stderr: string }
/// ```
pub(super) fn the_fixture_with_standard_error_on(
    standard_error: std::process::Stdio
) -> std::process::Output {
    return std::process::Command::new(
        std::env::current_exe().expect("the test binary's own path"),
    )
    .arg("--exact")
    .arg(THE_PROGRAM_THAT_DOES_NOT_ANSWER_IN_TIME)
    .arg("--ignored")
    .arg("--nocapture")
    .arg("--test-threads=1")
    .stderr(standard_error)
    .output()
    .expect("start the fixture the shipped runner waits for");
}

/// What:
/// The script the second fixture below runs:
/// it answers inside the shipped bound.
/// Why:
/// The bound is a time,
/// and only a program whose answer takes longer or shorter than it can show which
/// one the shipped call passes:
/// a control of the constant alone stayed green while `ProcessRunner::run` passed 600 ms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_PROGRAM_THAT_ANSWERS_INSIDE_THE_BOUND = 'sleep 1.0; echo answered';
/// ```
pub(super) const A_PROGRAM_THAT_ANSWERS_INSIDE_THE_BOUND: &str = "sleep 1.0; echo answered";

/// The name that fixture is filtered by,
/// the way the control below starts it.
pub(super) const THE_PROGRAM_THAT_ANSWERS_INSIDE_THE_BOUND: &str = "toolchain::runner::the_stand_ins_the_controls_of_a_wait_share_tests::the_program_that_answers_inside_the_bound";

/// What:
/// A program the shipped runner waits for that answers inside the bound,
/// started in a process of its own.
/// Why:
/// The line the wait prints goes to standard error of whichever process waits,
/// and only a process of its own lets the control read whether the shipped runner printed it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the program that answers inside the bound', () => { const outcome = ProcessRunner.run(sh(A_PROGRAM_THAT_ANSWERS_INSIDE_THE_BOUND)); expect(outcome.stdout).toBe('answered\n'); });
/// ```
#[test]
#[ignore = "a fixture a control starts: it answers inside the shipped bound"]
fn the_program_that_answers_inside_the_bound() {
    let outcome = ProcessRunner.run(&RunRequest::new(
        "sh",
        &["-c", A_PROGRAM_THAT_ANSWERS_INSIDE_THE_BOUND],
    ));
    assert_eq!(outcome.stdout, "answered\n", "{outcome:?}");
    assert_eq!(outcome.code, 0, "{outcome:?}");
}

/// What:
/// The fixture's own assertions,
/// in one place:
/// it ran ("1 passed")
/// and ended successfully.
/// Why:
/// A control that only reads the status cannot tell a fixture that passed from one that never ran
/// (a filter that matched nothing ends 0);
/// the count is what shows the fixture ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertTheFixtureRan(output: Output): void
/// ```
pub(super) fn assert_the_fixture_ran(output: &std::process::Output) {
    assert!(
        output.status.success(),
        "the fixture's wait ended with an answer even though a line it printed was refused: {:?} {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    let printed: String = String::from_utf8_lossy(&output.stdout).to_string();
    assert!(
        printed.contains("1 passed"),
        "the fixture ran and passed, so the wait it holds really happened: {printed}"
    );
}
