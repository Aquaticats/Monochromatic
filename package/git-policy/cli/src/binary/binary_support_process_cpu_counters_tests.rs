//! What:
//!  Controls of the readers of one process's processor time:
//!  the process-wide number the kernel keeps for the whole of it,
//!  the sum over the threads one listing names,
//!  and the plant that shows the first cannot fall where the second does.
//! Why:
//!   A process starts and ends threads while it serves,
//! so a listing of its threads is one moment and the reading of their own files is another.
//! A read that failed over a thread that went would name a process that is still there as one that ended,
//! which is what the gate of 2026-11-15T06:00-05:00 made of a service that was alive throughout
//! (`a_record_nothing_announced_is_found::an_idle_service_runs_no_work`).
//! The answer to that was a sum over every thread the listing named,
//! and that sum falls:
//!  the kernel keeps a thread's time in the process's own file once the thread ends,
//! in `sig->utime` and `sig->stime`,
//! so no thread's file carries it any more and a sum over the threads a moment has loses it (issue 6333).
//!
//! The kernel wakes a join inside the thread's own exit and removes its `/proc` entry later.
//! Line numbers are the v6.12 tag (`adc218676eef`) and v7.3,
//! the series the host that met this runs (7.3.5 and 7.3.6).
//! `mm_release` clears the thread id the join waits on and wakes that futex
//! (`kernel/fork.c:1617-1627` at v6.12,
//! `:1490-1497` at v7.3),
//! reached from `exit_mm` (`kernel/exit.c:926` at v6.12,
//! `:974` at v7.3).
//! The entry stops answering inside `release_task` (`kernel/exit.c:241` at v6.12,
//! `:248` at v7.3),
//! where `__exit_signal` (`:258` at v6.12,
//! `:272` at v7.3) runs `__unhash_process`,
//! which detaches the pid (`:129` at v6.12,
//! `:140` at v7.3);
//! `proc_flush_pid` (`:280` at v6.12,
//! `:297` at v7.3) flushes cached entries after that,
//! and `exit_notify` (`:959` at v6.12,
//! `:998` at v7.3) is where the same `do_exit` reaches `release_task`.
//! So a thread's own file may still be readable when `join` returns,
//! which one loaded gate did meet (issue 6330):
//! these controls wait for that file to go instead of assuming it has gone,
//! so they reach their named state under either order,
//! and never depend on one.
//!
//!  The same `__exit_signal` folds the thread's own time into its group's counters before that
//! (`:197-200` at v7.3,
//! `:189-190` at v6.12:
//! `sig->utime += utime;` and `sig->stime += stime;`).
//! Those two are what `thread_group_cputime` adds the live threads' counters to
//! (`kernel/sched/cputime.c:348-355` at v7.3),
//! and `/proc/<pid>/stat` prints their sum through `thread_group_cputime_adjusted`
//! (`fs/proc/array.c:570-571` at v7.3),
//! so the process-wide number holds an ended thread's time from that moment
//! and the sum over the threads a listing names loses it at the same moment.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const listing = taskNumbers(child); const summedThen = ticksOfThreads(child, listing);
//! const before = cpuTicks(child); await endAndJoin(ended); await untilUnreadable(child, ended);
//! expect(cpuTicks(child)).toBeGreaterThanOrEqual(before);
//! expect(ticksOfThreads(child, listing)).toBeLessThan(summedThen);
//! ```

