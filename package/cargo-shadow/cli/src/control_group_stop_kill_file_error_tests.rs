//! What:
//! What the stop of a scope says when its write into `cgroup.kill` answers an error:
//! no line at all when the group is already gone,
//! the fallback line when a member is really there to be signalled one by one,
//! and an error, never a report, when the absence the stop read cannot be verified.
//! Why:
//! A real successful build on this host printed
//! `cargo-shadow: warning: cgroup.kill of <the scope> could not be written (No such device (os error 19)); signalling the members one by one`
//! while nothing was signalled:
//! the manager had already removed the scope,
//! so the very next read found `cgroup.events` gone and the stop proved the absence instead.
//! The sentence is true only of a pass that signals a member,
//! and a group that is gone or empty is one the stop may never signal,
//! so these controls hold the line to what the stop really did.
//! The states cannot be staged inside a real scope:
//! a removed group's own control file answers `ENODEV` only inside the removal race,
//! and a fresh open answers `ENOENT` afterwards
//! (`doc/what-enodev-on-a-control-group-file-says-and-whether-descriptor-200-survives-a-scope-start-2026-12-01.md`,
//! "Fresh opens raced against removals").
//! So each arm points the stop at a directory this control made,
//! and stages the write's failure as a directory standing where the kill file would be,
//! which `open` refuses with `EISDIR` and no permission can turn into a success.
//! That is not the `ENODEV` of this host and no arm claims to reproduce it:
//! the stop reads one thing of that error,
//! whether it says `ENOENT`,
//! and every other error takes the same path.
//! What a person was really told is judged on the stop's own standard error,
//! read from a child process that runs the stop,
//! because a line this process writes cannot be read back from it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('what a stop says when its kill file answers an error', () => { it('says nothing about falling back when the group is gone', ...) })
//! ```

/// Holds the moment the stand-in clock reads,
/// the spans it is moved by,
/// and the counts of the questions the stop asked.
use std::cell::Cell;
/// Reads and writes the files of the directory a control made,
/// and gives the `EISDIR` this control stages.
use std::fs;
/// The error type a stop answers with,
/// which a handed-in wait reports through.
use std::io;
/// Borrows the directory the stop acts on,
/// and owns the paths of the files a control writes.
use std::path::{
    Path,
    PathBuf,
};
/// Starts the member a control puts into its group,
/// and kills it when the control ends however it ends.
use std::process::{
    Child,
    Command,
};
/// The moments a control compares,
/// and the spans it gives a child and a member to end within.
use std::time::{
    Duration,
    Instant,
};

/// The sentence the stop prints when it signals a member one by one,
/// which every arm compares the text a person was told with.
use super::the_fallback_line;
/// The bound the stop of a scope has always had.
use crate::bounded_run::QUIESCE_BOUND;
/// The scope whose files a control writes,
/// and the scope type that names its directory.
use crate::control_group::ControlGroup;
/// The clock,
/// the member reading and the wait the stop is handed.
use crate::control_group_stop::StopReading;
/// What the stop found.
use crate::control_group_stop::report::StopReport;
/// The state of one member,
/// which the stand-in answers and never has to tell apart.
use crate::control_group_stop::report::members::MemberStanding;
/// The switch that makes the check of an absent scope's absence fail,
/// and its arming.
use crate::failpoints::{
    Point,
    arm,
};
/// The re-run that reads a line a person reads,
/// and the question whether this half is that re-run.
use crate::test_scratch::probe_test_in_a_child::{
    is_the_child,
    the_same_test_in_a_child,
};
/// One empty directory under the build output,
/// removed when the control ends however it ends.
use crate::test_scratch::scratch;

/// What:
/// `const FIXTURE_DIRECTORY: &str = "CARGO_SHADOW_STOP_FIXTURE";` is the variable that names the directory the outer half made
/// to the child half that runs the stop.
/// Why:
/// The re-run is started for exactly this test,
/// so the child has to be told where the group it acts on is,
/// and the directory must outlive the child for the outer half to judge it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIXTURE_DIRECTORY = 'CARGO_SHADOW_STOP_FIXTURE'
/// ```
const FIXTURE_DIRECTORY: &str = "CARGO_SHADOW_STOP_FIXTURE";

/// What:
/// `const ONE_STOP: Duration = Duration::from_secs(120);` is how long the child half may take.
/// Why:
/// Nothing in this suite may wait forever,
/// and the child starts a test binary of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ONE_STOP_MS = 120_000
/// ```
const ONE_STOP: Duration = Duration::from_secs(120);

/// What:
/// `const A_MEMBER_ENDS_WITHIN: Duration = Duration::from_secs(10);` is how long the member of the fallback arm may take to end.
/// Why:
/// The stop signals it with `SIGKILL`,
/// so a member that is still there after this span is one the stop never signalled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_MEMBER_ENDS_WITHIN_MS = 10_000
/// ```
const A_MEMBER_ENDS_WITHIN: Duration = Duration::from_secs(10);

/// What:
/// `const THE_PAUSE_BETWEEN_TWO_LOOKS: Duration = Duration::from_millis(5);` is how long a control waits between two looks at its
/// member.
/// Why:
/// A process ends within microseconds of the signal,
/// and a control that looked as fast as it could would spend the machine's time on nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PAUSE_BETWEEN_TWO_LOOKS_MS = 5
/// ```
const THE_PAUSE_BETWEEN_TWO_LOOKS: Duration = Duration::from_millis(5);

