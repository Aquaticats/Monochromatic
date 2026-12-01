//! What:
//! The harness that measured the figures beside `mpm-shadow`'s bounds:
//! how long an ordinary program takes to be reported ended after `SIGKILL`,
//! what asking whether a program that closed its pipes has ended costs at two
//! grains,
//! how far `std::thread::sleep` overshoots the pause it is asked for,
//! and what one such ask costs on its own.
//! Why:
//! A record that quotes a figure has to name the command that measured it,
//! and
//! this file is that command:
//! `rustc -O` builds it and one argument picks the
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
//! rustc -O -o "${HOME}/temp/agent/the-bounds-on-a-wait/the_measurements" \
//!   package/mpm-shadow/cli/doc/the-measurement-harness-of-the-bounds-on-a-wait.rs
//! "${HOME}/temp/agent/the-bounds-on-a-wait/the_measurements" end-of-a-killed-program 600
//! ```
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
    let arguments: Vec<String> = std::env::args().collect();
    let which: &str = arguments.get(1).map(String::as_str).unwrap_or("");
    let rounds: usize = arguments
        .get(2)
        .and_then(|text| text.parse().ok())
        .unwrap_or(100);
    if which == "end-of-a-killed-program" {
        print_the_end_of_a_killed_program(rounds);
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
        "usage: the_measurements <end-of-a-killed-program|poll-grain|sleep-overshoot|cost-of-an-ask> [rounds]"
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
