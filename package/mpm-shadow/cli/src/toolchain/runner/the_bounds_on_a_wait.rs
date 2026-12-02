//! What:
//! The figures a wait for a program keeps:
//! how long a program may run before one line on standard error names it
//! (`A_WAIT_LONGER_THAN_ORDINARY`),
//! the deadline each read-only `rustup` question is given
//! (`THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS`),
//! the slowest honest answer that deadline is stated against
//! (`THE_SLOWEST_HONEST_ANSWER_MEASURED`),
//! the bound on waiting for a program this command stopped
//! (`THE_BOUND_ON_ENDING_A_PROGRAM`),
//! and the pause between the asks about a program that closed its pipes
//! (`THE_GRAIN_OF_A_PROGRAM_THAT_CLOSED_ITS_PIPES`).
//! Why:
//! Every figure here is a multiple of a measured one,
//! and each doc block names the measurement and its record,
//! so a bound and the sentence that explains it cannot move apart without a control failing.
//! A reader who asks "why 2 s" or "why 300 ms" finds the measurement beside the value rather than in a report.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-bounds-on-a-wait.ts
//! export const A_WAIT_LONGER_THAN_ORDINARY_MS = 2000;
//! export const THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS_MS = 500;
//! export const THE_SLOWEST_HONEST_ANSWER_MEASURED_MS = 34.559;
//! export const THE_BOUND_ON_ENDING_A_PROGRAM_MS = 300;
//! export const THE_GRAIN_OF_A_PROGRAM_THAT_CLOSED_ITS_PIPES_MS = 1;
//! ```

/// Imports `Duration` from `std::time`,
/// the length of a wait,
/// which is the type of every figure here.
use std::time::Duration;

/// What:
/// How long a program this command starts,
/// and keeps no deadline for,
/// may run before one line on standard error names it and the wait.
/// Why:
/// A wait for a program whose answer this command cannot read as "could not be read" has no end of its own:
/// a cut-off there would tell a person a toolchain's parts could not be read when `rustup` was merely slow.
/// What is missing instead is any word while it waits,
/// so a run that is stuck and a run that is working look alike.
/// The bound is where that word becomes useful,
/// and it is not a decision about the wait's end.
/// What the bound rests on,
/// and what it does not:
/// the round that shipped the line measured three arms interleaved in each of 40 rounds on 2026-11-28 (`da10506b07`,
/// `doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md`).
/// Its control,
/// this machine's `rustup 1.29.3` answering `--version`,
/// took 4.39 ms at the median and 45.61 ms at its slowest,
/// and that 45.61 ms is the slowest answer any of the three arms gave.
/// The two questions were timed there against a stand-in,
/// whose `which` took 12.85 ms at the median and 26.58 ms at its slowest and whose `component list --installed` took 12.63 ms and 26.28 ms.
/// So a real `rustup` was never timed at either question that round,
/// and the 75 times and 157 times that round wrote here were the stand-in's figures:
/// 2 s over the stand-in's slowest 26.58 ms and over its two medians' mean 12.74 ms.
/// Against the one real question figure there was,
/// 2 s is 44 times the slowest answer.
/// This round timed the real questions,
/// 600 answers of each in two runs of 300 rounds,
/// each round holding the control,
/// `which`,
/// `component list --installed` and a spawn floor in a rotating order,
/// with 20 ms between calls and no load added to the machine:
/// the control took 12.928 ms and 12.572 ms at its medians in the two runs,
/// `which` 5.427 ms and 5.530 ms,
/// and `component list --installed` 21.073 ms and 21.081 ms;
/// the slowest answer of either question was 34.559 ms,
/// and the slower question's median 21.081 ms.
/// The figures are this machine's on 2026-11-30,
/// in the package's record `doc/the-deadline-of-the-two-read-only-rustup-questions-and-the-measurement-it-rests-on.md`.
/// So 2 s is 58 times the slowest answer of either question and 95 times the slower question's median.
/// It is above the whole `list` command the README's own measurement took (20 to 116 ms) and above the spread both rounds showed (a slowest sample 1.45 to 3.26 times its median).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_WAIT_LONGER_THAN_ORDINARY = 2000;
/// ```
pub const A_WAIT_LONGER_THAN_ORDINARY: Duration = Duration::from_secs(2);

