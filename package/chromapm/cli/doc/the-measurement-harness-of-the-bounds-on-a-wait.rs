//! What:
//! The harness that measured the figures beside `mpm-shadow`'s bounds:
//! how long an ordinary program takes to be reported ended after `SIGKILL`,
//! how long a named program takes to be reported ended after `SIGKILL`
//! (the verb the round of 2026-12-01 added to stop the repository link check program itself),
//! what asking whether a program that closed its pipes has ended costs at two
//! grains,
//! how far `std::thread::sleep` overshoots the pause it is asked for,
//! and what one such ask costs on its own.
//! Why:
//! A record that quotes a figure has to name the command that measured it,
//! and
//! this file is that command:
//! `rustc --edition=2024 -O` builds it and one argument picks the
//! measurement.
//! It is not part of the crate,
//! nothing in the crate depends on it,
//! and no build
//! reads it:
//! it is here so the figures in
//! `the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md` can be
//! taken again on another machine.
//!
//! Run it as:
//!
//! ```sh
//! mkdir --parents "${HOME}/temp/agent/the-bounds-on-a-wait"
//! rustc --edition=2024 -O -o "${HOME}/temp/agent/the-bounds-on-a-wait/the_measurements" \
//!   package/chromapm/cli/doc/the-measurement-harness-of-the-bounds-on-a-wait.rs
//! "${HOME}/temp/agent/the-bounds-on-a-wait/the_measurements" end-of-a-killed-program 600
//! "${HOME}/temp/agent/the-bounds-on-a-wait/the_measurements" end-of-a-stopped-program 500 20 \
//!   the-check program:<file> the-stand-in stand-in:exec\ sleep\ 30
//! ```
//!
//! The second verb takes the number of rounds,
//! the pause before the stop in milliseconds,
//! and then one `name` and one `spec` for each arm:
//! `program:<file>` starts that executable,
//! and `stand-in:<shell script>` starts `sh -c <script>`.
//! Both arms are started the way the runner starts a program
//! (nothing on standard input,
//! both streams captured),
//! and `program:` arms inherit this harness's environment,
//! so the `HOME` the scope sets is the home whose identity file the program reads.
//!
//! Run it in a capped scope,
//! as this repository's rules ask:
//!
//! ```sh
//! systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
//!   --property=RuntimeMaxSec=20min --property=MemoryMax=2G --property=CPUQuota=150% \
//!   --property=TasksMax=256 --property=IOWeight=1 -- \
//!   "${HOME}/temp/agent/the-bounds-on-a-wait/the_measurements" end-of-a-killed-program 600
//! ```
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_measurements.ts
//! const which = process.argv[2];
//! if (which === 'end-of-a-killed-program') printEndOfAKilledProgram(Number(process.argv[3]));
//! if (which === 'poll-grain') printPollGrain(Number(process.argv[3]));
//! if (which === 'sleep-overshoot') printSleepOvershoot(Number(process.argv[3]));
//! ```