use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::a_child_that_reports_itself::{
    passed_after_being_told,
    wait_until_a_child_reports,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::{
    CHILD_TEST_DEADLINE,
    ChildTest,
    started,
};
use crate::support_process_cpu_counters::{
    cpu_ticks,
    thread_numbers,
    thread_ticks,
    ticks_of_threads,
};
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::is_a_thread_at_work::current_thread_id;
use std::ffi::OsStr;
use std::io::{
    BufRead as _,
    Write as _,
};
use std::process::{
    Child,
    ChildStdout,
    Stdio,
};
use std::sync::mpsc::{
    Receiver,
    Sender,
    channel,
};
use std::time::{
    Duration,
    Instant,
};

/// How long a control waits for the kernel to remove a joined thread's own file.
/// This is a ceiling,
/// not a measured latency:
/// it sits far under the 300 s at which nextest stops a test
/// (`slow-timeout = { period = "60s", terminate-after = 5 }` in `package/git-policy/cli/.config/nextest.toml`).
/// The removal itself is bookkeeping on the way out of the very exit that woke the join.
const RELEASE_PATIENCE: Duration = Duration::from_secs(30);

/// How often the wait looks for the file.
/// A gap of this size keeps the wait's own reads negligible beside [`RELEASE_PATIENCE`],
/// and it sleeps between looks,
/// so the wait adds no load to the host it runs on.
const RELEASE_POLL: Duration = Duration::from_millis(1);

/// How many clock ticks the thread that ends spends before it waits.
/// Why:
///   The fall the plant shows is that thread's own time leaving the sum over the threads a listing names,
/// so that sum has to have counted some of it:
/// one tick would do,
/// and a second keeps the fall larger than the fraction of a tick the leaders of the two processes
/// spend on the few system calls that end the other.
/// At the hundred ticks a second this host answers
/// (`getconf CLK_TCK`),
/// one tick is ten milliseconds.
const TICKS_THE_ENDING_THREAD_SPENDS: u64 = 2;

/// How many numbers of one `/proc` `stat` file are cut down to whole ticks on their own:
/// the user time and the system time,
/// which `do_task_stat` writes as `nsec_to_clock_t(utime)` and `nsec_to_clock_t(stime)`
/// (`fs/proc/array.c:603-604` at v7.3.6,
/// `:604-605` at v6.8),
/// and `nsec_to_clock_t` divides each of them by `NSEC_PER_SEC / USER_HZ`
/// and keeps no remainder
/// (`kernel/time/time.c:745-748` at v7.3.6,
/// `:733-736` at v6.8).
/// Why:
///   The sum of the two is the number `ticks_of_a_stat_file` answers
/// (`binary_support_process_cpu_counters.rs`),
/// and a sum of two numbers that were each cut down can sit below the time they came from,
/// so how far it can sit is counted from this number and never typed into a comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRUNCATED_PARTS_IN_A_STAT_FILE = 2; // the file's user time and its system time
/// ```
const TRUNCATED_PARTS_IN_A_STAT_FILE: u64 = 2;

/// The most whole ticks a sum of [`TRUNCATED_PARTS_IN_A_STAT_FILE`] separately cut numbers
/// can sit below the fraction of a tick those numbers would have added up to.
/// Why:
///   `floor(a) + floor(b)` is never less than `floor(a + b) - 1`,
/// because the two remainders the cuts throw away add up to less than two ticks,
/// so one tick is the whole of what two separately cut numbers can hide,
/// and a comparison that allows this much allows the kernel's own arithmetic and no more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TICKS_A_SUM_OF_TRUNCATED_PARTS_HIDES = TRUNCATED_PARTS_IN_A_STAT_FILE - 1;
/// ```
const TICKS_A_SUM_OF_TRUNCATED_PARTS_HIDES: u64 = TRUNCATED_PARTS_IN_A_STAT_FILE - 1;

/// The bytes the thread that ends adds up between two looks at its own counters.
/// Why:
///   The thread has to spend processor time for any of it to be counted,
/// and a buffer of this size is added up in a fraction of a tick,
/// so a look between two additions is what stops the work as soon as the kernel counted the ticks,
/// instead of a loop of a guess.
const BYTES_ONE_WORK_TURN_ADDS_UP: usize = 64 * 1024;

/// How many turns of that work the thread that ends may take before it waits anyway.
/// This is a ceiling and not a measurement:
/// two ticks are two turns on the edit that met the fall,
/// and this leaves the thread a self-limited end on a host where the count moved slower than that,
/// which the control's own reading then refuses.
const WORK_TURNS_MAX: u32 = 20_000;

/// The variable that tells the helper half of the plant from the control that starts it.
/// Its value says nothing:
/// being there is the whole of what it says.
const THE_CHILD_VARIABLE: &str = "CLI_GIT_TEST_ONLY_CPU_COUNTERS_CHILD";

/// The one test the helper half runs,
/// named as libtest names it in this target:
/// the test below,
/// whose first branch is the half and whose other branch is the control.
const THE_CHILD_TEST: &str = "process_cpu_counters_guard::a_thread_that_ended_between_two_readings_leaves_the_second_reading_no_smaller";

/// The first line the helper half writes:
/// its thread has spent its ticks and waits to be let go.
const THE_THREAD_THAT_WAITS: &str = "the ending thread waits";

/// The second line the helper half writes:
/// the kernel has released that thread's own file.
const THE_THREAD_THAT_IS_GONE: &str = "the ending thread is gone";

/// What:
///  Waits,
/// bounded,
/// until `thread`'s own file under `pid` can no longer be read.
/// Why:
///   A joined thread's `/proc` entry is removed by `release_task`,
/// after the futex the join waits on has woken,
/// so its absence is a state to reach,
/// never a moment to assume at the join.
///  The wait sleeps between looks,
/// so it adds nothing to the host's load while it waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (readable(pid, thread) && began.elapsed() < PATIENCE) await sleep(POLL);
/// ```
///
/// # Panics
/// When the kernel still lists the thread after [`RELEASE_PATIENCE`],
/// which is a thread this control could not observe in the state it names.
fn wait_until_the_thread_file_is_gone(
    pid: u32,
    thread: u32,
) {
    let began: Instant = Instant::now();
    while thread_ticks(pid, thread).is_some() {
        assert!(
            began.elapsed() < RELEASE_PATIENCE,
            "thread {thread} of process {pid} ended and was joined, and the kernel still answers its own file after {:?}, so this control did not reach the released thread it names",
            RELEASE_PATIENCE
        );
        std::thread::sleep(RELEASE_POLL);
    }
}

/// What:
///  The number the helper half wrote after `at` in its report line.
/// Why:
///   The control reads the thread the helper ended from the helper's own words,
/// so the number is the thread that waited and never another one that a runtime started or ended beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const word = line.split(at)[1].trim().split(/\s+/)[0]; return Number(word);
/// ```
///
/// # Panics
/// When the line holds no number after `at`,
/// which is a report this control cannot read.
fn the_number_after(
    line: &str,
    at: &str,
) -> u32 {
    // What: `split_once` answers the text before `at` and after it, or nothing when `at` is not there.
    // Why: the helper half writes one sentence and one number, and a sentence without it is a report this
    //      control cannot read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [, after] = line.split(at, 2);
    // ```
    let after: &str = match line.split_once(at) {
        Some((_, after)) => after,
        None => panic!("the line the helper half wrote names no `{at}`: {line}"),
    };
    // What: `split_whitespace` walks the words of the rest of the line and `next` takes the first of them.
    // Why: the number follows the sentence at once, and a line that ends there holds none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const word = after.trim().split(/\s+/)[0];
    // ```
    let word: &str = match after.split_whitespace().next() {
        Some(word) => word,
        None => panic!("the line the helper half wrote ends after `{at}`: {line}"),
    };
    // What: `parse::<u32>` reads those bytes as the unsigned 32-bit number a thread number is.
    // Why: a word that is not a number is a report this control cannot read, and the error names why.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Number(word);
    // ```
    let number: u32 = word.parse::<u32>().unwrap_or_else(|error| {
        // What: `panic!` ends this call with the text it is given, which is how a control fails.
        // Why: a word that is not a number is a report this control cannot read, and the error names why.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`no number after ${at}: ${line} (${error})`);
        // ```
        panic!("the line the helper half wrote holds no number after `{at}`: {line} ({error})")
    });
    return number;
}

/// What:
///  Whether the process-wide number `before` and one thread's own number `counted`,
///  both read while that thread waits,
///  are what the kernel promises of the two files.
/// Why:
///   The two files print the same two fields and cut each of them to whole ticks on its own
/// (`fs/proc/array.c:603-604`),
/// while the pair a file prints sums to the run time its own adjuster chose:
/// the process's pair to the whole thread group's run time,
/// through `thread_group_cputime_adjusted`,
/// and the thread's pair to that one thread's,
/// through `task_cputime_adjusted`
/// (`kernel/sched/cputime.c:855` and `:843` at v7.3.6,
/// `:642` and `:630` at v6.8,
/// and the guarantees beside `cputime_adjust`,
/// `stime + utime == rtime` at `:766-767` and `:553-554`).
/// The group's run time holds every live thread's own
/// (`:356` at v7.3.6,
/// `:345` at v6.8,
/// `times->sum_exec_runtime += read_sum_exec_runtime(t);`),
/// so while the thread is there the process's time is never the smaller,
/// and the two printed sums can differ only by the ticks the two cuts threw away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theProcessWideNumberCountsTheEndingThreadsTime(before: number, counted: number): boolean
/// ```
fn the_process_wide_number_counts_the_ending_threads_time(
    before: u64,
    counted: u64,
) -> bool {
    // What: `counted <= before + TICKS_A_SUM_OF_TRUNCATED_PARTS_HIDES` reads the thread's number as no more
    //       than that allowance below the process's.
    // Why: the process's run time is never smaller than that thread's, and each of the two files can hide a tick
    //      of its own in the two numbers it cuts, so this is the whole of what the kernel lets the two differ by.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return counted <= before + TICKS_A_SUM_OF_TRUNCATED_PARTS_HIDES;
    // ```
    return counted <= before + TICKS_A_SUM_OF_TRUNCATED_PARTS_HIDES;
}

/// What:
///  This test binary running the helper half below,
///  in a process of its own,
///  with a standard input the control lets go to end it.
/// Why:
///   The plant reads `/proc` of a process whose threads are its own:
/// a thread of this test process would be read beside every other test's threads,
/// and the sum over a listing of this process would then hold another test's work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = startOneTest(THE_CHILD_TEST, { [THE_CHILD_VARIABLE]: '1', stdin: 'pipe' });
/// ```
fn start_the_child_with_a_thread_that_ends() -> Child {
    let environment: [(&str, &OsStr); 1] = [(THE_CHILD_VARIABLE, OsStr::new("1"))];
    return started(ChildTest {
        exact_test: THE_CHILD_TEST,
        environment: environment.as_slice(),
        standard_input: Stdio::piped(),
        ..ChildTest::default()
    });
}

/// What:
///  The helper half:
///  a thread that spends some clock ticks and then waits,
///  a line saying it waits,
///  its end and the kernel's release of it,
///  a line saying it is gone,
///  and a process held open until the control ends it.
/// Why:
///   The control has to hold both moments it reads:
/// the thread alive with its ticks counted,
///  and then the thread released so its own file is gone.
/// The ticks are spent by the thread that ends itself,
/// which is the only way a thread's time appears in its own file,
/// and its work stops as soon as the kernel's own count reaches the number the control names.
///  The leader of this process waits on the standard input between the two lines,
/// which spends nothing,
/// so the two readings the control takes differ by that thread's own time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const thread = spawnThread(spendTicksAndWait); println(`${WAITS} ${thread}`);
/// readLine(stdin); letGo(thread); join(thread); untilUnreadable(pid, thread); println(`${GONE} ${thread}`); readLine(stdin);
/// ```
fn the_helper_half_ends_a_thread_and_says_when() {
    let pid: u32 = std::process::id();
    let (spent, spent_reported): (Sender<u32>, Receiver<u32>) = channel();
    let (let_go, let_gone): (Sender<()>, Receiver<()>) = channel();
    let ending: std::thread::JoinHandle<()> = std::thread::spawn(move || {
        let number: i32 = current_thread_id().expect("the kernel's number for this thread");
        let thread: u32 = u32::try_from(number).expect("a thread number");
        let work: Vec<u8> = vec![1u8; BYTES_ONE_WORK_TURN_ADDS_UP];
        let mut added_up: u64 = 0;
        let mut counted: u64 = thread_ticks(pid, thread).unwrap_or(0);
        let mut turns: u32 = 0;
        while counted < TICKS_THE_ENDING_THREAD_SPENDS && turns < WORK_TURNS_MAX {
            for byte in work.iter() {
                added_up = added_up.wrapping_add(u64::from(*byte));
            }
            turns += 1;
            counted = thread_ticks(pid, thread).unwrap_or(0);
        }
        // The sum is read so the work above is work this thread did and no loop the compiler may drop.
        let _added_up: u64 = std::hint::black_box(added_up);
        spent
            .send(thread)
            .expect("the half knows the thread that ends");
        let _let_go: Result<(), _> = let_gone.recv();
    });
    let thread: u32 = spent_reported
        .recv()
        .expect("the thread that ends names itself");
    println!("{THE_THREAD_THAT_WAITS} {thread}");
    let mut asked: String = String::new();
    std::io::stdin()
        .lock()
        .read_line(&mut asked)
        .expect("the control lets the thread end");
    let_go.send(()).expect("the thread that waits ends");
    ending.join().expect("the thread that waited ends");
    wait_until_the_thread_file_is_gone(pid, thread);
    println!("{THE_THREAD_THAT_IS_GONE} {thread}");
    let mut ends: String = String::new();
    std::io::stdin()
        .lock()
        .read_line(&mut ends)
        .expect("the control ends the half");
}

/// What:
///  The processor time a process used never falls while the process runs,
///  and the sum over the threads a listing names does fall when a thread of it ends.
/// Why:
///   The sum was the reader the idle-service control subtracted two readings of,
/// and it can answer less the second time:
/// a thread that ended between the two readings took its own ticks out of the sum,
/// and a difference of two `u64` values that runs backwards panics in a debug build
/// or reads as a huge count (issue 6333).
/// The process-wide number keeps that thread's time,
///  so this plant reads the same process at the same two moments both ways:
/// it holds one listing,
///  shows the sum over that listing fell by the ticks of the thread that ended,
/// and shows the number the reader now answers did not fall at all.
///  What the two files promise is that the pair each prints sums to the run time it came from
/// and that neither of the two numbers falls while the task lives
/// (`kernel/sched/cputime.c`).
/// What they do not promise is that two such pairs stay in the order of the run times they came from,
/// because `do_task_stat` writes each file's user time and its system time through `nsec_to_clock_t` on its own
/// (`fs/proc/array.c`),
/// so the two cuts can take a tick from the process's pair that the thread's pair kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = cpuTicks(child); const summed = ticksOfThreads(child, listing);
/// await releaseAndAwaitGone(child); expect(cpuTicks(child)).toBeGreaterThanOrEqual(before);
/// expect(ticksOfThreads(child, listing)).toBeLessThan(summed);
/// ```
#[test]
fn a_thread_that_ended_between_two_readings_leaves_the_second_reading_no_smaller() {
    if std::env::var_os(THE_CHILD_VARIABLE).is_some() {
        the_helper_half_ends_a_thread_and_says_when();
        return;
    }
    let mut child: Child = start_the_child_with_a_thread_that_ends();
    let mut said: ChildStdout = child
        .stdout
        .take()
        .expect("the helper half reports on its own standard output");
    let pid: u32 = child.id();
    let waits: String = wait_until_a_child_reports(
        &mut child,
        &mut said,
        |line| {
            return line.contains(THE_THREAD_THAT_WAITS);
        },
        CHILD_TEST_DEADLINE,
        Instant::now(),
    )
    .unwrap_or_else(|| {
        // What: this closure runs when the wait answered nothing, so the control fails here.
        // Why: nothing was said about the thread before the deadline, which is a helper half this control could not
        //      read rather than a plant that showed anything.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('the helper half said nothing about a thread that waits');
        // ```
        panic!(
            "the helper half said nothing about a thread that waits within {} s, so this control never reached the moment it reads",
            CHILD_TEST_DEADLINE.as_secs_f64()
        )
    });
    let thread: u32 = the_number_after(waits.as_str(), THE_THREAD_THAT_WAITS);
    let listing: Vec<u32> = thread_numbers(pid).expect("the threads of the helper half");
    assert!(
        listing.contains(&thread),
        "the listing is taken while that thread waits, so it names it: {listing:?} has no {thread}"
    );
    // The sum over the held listing, which is the reading this plant is about, taken while the thread waits.
    let summed: u64 = ticks_of_threads(pid, listing.as_slice());
    let before: u64 = cpu_ticks(pid).expect("the helper half is here while its thread waits");
    let counted: u64 = thread_ticks(pid, thread).expect("the thread that waits is here");
    assert!(
        counted >= TICKS_THE_ENDING_THREAD_SPENDS,
        "the thread that ends had spent {counted} ticks of its own when it started to wait, which is not the {TICKS_THE_ENDING_THREAD_SPENDS} that make the fall this plant reads a number rather than a rounding"
    );
    assert!(
        the_process_wide_number_counts_the_ending_threads_time(before, counted),
        "the process-wide number counts a worker thread's time and not the leader's alone: {before} ticks against the {counted} of thread {thread}, and each of the two files cuts its own two numbers to whole ticks on its own, which can hide {TICKS_A_SUM_OF_TRUNCATED_PARTS_HIDES} tick of that"
    );
    child
        .stdin
        .as_mut()
        .expect("the helper half reads its standard input")
        .write_all(b"let the thread end\n")
        .expect("the control lets the thread end");
    let gone: String = wait_until_a_child_reports(
        &mut child,
        &mut said,
        |line| {
            return line.contains(THE_THREAD_THAT_IS_GONE);
        },
        CHILD_TEST_DEADLINE,
        Instant::now(),
    )
    .unwrap_or_else(|| {
        // What: this closure runs when the second line never arrived, so the control fails here.
        // Why: the helper half never reached the moment this control's second reading is about.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`thread ${thread} is not gone`);
        // ```
        panic!(
            "the helper half never said that thread {thread} is gone within {} s of being let go, so this control never reached its second reading",
            CHILD_TEST_DEADLINE.as_secs_f64()
        )
    });
    assert!(
        gone.contains(thread.to_string().as_str()),
        "the line that says the thread is gone names the thread this control read: {gone}"
    );
    let after: u64 = cpu_ticks(pid).expect("the helper half is here after its thread ended");
    // The sum over the same listing, read again: this is the fall the idle-service control could meet.
    let summed_after: u64 = ticks_of_threads(pid, listing.as_slice());
    // What: the four numbers this control judged, so a run's log says what each reading answered.
    // Why: a green run that only asserted a relation would leave the reader of its log to take the relation on
    //      trust, and the run is the whole of the evidence this control leaves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(`the thread that ended spent ${counted} ticks; the sum over the listing ${summed} then ${summed_after}; the process-wide number ${before} then ${after}`);
    // ```
    println!(
        "the thread that ended spent {counted} ticks; the sum over the held listing {summed} then {summed_after}; the process-wide number {before} then {after}"
    );
    assert!(
        summed_after < summed,
        "a thread that ended takes its own ticks out of the sum over the threads a listing names, which is the fall this plant exists to show: {summed} ticks before the thread ended and {summed_after} after it"
    );
    assert!(
        after >= before,
        "the processor time a process used cannot fall while the process runs, and a thread that ended between two readings took its own time out of the second: {before} ticks before and {after} after, while the thread that ended had spent {counted} of them"
    );
    // The helper half ends when the control lets its standard input go.
    drop(child.stdin.take());
    passed_after_being_told(child, said, THE_CHILD_TEST);
}

/// What:
///  The comparison of the two readings,
///  fed the reading the red of 2026-12-08 met,
///  one the kernel cannot produce,
///  and two that agree.
/// Why:
///   That red comes once in about seventy whole runs of this target,
/// so the relation the plant judges is shown by a control that reads no `/proc` at all:
/// three numbers it names are enough to show that the allowance is the kernel's own arithmetic
/// and no more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const counted = TICKS_THE_ENDING_THREAD_SPENDS;
/// expect(consistent(counted - 1, counted)).toBe(true);   // the reading of 2026-12-08
/// expect(consistent(counted - counted, counted)).toBe(false); // a process with no time at all
/// expect(consistent(counted, counted)).toBe(true);       // two files that agree
/// ```
#[test]
fn the_comparison_accepts_a_process_wide_number_one_tick_below_the_threads_and_refuses_two() {
    // What: `counted` is the number of ticks the helper's thread spends, which is the number its own file answered
    //       in each red of 2026-12-08.
    // Why: the cases below are read from that constant rather than typed, so the red a real run meets is the case
    //      this control feeds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const counted = TICKS_THE_ENDING_THREAD_SPENDS;
    // ```
    let counted: u64 = TICKS_THE_ENDING_THREAD_SPENDS;
    // What: `one_tick_below` is the process-wide number those reds answered: 1 against the thread's 2.
    // Why: the process's run time is no smaller than the thread's, so one tick is all the two cuts can take from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const oneTickBelow = counted - TICKS_A_SUM_OF_TRUNCATED_PARTS_HIDES;
    // ```
    let one_tick_below: u64 = counted - TICKS_A_SUM_OF_TRUNCATED_PARTS_HIDES;
    // What: `assert!` ends this control unless the comparison answers yes for that reading.
    // Why: this is the reading a real run met and the old comparison refused, so it is the case that holds the mend.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(consistent(oneTickBelow, counted)).toBe(true);
    // ```
    assert!(
        the_process_wide_number_counts_the_ending_threads_time(one_tick_below, counted),
        "the reading three whole runs of 2026-12-08 met, {one_tick_below} for the process against {counted} for its thread, is what the kernel promises, and this comparison refused it"
    );
    // What: `two_ticks_below` is a process-wide number that counted none of the thread's ticks.
    // Why: a process whose run time holds the thread's cannot print that while the thread is there, so the
    //      comparison has to refuse it, which is what keeps the allowance from hiding a leader-only reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const twoTicksBelow = counted - TICKS_THE_ENDING_THREAD_SPENDS;
    // ```
    let two_ticks_below: u64 = counted - TICKS_THE_ENDING_THREAD_SPENDS;
    // What: `assert!` ends this control unless the comparison answers no for that reading.
    // Why: this is the case a slack wider than the kernel's arithmetic would wrongly accept.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(consistent(twoTicksBelow, counted)).toBe(false);
    // ```
    assert!(
        !the_process_wide_number_counts_the_ending_threads_time(two_ticks_below, counted),
        "the process-wide number counts a worker thread's time, so it cannot answer {two_ticks_below} while a thread of it answers {counted}, and this comparison accepted that"
    );
    // What: `assert!` ends this control unless two equal readings pass.
    // Why: two files that agree are the reading a process with one thread spends its time in, and the comparison
    //      has to accept what it meets most often.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(consistent(counted, counted)).toBe(true);
    // ```
    assert!(
        the_process_wide_number_counts_the_ending_threads_time(counted, counted),
        "two equal readings are the reading of two files that agree, and this comparison refused {counted} against {counted}"
    );
}