/// What:
/// The longest either read-only `rustup` question may take before this command ends it:
/// `rustup which --toolchain <channel> rustc`,
/// which says which installed toolchain a channel is,
/// and `rustup component list --installed --toolchain <channel>`,
/// which says which parts that toolchain holds.
/// Why:
/// The owner's answer of 2026-11-30 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
/// "Which of `mpm-shadow`'s waits get a deadline") chose that these two end at a deadline with a failure saying the toolchain's parts could not be read,
/// and that the bound comes from a measurement of the slowest honest answer,
/// made first.
/// Every other program this command starts keeps no deadline,
/// so a download,
/// a compile or an installer is still waited for as long as it needs.
/// The measurement,
/// and how far the bound lies from it:
/// this round took 600 answers of each question in two runs of 300 rounds on 2026-11-30,
/// interleaved with the control `rustup --version` in the same rounds (the record is `doc/the-deadline-of-the-two-read-only-rustup-questions-and-the-measurement-it-rests-on.md`).
/// The slowest of the 1,200 answers was 34.559 ms,
/// and the control took 12.928 ms and 12.572 ms at its medians,
/// so each question's median was 0.42 and 1.65 times the control's in the same round.
/// 500 ms is 14 times that slowest answer,
/// which is the margin an ordinary answer keeps against the machine being slower than it was;
/// the same rounds showed a slowest sample up to 3.26 times its own median,
/// so a host three times slower again than its worst sample still answers inside the bound.
/// It is also below `A_WAIT_LONGER_THAN_ORDINARY`,
/// so neither question ever reaches the line that says no deadline ends a wait:
/// the deadline comes first and ends it.
/// What it gives up,
/// which the owner's answer names:
/// an honest answer slower than 500 ms is reported as unreadable.
/// A toolchain folder on a network file system,
/// the first question after a boot,
/// or a host loaded far past what these rounds saw can take longer than that,
/// and the command then says it could not read the toolchain's parts instead of waiting.
/// The way not taken is the 2 s the wait line already uses:
/// it would tolerate a host 58 times slower than the slowest answer measured,
/// at the cost of an unattended run hanging four times as long and of a wait line whose sentence ("no deadline ends that wait") would be false at the same instant as the deadline.
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS = 500;
/// ```
pub const THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS: Duration = Duration::from_millis(500);

/// What:
/// The slowest of the 1,200 ordinary answers the measurement behind the deadline took:
/// 600 answers of `rustup which --toolchain <channel> rustc` and 600 of `rustup component list --installed --toolchain <channel>`,
/// interleaved with the control in each of 600 rounds on 2026-11-30.
/// Why:
/// The deadline is stated as a multiple of this figure,
/// so the sentence a person reads and the constant they can read from source hold one derivation,
/// and a change to either of them without the other fails a control.
/// Its own record is `doc/the-deadline-of-the-two-read-only-rustup-questions-and-the-measurement-it-rests-on.md`.
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SLOWEST_HONEST_ANSWER_MEASURED = 34.559;
/// ```
pub const THE_SLOWEST_HONEST_ANSWER_MEASURED: Duration = Duration::from_micros(34_559);

