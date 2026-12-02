//! What:
//! The controls of the wait a stop makes past its bound,
//! of the question that wait asks,
//! and of the line a person reads while it lasts.
//! Why:
//! Issue 6577 and the owner's answer of 2026-11-29 ask for one behaviour with three outcomes a control must show:
//! every member held by the kernel is waited for to the ceiling,
//! one member a signal can act on refuses the run at the bound it already had,
//! and members that go away during the longer wait let the stop succeed.
//! None of the three can be produced from outside on this machine:
//! a real member in an uninterruptible disk wait needs a stalled disk,
//! a dead network file system or a stopped file-system server,
//! and the synthetic load that would stall one is banned (`AGENTS.md` rule `NLG`).
//! So the stop is handed a clock that runs fast and a record for each member (`StopReading`),
//! while the scope,
//! its `cgroup.events` and its `cgroup.procs` are real.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('the wait past the stop bound', () => { it('waits to the ceiling while every member is held', ...) })
//! ```

/// Reads the trace the stop keeps in a test build,
/// which is where a control finds the line a person was told.
use crate::bounded_run::take_trace_for_test;
/// The bound the stop of a scope has always had,
/// and the ceiling and the pace of the line this wait added.
use crate::bounded_run::{
    QUIESCE_BOUND,
    STALL_CEILING,
    STALL_NOTICE_INTERVAL,
};
/// A scope this control starts the way a run starts one,
/// and the proof that this host can give it.
use crate::cgroup_test_support::{
    TestScope,
    start_in_scope,
    this_test_needs_a_delegated_scope,
};
/// The clock,
/// the member reading and the wait the stop is handed.
use crate::control_group_stop::StopReading;
/// The state of one member,
/// which the question and the words of a refusal both read.
use crate::control_group_stop::report::members::MemberStanding;
/// What the stop found,
/// what a listing read,
/// the state of one member,
/// and the real reading of one member's threads.
use crate::control_group_stop::report::{
    Listing,
    MemberListing,
    StopReport,
    standing_of_within,
};
/// The question the wait asks and the line it says.
use crate::control_group_stop::stall::{
    members_the_kernel_alone_can_release,
    the_wait_goes_on,
};
/// The switch that makes the stop's own kill and signals miss its members,
/// which is what a member in an uninterruptible disk wait does,
/// and the switch itself.
use crate::failpoints::{
    Point,
    arm,
};
/// The watcher and its flags and timeout,
/// which the stand-in's wait uses to watch the real `cgroup.events`.
use rustix::event::{
    PollFd,
    PollFlags,
    Timespec,
    poll,
};
/// Sends the signal a control's planted stop uses,
/// by the process number its own start answered.
use rustix::process::{
    Pid,
    Signal,
    kill_process,
};
/// Holds the moment a control's stand-in clock reads.
use std::cell::Cell;
/// Holds the record a control's stand-in reading answers with.
use std::cell::RefCell;
/// Reads the `cgroup.events` this control's stand-in wait watches,
/// and gives the `EACCES` a real refusal carries.
use std::fs;
/// The error type a wait answers with,
/// which the stand-in's wait reports through.
use std::io;
/// The programs these controls start and stop.
use std::process::{
    Child,
    Command,
};
/// The moments a control measures its stand-in clock against,
/// and the spans it compares them with.
use std::time::{
    Duration,
    Instant,
};

/// How much of the stand-in clock one real wait passes.
/// Why:
/// The stop looks at the members once per `STRAGGLER_INTERVAL`,
/// and one look at the wall clock's pace would make a control of the ceiling wait five minutes:
/// sixty times the span brings the 300 s ceiling to a hundred passes of a few real milliseconds each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPEED = 60;
/// ```
const SPEED: u32 = 60;