/// Imports `ExitStatus` and the process types from the standard library.
/// What:
/// `Child`,
/// `Command`,
/// `ExitStatus` and `Stdio` are the standard library's
/// types for starting another program and reading what became of it.
/// Why:
/// The measurement has to start real programs and kill them,
/// which is exactly
/// what the code under measurement does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    ExitStatus,
    Stdio,
};
/// Imports `Instant`,
/// the monotonic clock reading,
/// and `Duration`,
/// a length of
/// time.
/// Why:
/// Every figure here is a length of time measured from one reading to another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const started = performance.now();
/// const tookMs = performance.now() - started;
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
/// `fn main()` reads the measurement's name and its round count from the
/// command line and prints that measurement's lines.
/// Why:
/// One binary with four verbs keeps the figures comparable:
/// they are printed by
/// the same clock and the same parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): void { const [which, rounds] = process.argv.slice(2); ... }
/// ```
fn main() {
    // What:
    // the measurement verb,
    // taken as the first argument,
    // and the round count,
    // taken as the second.
    // Why:
    // A record has to say which arm and how many rounds produced a figure.
    // In TS you'd write (pseudocode):
    // ```ts
    // const which = process.argv[2] ?? ''; const rounds = Number(process.argv[3] ?? '0');
    // ```
    let mut arguments: Vec<String> = std::env::args().collect();
    let which: &str = arguments.get(1).map(String::as_str).unwrap_or("");
    let rounds: usize = arguments
        .get(2)
        .and_then(|text| text.parse().ok())
        .unwrap_or(100);
    if which == "end-of-a-killed-program" {
        print_the_end_of_a_killed_program(rounds);
        return;
    }
    if which == "end-of-a-stopped-program" {
        // What:
        // the pause before the stop,
        // taken as the third argument in milliseconds.
        // Why:
        // A program's own life is short or long, and the figure has to say how
        // far into that life the stop landed.
        // In TS you'd write (pseudocode):
        // ```ts
        // const pauseMs = Number(process.argv[4] ?? '20');
        // ```
        let pause_ms: u64 = arguments
            .get(3)
            .and_then(|text| text.parse().ok())
            .unwrap_or(20);
        // What:
        // the arms,
        // taken as one name and one spec after the pause,
        // so the count of them is half of what is left.
        // Why:
        // The name is what a reader of the table looks the figure up by.
        // In TS you'd write (pseudocode):
        // ```ts
        // const arms = process.argv.slice(5);
        // ```
        let arm_arguments: Vec<String> = arguments.split_off(4);
        print_the_end_of_a_stopped_program(rounds, pause_ms, &arm_arguments);
        return;
    }
    if which == "poll-grain" {
        print_the_poll_grain(rounds);
        return;
    }
    if which == "sleep-overshoot" {
        print_the_sleep_overshoot(rounds);
        return;
    }
    if which == "cost-of-an-ask" {
        print_the_cost_of_an_ask(rounds);
        return;
    }
    eprintln!(
        "usage: the_measurements <end-of-a-killed-program|end-of-a-stopped-program|poll-grain|sleep-overshoot|cost-of-an-ask> [rounds] [pause-ms] [name spec]..."
    );
    std::process::exit(2);
}

/// What:
/// The stand-in programs the first two measurements start,
/// as the script text a shell runs,
/// each with the name this harness prints for it.
/// Why:
/// The arms have to differ in one fact only,
/// so a difference in the figures belongs to that fact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARMS: [name: string, script: string][] = [['closed-its-pipes', 'exec 1>&- 2>&-; exec sleep 30'], ['open-pipes', 'exec sleep 30']];
/// ```
const ARMS: [(&str, &str); 2] = [
    (
        "closed-its-pipes",
        "exec 1>&- 2>&-; exec sleep 30",
    ),
    ("open-pipes", "exec sleep 30"),
];

/// What:
/// `fn start_a_stand_in(script: &str) -> Child` starts `sh -c <script>` with
/// both pipes captured and nothing on standard input.
/// Why:
/// This is the shape `ProcessRunner` starts a program in,
/// so the figures belong to the state the code under measurement creates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startAStandIn(script: string) { return spawn('sh', ['-c', script], { stdio: ['ignore', 'pipe', 'pipe'] }); }
/// ```
fn start_a_stand_in(script: &str) -> Child {
    return Command::new("sh")
        .arg("-c")
        .arg(script)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start the stand-in");
}

/// What:
/// `fn the_reading(sorted: &mut [Duration], share: f64) -> Duration` is one
/// sorted sample's reading at `share` of the way through it.
/// Why:
/// A median and a slowest sample are both this one function,
/// so the two figures are read the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theReading(sorted: number[], share: number): number { return sorted[Math.min(sorted.length - 1, Math.floor(share * sorted.length))]; }
/// ```
fn the_reading(
    sorted: &mut [Duration],
    share: f64,
) -> Duration {
    sorted.sort();
    let index: usize = ((share * sorted.len() as f64) as usize).min(sorted.len() - 1);
    return sorted[index];
}

