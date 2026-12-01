//! Unit tests of the program-start seam:
//! the real runner on harmless programs,
//! the toolchain environment,
//! and the
//! recording fake.

use std::collections::BTreeMap;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::time::Duration;

use super::fakes::FakeRunner;
use super::runner::{
    A_WAIT_LONGER_THAN_ORDINARY,
    ProcessRunner,
    RunRequest,
    Runner,
    THE_BOUND_ON_ENDING_A_PROGRAM,
    THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS,
    THE_GRAIN_OF_A_PROGRAM_THAT_CLOSED_ITS_PIPES,
    TheEndOfAProgram,
    toolchain_path_env,
};
use super::scope::{
    EXPOSURE_DIR_RELATIVE,
    EnvMap,
    repo_scope,
};
use crate::test_scratch::scratch;

#[test]
fn the_real_runner_captures_output_and_the_exit_code() {
    let outcome = ProcessRunner.run(&RunRequest::new(
        "sh",
        &["-c", "echo out; echo err 1>&2; exit 3"],
    ));
    assert_eq!(outcome.stdout, "out\n");
    assert_eq!(outcome.stderr, "err\n");
    assert_eq!(outcome.code, 3);
    assert!(!outcome.succeeded());
    assert_eq!(outcome.failure_text(), "err");
}

#[test]
fn failure_text_falls_back_to_standard_output() {
    let outcome = ProcessRunner.run(&RunRequest::new("sh", &["-c", "echo only-out; exit 1"]));
    assert_eq!(outcome.failure_text(), "only-out");
}

#[test]
fn a_program_that_cannot_start_reports_code_one_and_the_reason() {
    let outcome = ProcessRunner.run(&RunRequest::new(
        "/nonexistent/definitely-not-a-program",
        &[],
    ));
    assert_eq!(outcome.code, 1);
    assert!(
        outcome
            .stderr
            .contains("cannot start /nonexistent/definitely-not-a-program"),
        "{}",
        outcome.stderr
    );
}

#[test]
fn an_explicit_environment_replaces_the_inherited_one() {
    let mut env = BTreeMap::new();
    env.insert("ONLY_THIS".to_string(), "yes".to_string());
    env.insert("PATH".to_string(), "/usr/bin:/bin".to_string());
    let outcome = ProcessRunner
        .run(&RunRequest::new("sh", &["-c", "echo \"$ONLY_THIS:${HOME:-unset}\""]).with_env(env));
    assert_eq!(outcome.stdout, "yes:unset\n");
}

#[test]
fn the_working_directory_is_honoured() {
    let directory = scratch();
    let outcome =
        ProcessRunner.run(&RunRequest::new("pwd", &[]).with_cwd(directory.path().to_path_buf()));
    let printed = std::fs::canonicalize(outcome.stdout.trim()).expect("a real directory");
    assert_eq!(
        printed,
        std::fs::canonicalize(directory.path()).expect("a real directory")
    );
}

#[test]
fn the_toolchain_environment_sets_home_and_leads_path_with_the_scope_directories() {
    let env = EnvMap::from_pairs(&[
        ("HOME", "/real/home"),
        ("PATH", "/usr/bin:/bin"),
        ("KEEP", "me"),
        ("CARGO_HOME", "/cargo"),
    ]);
    let scope = repo_scope(std::path::Path::new("/work"), &env).expect("a scope");
    let merged = toolchain_path_env(&scope, &env);
    assert_eq!(merged.get("HOME").map(String::as_str), Some("/real/home"));
    assert_eq!(merged.get("KEEP").map(String::as_str), Some("me"));
    let path = merged.get("PATH").expect("PATH");
    let parts: Vec<&str> = path.split(':').collect();
    assert_eq!(
        parts[0],
        Path::new("/work")
            .join(EXPOSURE_DIR_RELATIVE)
            .to_str()
            .expect("a path of utf-8 names")
    );
    assert!(parts.contains(&"/cargo/bin"));
    assert_eq!(&parts[parts.len() - 2..], &["/usr/bin", "/bin"]);
}