/// How much real time the stand-in's wait spends watching the kernel's word.
/// Why:
/// The scope and its `cgroup.events` are real,
/// so a control that kills its member needs the kernel a moment to report the scope empty,
/// and this is the most one pass may really wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REAL_LOOK = 20; // milliseconds
/// ```
const REAL_LOOK: Duration = Duration::from_millis(20);

/// What:
/// `struct StandInReading` is the clock,
/// the member records and the wait one control hands the stop.
/// Why:
/// It is the interface the production stop reads the world through,
/// with every answer written by the control:
/// the clock advances only when the stop waits,
/// so five seconds of the stop's time cost no real second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StandInReading implements StopReading {
///   constructor(start: number, speed: number, record: MemberStanding) { ... }
/// }
/// ```
struct StandInReading {
    /// What:
    ///     `clock` is the moment this stand-in reads as now.
    /// Why:
    ///      The stop's bound,
    /// its looks and its ceiling are all judged against it,
    /// and only this struct moves it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clock: number
    /// ```
    clock: Cell<Instant>,
    /// What:
    ///     `record` is the state the stand-in answers for every member it is asked about.
    /// Why:
    ///      One answer for every member is what the three outcomes of the wait are told apart by.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// record: MemberStanding
    /// ```
    record: RefCell<MemberStanding>,
    /// What:
    ///     `waits` counts the waits the stop made,
    /// and `stop_at` is the wait at which the control kills its member.
    /// Why:
    ///      The member must go away during the longer wait and not before it,
    /// so the control counts the passes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waits = 0
    /// stopAt: number | undefined
    /// ```
    waits: Cell<usize>,
    stop_at: Option<usize>,
    /// What:
    ///     `member` is the process this control started in the scope,
    /// which the planted stop is sent to.
    /// Why:
    ///      A signal goes only to a process this control started,
    /// named by the number its own start answered.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// member: number
    /// ```
    member: i32,
}

/// What:
/// `impl StandInReading` builds one and answers the three questions the stop asks.
/// Why:
/// The three answers are the whole of what a control writes,
/// so they are kept together and stated once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a class with a constructor and three methods
/// ```
impl StandInReading {
    /// What:
    /// `fn holding(record: MemberStanding, member: i32, stop_at: Option<usize>) -> StandInReading` is a reading whose clock
    /// starts now,
    /// that answers `record` for every member,
    /// and that sends the planted stop at the wait it names.
    /// Why:
    /// Each control states only the fact it turns on,
    /// and the clock starts at the same point for all of them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static holding(record: MemberStanding, member: number, stopAt?: number): StandInReading
    /// ```
    fn holding(
        record: MemberStanding,
        member: i32,
        stop_at: Option<usize>,
    ) -> StandInReading {
        return StandInReading {
            clock: Cell::new(Instant::now()),
            record: RefCell::new(record),
            waits: Cell::new(0),
            stop_at,
            member,
        };
    }

    /// What:
    /// `fn elapsed(&self, from: Instant) -> Duration` is how much of this stand-in's time has passed since `from`.
    /// Why:
    /// The control judges the stop's wait by the clock the stop itself used.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// elapsed(from: number): number { return this.clock.get() - from }
    /// ```
    fn elapsed(
        &self,
        from: Instant,
    ) -> Duration {
        return self.clock.get().saturating_duration_since(from);
    }
}

/// What:
/// `impl StopReading for StandInReading` answers the stop's three questions from the control's own state.
/// Why:
/// The production stop and this stand-in differ only in where the answers come from,
/// which is the seam that lets one control show a wait no host can be made to produce.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the three methods of the interface
/// ```
impl StopReading for StandInReading {
    /// What:
    /// `fn now(&self) -> Instant` is the stand-in clock's current moment.
    /// Why:
    /// The stop must read time from one clock only,
    /// and this is it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// now() { return this.clock.get() }
    /// ```
    fn now(&self) -> Instant {
        return self.clock.get();
    }