/// What:
/// `fn print_the_end_of_a_killed_program(rounds)` prints,
/// round by round,
/// how long `kill()` followed by `wait()` took for each arm,
/// then each arm's median and slowest.
/// Why:
/// That pair is the wait `end_the_program_at_its_deadline` used to make with no
/// bound,
/// so its spread is what a bound on that wait has to sit above.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printTheEndOfAKilledProgram(rounds: number): void { for (const [name, script] of ARMS) { ... } }
/// ```
fn print_the_end_of_a_killed_program(rounds: usize) {
    println!("measurement\tend-of-a-killed-program");
    println!("round\tarm\tms_from_the_kill_to_the_reported_end");
    // What:
    // one list of readings per arm,
    // filled round by round so the two arms share each round's conditions.
    // Why:
    // Interleaving the arms is what keeps a slow moment of the machine from
    // landing on one arm only.
    // In TS you'd write (pseudocode):
    // ```ts
    // const readings: Record<string, number[]> = { 'closed-its-pipes': [], 'open-pipes': [] };
    // ```
    let mut readings: Vec<Vec<Duration>> = vec![Vec::new(), Vec::new()];
    for round in 0..rounds {
        for (index, (name, script)) in ARMS.iter().enumerate() {
            // What:
            // the program,
            // started the way the runner starts one.
            // Why:
            // The kill has to land on a program that is really running.
            // In TS you'd write (pseudocode):
            // ```ts
            // const child = startAStandIn(script);
            // ```
            let mut child: Child = start_a_stand_in(script);
            // A pause so the program is settled behind its own `exec` before the kill,
            // which is the state the code asks about.
            std::thread::sleep(Duration::from_millis(20));
            // What:
            // the moment the stop is sent,
            // and the wait the code then made with no bound.
            // Why:
            // The figure is the whole of that wait.
            // In TS you'd write (pseudocode):
            // ```ts
            // const sent = Instant.now(); child.kill(); const status: ExitStatus = child.wait();
            // ```
            let sent: Instant = Instant::now();
            let _ = child.kill();
            let _status: ExitStatus = child.wait().expect("wait for the stand-in");
            let took: Duration = sent.elapsed();
            readings[index].push(took);
            println!("{round}\t{name}\t{:.4}", took.as_secs_f64() * 1000.0);
        }
    }
    println!("arm\tmedian_ms\tslowest_ms\tsamples");
    for (index, (name, _)) in ARMS.iter().enumerate() {
        let mut samples: Vec<Duration> = readings[index].clone();
        let median: Duration = the_reading(&mut samples, 0.5);
        let slowest: Duration = the_reading(&mut samples, 0.999);
        println!(
            "{name}\t{:.4}\t{:.4}\t{}",
            median.as_secs_f64() * 1000.0,
            slowest.as_secs_f64() * 1000.0,
            samples.len()
        );
    }
}

/// What:
/// `fn start_the_program_an_arm_names(spec: &str) -> Child` starts the program
/// one arm of `end-of-a-stopped-program` names.
/// A spec of the form `program:<file>` starts that executable directly,
/// the way the runner starts the installed check program;
/// a spec of the form `stand-in:<shell script>` starts `sh -c <script>`.
/// Why:
/// The verb has to be able to start the real program the bound is about and a stand-in beside it in the same round,
/// and one function is what keeps both arms in the shape the runner uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startTheProgramAnArmNames(spec: string) { const [kind, rest] = spec.split(/:(.*)/s); if (kind === 'program') return spawn(rest, [], { stdio: ['ignore', 'pipe', 'pipe'] }); return startAStandIn(rest); }
/// ```
fn start_the_program_an_arm_names(spec: &str) -> Child {
    // What:
    // the two halves of the spec,
    // the word before the first colon and everything after it.
    // Why:
    // The kind of start and the program it starts are told apart here once, so
    // no caller parses the spec again.
    // In TS you'd write (pseudocode):
    // ```ts
    // const [kind, rest] = [spec.slice(0, spec.indexOf(':')), spec.slice(spec.indexOf(':') + 1)];
    // ```
    let (kind, rest): (&str, &str) = spec
        .split_once(':')
        .expect("an arm spec is <kind>:<what to start>");
    if kind == "stand-in" {
        // What:
        // the stand-in arm, started by the same function the other verbs use.
        // Why:
        // A stand-in that was started by two different functions would not be
        // the same control.
        // In TS you'd write (pseudocode):
        // ```ts
        // return startAStandIn(rest);
        // ```
        return start_a_stand_in(rest);
    }
    // What:
    // the command that starts the named program,
    // with nothing on standard input and both streams captured, exactly as
    // `repository_link_cause` starts the check.
    // Why:
    // A program started in another shape would answer about another state.
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command(rest); command.stdin('null'); command.stdout('piped'); command.stderr('piped');
    // ```
    let mut command: Command = Command::new(rest);
    let _stdin_null: &mut Command = command.stdin(Stdio::null());
    let _stdout_piped: &mut Command = command.stdout(Stdio::piped());
    let _stderr_piped: &mut Command = command.stderr(Stdio::piped());
    // What:
    // the started program,
    // which is this arm's program for this round.
    // Why:
    // The arm has to hold a `Child` so the round can read its state and stop
    // it.
    // In TS you'd write (pseudocode):
    // ```ts
    // return command.spawn();
    // ```
    return command.spawn().expect("start the program this arm names");
}