/// What:
/// How long this command keeps asking the system whether a program it stopped has ended,
/// before it stops asking and says that the program may still be running.
/// Why:
/// A stop is a request and not a fact.
/// The kernel acts on a pending signal when a process returns from kernel mode to user mode
/// (`signal(7)`,
/// section "Execution of signal handlers"),
/// so a program inside an uninterruptible wait the kernel put it in
/// (`D` in `/proc/<pid>/stat`,
/// `proc_pid_stat(5)` field 3,
/// "Waiting in uninterruptible disk sleep")
/// acts on `SIGKILL` only when that call returns,
/// and the wait for its status has no bound of its own (`wait(2)` takes no timeout).
/// Without this bound the deadline would end the program and then wait for it for ever,
/// printing nothing,
/// which is the silence the deadline exists to end.
/// Where the figure comes from:
/// two measurements of stops on this machine,
/// both in `doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`.
/// The first was of stand-ins,
/// on 2026-11-30:
/// 1,200 waits,
/// 600 for a program that had closed both pipes and 600 for one that had not,
/// took 0.1830 ms and 0.1903 ms at the medians and 4.5965 ms and 5.8619 ms at the slowest.
/// The second was of the program this bound is really about,
/// the installed repository link check,
/// on 2026-12-01:
/// 2,226 stops of it took 0.2768 ms at the median and 26.1044 ms at the slowest,
/// and one of them was in an uninterruptible wait when it was stopped and took 17.5065 ms.
/// So the slowest stop measured of any program is 26.1044 ms,
/// and 300 ms is 11.5 times it;
/// of the slowest stop of a program that was in an uninterruptible wait,
/// 36.1044 ms,
/// it is 8.3 times.
/// What it gives up:
/// a stop that would have been answered after 300 ms is reported as unanswered,
/// which the failure sentence says in words rather than hiding.
/// What it does not cover,
/// and cannot:
/// a program the kernel is holding in a call that never returns does not end in any bound;
/// no control on this machine holds one there on purpose,
/// the two stops that happened to be in that state there held it for under 20 ms,
/// and the synthetic load that would stall a disk is banned.
/// So this is not a bound on the kernel,
/// it is the point at which this command stops asking and says the program may still be running.
/// The way not taken is the 100 ms this bound was before the round of 2026-12-01,
/// which is 3.8 times the slowest stop of that program measured:
/// the margin that leaves an honest answer is worth the extra 200 ms a stop that the system answers
/// quickly does not spend.
/// Its own record is `doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`.
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_BOUND_ON_ENDING_A_PROGRAM = 300;
/// ```
pub const THE_BOUND_ON_ENDING_A_PROGRAM: Duration = Duration::from_millis(300);

/// What:
/// How long the wait pauses between asks whether a program that closed its pipes has exited,
/// while a request with a deadline is checking that deadline.
/// Why:
/// A program that closed both streams before it exits is asked about here,
/// and only a request with a deadline reaches this loop at all (`wait_with_both_readers`:
/// a request with no deadline blocks in `wait` instead),
/// so the whole of what this figure costs is spent inside one deadline.
/// It is a trade between two figures,
/// and both are measured:
/// what one ask costs,
/// and how many asks a second this process really makes.
/// What it costs:
/// one ask is a `waitpid` with `WNOHANG`,
/// measured at 0.4045 microseconds over 2,000 asks against a program that was still running,
/// whose record is the document this one is beside:
/// `doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`.
/// There are two ways to count the second figure,
/// and the record holds both,
/// so both are given here:
/// by the grain alone,
/// a millisecond between asks is a thousand asks a second while such a program runs,
/// which is 0.405 milliseconds of this process's own CPU per second,
/// and the whole 0.5 s a `rustup` question may spend here is 500 asks and 0.203 milliseconds;
/// measured,
/// the same loop made 911 to 925 asks a second in the record's ten rounds of three seconds,
/// which is about 0.37 milliseconds of CPU per second and 458 asks and 0.185 milliseconds in one deadline,
/// because a `sleep` of a millisecond really takes a little longer than a millisecond.
/// The control `the_grain_spends_the_cpu_per_second_the_record_says` holds the nominal figures,
/// and says so.
/// A tenfold longer pause would save the difference between the two grains,
/// about 0.36 milliseconds of CPU per second of waiting at the grain's own count and 0.33 at the measured rate.
/// What it gives up:
/// a program that ends just after an ask is reported up to one millisecond later,
/// so this is the lag a longer grain would grow and a shorter one would shrink;
/// a measured round's ask took a little longer than the millisecond it asked for,
/// so a program's end is reported up to that much later again.
/// The way not taken is the ten milliseconds above:
/// it delays that report ten times as far to save a third of a millisecond of CPU per second.
/// Its own record is `doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`.
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_GRAIN_OF_A_PROGRAM_THAT_CLOSED_ITS_PIPES = 1;
/// ```
pub(in crate::toolchain) const THE_GRAIN_OF_A_PROGRAM_THAT_CLOSED_ITS_PIPES: Duration =
    Duration::from_millis(1);