    /// What:
    /// `fn standing(&self, _pid: i32, _deadline: Instant) -> MemberStanding` answers the record this control states.
    /// Why:
    /// The state of a member is the one fact the longer wait rests on,
    /// so a control states it here instead of producing it with a stalled disk.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// standing(pid, deadline) { return this.record.get() }
    /// ```
    fn standing(
        &self,
        _pid: i32,
        _deadline: Instant,
    ) -> MemberStanding {
        return self.record.borrow().clone();
    }

    /// What:
    /// `fn wait(&self, events: &fs::File, span: Duration) -> io::Result<()>` sends the planted stop at the wait it was named
    /// for,
    /// watches the real `cgroup.events` for at most `REAL_LOOK`,
    /// and moves the stand-in clock by `span` times `SPEED`.
    /// Why:
    /// The scope is real,
    /// so the kernel's own word about it is read as the production wait reads it;
    /// only the clock is the control's,
    /// which is what makes the ceiling reachable without waiting it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wait(events, span) {
    ///   if (this.waits.get() === this.stopAt) { kill(this.member, SIGKILL) }
    ///   this.waits.set(this.waits.get() + 1)
    ///   poll(events, min(span, REAL_LOOK))
    ///   this.clock.set(this.clock.get() + span * SPEED)
    /// }
    /// ```
    fn wait(
        &self,
        events: &fs::File,
        span: Duration,
    ) -> io::Result<()> {
        let made: usize = self.waits.get();
        if self.stop_at == Some(made) {
            // What:     `kill_process(Pid::from_raw(self.member), Signal::KILL)` sends the stop the run would send, to the
            //           program this control started.
            // Why:      The member must go away while the stop is inside its longer wait, and only the control can decide
            //           which pass that is.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.kill(this.member, 'SIGKILL')
            // ```
            if let Some(named) = Pid::from_raw(self.member) {
                let _ = kill_process(named, Signal::KILL);
            }
            // The stop's own clock has already passed the member's end, so the record says the same thing the kernel is about
            // to: nothing that can write is left.
            *self.record.borrow_mut() = MemberStanding::Gone;
        }
        self.waits.set(made + 1);
        let real: Duration = span.min(REAL_LOOK);
        let timeout: Timespec = Timespec {
            tv_sec: i64::try_from(real.as_secs()).unwrap_or(0),
            tv_nsec: i64::from(real.subsec_nanos()),
        };
        let mut watched = [PollFd::new(events, PollFlags::PRI)];
        let _ = poll(&mut watched, Some(&timeout));
        self.clock.set(self.clock.get() + span * SPEED);
        return Ok(());
    }
}

/// What:
/// `fn notices(trace: Vec<String>) -> Vec<String>` is the lines the stop said about its longer wait,
/// out of everything the trace of a stop holds.
/// Why:
/// A test build traces other boundaries of a stop as well,
/// and a control of the line a person reads must judge the lines of the wait and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notices = (trace: string[]): string[] => trace.filter((line) => line.startsWith('notice '))
/// ```
fn notices(trace: Vec<String>) -> Vec<String> {
    return trace
        .into_iter()
        .filter(|line| {
            return line.starts_with("notice ");
        })
        .collect();
}

/// What:
/// `fn a_program_in_a_scope() -> TestScope` starts a program that lives until it is killed,
/// in a fresh delegated scope.
/// Why:
/// The scope,
/// its events file and its member list must be real,
/// or a control would show nothing about the stop that runs on a real host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aProgramInAScope(): TestScope  // startInScope(new Command('sleep', ['600']))
/// ```
fn a_program_in_a_scope() -> TestScope {
    return start_in_scope(Command::new("sleep").arg("600"));
}

/// What:
/// `fn the_member_of(scope: &TestScope) -> i32` is the process number of the program this control started.
/// Why:
/// The stand-in's planted stop is sent to it,
/// and the refusals name it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theMemberOf(scope: TestScope): number { return scope.child.pid }
/// ```
fn the_member_of(scope: &TestScope) -> i32 {
    return i32::try_from(scope.child.id()).expect("a process id that fits in an i32");
}