/// What:
/// `fn the_state_the_system_reports(pid: u32) -> char` is the letter the kernel
/// reports in field 3 of `/proc/<pid>/stat` for a process this harness started.
/// `R` is running,
/// `S` is a wait the system can end,
/// `D` is a wait it cannot,
/// `Z` is a program that has ended and has not been reaped.
/// Why:
/// A stop means something only about a program that was still there,
/// and this letter is the one fact that proves it was without a `try_wait`,
/// which would reap the program before the stop was sent to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theStateTheSystemReports(pid: number): string { return readFileSync(`/proc/${pid}/stat`, 'utf8').split(') ')[1][0]; }
/// ```
fn the_state_the_system_reports(pid: u32) -> char {
    // What:
    // the whole text of the program's own record,
    // which this account may read because this harness started the program.
    // Why:
    // The fields are counted after the name, which may hold spaces and
    // brackets, so the text is cut at the last bracket first.
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync(`/proc/${pid}/stat`, 'utf8');
    // ```
    let text: String = std::fs::read_to_string(format!("/proc/{pid}/stat")).expect("read the program's record");
    let after_name: &str = text.rsplit_once(')').expect("the record holds the name in brackets").1;
    // What:
    // the letter itself,
    // the first character of field 3.
    // Why:
    // It is the state the program was in when the stop was sent.
    // In TS you'd write (pseudocode):
    // ```ts
    // return afterName.trim()[0];
    // ```
    return after_name
        .trim_start()
        .chars()
        .next()
        .expect("the record holds a state letter");
}

/// What:
/// the bound the shipped wait after a stop keeps,
/// in milliseconds,
/// which is `THE_BOUND_ON_ENDING_THE_CHECK` in `src/toolchain/repository_link_cause.rs`:
/// 300 since the round of 2026-12-01,
/// and 100 when the runs the record quotes were taken.
/// Why:
/// The shipped loop's shape is reproduced here rather than derived,
/// so the figure this verb prints is the wait a person really makes.
/// No run the record quotes ever spent the bound,
/// so the two values give the same figures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_BOUND = 300;
/// ```
const THE_BOUND_IN_MILLISECONDS: u64 = 300;

/// What:
/// the pause the shipped wait asks between two questions about the program,
/// in milliseconds,
/// which is `CHECK_POLL` in `src/toolchain/repository_link_cause.rs`.
/// Why:
/// The person's wait is this pause after the answer the system gives,
/// so a measurement of the shipped wait has to ask at the shipped grain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_POLL = 10;
/// ```
const THE_POLL_IN_MILLISECONDS: u64 = 10;