/// What:
/// `const THE_KERNELS_WORD_FOR_ONE_MEMBER: &str = "populated 1\n";` and its sibling for none are the two lines the kernel writes
/// into `cgroup.events`.
/// Why:
/// The stop reads that file through a descriptor it opened once,
/// so a control's wait writes the second line where the kernel would and the next pass reads it.
/// The words are the ones `parse_populated` accepts (`src/control_group_stop.rs`),
/// and the newline is what the kernel's own `seq_puts` writes after them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POPULATED_ONE = 'populated 1\n'
/// const POPULATED_ZERO = 'populated 0\n'
/// ```
const POPULATED_ONE: &str = "populated 1\n";
/// The same file's word for a group that holds nothing.
const POPULATED_ZERO: &str = "populated 0\n";

/// What:
/// `const SCOPE_NAME: &str = "cargo-shadow-fixture";` is the name of the scope a control makes, without the `.scope` suffix.
/// Why:
/// The scope's directory is named after it,
/// and the sentence the stop prints carries that directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCOPE_NAME = 'cargo-shadow-fixture'
/// ```
const SCOPE_NAME: &str = "cargo-shadow-fixture";

/// What:
/// `const A_SLICE_NAME: &str = "a-slice";` is the name of the directory the manager would have made the scope in.
/// Why:
/// The outer half makes it and both halves name it,
/// so its name is written once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_SLICE_NAME = 'a-slice'
/// ```
const A_SLICE_NAME: &str = "a-slice";

/// What:
/// `struct StandIn` is the clock,
/// the member record and the wait one control hands the stop.
/// Why:
/// The wait is where the kernel's own notification would say the last member left,
/// so it is the one point a control can write the kernel's second word into the file the stop already holds open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StandIn implements StopReading {
///   constructor(events: string) { ... }
/// }
/// ```
struct StandIn {
    /// What:
    ///     `clock` is the moment this stand-in reads as now.
    /// Why:
    ///      The stop's bound is judged against it, and only the wait moves it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clock: number
    /// ```
    clock: Cell<Instant>,
    /// What:
    ///     `events` is the `cgroup.events` file the wait rewrites.
    /// Why:
    ///      The stop read the kernel's first word before it signals, so the second word is what ends its loop.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// events: string
    /// ```
    events: PathBuf,
    /// What:
    ///     `waits` counts the waits the stop made,
    /// and `looks` the member records it read.
    /// Why:
    ///      A control that says nothing about a fallback must show that the stop neither waited nor looked.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waits = 0
    /// looks = 0
    /// ```
    waits: Cell<usize>,
    looks: Cell<usize>,
}

/// What:
/// `impl StandIn` builds one and reports its two counts.
/// Why:
/// A control judges what the stop did by the questions it asked,
/// so the counts are read through methods rather than out of the fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StandIn { static whoseWaitEmptiesTheGroup(events: string): StandIn }
/// ```
impl StandIn {
    /// What:
    /// `fn whose_wait_empties_the_group(events: PathBuf) -> StandIn` is a stand-in whose clock starts now and whose wait writes
    /// `populated 0` into `events`.
    /// Why:
    /// The stop only reaches its wait after it has signalled a member,
    /// so a wait that empties the group is what lets the arm end as the successful fallback it is.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static whoseWaitEmptiesTheGroup(events: string): StandIn { return new StandIn(events) }
    /// ```
    fn whose_wait_empties_the_group(events: PathBuf) -> StandIn {
        // What:     `StandIn { ... }` builds the value with its clock at this moment and both counts at zero.
        // Why:      A control reads what the stop did of this one start, so nothing may be carried between arms.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { clock: performance.now(), events, waits: 0, looks: 0 }
        // ```
        return StandIn {
            clock: Cell::new(Instant::now()),
            events,
            waits: Cell::new(0),
            looks: Cell::new(0),
        };
    }

    /// What:
    /// `fn waits(&self) -> usize` is how many waits the stop made.
    /// Why:
    /// A stop that proved the group gone or empty must never wait,
    /// and one that signalled a member waits once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waits(): number { return this.waits }
    /// ```
    fn waits(&self) -> usize {
        return self.waits.get();
    }

    /// What:
    /// `fn looks(&self) -> usize` is how many member records the stop read.
    /// Why:
    /// A look costs a walk of the scope and happens only past the bound,
    /// so a count of zero is what shows the stop ended inside its bound.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// looks(): number { return this.looks }
    /// ```
    fn looks(&self) -> usize {
        return self.looks.get();
    }
}

/// What:
/// `impl StopReading for StandIn` answers the stop's three questions from the control's own state.
/// Why:
/// The production stop and this stand-in differ only in where the answers come from,
/// which is the seam that lets a control hold a group's files in a state this host cannot produce.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the three methods of the interface
/// ```
impl StopReading for StandIn {
    /// What:
    /// `fn now(&self) -> Instant` is the stand-in clock's current moment.
    /// Why:
    /// The stop reads its bound from one clock only, and this is it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// now() { return this.clock }
    /// ```
    fn now(&self) -> Instant {
        return self.clock.get();
    }