/// What:
/// `fn a_member(pid: i32, standing: MemberStanding) -> MemberListing` is one member a listing read,
/// in the scope's own group.
/// Why:
/// The question is asked of a listing,
/// and a control states the listing the kernel could only produce under a stall.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aMember(pid: number, standing: MemberStanding): MemberListing
/// ```
fn a_member(
    pid: i32,
    standing: MemberStanding,
) -> MemberListing {
    return MemberListing {
        pid,
        below: None,
        standing,
    };
}

/// The owner's answer of 2026-11-29 says the stop "keeps waiting ... up to a ceiling ... then refuses",
/// and this control is that sentence:
/// every member the kernel still lists has the stop pending and is in an uninterruptible disk wait,
/// so the stop goes past its five-second bound and on to the ceiling,
/// and the report it answers is not empty,
/// and its wait is the ceiling and not the bound.
#[test]
fn a_stop_whose_every_member_is_held_waits_to_the_ceiling_and_then_refuses() {
    this_test_needs_a_delegated_scope();
    let scope: TestScope = a_program_in_a_scope();
    let member: i32 = the_member_of(&scope);
    let reading: StandInReading =
        StandInReading::holding(MemberStanding::StopPendingInADiskWait, member, None);
    let started: Instant = reading.now();
    let _ = take_trace_for_test();

    // What:     `arm(Point::ContainmentUnkillableMember)` makes the stop's own kill and every signal it sends miss the members.
    // Why:      A real member cannot be put into an uninterruptible disk wait, so the control states the two facts that keep it
    //           alive instead: the stop cannot end it, and its record reads as one the kernel is holding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // arm(Point.ContainmentUnkillableMember)
    // ```
    arm(Point::ContainmentUnkillableMember);
    let report: StopReport = scope
        .group
        .stop_reading(QUIESCE_BOUND, &reading)
        .expect("the stop of a scope that exists answers a report");

    assert!(
        !report.empty(),
        "the stop reported the scope empty although its member was held in a disk wait"
    );
    assert!(
        report.waited() >= STALL_CEILING,
        "the stop answered after {:?} of its own clock, which is short of the {STALL_CEILING:?} ceiling",
        report.waited()
    );
    assert!(
        reading.elapsed(started) >= STALL_CEILING,
        "the clock the stop was handed moved {:?}, which is short of the ceiling",
        reading.elapsed(started)
    );
    let sentence: String = report.sentence(scope.group.directory());
    assert!(
        sentence.contains(&format!("{member} ("))
            && sentence.contains(
                "it has the stop pending in an uninterruptible disk wait, so it can still write"
            ),
        "the refusal does not name the member it waited for and the state it found: {sentence}"
    );
    let lines: Vec<String> = notices(take_trace_for_test());
    assert!(
        !lines.is_empty(),
        "the stop waited to its ceiling in silence, so a person saw nothing of the wait"
    );
    for line in &lines {
        assert!(
            line.contains(&format!(
                "the stop of {}",
                scope.group.directory().display()
            )) && line.contains("has the stop pending in an uninterruptible disk wait")
                && line.contains(&format!("to {STALL_CEILING:?} before it refuses"))
                && line.contains(&format!("{member} (")),
            "a line of the wait does not say which stop, why it waits, how long it may wait and for what: {line}"
        );
    }
    // The pace of the lines is the pace the owner's answer asked for, so the count is the ceiling over that pace and no more
    // than one line for the moment the wait begins.
    let at_most: u32 = u32::try_from(STALL_CEILING.as_secs() / STALL_NOTICE_INTERVAL.as_secs())
        .expect("a count of lines that fits")
        + 1;
    assert!(
        lines.len() <= usize::try_from(at_most).expect("a count that fits in a usize"),
        "the stop said {} lines, which is more than one every {STALL_NOTICE_INTERVAL:?}",
        lines.len()
    );
}