#[test]
fn the_fake_records_requests_answers_by_prefix_and_defaults_to_success() {
    let runner = FakeRunner::new();
    runner.answer("cargo binstall", "installed", 0);
    runner.fail("rustup toolchain install", "no such toolchain");
    let installed = runner.run(&RunRequest::new(
        "/some/dir/cargo",
        &["binstall", "--no-confirm", "fd-find"],
    ));
    assert_eq!(installed.stdout, "installed");
    let failed = runner.run(&RunRequest::new(
        "rustup",
        &["toolchain", "install", "nightly"],
    ));
    assert_eq!(failed.code, 1);
    assert_eq!(failed.stderr, "no such toolchain");
    let unmatched = runner.run(&RunRequest::new("anything", &["else"]));
    assert!(unmatched.succeeded());
    assert_eq!(
        runner.lines(),
        vec![
            "cargo binstall --no-confirm fd-find".to_string(),
            "rustup toolchain install nightly".to_string(),
            "anything else".to_string()
        ]
    );
    assert_eq!(
        runner.calls()[0].line(),
        "/some/dir/cargo binstall --no-confirm fd-find"
    );
}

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
fn the_lines_said() -> (std::rc::Rc<std::cell::RefCell<Vec<String>>>, impl Fn(&str)) {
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
fn wait_for_a_shell(
    script: &str,
    bound: std::time::Duration,
    say: &dyn Fn(&str),
) -> (std::process::Output, RunRequest) {
    let request = RunRequest::new("sh", &["-c", script]);
    let answer = super::runner::wait_for_the_program(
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
fn start_a_shell(script: &str) -> std::process::Child {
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
/// A clock that moves itself forward by `by` on every reading,
/// so a control can say "this question took longer than the bound" without waiting for it.
/// Why:
/// The wait asks the clock once at the start and then again whenever the process has a figure to name,
/// so a clock that advances per reading is what makes the second reading outside the bound while the process itself is instant.
/// In TS you'd write (pseudocode):
/// ```ts
/// function aClockThatJumpsBy(by: number): () => Instant { let elapsed = 0; const base = Instant.now(); return () => { elapsed += by; return base.add(elapsed); }; }
/// ```
fn a_clock_that_jumps_by(by: std::time::Duration) -> impl Fn() -> std::time::Instant {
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
    let elapsed: std::cell::Cell<std::time::Duration> = std::cell::Cell::new(std::time::Duration::ZERO);
    return move || {
        let next: std::time::Duration = elapsed.get() + by;
        elapsed.set(next);
        return base + next;
    };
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
fn a_clock_that_counts_its_readings() -> (std::rc::Rc<std::cell::Cell<u32>>, impl Fn() -> std::time::Instant)
{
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
    // and a second handle on that same cell for the closure to count into
    // (the sibling `Rc::strong_count` reports how many handles there are, and nothing here needs it).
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

/// A wait that ends within the bound says nothing:
/// the line is for a wait that has outlasted an ordinary answer,
/// not for every start.
#[test]
fn a_wait_that_ends_within_the_bound_is_silent() {
    let (said, say) = the_lines_said();
    let (output, _) = wait_for_a_shell("echo answered", Duration::from_secs(30), &say);
    assert_eq!(String::from_utf8_lossy(&output.stdout), "answered\n");
    assert!(
        said.borrow().is_empty(),
        "an ordinary answer prints no line about waiting: {:?}",
        said.borrow()
    );
}

/// What:
/// The one line a wait prints once it has passed the bound,
/// which names the program and every argument it was started with.
/// Why:
/// A run whose `rustup` never answers prints nothing else,
/// so this line is the only thing that tells a person what is outstanding;
/// the command it names has to be the one the run is waiting on.
#[test]
fn a_wait_that_passes_the_bound_says_what_is_being_waited_for() {
    let (said, say) = the_lines_said();
    let bound = Duration::from_millis(50);
    let (output, request) = wait_for_a_shell("sleep 0.4; echo answered", bound, &say);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "answered\n",
        "the answer is still read whole"
    );
    let lines: Vec<String> = said.borrow().clone();
    assert_eq!(lines.len(), 1, "the wait is named once: {lines:?}");
    assert!(
        lines[0].contains(&format!("still waiting for `{}` to answer", request.line())),
        "the line names the command the run waits on: {lines:?}"
    );
    assert!(
        lines[0].contains(&format!(
            "{:.1} s after this command started it",
            bound.as_secs_f64()
        )),
        "the line says how long the bound is, so a reader can judge the wait: {lines:?}"
    );
    assert!(
        lines[0].contains("no deadline ends that wait"),
        "the line says no cut-off follows, which is what the run does: {lines:?}"
    );
}

/// A wait that outlasts the bound several times over is named once,
/// not once per bound:
/// a program that runs for a minute prints one line.
#[test]
fn a_wait_that_outlasts_the_bound_twice_is_still_named_once() {
    let (said, say) = the_lines_said();
    let (output, _) = wait_for_a_shell("sleep 0.6; echo answered", Duration::from_millis(50), &say);
    assert_eq!(String::from_utf8_lossy(&output.stdout), "answered\n");
    assert_eq!(
        said.borrow().len(),
        1,
        "one line however long the wait lasts: {:?}",
        said.borrow()
    );
}

/// The output of a program that prints more than a pipe holds is read while it runs,
/// which is what the wait's own reading thread is for:
/// a child blocked on a full pipe would otherwise never end,
/// and no wait would end with it.
#[test]
fn a_programs_whole_output_is_read_even_when_it_is_larger_than_a_pipe() {
    let (said, say) = the_lines_said();
    let (output, _) = wait_for_a_shell(
        "i=0; while [ $i -lt 4000 ]; do echo 0123456789012345678901234567890123456789; i=$((i+1)); done",
        Duration::from_secs(30),
        &say,
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().count(),
        4000,
        "every line the program printed is in the answer"
    );
    assert!(
        said.borrow().is_empty(),
        "reading a large answer needs no line about waiting: {:?}",
        said.borrow()
    );
}

/// What:
/// The shipped bound is the one the measurement supports,
/// and the wait for an ordinary answer is shorter than it.
/// Why:
/// The line is meant for a wait that has outlasted an ordinary call,
/// so the constant has to sit far above what an ordinary answer costs;
/// the measurement in `runner.rs` puts an ordinary `rustup` question at a median of 12.85 ms
/// and its slowest of 26.58 ms,
/// and this control holds the shipped bound above both by a wide margin.
#[test]
fn the_shipped_bound_is_far_above_an_ordinary_answer() {
    // What: the slowest of the forty ordinary `which` and `component list` answers this release measured,
    //  26.58 ms, rounded up to the next whole millisecond.
    // Why: the bound exists for a wait that has outlasted an ordinary answer, so the margin to that answer is the
    //  property under test; the figure is the round's measurement, not a value this test chose.
    let the_slowest_ordinary_answer_measured: Duration = Duration::from_millis(27);
    assert!(
        super::runner::A_WAIT_LONGER_THAN_ORDINARY >= the_slowest_ordinary_answer_measured * 20,
        "the bound is at least twenty times the slowest ordinary question measured: {:?}",
        super::runner::A_WAIT_LONGER_THAN_ORDINARY
    );
}

/// What:
/// The shipped bound is the two seconds the record promises,
/// not merely a value far above an ordinary answer.
/// Why:
/// `README.md` says the line arrives "once it has passed 2 s",
/// and the control above holds only that the bound is at least twenty times an ordinary answer,
/// so a bound of 600 ms passed it while every sentence of the record said 2 s.
/// The number here is the record's figure,
/// which is what the control holds the code to.
#[test]
fn the_shipped_bound_is_the_two_seconds_the_record_promises() {
    // What: the bound the record promises, as a `Duration`.
    // Why: a comparison of the shipped constant with this value is what fails when the constant moves
    //  without the record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const thePromisedBound = 2000;
    // ```
    let the_promised_bound: Duration = Duration::from_millis(2000);
    assert_eq!(
        super::runner::A_WAIT_LONGER_THAN_ORDINARY,
        the_promised_bound,
        "the bound the README promises is the one that ships"
    );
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
const A_PROGRAM_THAT_DOES_NOT_ANSWER_IN_TIME: &str = "sleep 2.4; echo answered";

/// The name this fixture is filtered by,
/// the way the control below starts it.
const THE_PROGRAM_THAT_DOES_NOT_ANSWER_IN_TIME: &str =
    "toolchain::runner_tests::the_program_that_does_not_answer_in_time";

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

/// What:
/// The line the shipped runner prints for a wait that passes its own bound,
/// read from the standard error of a process that ran it.
/// Why:
/// The controls above pass their own bound and their own sink,
/// so none of them holds that the shipped program prints the line at all or that its bound is reachable;
/// this one starts the fixture with nothing changed.
#[test]
fn the_shipped_runner_names_a_program_whose_answer_passes_the_bound() {
    let output = std::process::Command::new(
        std::env::current_exe().expect("the test binary's own path"),
    )
    .arg("--exact")
    .arg(THE_PROGRAM_THAT_DOES_NOT_ANSWER_IN_TIME)
    .arg("--ignored")
    .arg("--nocapture")
    .arg("--test-threads=1")
    .output()
    .expect("start the fixture the shipped runner waits for");
    assert!(
        output.status.success(),
        "the fixture's own wait ended with an answer: {:?} {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    let printed: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        printed.contains(&format!(
            "still waiting for `sh -c {A_PROGRAM_THAT_DOES_NOT_ANSWER_IN_TIME}` to answer"
        )),
        "the shipped runner names the program it waits for: {printed}"
    );
    assert_eq!(
        printed.matches("still waiting for").count(),
        1,
        "one line however long the wait lasts: {printed}"
    );
}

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
fn the_fixture_with_standard_error_on(standard_error: std::process::Stdio) -> std::process::Output {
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
const A_PROGRAM_THAT_ANSWERS_INSIDE_THE_BOUND: &str = "sleep 1.0; echo answered";

/// The name that fixture is filtered by,
/// the way the control below starts it.
const THE_PROGRAM_THAT_ANSWERS_INSIDE_THE_BOUND: &str =
    "toolchain::runner_tests::the_program_that_answers_inside_the_bound";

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
/// The shipped runner says nothing about an answer that took less than its bound,
/// read from the standard error of a process that ran it.
/// Why:
/// The controls above pass their own bound and their own sink,
/// and the one control that pins the shipped bound reads the constant rather than the value the shipped
/// call passes,
/// so `ProcessRunner::run` passing 600 ms,
/// or the constant divided by four,
/// left every one of them green while the line appeared for answers the record calls ordinary.
/// This control starts the shipped runner with nothing changed and an answer of about one second,
/// so a bound below that shows up as a line the record says must not be there.
#[test]
fn the_shipped_runner_is_silent_for_a_program_that_answers_inside_the_bound() {
    let output = std::process::Command::new(
        std::env::current_exe().expect("the test binary's own path"),
    )
    .arg("--exact")
    .arg(THE_PROGRAM_THAT_ANSWERS_INSIDE_THE_BOUND)
    .arg("--ignored")
    .arg("--nocapture")
    .arg("--test-threads=1")
    .output()
    .expect("start the fixture the shipped runner waits for");
    assert!(
        output.status.success(),
        "the fixture's own wait ended with an answer: {:?} {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    let printed: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        !printed.contains("still waiting for"),
        "an answer inside the bound prints no line about waiting: {printed}"
    );
}

// region A question with a deadline is ended at it

/// What:
/// A question whose answer comes before the deadline is read as the answer:
/// no stream is dropped,
/// nothing is ended,
/// and nothing is said about waiting.
/// Why:
/// The deadline exists for an answer that never comes;
/// a command that ended an ordinary answer would report an honest `rustup` as unreadable,
/// so the state just inside the bound has to be the ordinary one.
#[test]
fn an_answer_just_inside_the_deadline_is_read_as_the_answer() {
    let request: RunRequest = RunRequest::new("sh", &["-c", "sleep 0.05; echo answered"])
        .with_deadline(Duration::from_millis(400));
    let (said, say) = the_lines_said();
    let outcome: super::runner::RunOutcome = ProcessRunner.run(&request);
    assert_eq!(
        outcome.end,
        TheEndOfAProgram::EndedOnItsOwn,
        "an answer inside the deadline is an answer: {outcome:?}"
    );
    assert_eq!(outcome.stdout, "answered\n", "{outcome:?}");
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert!(
        said.borrow().is_empty(),
        "an answer inside the deadline says nothing about waiting: {:?}",
        said.borrow().join(" ")
    );
    let _ = say;
}

/// What:
/// A question answered after its deadline is ended,
/// and what it printed on the way is not read as its answer.
/// Why:
/// The rule the owner's answer chose is that the question ends at the deadline;
/// a program that printed its answer just too late has given no answer to this command,
/// and a caller that read the bytes would act on a reply the bound rejected.
#[test]
fn an_answer_just_outside_the_deadline_is_ended_and_carries_no_stream() {
    let request: RunRequest = RunRequest::new("sh", &["-c", "sleep 0.3; echo answered"])
        .with_deadline(Duration::from_millis(40));
    let outcome: super::runner::RunOutcome = ProcessRunner.run(&request);
    assert!(
        outcome.end.the_deadline_ended_it(),
        "a late answer is no answer: {outcome:?}"
    );
    assert_eq!(outcome.stdout, "", "no answer is carried: {outcome:?}");
    assert_eq!(outcome.stderr, "", "no diagnostic is carried: {outcome:?}");
    assert_eq!(outcome.code, 1, "the ended question is a failure: {outcome:?}");
    assert!(!outcome.succeeded(), "{outcome:?}");
}

/// What:
/// A program that printed its answer and then stayed is ended,
/// and the answer it printed is not read.
/// Why:
/// The bound is on the question's end,
/// not on its first line:
/// a program still running after the deadline has not finished answering,
/// and this is the state where a partly read stream would look most like an answer.
#[test]
fn a_program_that_answers_after_it_was_ended_is_never_read_as_an_answer() {
    let request: RunRequest = RunRequest::new("sh", &["-c", "echo answered; sleep 3"])
        .with_deadline(Duration::from_millis(40));
    let outcome: super::runner::RunOutcome = ProcessRunner.run(&request);
    assert!(
        outcome.end.the_deadline_ended_it(),
        "a program that has not ended has not answered: {outcome:?}"
    );
    assert_eq!(
        outcome.stdout, "",
        "the bytes it printed before the deadline are not its answer: {outcome:?}"
    );
}

/// What:
/// A program that never answers is ended at the deadline,
/// and the wait leaves no zombie behind.
/// Why:
/// The point of the deadline is that an unattended run cannot hang on the question,
/// and a killed program this command started has to be reaped.
#[test]
fn a_program_that_never_answers_is_ended_at_the_deadline_and_reaped() {
    let request: RunRequest =
        RunRequest::new("sh", &["-c", "exec sleep 300"]).with_deadline(Duration::from_millis(20));
    let child: std::process::Child = start_a_shell("exec sleep 300");
    // What:
    // the program's own number,
    // taken before the handle is given to the wait.
    // Why:
    // The control has to ask about that one process afterwards,
    // and the handle does not outlive the wait.
    // In TS you'd write (pseudocode):
    // ```ts
    // const pid = child.pid;
    // ```
    let pid: u32 = child.id();
    let (said, say) = the_lines_said();
    let answer = super::runner::wait_for_the_program(
        child,
        &request,
        Duration::from_secs(30),
        &say,
        &std::time::Instant::now,
    )
    .expect("the wait answers even when the program does not");
    assert!(
        answer.end.the_deadline_ended_it(),
        "the program never answered, so the deadline ended it"
    );
    assert!(
        said.borrow().is_empty(),
        "the deadline came before the notice's bound: {:?}",
        said.borrow().join(" ")
    );
    // What:
    // the entry the kernel keeps for a process number,
    // which is there for a living process and for an unreaped one,
    // and gone once it is reaped.
    // Why:
    // The entry is what tells "ended and reaped" from "ended and left standing",
    // and the wait's own promise is the first.
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(existsSync(`/proc/${pid}`)).toBe(false);
    // ```
    let kept: std::path::PathBuf = std::path::Path::new("/proc").join(pid.to_string());
    assert!(
        !kept.exists(),
        "the program was reaped, so the kernel keeps no entry for it: {}",
        kept.display()
    );
}

/// What:
/// The deadline ends the program it was given and nothing else:
/// a second program this command started keeps running.
/// Why:
/// The owner's answer gives a deadline to the two questions,
/// and a command that ended whatever it could reach would end other work of the same run;
/// this is the state that would show it.
#[test]
fn the_deadline_ends_the_program_it_was_given_and_no_other() {
    // What:
    // a program this command started for its own reasons,
    // held by its own handle,
    // which nothing should end.
    // Why:
    // The control needs a live child of the same process that the wait does not own.
    // In TS you'd write (pseudocode):
    // ```ts
    // let bystander = spawn('sh', ['-c', 'exec sleep 300']);
    // ```
    let mut bystander: std::process::Child = std::process::Command::new("sh")
        .arg("-c")
        .arg("exec sleep 300")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("start the program that must keep running");
    let request: RunRequest =
        RunRequest::new("sh", &["-c", "exec sleep 300"]).with_deadline(Duration::from_millis(20));
    let (said, say) = the_lines_said();
    let answer = super::runner::wait_for_the_program(
        start_a_shell("exec sleep 300"),
        &request,
        Duration::from_secs(30),
        &say,
        &std::time::Instant::now,
    )
    .expect("the wait answers");
    assert!(
        answer.end.the_deadline_ended_it(),
        "the deadline ended the program it was given"
    );
    let still_running: bool = bystander
        .try_wait()
        .expect("ask whether the other program ended")
        .is_none();
    assert!(
        still_running,
        "the deadline ended only the program it was given, not this one"
    );
    bystander.kill().expect("end the program the control started");
    bystander.wait().expect("reap the program the control started");
    assert!(said.borrow().is_empty(), "{:?}", said.borrow().join(" "));
}

/// What:
/// The wait a question lasted is read from the clock the caller handed in.
/// Why:
/// A control must not sleep for the shipped bound,
/// and the sentence a person reads gives that figure,
/// so the number has to come from the clock rather than from a stopwatch the control cannot move.
#[test]
fn the_wait_a_question_ended_is_the_clock_it_was_given() {
    let request: RunRequest =
        RunRequest::new("sh", &["-c", "exec sleep 300"]).with_deadline(Duration::from_millis(20));
    let child: std::process::Child = start_a_shell("exec sleep 300");
    let (said, say) = the_lines_said();
    let jumps_by: Duration = Duration::from_secs(1);
    let clock = a_clock_that_jumps_by(jumps_by);
    let answer = super::runner::wait_for_the_program(
        child,
        &request,
        Duration::from_secs(30),
        &say,
        &clock,
    )
    .expect("the wait answers even when the program does not");
    // What:
    // the wait the answer names,
    // which is a whole number of the clock's own movements.
    // Why:
    // The wait reads the clock once at the start and again at each moment it has a figure to give,
    // so a wait taken from that clock is a multiple of one movement;
    // the count itself is the code's business and the control holds only that the figure is the clock's.
    // In TS you'd write (pseudocode):
    // ```ts
    // const waited = answer.endedAtTheDeadlineAfter; expect(waited % jumpsBy).toBe(0); expect(waited).toBeGreaterThanOrEqual(jumpsBy);
    // ```
    let waited: Duration = answer
        .end
        .waited()
        .expect("the deadline ended the program");
    assert!(
        waited >= jumps_by,
        "the figure is at least one movement of the clock, not the 20 ms the wait really took: {waited:?}"
    );
    assert_eq!(
        waited.as_millis() % jumps_by.as_millis(),
        0,
        "the figure is a whole number of the clock's movements: {waited:?}"
    );
    assert!(said.borrow().is_empty(), "{:?}", said.borrow().join(" "));
}

/// What:
/// A program whose answer comes after this command's notice bound but inside its deadline is named once by the wait line,
/// and is not ended.
/// Why:
/// A deadline longer than the notice keeps the line's own purpose:
/// the person learns what is outstanding while the command still waits,
/// and the line then says the deadline that ends it rather than that nothing does.
#[test]
fn a_wait_past_the_notice_inside_the_deadline_is_named_and_then_answered() {
    let request: RunRequest = RunRequest::new("sh", &["-c", "sleep 0.25; echo answered"])
        .with_deadline(Duration::from_millis(5000));
    let child: std::process::Child = start_a_shell("sleep 0.25; echo answered");
    let (said, say) = the_lines_said();
    let answer = super::runner::wait_for_the_program(
        child,
        &request,
        Duration::from_millis(50),
        &say,
        &std::time::Instant::now,
    )
    .expect("the wait answers even when the program does not");
    assert_eq!(
        answer.end,
        TheEndOfAProgram::EndedOnItsOwn,
        "the deadline is far away, so the answer is the answer"
    );
    assert_eq!(String::from_utf8_lossy(&answer.output.stdout), "answered\n");
    let lines: Vec<String> = said.borrow().clone();
    assert_eq!(lines.len(), 1, "the wait is named once: {lines:?}");
    assert!(
        lines[0].contains("this command ends that wait 5.0 s after it started it"),
        "the line says what ends the wait it names: {lines:?}"
    );
}

// endregion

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
fn assert_the_fixture_ran(output: &std::process::Output) {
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

/// What:
/// A wait past the shipped bound whose line standard error refuses
/// (`/dev/full`,
/// an open stream that answers every write `ENOSPC`)
/// still ends with the program's answer and a successful command.
/// Why:
/// `0.2.7-alpha.20` wrote the line with `eprintln!`,
/// which panics on a write error,
/// and the release profile sets `panic = "abort"`,
/// so an install whose standard error was a full disk stopped with `SIGABRT` at the first program
/// that took more than 2 s.
/// The line is a courtesy and not the command's result,
/// so the command has to finish in this state as it did in `0.2.7-alpha.19`.
#[test]
fn a_wait_notice_a_full_standard_error_refuses_does_not_end_the_command() {
    // What: `/dev/full` opened for writing: the one stream on this machine that is open and refuses
    //  every byte with `ENOSPC`.
    // Why: the defect needs a stream that answers an error rather than a closed descriptor,
    //  because the standard library ignores a closed one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const full = fs.openSync('/dev/full', 'w');
    // ```
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("/dev/full is open for writing on this machine");
    let output = the_fixture_with_standard_error_on(std::process::Stdio::from(full));
    assert_the_fixture_ran(&output);
}

/// What:
/// A wait past the shipped bound whose line a pipe refuses
/// (a pipe whose reader has left:
/// every write answers `EPIPE`)
/// still ends with the program's answer and a successful command.
/// Why:
/// A caller that stops reading (`| head`,
/// a wrapper that exits) leaves exactly this stream,
/// and `0.2.7-alpha.20` ended such an install with `SIGABRT` at the first long wait.
#[test]
fn a_wait_notice_a_departed_reader_refuses_does_not_end_the_command() {
    // What: the fixture started with a pipe for its standard error, which the next line then closes
    //  on this side (dropping the read end is what makes the writer answer `EPIPE`).
    // Why: this is the state a pipeline creates when its reader exits early,
    //  and it is the second state the release aborted in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(exe, args, { stdio: ['ignore', 'pipe', 'pipe'] });
    // child.stderr.destroy();
    // ```
    let mut child = std::process::Command::new(
        std::env::current_exe().expect("the test binary's own path"),
    )
    .arg("--exact")
    .arg(THE_PROGRAM_THAT_DOES_NOT_ANSWER_IN_TIME)
    .arg("--ignored")
    .arg("--nocapture")
    .arg("--test-threads=1")
    .stdout(std::process::Stdio::piped())
    .stderr(std::process::Stdio::piped())
    .spawn()
    .expect("start the fixture the shipped runner waits for");
    // What: `child.stderr.take()` takes the read end out of the child handle and the discard drops it,
    //  which closes the only reader the pipe had.
    // Why: the fixture keeps the write end and must meet a refusal on its first line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.stderr.destroy();
    // ```
    let _ = child.stderr.take();
    let output = child
        .wait_with_output()
        .expect("read what the fixture printed");
    assert_the_fixture_ran(&output);
}


// region The wait after a stop is bounded, and each bound cites its measurement

/// What:
/// A program that ends as soon as it is stopped is answered as stopped,
/// within the bound,
/// and the answer says so.
/// Why:
/// This is the ordinary state of the deadline,
/// and it is what the new bound must leave exactly as it was:
/// a control that only proved an unanswered stop would also pass with every stop reported as unanswered.
#[test]
fn a_program_the_stop_ends_is_reported_stopped_within_the_bound() {
    let request: RunRequest =
        RunRequest::new("sh", &["-c", "exec sleep 300"]).with_deadline(Duration::from_millis(20));
    let child: std::process::Child = start_a_shell("exec sleep 300");
    let (said, say) = the_lines_said();
    let started: std::time::Instant = std::time::Instant::now();
    let answer = super::runner::wait_for_the_program(
        child,
        &request,
        Duration::from_secs(30),
        &say,
        &std::time::Instant::now,
    )
    .expect("the wait answers even when the program does not");
    let took: Duration = started.elapsed();
    // What:
    // the state the answer reports,
    // which has to be the stopped one and not the one about a program that is still there.
    // Why:
    // The two differ only in whether the system gave a status inside the bound,
    // so a control that did not name the state would pass on either.
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(answer.end.kind).toBe('stopped-at-the-deadline');
    // ```
    assert!(
        matches!(answer.end, TheEndOfAProgram::StoppedAtTheDeadline(_)),
        "a program a stop ends is answered as stopped: {:?}",
        answer.end
    );
    assert!(
        !answer.end.still_running_after_the_stop(),
        "the program was gone, so the clause about it still running must not be said: {:?}",
        answer.end
    );
    // What:
    // how long the whole wait took,
    // which is the deadline plus however long the stop took to be answered.
    // Why:
    // The bound is what keeps that second part small;
    // a control only on the reported figure would pass a wait that never returned.
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(took).toBeLessThan(20 + THE_BOUND_ON_ENDING_A_PROGRAM + slack);
    // ```
    assert!(
        took < Duration::from_millis(20) + THE_BOUND_ON_ENDING_A_PROGRAM + Duration::from_millis(200),
        "the whole wait is the deadline plus one stop within its bound: {took:?}"
    );
    assert!(said.borrow().is_empty(), "{:?}", said.borrow().join(" "));
}

/// What:
/// A program the kernel is holding when the stop is sent is reported as stopped and still there,
/// after the bound and not before it.
/// Why:
/// This is M-2's state:
/// `SIGKILL` to a program in an uninterruptible wait is pending until the call returns,
/// so the old `wait()` waited for as long as the kernel took and printed nothing.
/// The state is stated by the clock,
/// not by the program:
/// the wait reads the bound before it asks the system about the program,
/// so a clock that has already spent the bound makes the answer `StillRunningAfterTheStop` whatever the kernel has done with the program meanwhile.
/// That is what the earlier control lacked (L-11 of the second pass):
/// it relied on the first ask still answering "not yet",
/// which a descheduled test thread,
/// or a kernel that reaped the program before the ask,
/// turns into a failure on a correct build.
#[test]
fn a_program_the_stop_does_not_end_is_reported_after_the_bound_and_never_waited_for() {
    // What:
    // a real program behind the child handle, so the call has something to ask about,
    // and a clock that reports the bound spent on its first reading after the stop.
    // Why:
    // The state under test is "the system does not report this program gone inside the bound",
    // which no stand-in on this machine produces without a stalled disk;
    // the clock is the control's, so the state is reached without the program's help at all.
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn('sh', ['-c', 'exec sleep 300']);
    // const clock = aClockThatJumpsBy(jump);
    // ```
    let mut child: std::process::Child = start_a_shell("exec sleep 300");
    let jumps_by: Duration = THE_BOUND_ON_ENDING_A_PROGRAM;
    let clock = a_clock_that_jumps_by(jumps_by);
    // What:
    // the answer of the function that ends a program at its deadline,
    // asked for directly so the program it is given is never really stopped.
    // Why:
    // A control must not signal a program it then leaves running,
    // and the state below is the one this function reports when the system never answers.
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = endTheProgramAtItsDeadline(child, started, clock);
    // ```
    let started: std::time::Instant = std::time::Instant::now();
    let answer = super::runner::end_the_program_at_its_deadline(&mut child, started, &clock)
        .expect("the wait answers");
    let _ = child.kill();
    let _ = child.wait();
    // What:
    // whether the answer is the state about a program that is still there,
    // which is the whole of what the bound buys.
    // Why:
    // The old code had no such state: it waited until the kernel let the program go.
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(answer.end.kind).toBe('still-running-after-the-stop');
    // ```
    assert!(
        answer.end.still_running_after_the_stop(),
        "a program the system never reports gone is answered as still there: {:?}",
        answer.end
    );
    // What:
    // the figures the failure sentence gives,
    // the whole wait and the length of the stop.
    // Why:
    // Both are read from the clock the caller passed, so a person's sentence and a control's reading come from one place.
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(answer.end.waited()).toBeDefined(); expect(answer.end.stoppedFor).toBeGreaterThanOrEqual(jumpsBy);
    // ```
    assert!(
        answer.end.waited().is_some_and(|waited| return waited >= jumps_by),
        "the wait the answer names is at least one movement of the clock: {:?}",
        answer.end.waited()
    );
    let stopped_for: Duration = match answer.end {
        TheEndOfAProgram::StillRunningAfterTheStop { stopped_for, .. } => stopped_for,
        _ => panic!("the state was just checked: {:?}", answer.end),
    };
    assert!(
        stopped_for >= jumps_by,
        "the stop is reported as having lasted the bound it ran out: {stopped_for:?}"
    );
    assert_eq!(
        answer.output.stdout,
        Vec::<u8>::new(),
        "an ended question carries no stream"
    );
    assert!(
        answer.output.status.code().is_none(),
        "the status carried is the signal this command sent, which has no exit code"
    );
    assert_eq!(
        answer.output.status.signal(),
        Some(9),
        "the status carried names the stop this command sent"
    );
}

/// What:
/// The sentence a person reads when the stop did not end the program says so,
/// and the sentence for a stop that did says nothing about it.
/// Why:
/// The words are the whole of what a person has when a run stops answering,
/// and a sentence that promised an end that did not come would be false in exactly that state.
#[test]
fn the_deadline_sentence_says_whether_the_stop_was_answered() {
    let request: RunRequest =
        RunRequest::new("rustup", &["which", "--toolchain", "nightly", "rustc"])
            .with_deadline(THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS);
    // What:
    // the two stopped states,
    // one with a status the system gave and one without.
    // Why:
    // The difference between the two sentences is the one fact the states carry.
    // In TS you'd write (pseudocode):
    // ```ts
    // const answered = { kind: 'stopped-at-the-deadline', waited: 500 };
    // const unanswered = { kind: 'still-running-after-the-stop', waited: 600, stoppedFor: 100 };
    // ```
    let answered: TheEndOfAProgram =
        TheEndOfAProgram::StoppedAtTheDeadline(THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS);
    let unanswered: TheEndOfAProgram = TheEndOfAProgram::StillRunningAfterTheStop {
        at_the_deadline_after: THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS + THE_BOUND_ON_ENDING_A_PROGRAM,
        stopped_for: THE_BOUND_ON_ENDING_A_PROGRAM,
    };
    let quiet: String = super::install_support::the_deadline_failure(&request, &answered).message;
    let loud: String = super::install_support::the_deadline_failure(&request, &unanswered).message;
    assert!(
        !quiet.contains("still there"),
        "a stop the system answered says nothing about a program still running: {quiet}"
    );
    assert!(
        loud.contains("still there") && loud.contains("acts on no signal"),
        "a stop nothing acted on says the program may still be running and why: {loud}"
    );
    assert!(
        loud.contains("0.6 s"),
        "the sentence gives the wait this command really made, not only the bound: {loud}"
    );
    // What:
    // how the sentence names where its measurement was taken,
    // which is a machine and a date rather than "this machine".
    // Why:
    // A reader on a slower machine read "a measurement on this machine" as a fact about their own.
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(quiet).toContain('on one machine, on 2026-11-30');
    // expect(quiet).not.toContain('a measurement on this machine');
    // ```
    assert!(
        quiet.contains("on one machine, on 2026-11-30"),
        "the sentence says whose machine the measurement was taken on: {quiet}"
    );
    assert!(
        !quiet.contains("a measurement on this machine"),
        "the sentence does not claim the measurement was taken on the reader's machine: {quiet}"
    );
}

/// What:
/// The wait after a stop is bounded by a figure far above what those stops really took.
/// Why:
/// The bound exists for the state that has none;
/// a figure near an ordinary stop would report ordinary stops as unanswered.
#[test]
fn the_bound_on_ending_a_program_is_far_above_the_stops_measured() {
    // What:
    // the slowest of the 1,200 stops this release measured,
    // 5.8619 ms.
    // Why:
    // The ratio to that figure is the property under test, not a value this test chose.
    // In TS you'd write (pseudocode):
    // ```ts
    // const theSlowestStopMeasured = 5.8619;
    // ```
    let the_slowest_stop_measured: Duration = Duration::from_micros(5_862);
    assert!(
        THE_BOUND_ON_ENDING_A_PROGRAM >= the_slowest_stop_measured * 10,
        "the bound is at least ten times the slowest stop measured: {THE_BOUND_ON_ENDING_A_PROGRAM:?}"
    );
    assert!(
        THE_BOUND_ON_ENDING_A_PROGRAM < THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS,
        "an ended question still costs less than twice its deadline: {THE_BOUND_ON_ENDING_A_PROGRAM:?}"
    );
}

/// What:
/// The grain between asks,
/// over the cost of one ask,
/// is the CPU per second the grain spends,
/// and it matches the figure the record writes beside it.
/// Why:
/// The grain had no measurement beside it in the release this round mends;
/// this control and the record keep one derivation,
/// so a changed grain or a changed ask moves a control rather than only a sentence.
/// Which of the record's two figures it holds:
/// the nominal one,
/// the grain's own count of a thousand asks a second,
/// and not the rate the loop was measured at (911 to 925 asks a second),
/// because only the nominal figure follows from the grain and the measured cost of one ask.
/// The measured rate is a fact about how long a pause of a millisecond really lasts,
/// and `the_readme_and_the_record_state_the_same_two_figures_of_the_grain` holds it against the README and the record.
#[test]
fn the_grain_spends_the_cpu_per_second_the_record_says() {
    // What:
    // the cost of one ask this release measured,
    // 0.4045 microseconds over 2,000 asks against a program that was still running.
    // Why:
    // The figure is the round's measurement and not a value this control chose,
    // so the record it comes from is named here and the arithmetic below is the record's own sentence.
    // In TS you'd write (pseudocode):
    // ```ts
    // const theCostOfOneAskMeasured = 0.4045; // microseconds
    // ```
    let the_cost_of_one_ask_measured: Duration = Duration::from_nanos(405);
    // What:
    // how many asks a second the grain allows,
    // and the CPU those asks cost.
    // Why:
    // Both figures are derived from the grain and the measured cost rather than written twice.
    // In TS you'd write (pseudocode):
    // ```ts
    // const asksASecond = 1 / THE_GRAIN * 1_000_000; const cpuMsASecond = asksASecond * theCostOfOneAskMeasuredSeconds * 1000;
    // ```
    let asks_a_second: f64 = 1_000_000.0 / THE_GRAIN_OF_A_PROGRAM_THAT_CLOSED_ITS_PIPES.as_micros() as f64;
    let cpu_ms_a_second: f64 =
        asks_a_second * the_cost_of_one_ask_measured.as_secs_f64() * 1_000.0;
    assert!(
        (asks_a_second - 1_000.0).abs() < 1.0,
        "a one-millisecond grain is a thousand asks a second: {asks_a_second}"
    );
    assert!(
        (cpu_ms_a_second - 0.405).abs() < 0.01,
        "the asking costs about 0.4 ms of CPU per second of waiting: {cpu_ms_a_second}"
    );
    // What:
    // the CPU the whole 0.5 s a `rustup` question may spend in this loop costs,
    // which is the figure the record quotes for that state.
    // Why:
    // It is the interesting one: the state the grain exists for lasts at most one deadline.
    // In TS you'd write (pseudocode):
    // ```ts
    // const cpuInOneDeadline = cpuMsASecond * THE_DEADLINE / 1000;
    // ```
    let cpu_in_one_deadline: f64 =
        cpu_ms_a_second * THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS.as_secs_f64();
    assert!(
        (cpu_in_one_deadline - 0.203).abs() < 0.01,
        "the whole deadline costs about 0.2 ms of CPU in this loop: {cpu_in_one_deadline}"
    );
    // What:
    // the same two figures worked out from the rate the loop was measured at,
    // 911 to 925 asks a second,
    // rather than from the grain.
    // Why:
    // The record holds both, and the README and the record have to say the same thing about them;
    // a control on the nominal pair alone let the record's 458 asks stand beside a 0.203 ms that only the
    // nominal pair gives (L-10 of the second pass).
    // In TS you'd write (pseudocode):
    // ```ts
    // const measuredAsks = [911, 925]; const measuredCpuMs = measuredAsks.map(a => a * 0.4045 / 1000);
    // ```
    let slowest_measured_asks_a_second: f64 = 911.0;
    let fastest_measured_asks_a_second: f64 = 925.0;
    let measured_cpu_ms_a_second: f64 =
        slowest_measured_asks_a_second * the_cost_of_one_ask_measured.as_secs_f64() * 1_000.0;
    assert!(
        measured_cpu_ms_a_second > 0.36 && measured_cpu_ms_a_second < 0.38,
        "the measured rate costs about 0.37 ms of CPU per second: {measured_cpu_ms_a_second}"
    );
    // What:
    // the asks and the CPU one whole deadline costs at the measured rate,
    // which is the record's 458 asks and the 0.185 ms that follows from it.
    // Why:
    // This is the pair the record mixes with the nominal one, and the README and the record must agree on it.
    // In TS you'd write (pseudocode):
    // ```ts
    // const measuredAsksInADeadline = 915 * THE_DEADLINE; const measuredCpuInADeadline = measuredAsksInADeadline * 0.4045 / 1000;
    // ```
    let measured_asks_in_one_deadline: f64 =
        (slowest_measured_asks_a_second + fastest_measured_asks_a_second) / 2.0
            * THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS.as_secs_f64();
    let measured_cpu_in_one_deadline: f64 =
        measured_asks_in_one_deadline * the_cost_of_one_ask_measured.as_secs_f64() * 1_000.0;
    assert!(
        (measured_asks_in_one_deadline - 458.0).abs() < 2.0,
        "the whole deadline is about 458 asks at the measured rate: {measured_asks_in_one_deadline}"
    );
    assert!(
        (measured_cpu_in_one_deadline - 0.185).abs() < 0.005,
        "the whole deadline costs about 0.185 ms of CPU at the measured rate: {measured_cpu_in_one_deadline}"
    );
}

/// What:
/// A request with no deadline never reaches the asking loop:
/// the blocking wait answers it,
/// and the clock the loop reads on every pass is read at most a handful of times.
/// Why:
/// This is the other half of the earlier read's L-8:
/// the release asked about a program that closed its pipes every millisecond for as long as it ran,
/// and a request with no deadline is most of the programs this tool starts.
/// The count of the clock's readings is the one thing that tells the two paths apart from outside:
/// the blocking wait reads the clock at the start and once when it asks whether a deadline has passed,
/// and the asking loop reads it once on every pass,
/// so half a second of asking is hundreds of readings and the blocking wait is two.
/// The earlier control asserted only that the program ended on its own within its own half second,
/// which the asking loop answers exactly as the blocking wait does,
/// so putting the loop back left it green (L-11 of the second pass).
#[test]
fn a_request_with_no_deadline_is_waited_for_without_asking() {
    // What:
    // a program that closes both pipes at once and then runs for a measured half second,
    // with no deadline on the request,
    // and a clock that counts its own readings.
    // Why:
    // The state the asking loop was written for is exactly this one,
    // and the count is what says whether that loop ran.
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = RunRequest::new('sh', ['-c', 'exec 1>&- 2>&-; exec sleep 0.5']);
    // const [readings, clock] = aClockThatCountsItsReadings();
    // ```
    let request: RunRequest =
        RunRequest::new("sh", &["-c", "exec 1>&- 2>&-; exec sleep 0.5"]);
    let child: std::process::Child = start_a_shell("exec 1>&- 2>&-; exec sleep 0.5");
    let (said, say) = the_lines_said();
    let (readings, clock) = a_clock_that_counts_its_readings();
    let started: std::time::Instant = std::time::Instant::now();
    let answer = super::runner::wait_for_the_program(
        child,
        &request,
        A_WAIT_LONGER_THAN_ORDINARY,
        &say,
        &clock,
    )
    .expect("the wait answers");
    let took: Duration = started.elapsed();
    assert_eq!(
        answer.end,
        TheEndOfAProgram::EndedOnItsOwn,
        "a request with no deadline is never ended by one: {:?}",
        answer.end
    );
    assert!(
        took >= Duration::from_millis(500),
        "the wait is as long as the program ran and no shorter: {took:?}"
    );
    assert!(
        said.borrow().is_empty(),
        "half a second is inside the notice's bound: {:?}",
        said.borrow()
    );
    // What:
    // how many times the wait read the clock it was given,
    // which is two on the blocking wait and one per pass on the asking loop.
    // Why:
    // A loop that asks every millisecond for half a second reads the clock hundreds of times,
    // so a handful is what "without asking" means in a figure a control can hold.
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(readings.value).toBeLessThan(10);
    // ```
    assert!(
        readings.get() < 10,
        "the blocking wait read the clock {} times in {:?}; the asking loop reads it once a millisecond, which is hundreds",
        readings.get(),
        took
    );
}

// endregion

/// What:
/// The example sentence the README prints for an ended question is the one this code really prints.
/// Why:
/// The README's block is the sentence a person meets when a `rustup` question does not answer,
/// and it was left holding the words "a measurement on this machine" for every machine (L-5).
/// A copy that no control compares drifts the moment the code's words change,
/// so this reads the README and asks it for the sentence built here.
#[test]
fn the_readme_quotes_the_sentence_the_deadline_really_prints() {
    // What:
    // the question the README's example ran,
    // and the state it describes: the deadline passed and the stop was answered.
    // Why:
    // The sentence differs by which question was asked and by whether the stop was answered,
    // so a control has to state both.
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = new RunRequest('rustup', ['which', '--toolchain', 'nightly-2026-11-30', 'rustc'], { deadline: 500 });
    // const end = { kind: 'stopped-at-the-deadline', waited: 500 };
    // ```
    let request: RunRequest = RunRequest::new(
        "rustup",
        &["which", "--toolchain", "nightly-2026-11-30", "rustc"],
    )
    .with_deadline(THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS);
    let end: TheEndOfAProgram =
        TheEndOfAProgram::StoppedAtTheDeadline(THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS);
    let message: String = super::install_support::the_deadline_failure(&request, &end).message;
    // What:
    // the README's own text,
    // compiled into the test binary so the control reads the file this crate ships.
    // Why:
    // A doc-drift control has to read the shipped document and not a copy of it.
    // In TS you'd write (pseudocode):
    // ```ts
    // const readme = readFileSync(new URL('../../README.md', import.meta.url), 'utf8');
    // ```
    let readme: &str = include_str!("../../README.md");
    assert!(
        readme.contains(&message),
        "the README must quote this sentence word for word: {message}"
    );
    assert!(
        !readme.contains("a measurement on this machine"),
        "the README must not claim the measurement describes the reader's machine"
    );
}

/// What:
/// The README's paragraph and the record's section state the same two figures of the grain,
/// the nominal one and the measured one,
/// and neither of them writes a figure of one beside a count of the other.
/// Why:
/// L-10 of the second pass of `0.2.7-alpha.31`:
/// the README and the constant said about 915 asks a second and 0.37 ms of CPU per second,
/// the record and the control said a thousand asks a second and 0.405 ms,
/// and the record's own 458 asks stood beside a 0.203 ms that only the nominal count gives.
/// The figures are the measurement's,
/// so only a control that reads both texts can keep them together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const text of [README, RECORD]) { expect(text).toContain('0.405'); expect(text).toContain('911 to 925'); }
/// ```
#[test]
fn the_readme_and_the_record_state_the_same_two_figures_of_the_grain() {
    // What:
    // the README the crate ships and the record beside it,
    // compiled into this test binary so the control reads the files themselves.
    // Why:
    // A sentence copied into a control proves nothing about the files a person reads,
    // and the two texts are what drifted apart.
    // In TS you'd write (pseudocode):
    // ```ts
    // const readme = readFileSync('../../README.md', 'utf8'); const record = readFileSync('../../doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md', 'utf8');
    // ```
    let readme: &str = include_str!("../../README.md");
    let record: &str = include_str!(
        "../../doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md"
    );
    // What:
    // the figures each text has to hold,
    // the nominal pair and the measured pair,
    // with the measured rate written as the range the record took it over.
    // Why:
    // The two pairs are what the round agreed to state apart;
    // a text that loses one of them leaves a reader with the other and no way to tell which is which.
    // In TS you'd write (pseudocode):
    // ```ts
    // const figures = ['0.405', '0.203', '0.37', '0.185', '911 to 925'];
    // ```
    let figures: [&str; 5] = ["0.405", "0.203", "0.37", "0.185", "911 to 925"];
    for figure in figures {
        assert!(
            readme.contains(figure),
            "the README states the grain's figure {figure}"
        );
        assert!(
            record.contains(figure),
            "the record states the grain's figure {figure}"
        );
    }
    // What:
    // whether either text still calls the grain's own count the measured one.
    // Why:
    // "about 915 asks a second" was the README's sentence for the nominal grain,
    // and that wording is what put one figure of the pair beside the other's name.
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(readme).not.toContain('about 915 asks'); expect(record).not.toContain('about 915 asks');
    // ```
    assert!(
        !readme.contains("about 915 asks"),
        "the README names the measured rate as a range and the grain's count as a thousand"
    );
    assert!(
        !record.contains("about 915 asks"),
        "the record names the measured rate as a range and the grain's count as a thousand"
    );
}