    /// What:
    /// `fn standing(&self, _pid: i32, _deadline: Instant) -> MemberStanding` counts the look and answers that the member has
    /// ended.
    /// Why:
    /// A look past the bound is the path these arms must not take,
    /// so the answer says nothing a control relies on beyond the count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// standing(pid, deadline) { this.looks += 1; return 'gone' }
    /// ```
    fn standing(
        &self,
        _pid: i32,
        _deadline: Instant,
    ) -> MemberStanding {
        // What:     `self.looks.set(self.looks.get() + 1)` counts this look.
        // Why:      The count is the evidence that the stop asked past its bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.looks += 1
        // ```
        self.looks.set(self.looks.get() + 1);
        // What:     `MemberStanding::Gone` is the record of a member the kernel has taken out of the group.
        // Why:      No arm reaches this answer, so any record would do; saying it has ended is the one that cannot be
        //           mistaken for a member that can still write.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'gone'
        // ```
        return MemberStanding::Gone;
    }

    /// What:
    /// `fn wait(&self, _events: &fs::File, span: Duration) -> io::Result<()>` counts the wait, writes the kernel's word for an
    /// empty group into the file the stop holds open, and moves the clock by `span`.
    /// Why:
    /// The stop's next pass re-reads that descriptor from its start,
    /// so the file's new text is what ends the loop as the kernel's own notification would.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wait(events, span) { this.waits += 1; writeFileSync(this.events, POPULATED_ZERO); this.clock += span }
    /// ```
    fn wait(
        &self,
        _events: &fs::File,
        span: Duration,
    ) -> io::Result<()> {
        // What:     `self.waits.set(self.waits.get() + 1)` counts this wait.
        // Why:      The count says whether the stop reached the fallback it announced.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.waits += 1
        // ```
        self.waits.set(self.waits.get() + 1);
        // What:     `fs::write(&self.events, POPULATED_ZERO)?` writes the kernel's word for an empty group into the same file,
        //           which the stop's open descriptor still names, and hands a failed write back to the stop.
        // Why:      The loop's next pass reads that descriptor, so this is the moment the last member's leaving would be
        //           reported.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeFileSync(this.events, POPULATED_ZERO)
        // ```
        fs::write(&self.events, POPULATED_ZERO)?;
        // What:     `self.clock.set(self.clock.get() + span)` moves the stand-in clock by as much as the wait was asked to
        //           pass.
        // Why:      The stop's own claim about how long it waited stays on the clock it was handed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.clock += span
        // ```
        self.clock.set(self.clock.get() + span);
        // What:     `Ok(())` constructs the success variant of the wait's answer, with no value to carry.
        // Why:      The wait passed its span without an error, which is what the production wait answers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return
        // ```
        return Ok(());
    }
}

/// What:
/// `struct AMember` is the program a control puts into its group,
/// which is killed and reaped when the control ends however it ends.
/// Why:
/// The fallback arm needs a member the stop can really signal,
/// and a member that outlived a failed assertion would keep the machine's process table for ten minutes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AMember { constructor() { this.child = spawn('sleep', ['600']) } [Symbol.dispose]() { this.child.kill() } }
/// ```
struct AMember {
    /// What:
    ///     `child` is the program this control started.
    /// Why:
    ///      Its number is what the group's `cgroup.procs` names, and its end is the evidence that a signal was sent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// child: ChildProcess
    /// ```
    child: Child,
}

/// What:
/// `impl AMember` starts one, names its number and waits for its end.
/// Why:
/// The arm judges a signal by the end of the process it named, so the two facts are read here once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AMember { start(): AMember; number(): number; hasEnded(bound: number): boolean }
/// ```
impl AMember {
    /// What:
    /// `fn started() -> AMember` starts `sleep 600` and owns it.
    /// Why:
    /// A sleep writes nothing and ends on `SIGKILL`,
    /// so it is a member whose only observable act is the one the stop performs on it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static start(): AMember { return new AMember(spawn('sleep', ['600'])) }
    /// ```
    fn started() -> AMember {
        // What:     `AMember { child: Command::new("sleep").arg("600").spawn().expect(...) }` starts the program and takes
        //           its handle.
        // Why:      A start that failed is this control's own failure and not the tool's, so it is stated with what was tried.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { child: spawnSync('sleep', ['600']) }
        // ```
        return AMember {
            child: Command::new("sleep")
                .arg("600")
                .spawn()
                .expect("start a member the stop can signal"),
        };
    }

    /// What:
    /// `fn number(&self) -> u32` is the process number the start answered.
    /// Why:
    /// The group's `cgroup.procs` names members by that number, and no other source may stand in for it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// number(): number { return this.child.pid }
    /// ```
    fn number(&self) -> u32 {
        return self.child.id();
    }