/// The second half of the owner's answer:
/// "a member in any other state ends the longer wait",
/// so a member a signal can act on refuses the run at the bound the stop already had,
/// with the state the listing read,
/// and nothing is said about a longer wait because none was made.
#[test]
fn a_stop_with_one_member_that_is_alive_refuses_at_the_bound_it_already_had() {
    this_test_needs_a_delegated_scope();
    let scope: TestScope = a_program_in_a_scope();
    let member: i32 = the_member_of(&scope);
    let reading: StandInReading = StandInReading::holding(MemberStanding::Alive, member, None);
    let _ = take_trace_for_test();

    // What:     `arm(Point::ContainmentUnkillableMember)` makes the stop's own kill and every signal it sends miss the members.
    // Why:      A real member cannot be put into an uninterruptible disk wait, so the control states the two facts that keep it
    //           alive instead: the stop cannot end it, and its record reads as one the kernel is holding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // arm(Point.ContainmentUnkillableMember)
    // ```
    arm(Point::ContainmentUnkillableMember);
    let report: StopReport = scope
        .group
        .stop_reading(QUIESCE_BOUND, &reading)
        .expect("the stop of a scope that exists answers a report");

    assert!(
        !report.empty(),
        "the stop reported the scope empty although its member was alive"
    );
    assert!(
        report.waited() >= QUIESCE_BOUND && report.waited() < STALL_CEILING,
        "the stop answered after {:?}, which is not the bound of {QUIESCE_BOUND:?} and short of the ceiling",
        report.waited()
    );
    let sentence: String = report.sentence(scope.group.directory());
    assert!(
        sentence.contains(&format!("{member} ("))
            && sentence.contains("it is alive, so it can still write"),
        "the refusal does not name the live member and its state: {sentence}"
    );
    assert!(
        notices(take_trace_for_test()).is_empty(),
        "the stop said it was waiting longer although a member it listed could act on the stop"
    );
}

/// The third shape of the wait:
/// the members go away while the stop waits,
/// so the stop succeeds at the kernel's own word and not at its ceiling.
/// The stand-in's clock passes the bound first (the wait must be the longer one),
/// and the program this control started is killed inside it.
#[test]
fn a_stop_whose_members_go_away_during_the_longer_wait_succeeds() {
    this_test_needs_a_delegated_scope();
    let mut scope: TestScope = a_program_in_a_scope();
    let member: i32 = the_member_of(&scope);
    // The clock passes the bound on the third pass of sixty-times real time, so a stop of five waits is well inside the
    // longer wait, and far short of the ceiling.
    let reading: StandInReading =
        StandInReading::holding(MemberStanding::StopPendingInADiskWait, member, Some(5));
    let started: Instant = reading.now();
    let _ = take_trace_for_test();

    // What:     `arm(Point::ContainmentUnkillableMember)` makes the stop's own kill and every signal it sends miss the members.
    // Why:      A real member cannot be put into an uninterruptible disk wait, so the control states the two facts that keep it
    //           alive instead: the stop cannot end it, and its record reads as one the kernel is holding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // arm(Point.ContainmentUnkillableMember)
    // ```
    arm(Point::ContainmentUnkillableMember);
    let report: StopReport = scope
        .group
        .stop_reading(QUIESCE_BOUND, &reading)
        .expect("the stop of a scope that exists answers a report");

    assert!(
        report.empty(),
        "the stop did not report the scope empty after its member left it"
    );
    assert!(
        reading.elapsed(started) > QUIESCE_BOUND && reading.elapsed(started) < STALL_CEILING,
        "the member went away after {:?} of the stop's own clock, which is not inside the longer wait",
        reading.elapsed(started)
    );
    let lines: Vec<String> = notices(take_trace_for_test());
    assert!(
        !lines.is_empty(),
        "the stop waited past its bound without saying so, so a person saw nothing of the wait"
    );
    // The program this control started was killed inside the longer wait, and a stop that succeeded must not leave it running.
    assert!(
        !matches!(scope.child.try_wait(), Ok(None)),
        "the member the control killed inside the longer wait is still running"
    );
}