/// What:
/// `fn print_the_end_of_a_stopped_program(rounds, pause_ms, arm_arguments)` prints,
/// round by round and arm by arm,
/// the state a program was in when the stop was sent and how long it took to be reported gone,
/// in both shapes the code uses:
/// `the-end`,
/// a blocking `wait()` right after the stop,
/// and `the-shipped-loop`,
/// the shipped wait's own loop with the bound the code ships
/// and its 10 ms pause.
/// Why:
/// A bound on the wait after a stop has to sit above the longest a real stop of this program takes,
/// and the two shapes say what the program cost and what the shipped loop adds to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printTheEndOfAStoppedProgram(rounds: number, pauseMs: number, armArguments: string[]): void { ... }
/// ```
fn print_the_end_of_a_stopped_program(
    rounds: usize,
    pause_ms: u64,
    arm_arguments: &[String],
) {
    println!("measurement\tend-of-a-stopped-program");
    println!("pause_ms\t{pause_ms}");
    // What:
    // the arms,
    // one name and one spec each, in the order they were given.
    // Why:
    // The arms are interleaved in every round, so a slow moment of the machine
    // lands on all of them and not on one.
    // In TS you'd write (pseudocode):
    // ```ts
    // const arms = []; for (let i = 0; i + 1 < armArguments.length; i += 2) arms.push([armArguments[i], armArguments[i + 1]]);
    // ```
    let mut arms: Vec<(&str, &str)> = Vec::new();
    for pair in arm_arguments.chunks(2) {
        if let [name, spec] = pair {
            arms.push((name.as_str(), spec.as_str()));
        }
    }
    // What:
    // the two shapes the stop is measured in,
    // each with the word the table prints for it.
    // Why:
    // The blocking wait is the figure the record's earlier measurement took,
    // and the loop is the shape the shipped code has.
    // In TS you'd write (pseudocode):
    // ```ts
    // const shapes = ['the-end', 'the-shipped-loop'];
    // ```
    let shapes: [&str; 2] = ["the-end", "the-shipped-loop"];
    println!("round\tarm\tstate_at_the_stop\tshape\tasks\tbound_ran_out\tms_from_the_kill_to_the_reported_end");
    // What:
    // one list of readings and one count of rounds that were not stops per arm
    // and shape,
    // indexed arm times two plus shape.
    // Why:
    // A round whose program had already ended is not a stop,
    // and counting it as a zero would make the figures look faster than they are.
    // In TS you'd write (pseudocode):
    // ```ts
    // const readings = arms.map(() => shapes.map(() => [] as number[])); const notStopped = arms.map(() => shapes.map(() => 0));
    // ```
    let mut readings: Vec<Vec<Duration>> = vec![Vec::new(); arms.len() * shapes.len()];
    let mut not_stopped: Vec<usize> = vec![0; arms.len() * shapes.len()];
    for round in 0..rounds {
        for (arm_index, (name, spec)) in arms.iter().enumerate() {
            for (shape_index, shape) in shapes.iter().enumerate() {
                // What:
                // the program this round and this shape stops,
                // started the way the runner starts one.
                // Why:
                // The stop has to land on a program that is really running.
                // In TS you'd write (pseudocode):
                // ```ts
                // const child = startTheProgramAnArmNames(spec);
                // ```
                let mut child: Child = start_the_program_an_arm_names(spec);
                let pid: u32 = child.id();
                std::thread::sleep(Duration::from_millis(pause_ms));
                // What:
                // the state the program was in when the stop was sent,
                // read before the stop so the reading is of the running program.
                // Why:
                // `Z` says the round is not a stop at all.
                // In TS you'd write (pseudocode):
                // ```ts
                // const state = theStateTheSystemReports(pid);
                // ```
                let state: char = the_state_the_system_reports(pid);
                // What:
                // the moment the stop is sent,
                // which every figure is measured from.
                // Why:
                // The person's wait starts at the stop.
                // In TS you'd write (pseudocode):
                // ```ts
                // const sent = performance.now();
                // ```
                let sent: Instant = Instant::now();
                let _ = child.kill();
                // What:
                // how many questions this round asked about the program,
                // and whether the bound ran out before an answer came.
                // Why:
                // The asking is what the bound pays for,
                // and a bound that ran out is the state the sentence describes.
                // In TS you'd write (pseudocode):
                // ```ts
                // let asks = 0; let boundRanOut = false;
                // ```
                let mut asks: u64 = 0;
                let mut bound_ran_out: bool = false;
                let took: Duration = if *shape == "the-end" {
                    // What:
                    // the blocking wait the released code made,
                    // which returns when the system reports the program gone.
                    // Why:
                    // This is the figure the record's earlier measurement took,
                    // so the two can be read side by side.
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // child.wait(); return performance.now() - sent;
                    // ```
                    let _status: ExitStatus = child.wait().expect("wait for the program");
                    sent.elapsed()
                }
                else {
                    // What:
                    // the shipped wait's own loop,
                    // which reads the clock before each question and pauses its
                    // grain after each one.
                    // Why:
                    // The person's wait is this loop's,
                    // so its figure is the one the bound is compared with.
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // for (;;) { asks++; if (performance.now() - sent >= THE_BOUND) { boundRanOut = true; break; } if (child.tryWait() !== undefined) break; sleep(THE_POLL); } return performance.now() - sent;
                    // ```
                    let stopped_at: Instant = sent;
                    loop {
                        asks += 1;
                        if stopped_at.elapsed() >= Duration::from_millis(THE_BOUND_IN_MILLISECONDS) {
                            bound_ran_out = true;
                            break;
                        }
                        let asked: Option<ExitStatus> = child.try_wait().expect("ask whether the program ended");
                        if asked.is_some() {
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(THE_POLL_IN_MILLISECONDS));
                    }
                    sent.elapsed()
                };
                let index: usize = arm_index * shapes.len() + shape_index;
                if state == 'Z' {
                    not_stopped[index] += 1;
                }
                else {
                    readings[index].push(took);
                }
                println!(
                    "{round}\t{name}\t{state}\t{shape}\t{asks}\t{bound_ran_out}\t{:.4}",
                    took.as_secs_f64() * 1000.0
                );
            }
        }
    }
    println!("arm\tshape\tmedian_ms\tslowest_ms\tsamples\tnot_stopped");
    for (arm_index, (name, _)) in arms.iter().enumerate() {
        for (shape_index, shape) in shapes.iter().enumerate() {
            let index: usize = arm_index * shapes.len() + shape_index;
            let mut samples: Vec<Duration> = readings[index].clone();
            if samples.is_empty() {
                println!("{name}\t{shape}\t-\t-\t0\t{}", not_stopped[index]);
                continue;
            }
            let median: Duration = the_reading(&mut samples, 0.5);
            let slowest: Duration = the_reading(&mut samples, 0.999);
            println!(
                "{name}\t{shape}\t{:.4}\t{:.4}\t{}\t{}",
                median.as_secs_f64() * 1000.0,
                slowest.as_secs_f64() * 1000.0,
                samples.len(),
                not_stopped[index]
            );
        }
    }
}