    /// What:
    /// `fn has_ended(&mut self, bound: Duration) -> bool` says whether the program ended within `bound`.
    /// Why:
    /// The stop signals it with `SIGKILL`,
    /// so an end inside the span is the evidence that the fallback really ran,
    /// and a program that is still there has to be named rather than waited for forever.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hasEnded(bound: number): boolean { const deadline = Date.now() + bound; while (true) { if (this.child.exitCode !== null) return true; if (Date.now() >= deadline) return false; sleep(5) } }
    /// ```
    fn has_ended(
        &mut self,
        bound: Duration,
    ) -> bool {
        // What:     `Instant::now() + bound` is the last moment this wait may look.
        // Why:      A signal that missed is told apart from one that is on its way by the bound alone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const deadline = performance.now() + bound
        // ```
        let deadline: Instant = Instant::now() + bound;
        loop {
            // What:     `self.child.try_wait()` asks the kernel whether the program has ended, and reaps it when it has.
            // Why:      A reaped member is the one state that shows the signal arrived, and the wait must not block for it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const ended = this.child.exitCode !== null
            // ```
            match self.child.try_wait() {
                // What:     `Ok(Some(_))` is the program's end, which this wait only needs to know happened.
                // Why:      The status is the member's own and judges nothing here.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return true
                // ```
                Ok(Some(_status)) => return true,
                // What:     `Ok(None)` says the program is still running.
                // Why:      The wait goes on until the bound.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // // keep waiting
                // ```
                Ok(None) => {}
                // What:     `Err(_)` says the state could not be read, which no bound turns into an end.
                // Why:      A read that failed is answered as "it has not ended", so a red assertion names it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return false
                // ```
                Err(_error) => return false,
            }
            if Instant::now() >= deadline {
                return false;
            }
            std::thread::sleep(THE_PAUSE_BETWEEN_TWO_LOOKS);
        }
    }
}