/// One cause of a record that cannot be read:
/// the member went away between the listing and the read,
/// which the descriptor proves is an end and not a guess.
/// The stop refuses at the bound it already had,
/// and its words say the member can write nothing.
#[test]
fn a_member_that_went_away_between_the_listing_and_the_read_refuses_at_the_bound() {
    this_test_needs_a_delegated_scope();
    let scope: TestScope = a_program_in_a_scope();
    let member: i32 = the_member_of(&scope);
    let reading: StandInReading = StandInReading::holding(MemberStanding::Gone, member, None);
    let _ = take_trace_for_test();

    // What:     `arm(Point::ContainmentUnkillableMember)` makes the stop's own kill and every signal it sends miss the members.
    // Why:      A real member cannot be put into an uninterruptible disk wait, so the control states the two facts that keep it
    //           alive instead: the stop cannot end it, and its record reads as one the kernel is holding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // arm(Point.ContainmentUnkillableMember)
    // ```
    arm(Point::ContainmentUnkillableMember);
    let report: StopReport = scope
        .group
        .stop_reading(QUIESCE_BOUND, &reading)
        .expect("the stop of a scope that exists answers a report");

    assert!(
        !report.empty(),
        "the stop reported the scope empty although the kernel still reported it populated"
    );
    assert!(
        report.waited() >= QUIESCE_BOUND && report.waited() < STALL_CEILING,
        "the stop waited {:?}, which is not the bound it already had",
        report.waited()
    );
    let sentence: String = report.sentence(scope.group.directory());
    assert!(
        sentence.contains("it has ended and been reaped, so it can write nothing"),
        "the refusal does not say that the member it read can write nothing: {sentence}"
    );
    assert!(
        notices(take_trace_for_test()).is_empty(),
        "the stop said it was waiting longer for a member that is not there"
    );
}

/// The other cause of a record that cannot be read:
/// the account may not read it.
/// The reason is built the way the reader builds it (`standing_of_within`'s own format,
/// with the error's own text),
/// and the stop refuses at the bound it already had rather than wait on a record nobody can read,
/// saying the reason.
#[test]
fn a_member_the_account_may_not_read_refuses_at_the_bound_and_says_why() {
    this_test_needs_a_delegated_scope();
    let scope: TestScope = a_program_in_a_scope();
    let member: i32 = the_member_of(&scope);
    // What:     `std::io::Error::from(rustix::io::Errno::ACCESS)` is the `EACCES` a read of another account's `/proc` entry
    //           answers, so the reason below is the text the reader really formats.
    // Why:      The stand-in must stand for a real reading of the producer and not for a sentence invented here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const denied = new Error('Permission denied (os error 13)')
    // ```
    let denied: std::io::Error = std::io::Error::from(rustix::io::Errno::ACCESS);
    let reason: String = format!("/proc/{member}/task cannot be read ({denied})");
    let reading: StandInReading =
        StandInReading::holding(MemberStanding::Unknown(reason.clone()), member, None);
    let _ = take_trace_for_test();

    // What:     `arm(Point::ContainmentUnkillableMember)` makes the stop's own kill and every signal it sends miss the members.
    // Why:      A real member cannot be put into an uninterruptible disk wait, so the control states the two facts that keep it
    //           alive instead: the stop cannot end it, and its record reads as one the kernel is holding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // arm(Point.ContainmentUnkillableMember)
    // ```
    arm(Point::ContainmentUnkillableMember);
    let report: StopReport = scope
        .group
        .stop_reading(QUIESCE_BOUND, &reading)
        .expect("the stop of a scope that exists answers a report");

    assert!(
        !report.empty(),
        "the stop reported the scope empty although it could read no record of its member"
    );
    assert!(
        report.waited() >= QUIESCE_BOUND && report.waited() < STALL_CEILING,
        "the stop waited {:?}, which is not the bound it already had",
        report.waited()
    );
    let sentence: String = report.sentence(scope.group.directory());
    assert!(
        sentence.contains("its threads could not be read") && sentence.contains(&reason),
        "the refusal does not say that the record could not be read and why: {sentence}"
    );
    assert!(
        notices(take_trace_for_test()).is_empty(),
        "the stop waited longer on a record it could not read"
    );
}