/// What:
/// `fn cpu_ticks() -> u64` is this process's own user plus system time in
/// clock ticks of 10 ms,
/// read from `/proc/self/stat` fields 14 and 15.
/// Why:
/// The cost of asking whether a program has ended is CPU burned in this
/// process,
/// and that is where the kernel reports it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cpuTicks(): number { const fields = stat().split(' '); return Number(fields[13]) + Number(fields[14]); }
/// ```
fn cpu_ticks() -> u64 {
    // What:
    // the whole text of this process's own record,
    // which is world readable and holds no credential.
    // Why:
    // The fields are counted after the name, which may hold spaces and brackets.
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync('/proc/self/stat', 'utf8');
    // ```
    let text: String = std::fs::read_to_string("/proc/self/stat").expect("read this process's record");
    let after_name: &str = text.rsplit_once(')').expect("the record holds the name in brackets").1;
    let fields: Vec<&str> = after_name.split_whitespace().collect();
    let user: u64 = fields[11].parse().expect("user time");
    let system: u64 = fields[12].parse().expect("system time");
    return user + system;
}

/// What:
/// `fn print_the_poll_grain(rounds)` prints,
/// per round and per grain,
/// how many times the loop asked whether the program had ended,
/// how long the program ran after its pipes ended,
/// and how much of this process's CPU the asking cost.
/// Why:
/// The grain is the pause between two asks while a program that closed its
/// pipes keeps running,
/// so these are the two sides of the trade it makes:
/// the asks it costs and the delay it adds to learning the program ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printThePollGrain(rounds: number): void { for (const grain of [1, 10]) { ... } }
/// ```
fn print_the_poll_grain(rounds: usize) {
    println!("measurement\tpoll-grain");
    // What:
    // the two grains compared,
    // the shipped one and one ten times longer.
    // Why:
    // A second arm is the control: it shows whether the figure moves with the
    // grain at all, and by how much.
    // In TS you'd write (pseudocode):
    // ```ts
    // const grains = [1, 10];
    // ```
    let grains: [u64; 2] = [1, 10];
    println!("round\tgrain_ms\tasks\tran_ms\tcpu_ms\tasks_a_second");
    for round in 0..rounds {
        for grain in grains {
            // What:
            // a program that closes both pipes and then keeps running for a
            // measured while, which is the only state the grain is used in.
            // Why:
            // The loop below runs for exactly as long as this program keeps
            // running, so its length is the loop's length.
            // In TS you'd write (pseudocode):
            // ```ts
            // const child = startAStandIn('exec 1>&- 2>&-; exec sleep 3');
            // ```
            let mut child: Child = start_a_stand_in("exec 1>&- 2>&-; exec sleep 3");
            let before: u64 = cpu_ticks();
            let started: Instant = Instant::now();
            // What:
            // how many times this round asked.
            // Why:
            // The asks are what the CPU figure is spent on.
            // In TS you'd write (pseudocode):
            // ```ts
            // let asks = 0;
            // ```
            let mut asks: u64 = 0;
            loop {
                asks += 1;
                if child.try_wait().expect("ask whether the program ended").is_some() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(grain));
            }
            let ran: Duration = started.elapsed();
            let after: u64 = cpu_ticks();
            // A clock tick is 10 ms, so a difference of ticks is 10 ms each.
            let cpu: f64 = (after - before) as f64 * 10.0;
            println!(
                "{round}\t{grain}\t{asks}\t{:.2}\t{:.0}\t{:.0}",
                ran.as_secs_f64() * 1000.0,
                cpu,
                asks as f64 / ran.as_secs_f64()
            );
        }
    }
}