/// What:
/// `impl Drop for AMember` kills and reaps the program however the control ends.
/// Why:
/// An assertion that fails must not leave a process behind,
/// and this is the one place every ending of the arm passes through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose](): void { try { this.child.kill() } catch {} ; await this.child.wait() }
/// ```
impl Drop for AMember {
    /// What:
    /// `fn drop(&mut self)` sends the program the end signal and reaps it.
    /// Why:
    /// The program is this control's own,
    /// so nothing else will end it once the arm stops looking.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// this.child.kill(); this.child.wait()
    /// ```
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// What:
/// `fn the_fixture_directory() -> PathBuf` is the directory the outer half made, as the child half reads it.
/// Why:
/// The child acts on the files the outer made and cannot recreate them,
/// because a second creation of a directory fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theFixtureDirectory(): string { return process.env[FIXTURE_DIRECTORY] }
/// ```
fn the_fixture_directory() -> PathBuf {
    // What:     `PathBuf::from(std::env::var(FIXTURE_DIRECTORY).expect(...))` reads the variable as text and owns it as a path.
    // Why:      The path is used for every file of the group, and the outer half wrote it as the same text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return process.env[FIXTURE_DIRECTORY]
    // ```
    return PathBuf::from(
        std::env::var(FIXTURE_DIRECTORY).expect("the directory the outer half made"),
    );
}

/// What:
/// `fn the_slice_in(root: &Path) -> PathBuf` is the directory the manager would have made the scope in.
/// Why:
/// The view that the absence check reads is the one of this directory,
/// and both halves name it the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theSliceIn(root: string): string { return `${root}/${A_SLICE_NAME}` }
/// ```
fn the_slice_in(root: &Path) -> PathBuf {
    // What:     `root.join(A_SLICE_NAME)` is that directory's path.
    // Why:      The callers below create it and name the scope inside it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${root}/${A_SLICE_NAME}`
    // ```
    return root.join(A_SLICE_NAME);
}

/// What:
/// `fn the_scope_in(root: &Path) -> ControlGroup` is the scope this control points the stop at.
/// Why:
/// The stop answers for the directory it is given,
/// so the scope is built in both halves from the same root and names the same directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theScopeIn(root: string): ControlGroup { return ControlGroup.madeIn(`${root}/a-slice`, SCOPE_NAME) }
/// ```
fn the_scope_in(root: &Path) -> ControlGroup {
    // What:     `the_slice_in(root)` is the directory the manager would have made the scope in.
    // Why:      The view the absence check reads is the one of that directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parent = theSliceIn(root)
    // ```
    let parent: PathBuf = the_slice_in(root);
    // What:     `ControlGroup::made_in(parent, SCOPE_NAME.to_string())` builds the scope and names its directory after the name.
    // Why:      `.to_string()` gives the owned copy the type asks for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ControlGroup.madeIn(parent, SCOPE_NAME)
    // ```
    return ControlGroup::made_in(parent, SCOPE_NAME.to_string())
        .expect("a scope in a directory this control made");
}

/// What:
/// `fn the_scope_whose_kill_file_answers_an_error(root: &Path) -> ControlGroup` makes the scope's directory and puts a directory
/// where the kill file would be.
/// Why:
/// A write into a directory is refused with `EISDIR` by every account,
/// so the stop takes the arm a failed `cgroup.kill` write takes without a permission or a removed real group standing in for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theScopeWhoseKillFileAnswersAnError(root: string): ControlGroup { const scope = theScopeIn(root); mkdirSync(`${scope.directory}/cgroup.kill`, { recursive: true }); return scope }
/// ```
fn the_scope_whose_kill_file_answers_an_error(root: &Path) -> ControlGroup {
    // What:     `fs::create_dir_all(the_slice_in(root))` makes the directory the manager would have made, before the scope is
    //           built.
    // Why:      The scope's own view is read from that directory, so it has to be there first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(theSliceIn(root), { recursive: true })
    // ```
    fs::create_dir_all(the_slice_in(root)).expect("make the directory the scope is planned in");
    // What:     `the_scope_in(root)` is the scope this control points the stop at.
    // Why:      The directory it names is the one the files below are made in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scope = theScopeIn(root)
    // ```
    let scope: ControlGroup = the_scope_in(root);
    // What:     `fs::create_dir(scope.directory())` makes the scope's own directory.
    // Why:      The manager would have made it, and a control cannot ask for one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(scope.directory)
    // ```
    fs::create_dir(scope.directory()).expect("make the scope's directory");
    // What:     `fs::create_dir(scope.directory().join("cgroup.kill"))` makes a directory where the kernel would have made the
    //           kill file.
    // Why:      Opening it for writing is refused, which is the error this control stages.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(`${scope.directory}/cgroup.kill`)
    // ```
    fs::create_dir(scope.directory().join("cgroup.kill"))
        .expect("put a directory where the kill file would be");
    return scope;
}

/// What:
/// `fn the_line_this_control_expects(scope: &ControlGroup) -> String` is the sentence the stop prints for this group, built from
/// the write's own error as the stop builds it.
/// Why:
/// A copy of the sentence in this file could drift from the one a person is told,
/// so the expectation is made by the one production build of it over the same file and the same error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLineThisControlExpects(scope: ControlGroup): string { const error = theWriteError(scope); return theFallbackLine(scope.directory, error) }
/// ```
fn the_line_this_control_expects(scope: &ControlGroup) -> String {
    // What:     `fs::OpenOptions::new().write(true).open(...)` opens the kill file for writing exactly as `write_text` does.
    // Why:      The refusal is the error the stop's own write answered, so the sentence is built from the same words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refused = openSync(`${scope.directory}/cgroup.kill`, 'w')
    // ```
    let refused: io::Error = fs::OpenOptions::new()
        .write(true)
        .open(scope.directory().join("cgroup.kill"))
        .expect_err("a directory is refused when it is opened for writing");
    return the_fallback_line(scope.directory(), &refused);
}

/// What:
/// `fn the_stop_of_an_absent_scope(scope: &ControlGroup) -> (StopReport, StandIn)` runs the stop of a group whose records are
/// gone, and answers its report and the questions it asked.
/// Why:
/// Two arms make the same run and judge it differently,
/// so the run itself stands once,
/// and a reader sees that both arms put the stop in the same state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theStopOfAnAbsentScope(scope: ControlGroup): [StopReport, StandIn]
/// ```
fn the_stop_of_an_absent_scope(scope: &ControlGroup) -> (StopReport, StandIn) {
    // What:     `StandIn::whose_wait_empties_the_group(...)` is the reading the stop is handed.
    // Why:      The wait is named even though these arms must never reach it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reading = StandIn.whoseWaitEmptiesTheGroup(`${scope.directory}/cgroup.events`)
    // ```
    let reading: StandIn =
        StandIn::whose_wait_empties_the_group(scope.directory().join("cgroup.events"));
    // What:     `scope.stop_reading(QUIESCE_BOUND, &reading)` is the stop itself, with the control's clock and wait.
    // Why:      The report is the stop's own answer, and the reading says what it asked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const report = scope.stopReading(QUIESCE_BOUND, reading)
    // ```
    let report: StopReport = scope
        .stop_reading(QUIESCE_BOUND, &reading)
        .expect("a group whose absence is verified is a stop with an answer");
    return (report, reading);
}

/// What:
/// The arm the reported line never belonged to:
/// a group whose `cgroup.kill` answers an error and whose own files are gone,
/// so the stop proves the absence and signals nothing,
/// and says nothing about signalling members one by one.
/// Why:
/// A real successful build printed the fallback line in exactly this state,
/// and the run's own output is what a person read.
/// A line that claims an act is true only when the act is made,
/// so the control reads the sentence on the stop's standard error and requires it absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('says nothing about falling back when the group is gone', () => { ... })
/// ```
#[test]
fn a_stop_whose_kill_file_answers_an_error_and_whose_group_is_gone_says_nothing_about_falling_back()
{
    // What:     `if is_the_child()` runs the stop in the child half, whose own standard error carries what the stop printed.
    // Why:      A line this process writes to standard error cannot be read back from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isTheChild()) { ...; return }
    // ```
    if is_the_child() {
        // What:     `the_scope_in(&the_fixture_directory())` is the scope the outer half filled.
        // Why:      The child may not make the directory a second time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const scope = theScopeIn(theFixtureDirectory())
        // ```
        let scope: ControlGroup = the_scope_in(&the_fixture_directory());
        // What:     `the_stop_of_an_absent_scope(&scope)` is the stop and the questions it asked.
        // Why:      The report must be the one a verified absence gives, and the counts must show nothing was signalled.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [report, reading] = theStopOfAnAbsentScope(scope)
        // ```
        let (report, reading): (StopReport, StandIn) = the_stop_of_an_absent_scope(&scope);
        assert!(
            report.empty(),
            "the stop did not show the gone scope empty: {}",
            report.sentence(scope.directory())
        );
        // What:     `reading.looks() == 0` and `reading.waits() == 0` say the stop asked nothing past the report.
        // Why:      A look or a wait would be work done for members that are not there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assert.equal(reading.looks(), 0); assert.equal(reading.waits(), 0)
        // ```
        assert_eq!(
            reading.looks(),
            0,
            "the stop read members of a group whose absence it had already verified"
        );
        assert_eq!(
            reading.waits(),
            0,
            "the stop waited on a group whose absence it had already verified"
        );
        return;
    }
    // What:     `scratch()` is the empty directory this arm fills.
    // Why:      The group's files must be this control's own and must not sit under any real control group.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = scratch()
    // ```
    let root = scratch();
    // What:     `the_scope_whose_kill_file_answers_an_error(root.path())` makes the group whose write is refused.
    // Why:      The stop's first act is that write, and its own files are gone so the absence is the answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scope = theScopeWhoseKillFileAnswersAnError(root.path())
    // ```
    let scope: ControlGroup = the_scope_whose_kill_file_answers_an_error(root.path());
    // What:     `the_line_this_control_expects(&scope)` is the sentence this state would print if it printed one.
    // Why:      The absence of that exact sentence is what the arm requires, not the absence of some other line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = theLineThisControlExpects(scope)
    // ```
    let expected: String = the_line_this_control_expects(&scope);
    // What:     `root.path().display().to_string()` is the root as the text the child reads.
    // Why:      The environment carries text, and the child must act on this very directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = String(root.path())
    // ```
    let at: String = root.path().display().to_string();
    // What:     `the_same_test_in_a_child(ONE_STOP, ...)` runs this test again in a child and answers what it wrote to standard
    //           error.
    // Why:      That text is the run's own output, which is what the reported line was read from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const heard = theSameTestInAChild(ONE_STOP, [[FIXTURE_DIRECTORY, at]])
    // ```
    let heard: String = the_same_test_in_a_child(ONE_STOP, &[(FIXTURE_DIRECTORY, at.as_str())]);
    assert!(
        heard.contains("could not be written")
            && heard.contains(&scope.directory().display().to_string()),
        "a directory in place of cgroup.kill must still be reported: {heard}"
    );
    assert!(
        !heard.lines().any(|line| {
            return line == expected;
        }),
        "the stop announced a fallback although nothing was signalled: it said {expected:?} and a person read {heard}"
    );
}

/// What:
/// A kill write to a removed group is quiet only after a separate check.
#[test]
fn a_missing_device_at_the_kill_write_does_not_prove_the_stop() {
    if is_the_child() {
        let scope = the_scope_in(&the_fixture_directory());
        let reading =
            StandIn::whose_wait_empties_the_group(scope.directory().join("cgroup.events"));
        arm(Point::KillFileNoDevice);
        arm(Point::AbsenceUnverifiable);
        let result = scope.stop_reading(QUIESCE_BOUND, &reading);
        assert!(matches!(result, Err(error) if error.to_string().contains("cannot be verified")));
        return;
    }
    let root = scratch();
    let scope = the_scope_whose_kill_file_answers_an_error(root.path());
    let at = root.path().display().to_string();
    let heard = the_same_test_in_a_child(ONE_STOP, &[(FIXTURE_DIRECTORY, &at)]);
    let reason = io::Error::from_raw_os_error(rustix::io::Errno::NODEV.raw_os_error());
    assert!(heard.contains(&reason.to_string()), "{heard}");
    assert!(
        heard.contains(&scope.directory().display().to_string()),
        "{heard}"
    );
    assert!(!heard.contains("signalling the members"), "{heard}");
}

/// What:
/// The kernel can refuse a kill between removal and a fresh read.
/// Why:
/// Both proofs of emptiness must keep the ordinary shutdown silent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const state of [absent, empty]) { expect(stop(state).stderr).not.toContain("cgroup.kill"); }
/// ```
#[test]
fn a_missing_device_at_the_kill_write_is_quiet_after_either_proof_of_emptiness() {
    if is_the_child() {
        let scope = the_scope_in(&the_fixture_directory());
        arm(Point::KillFileNoDevice);
        let (report, _) = the_stop_of_an_absent_scope(&scope);
        assert!(report.empty());
        return;
    }
    let root = scratch();
    let scope = the_scope_whose_kill_file_answers_an_error(root.path());
    let at = root.path().display().to_string();
    let gone = the_same_test_in_a_child(ONE_STOP, &[(FIXTURE_DIRECTORY, &at)]);
    assert!(!gone.contains("cgroup.kill"), "{gone}");
    fs::write(scope.directory().join("cgroup.events"), POPULATED_ZERO)
        .expect("the kernel reports this group empty");
    let empty = the_same_test_in_a_child(ONE_STOP, &[(FIXTURE_DIRECTORY, &at)]);
    assert!(!empty.contains("cgroup.kill"), "{empty}");
}

/// What:
/// The positive control with a live member:
/// a group whose `cgroup.kill` answers an error and which really holds a member,
/// so the stop signals it one by one and the sentence is true.
/// Why:
/// A stop that never printed the line in any state would pass the arm above and lose the warning a person needs when the
/// fallback runs,
/// so this arm requires the line, the member's end and the wait that followed them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps the fallback line when a member is really signalled', () => { ... })
/// ```
#[test]
fn a_stop_whose_kill_file_answers_an_error_and_whose_group_holds_a_member_keeps_the_fallback_line()
{
    // What:     `if is_the_child()` is the half that runs the stop, as in the arm above.
    // Why:      The line is read from a process that wrote it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isTheChild()) { ...; return }
    // ```
    if is_the_child() {
        // What:     `the_scope_in(&the_fixture_directory())` is the group the outer half filled with a member.
        // Why:      The member and the kernel's first word are already in the files the stop reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const scope = theScopeIn(theFixtureDirectory())
        // ```
        let scope: ControlGroup = the_scope_in(&the_fixture_directory());
        // What:     `StandIn::whose_wait_empties_the_group(...)` is the wait that reports the member's leaving.
        // Why:      The stop ends at that report, which is the state a successful fallback reaches.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reading = StandIn.whoseWaitEmptiesTheGroup(`${scope.directory}/cgroup.events`)
        // ```
        let reading: StandIn =
            StandIn::whose_wait_empties_the_group(scope.directory().join("cgroup.events"));
        // What:     `scope.stop_reading(QUIESCE_BOUND, &reading)` is the stop of a group that holds a member.
        // Why:      The report and the counts below are the stop's own answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const report = scope.stopReading(QUIESCE_BOUND, reading)
        // ```
        let report: StopReport = scope
            .stop_reading(QUIESCE_BOUND, &reading)
            .expect("the stop of a group whose member it signalled answers a report");
        assert!(
            report.empty(),
            "the stop did not show the group empty after its member was signalled: {}",
            report.sentence(scope.directory())
        );
        // What:     `reading.waits() == 1` is the one wait the stop makes between its signal and the kernel's second word.
        // Why:      A stop that never waited ended before the fallback it announced.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assert.equal(reading.waits(), 1)
        // ```
        assert_eq!(
            reading.waits(),
            1,
            "the stop did not wait once for the member it had signalled"
        );
        assert_eq!(
            reading.looks(),
            0,
            "the stop looked at member records inside its bound"
        );
        return;
    }
    // What:     `scratch()` is the empty directory this arm fills.
    // Why:      The group and its member are this control's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = scratch()
    // ```
    let root = scratch();
    // What:     `the_scope_whose_kill_file_answers_an_error(root.path())` makes the group whose write is refused.
    // Why:      The fallback is the arm a refused write takes, so the write must be refused for this to be that arm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scope = theScopeWhoseKillFileAnswersAnError(root.path())
    // ```
    let scope: ControlGroup = the_scope_whose_kill_file_answers_an_error(root.path());
    // What:     `fs::write(..., POPULATED_ONE)` gives the group the kernel's word that it holds a member.
    // Why:      The stop signals the members only while that word says something is there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(`${scope.directory}/cgroup.events`, POPULATED_ONE)
    // ```
    fs::write(scope.directory().join("cgroup.events"), POPULATED_ONE)
        .expect("give the group the kernel's word that it holds a member");
    // What:     `AMember::started()` is the program the stop will signal.
    // Why:      Its end is the evidence that the fallback really ran.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const member = AMember.start()
    // ```
    let mut member: AMember = AMember::started();
    // What:     `fs::write(..., format!("{}\n", member.number()))` lists that program as the group's member.
    // Why:      The stop reads the members it signals from `cgroup.procs`, one number per line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(`${scope.directory}/cgroup.procs`, `${member.number()}\n`)
    // ```
    fs::write(
        scope.directory().join("cgroup.procs"),
        format!("{}\n", member.number()),
    )
    .expect("list the member in the group");
    // What:     `the_line_this_control_expects(&scope)` is the sentence the stop must print in this state.
    // Why:      The arm requires the line, so it needs the one production build of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = theLineThisControlExpects(scope)
    // ```
    let expected: String = the_line_this_control_expects(&scope);
    // What:     `root.path().display().to_string()` is the root as text for the child.
    // Why:      The child acts on this very directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = String(root.path())
    // ```
    let at: String = root.path().display().to_string();
    // What:     `the_same_test_in_a_child(ONE_STOP, ...)` runs the stop in the child half and answers its standard error.
    // Why:      The line a person reads is that text and no value this process could compute.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const heard = theSameTestInAChild(ONE_STOP, [[FIXTURE_DIRECTORY, at]])
    // ```
    let heard: String = the_same_test_in_a_child(ONE_STOP, &[(FIXTURE_DIRECTORY, at.as_str())]);
    // What:     `member.has_ended(A_MEMBER_ENDS_WITHIN)` is the program's end, read after the child returned.
    // Why:      The sentence claims the members were signalled one by one, and a member still running would make it false.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = member.hasEnded(A_MEMBER_ENDS_WITHIN)
    // ```
    let ended: bool = member.has_ended(A_MEMBER_ENDS_WITHIN);
    assert!(
        ended,
        "the stop printed the fallback line without ending the member it listed"
    );
    // What:     `fs::read_to_string(...)` is the group's own word after the stop.
    // Why:      The stand-in wait is what wrote the second word, so finding it shows the stop reached the fallback's wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const events = readFileSync(`${scope.directory}/cgroup.events`, 'utf8')
    // ```
    let events: String = fs::read_to_string(scope.directory().join("cgroup.events"))
        .expect("read the group's own word after the stop");
    assert_eq!(
        events, POPULATED_ZERO,
        "the stop never reached its wait, so its fallback was never run"
    );
    assert!(
        heard.lines().any(|line| {
            return line == expected;
        }),
        "the stop signalled the member one by one and said nothing about the write that made it: it had to say {expected:?} and a person read {heard}"
    );
}

/// What:
/// The control of the first arm:
/// the same group,
/// with the check that makes an absence readable as emptiness made to fail,
/// is refused and answers no report at all.
/// Why:
/// The first arm's report must rest on that check and never on the write's error alone,
/// and this arm is what tells the two apart:
/// the same files and the same write, with only the check failing, end the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers no report when the absence it read cannot be verified', () => { ... })
/// ```
#[test]
fn a_stop_whose_kill_file_answers_an_error_and_whose_absence_cannot_be_verified_is_no_report() {
    // What:     `if is_the_child()` is the half that runs the stop.
    // Why:      The failure is a panic in the child, which the probe reports with the child's own output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isTheChild()) { ...; return }
    // ```
    if is_the_child() {
        // What:     `the_scope_in(&the_fixture_directory())` is the group the outer half filled.
        // Why:      The files are the ones the first arm's stop proved absent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const scope = theScopeIn(theFixtureDirectory())
        // ```
        let scope: ControlGroup = the_scope_in(&the_fixture_directory());
        // What:     `StandIn::whose_wait_empties_the_group(...)` is the reading the stop is handed.
        // Why:      This arm must never reach the wait, and the reading counts it if it does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reading = StandIn.whoseWaitEmptiesTheGroup(`${scope.directory}/cgroup.events`)
        // ```
        let reading: StandIn =
            StandIn::whose_wait_empties_the_group(scope.directory().join("cgroup.events"));
        // What:     `arm(Point::AbsenceUnverifiable)` makes the next check of an absent scope's absence fail.
        // Why:      This process sees the cgroup namespace and the mount the scope was planned in,
        //           so nothing it can do makes that check fail the way another view would.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // arm(Point.AbsenceUnverifiable)
        // ```
        arm(Point::AbsenceUnverifiable);
        // What:     `match ... { Ok(_) => panic!(...), Err(error) => error }` takes the stop's own error and refuses a report.
        // Why:      An absence that could not be verified is not emptiness, so no report may be built from it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const error = (() => { try { stopReading(...) } catch (e) { return e } throw new Error('a report was answered') })()
        // ```
        let error: io::Error = match scope.stop_reading(QUIESCE_BOUND, &reading) {
            // What:     `Ok(_report)` is a report, which this state must never produce.
            // Why:      A report here would let the run go on after a scope it could not prove empty.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error('the stop answered a report')
            // ```
            Ok(_report) => panic!(
                "the stop answered a report although the absence of the scope could not be verified"
            ),
            // What:     `Err(error)` is the refusal, which is the only answer this state may have.
            // Why:      The caller reads the error as "not quiescent" and refuses the run.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return error
            // ```
            Err(error) => error,
        };
        // What:     `error.to_string().contains("cannot be verified")` is the refusal's own reason.
        // Why:      A stop that failed for another reason would be a different arm wearing this one's name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assert.match(String(error), /cannot be verified/)
        // ```
        assert!(
            error.to_string().contains("cannot be verified"),
            "the stop's error does not say that the absence it read could not be verified: {error}"
        );
        assert_eq!(
            reading.waits(),
            0,
            "the stop waited on a group whose absence it could not verify"
        );
        assert_eq!(
            reading.looks(),
            0,
            "the stop read members of a group whose absence it could not verify"
        );
        return;
    }
    // What:     `scratch()` is the empty directory this arm fills.
    // Why:      The group is this control's own and is the first arm's group exactly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = scratch()
    // ```
    let root = scratch();
    // What:     `the_scope_whose_kill_file_answers_an_error(root.path())` makes the group whose write is refused.
    // Why:      The run must be refused for the absence check and not for the write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scope = theScopeWhoseKillFileAnswersAnError(root.path())
    // ```
    let scope: ControlGroup = the_scope_whose_kill_file_answers_an_error(root.path());
    // What:     `the_line_this_control_expects(&scope)` is the sentence a fallback in this state would print.
    // Why:      The arm requires that sentence absent: nothing was signalled here either.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = theLineThisControlExpects(scope)
    // ```
    let expected: String = the_line_this_control_expects(&scope);
    // What:     `root.path().display().to_string()` is the root as text for the child.
    // Why:      The child acts on this very directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = String(root.path())
    // ```
    let at: String = root.path().display().to_string();
    // What:     `the_same_test_in_a_child(ONE_STOP, ...)` runs the stop in the child half and answers its standard error.
    // Why:      The reported line was read from a run's own output, so the absence is judged on the same text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const heard = theSameTestInAChild(ONE_STOP, [[FIXTURE_DIRECTORY, at]])
    // ```
    let heard: String = the_same_test_in_a_child(ONE_STOP, &[(FIXTURE_DIRECTORY, at.as_str())]);
    assert!(
        heard.contains("could not be written")
            && heard.contains(&scope.directory().display().to_string()),
        "a directory in place of cgroup.kill must still be reported: {heard}"
    );
    assert!(
        !heard.lines().any(|line| {
            return line == expected;
        }),
        "the stop announced a fallback although nothing was signalled: it said {expected:?} and a person read {heard}"
    );
}