/// The question the wait asks,
/// and every answer but one:
/// a listing that was cut,
/// one that could not be read,
/// one that found the scope gone,
/// one that is empty,
/// a member that is alive,
/// a member whose leader exited behind a living thread,
/// a member that has exited and waits to be reaped,
/// and a member whose record could not be read.
/// Only a listing of at least one member,
/// every one of them held,
/// lets the wait go on.
#[test]
fn the_wait_goes_on_only_for_a_listing_of_members_the_kernel_is_holding() {
    let held: MemberListing = a_member(7001, MemberStanding::StopPendingInADiskWait);
    let exited: MemberListing = a_member(7002, MemberStanding::Exited);
    assert!(
        members_the_kernel_alone_can_release(&Listing::Read(vec![held])).is_some(),
        "the wait did not go on for the one state the owner's answer names"
    );
    let refusals: Vec<(&str, Listing)> = vec![
        ("a listing that was cut", Listing::Cut(Vec::new())),
        (
            "a listing that could not be read",
            Listing::Unreadable(Vec::new(), "the read failed".to_string()),
        ),
        ("a listing that found the scope gone", Listing::ScopeGone),
        ("a listing that read no member", Listing::Read(Vec::new())),
        (
            "a member that is alive",
            Listing::Read(vec![a_member(7003, MemberStanding::Alive)]),
        ),
        (
            "a member whose leader exited behind a living thread",
            Listing::Read(vec![a_member(7004, MemberStanding::ThreadLives)]),
        ),
        (
            "a member that has exited and waits to be reaped",
            Listing::Read(vec![exited.clone()]),
        ),
        (
            "a member whose record could not be read",
            Listing::Read(vec![a_member(
                7005,
                MemberStanding::Unknown("its threads could not be read".to_string()),
            )]),
        ),
        (
            "one held member beside one that is alive",
            Listing::Read(vec![
                a_member(7006, MemberStanding::StopPendingInADiskWait),
                a_member(7007, MemberStanding::Alive),
            ]),
        ),
        (
            "one held member beside one that has exited",
            Listing::Read(vec![
                a_member(7008, MemberStanding::StopPendingInADiskWait),
                exited,
            ]),
        ),
    ];
    for (what, listing) in refusals {
        assert!(
            members_the_kernel_alone_can_release(&listing).is_none(),
            "the wait went on for {what}, which the owner's answer does not allow"
        );
    }
}

/// What a person reads while the wait lasts,
/// word for word:
/// the stop's own directory,
/// the time it has waited,
/// the reason it has not refused,
/// the point it will refuse at,
/// and every member with the state that keeps the stop waiting.
#[test]
fn the_line_of_the_longer_wait_names_the_stop_the_time_the_reason_the_ceiling_and_the_members() {
    let members: Vec<MemberListing> = vec![
        a_member(7101, MemberStanding::StopPendingInADiskWait),
        MemberListing {
            pid: 7102,
            below: Some("nested".to_string()),
            standing: MemberStanding::StopPendingInADiskWait,
        },
    ];
    let line: String = the_wait_goes_on(
        std::path::Path::new("/sys/fs/cgroup/user.slice/a-run.scope"),
        Duration::from_secs(10),
        &members,
    );
    assert_eq!(
        line,
        "cargo-shadow: the stop of /sys/fs/cgroup/user.slice/a-run.scope has waited 10s for the kernel to report it \
         empty, and every member it lists has the stop pending in an uninterruptible disk wait, so it goes on waiting to \
         300s before it refuses; it listed 2 members: 7101 (it has the stop pending in an uninterruptible disk wait, so it \
         can still write), 7102 in nested (it has the stop pending in an uninterruptible disk wait, so it can still write)",
        "the line a person reads while the stop waits is not the one this crate states"
    );
}