/// What:
/// `fn print_the_sleep_overshoot(rounds)` prints,
/// for each pause the busy-file retry asks for,
/// the median and slowest pause it really took.
/// Why:
/// The retry's tally adds up the pauses it asked for,
/// so a record that says
/// what a person waited has to know how far the asking is from the taking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printTheSleepOvershoot(rounds: number): void { for (const wanted of [1, 2, 4, 8]) { ... } }
/// ```
fn print_the_sleep_overshoot(rounds: usize) {
    println!("measurement\tsleep-overshoot");
    println!("round\tasked_ms\ttaken_ms");
    // What:
    // the four pauses the busy-file cause asks for, in the order it doubles them.
    // Why:
    // They are the figures the message adds up.
    // In TS you'd write (pseudocode):
    // ```ts
    // const pauses = [1, 2, 4, 8];
    // ```
    let pauses: [u64; 4] = [1, 2, 4, 8];
    let mut readings: Vec<Vec<Duration>> = vec![Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    for round in 0..rounds {
        for (index, asked) in pauses.iter().enumerate() {
            let started: Instant = Instant::now();
            std::thread::sleep(Duration::from_millis(*asked));
            let taken: Duration = started.elapsed();
            readings[index].push(taken);
            println!("{round}\t{asked}\t{:.4}", taken.as_secs_f64() * 1000.0);
        }
    }
    println!("asked_ms\tmedian_taken_ms\tslowest_taken_ms\tsamples");
    for (index, asked) in pauses.iter().enumerate() {
        let mut samples: Vec<Duration> = readings[index].clone();
        let median: Duration = the_reading(&mut samples, 0.5);
        let slowest: Duration = the_reading(&mut samples, 0.999);
        println!(
            "{asked}\t{:.4}\t{:.4}\t{}",
            median.as_secs_f64() * 1000.0,
            slowest.as_secs_f64() * 1000.0,
            samples.len()
        );
    }
}

/// What:
/// `fn print_the_cost_of_an_ask(rounds)` prints how long one
/// `Child::try_wait()` takes,
/// over `rounds` asks against a program that is still
/// running.
/// Why:
/// The whole cost of the grain is how often the loop asks times what one ask
/// costs,
/// so this is the second factor of that figure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printTheCostOfAnAsk(rounds: number): void { const child = startAStandIn('exec sleep 30'); const started = performance.now(); for (let i = 0; i < rounds; i++) child.tryWait(); print((performance.now() - started) / rounds); }
/// ```
fn print_the_cost_of_an_ask(rounds: usize) {
    println!("measurement\tcost-of-an-ask");
    // What:
    // a program that is still running,
    // so every ask does the work of a question that has no answer yet.
    // Why:
    // A question that has an answer is not what the grain is spent on.
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = startAStandIn('exec sleep 30');
    // ```
    let mut child: Child = start_a_stand_in("exec sleep 30");
    std::thread::sleep(Duration::from_millis(50));
    let started: Instant = Instant::now();
    for _ in 0..rounds {
        let asked: Option<ExitStatus> = child.try_wait().expect("ask whether the program ended");
        assert!(asked.is_none(), "the program was a pause, not a short one");
    }
    let took: Duration = started.elapsed();
    let _ = child.kill();
    let _ = child.wait();
    println!("asks\ttotal_ms\tus_per_ask");
    println!(
        "{rounds}\t{:.4}\t{:.4}",
        took.as_secs_f64() * 1000.0,
        took.as_secs_f64() * 1_000_000.0 / rounds as f64
    );
}