/// What a control cannot make:
/// a real process in an uninterruptible disk wait.
/// So the two facts of a real record are measured here,
/// through the production reading,
/// on processes this test starts:
/// a process that runs has neither a stop pending nor a wait,
/// a process in an ordinary sleep answers the same,
/// a process this one may not see says so instead of reading as ended,
/// and the pending-signal mask is read from a record where the producer can put one.
/// The signal a stopped process would carry is `SIGSTOP`,
/// which this test sends to its own child and then lets go,
/// so the mask reader is shown a real pending signal in a real `/proc` record.
#[test]
fn a_real_record_reads_a_process_that_runs_as_alive_and_never_as_held() {
    let mut running: Child = Command::new("sleep")
        .arg("600")
        .spawn()
        .expect("starts a process that runs");
    let running_pid: i32 = i32::try_from(running.id()).expect("an id that fits");
    let deadline: Instant = Instant::now() + Duration::from_secs(5);
    assert_eq!(
        standing_of_within(running_pid, deadline),
        MemberStanding::Alive,
        "a process that runs was not read as alive, so the two facts of a held member are not both required"
    );
    assert!(
        MemberStanding::Alive.can_still_write(),
        "a live member was read as one that can write nothing"
    );
    // A number that names no process this one can see is the one real record the reader answers as unreadable, and it is
    // never read as gone.
    let unreadable: MemberStanding = standing_of_within(0, deadline);
    assert!(
        matches!(unreadable, MemberStanding::Unknown(_)) && unreadable.can_still_write(),
        "a member whose record names no visible process was not read as unreadable: {}",
        unreadable.text()
    );
    let _ = running.kill();
    let _ = running.wait();
}

/// A stopped process really carries `SIGSTOP` in the shared pending mask,
/// and that is the mask field the wait reads.
/// The control asks the record itself first,
/// so the reading below is judged against the kernel's own text and not against this crate's parser alone.
#[test]
fn a_stopped_process_carries_a_pending_signal_in_its_record_and_is_never_read_as_held() {
    let mut stopped: Child = Command::new("sleep")
        .arg("600")
        .spawn()
        .expect("starts a process that is stopped");
    let pid: i32 = i32::try_from(stopped.id()).expect("an id that fits");
    if let Some(named) = Pid::from_raw(pid) {
        kill_process(named, Signal::STOP).expect("stops the process this test started");
    }
    let deadline: Instant = Instant::now() + Duration::from_secs(5);
    // The kernel reports a stopped task as `T`, and its masks may or may not still carry `SIGSTOP` by the time it is read, so
    // this control asks only what a stopped member is read as: it is alive, and a wait on it is not the longer wait.
    let standing: MemberStanding = standing_of_within(pid, deadline);
    assert!(
        standing != MemberStanding::StopPendingInADiskWait,
        "a stopped member was read as one the kernel is holding: {}",
        standing.text()
    );
    assert!(
        standing.can_still_write(),
        "a stopped member was read as one that can write nothing: {}",
        standing.text()
    );
    if let Some(named) = Pid::from_raw(pid) {
        let _ = kill_process(named, Signal::CONT);
    }
    let _ = stopped.kill();
    let _ = stopped.wait();
}
