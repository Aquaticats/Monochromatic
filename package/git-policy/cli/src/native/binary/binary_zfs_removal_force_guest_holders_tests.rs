//! What:
//!  The typed command against a clone a child of the run holds:
//!  a working directory in the clone,
//!  a file of the clone open,
//!  and a mount namespace of its own that holds only a copy of the slot's mount.
//! Why:
//!  Every run of the forced removal on record drives the act through an arm that calls the stage itself,
//!  and no committed arm typed `git worktree remove --force --force` at a clone something held,
//!  so what a person's own command prints,
//!  what it ends,
//!  what it spares and what the pool answers afterwards were recorded by nothing
//!  (the alpha.58 read's fourteenth finding).
//!  The three shapes are the design's own rows:
//!  a task of the same account in a session of its own that works inside the clone,
//!  a task of the same account holding a file of it,
//!  and a task of the same account in a mount namespace of its own whose copy of the mount is the only one left
//!  (`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`,
//!  "Holder classes against no force,
//!  one force and two forces").
//!  Every arm runs where the guest's own variable names the machine,
//!  prints `SKIP` everywhere else,
//!  and ends every child it started on every path.
//!  The first two shapes show the unmount refusing before any act is asked.
//!  The third shows the act asked and weighing the copy's own task:
//!  the task sets no working directory in the clone and holds no file of it,
//!  so the read shows it holding nothing and the act ends nothing and refuses
//!  the whole namespace,
//!  which is the state a two-force removal leaves for a copy that only a
//!  namespace holds (the release read's M6 of 2026-12-01).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const held = aChildWhoseWorkingDirectoryIs(slot);
//! const said = arm.wrapperGit(['worktree', 'remove', '--force', '--force', shown(slot)]);
//! expect(held.ended).toBe(false); // two forces did not reach it: the unmount came first
//! ```

use super::zfs_removal_force_guest_fixture::{
    Arm,
    in_the_guest,
    shown,
};
use super::zfs_sweep_guest::{
    mount_row,
    unmount_at,
};
use git_policy_cli::subvolume_command::REFUSED_EXIT_CODE;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    ExitStatus,
};
use std::time::{
    Duration,
    Instant,
};

/// What:
///  The pool the arm about a working directory in the clone builds.
/// Why:
///  Each arm takes a pool of its own,
///  so an arm that failed leaves the next one a machine it cannot see,
///  and the driver's own cleanup names the same numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_WORKING_DIRECTORYS_POOL = 13;
/// ```
const THE_WORKING_DIRECTORYS_POOL: usize = 13;

/// What:
///  The pool the arm about a file of the clone held open builds.
/// Why:
///  The same reason as the working directory's pool:
///  an arm's wreckage must not be the next arm's fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_OPEN_FILES_POOL = 14;
/// ```
const THE_OPEN_FILES_POOL: usize = 14;

/// What:
///  The pool the arm about a holder's own mount namespace builds.
/// Why:
///  The same reason as the other two:
///  one pool per arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_NAMESPACES_POOL = 15;
/// ```
const THE_NAMESPACES_POOL: usize = 15;

/// What:
///  How long one holder of these arms waits before the kernel ends it by itself,
///  in seconds.
/// Why:
///  A holder that outlived its arm would hold a copy in a namespace the next arm cannot see,
///  so each one carries its own end as a backstop for a run that was killed,
///  and the arm ends it much sooner on every path it takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_HOLDERS_OWN_END = '600';
/// ```
const A_HOLDERS_OWN_END: &str = "600";

/// What:
///  How long a wait for a holder's own mount namespace may take,
///  which is a stop for a start that never unshared and never a deadline the guest is expected to meet.
/// Why:
///  `spawn` answers once the program it started is exec'd,
///  and `unshare` makes the namespace between its own start and the `sleep` it execs,
///  so an arm that read the link once could read this process's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_NAMESPACES_OWN_DEADLINE: Duration = Duration::from_secs(10);
/// ```
const THE_NAMESPACES_OWN_DEADLINE: Duration = Duration::from_secs(10);

/// What:
///  The word a holder's file keeps in the clone for the arm to open,
///  which is the checkout's own one file.
/// Why:
///  The clone is the checkout's content at its snapshot,
///  so the file a holder opens is a file the fixture wrote and not a name this arm invented.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FILES_NAME = 'a.txt';
/// ```
const THE_FILES_NAME: &str = "a.txt";

/// What:
///  The clause the act's sentence for one ending begins its ending with.
/// Why:
///  The record names the sentence the act printed for an ending and not the
///  arm's summary of it,
///  so the search reads the clause the sentence is built with
///  (`src/native/worktree_clone_forced_removal/the_acts_shapes_and_endings.rs`,
///  `the_line_of_one_ending`, whose own format reads
///  `two forces were given, so this removal ended process`).
///  It searched for an older wording and answered `none` for every ending the
///  act made (the release read's M6).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_ENDING_CLAUSE = 'so this removal ended process ';
/// ```
const THE_ENDING_CLAUSE: &str = "so this removal ended process ";

/// What:
///  The clause the weighing's refusal for a namespace whose tasks hold nothing
///  carries its reason with.
/// Why:
///  The arm asserts the refusal the act prints and not a summary of it,
///  and the clause is copied from the sentence's producer
///  (`src/native/worktree_clone_forced_removal/the_tasks_the_act_weighs.rs`,
///  the `cannot_end` call in `the_tasks_the_act_weighs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_REFUSALS_REASON = 'no task of that namespace is shown to hold it';
/// ```
const THE_REFUSALS_REASON: &str = "no task of that namespace is shown to hold it";

/// What:
///  One arm's reading of what the typed command did:
///  its exit status,
///  its words,
///  the holder's and the bystander's endings,
///  the clone's state,
///  the mount at the slot and the plans that stand.
/// Why:
///  The evidence of these arms is what a person's command printed beside what
///  the kernel and the pool answer about the processes and the dataset,
///  and the arm prints the whole reading before it judges any of it,
///  so a run whose judgement failed still leaves the log that says why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheReading = { line: string; exit?: number; said: string; holderEnded: boolean; … };
/// ```
struct TheReading {
    /// The line the arm prints,
    /// which names every fact of the run.
    line: String,
    /// What the command's process exited with,
    /// which a signal leaves nothing for.
    exit: Option<i32>,
    /// Whether the holder was already gone when the arm read it,
    /// which is the act's own ending and not the arm's cleanup.
    holder_ended: bool,
    /// Whether the clone's dataset still stands in the pool.
    clone_stands: bool,
    /// Whether a mount of the clone still stands at the slot.
    mounted_at_the_slot: bool,
    /// How many entries the removal's plan folder holds after the command,
    /// which says whether a destruction plan stands.
    plans: usize,
    /// The command's own standard output and error,
    /// joined.
    said: String,
}

/// What:
///  The command word the kernel reports for one process number,
///  read from the process's own `comm` file.
/// Why:
///  The record has to say which program the act ended and not only its number,
///  and a number the kernel gave to a program that has already ended still
///  answers its last word while the entry stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const word = readFileSync(`/proc/${pid}/comm`, 'utf8').trim();
/// ```
fn the_word_of(pid: u32) -> String {
    let path: PathBuf = PathBuf::from(format!("/proc/{pid}/comm"));
    return match std::fs::read_to_string(path.as_path()) {
        Ok(text) => text.trim().to_string(),
        Err(_gone) => String::from("gone"),
    };
}

/// What:
///  One mount namespace's kernel identity,
///  read from the link that names it.
/// Why:
///  The arm proves a holder's namespace is not this process's before it asks
///  the removal anything,
///  and afterwards it asserts that the act's refusal names the identity the
///  kernel gave that holder,
///  so one read answers both and neither keeps a second spelling of the link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identity = readlinkSync('/proc/1234/ns/mnt');   // 'mnt:[4026532001]'
/// ```
fn the_mount_namespace_the_link_names(at: &str) -> Option<String> {
    return match std::fs::read_link(Path::new(at)) {
        Ok(link) => Some(link.display().to_string()),
        Err(_refused) => None,
    };
}

/// What:
///  The mount namespace one process number stands in,
///  or nothing when the kernel refuses the read.
/// Why:
///  A holder's own namespace is what tells this arm that the shape it measures
///  is the shapes' third, and its identity is what the assertion about the
///  refusal compares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theirs = theMountNamespaceOf(held.pid);
/// ```
fn the_mount_namespace_of(pid: u32) -> Option<String> {
    return the_mount_namespace_the_link_names(format!("/proc/{pid}/ns/mnt").as_str());
}

/// What:
///  Whether one process's mount namespace is another one's,
///  read by the two links the kernel publishes.
/// Why:
///  A holder whose namespace is this process's own holds a copy of the same mount,
///  and a copy in a namespace of its own is the shape this arm's third phase is about,
///  so the arm proves the link differs before it asks the removal anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ours = readlinkSync('/proc/self/ns/mnt');
/// const theirs = readlinkSync(`/proc/${pid}/ns/mnt`);
/// expect(theirs).not.toBe(ours);
/// ```
fn has_a_namespace_of_its_own(pid: u32) -> bool {
    let Some(theirs) = the_mount_namespace_of(pid) else {
        return false;
    };
    let Some(ours) = the_mount_namespace_the_link_names("/proc/self/ns/mnt") else {
        return false;
    };
    return theirs != ours;
}

/// What:
///  Wait,
///  bounded,
///  until one child has a mount namespace of its own.
/// Why:
///  `unshare` makes the namespace after `spawn` answered,
///  so a read taken at once could name this process's own namespace and the arm
///  would then measure a holder that holds the same mount as its caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (Date.now() < deadline) { if (hasAOwnNamespace(pid)) return true; await sleep(20); }
/// return false;
/// ```
fn wait_for_its_own_namespace(pid: u32) -> bool {
    let deadline: Instant = Instant::now() + THE_NAMESPACES_OWN_DEADLINE;
    while Instant::now() < deadline {
        if has_a_namespace_of_its_own(pid) {
            return true;
        }
        let (_sender, receiver) = std::sync::mpsc::channel::<()>();
        let _timed_out: Result<(), std::sync::mpsc::RecvTimeoutError> =
            receiver.recv_timeout(Duration::from_millis(20));
    }
    return false;
}

/// What:
///  One child of this run that keeps a working directory inside the clone.
/// Why:
///  A working directory inside a mount is one of the two ways a task keeps a mount busy,
///  and it is the commonest holder of a clone:
///  a shell standing in the slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = spawn('sleep', [A_HOLDERS_OWN_END], { cwd: slot });
/// ```
fn a_child_whose_working_directory_is(slot: &Path) -> Child {
    return Command::new("sleep")
        .arg(A_HOLDERS_OWN_END)
        .current_dir(slot)
        .spawn()
        .unwrap_or_else(|error| {
            panic!("the child whose working directory is the clone starts: {error}");
        });
}

/// What:
///  One child of this run that holds a file of the clone open,
///  and a working directory outside it.
/// Why:
///  An open file is the other way a task keeps a mount busy,
///  and this arm keeps it apart from the working-directory shape by starting the child in `/`:
///  a holder that did both could not say which of the two the pool answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = spawn('sh', ['-c', 'exec 3<"$0" || exit 9; exec sleep 600', file], { cwd: '/' });
/// ```
fn a_child_holding_a_file_in(slot: &Path) -> Child {
    let file: String = slot.join(THE_FILES_NAME).display().to_string();
    // What: the shell's own script, whose `$0` is the file the shell opens on descriptor 3 and then hands to `sleep`.
    // Why:  the descriptor is inherited across the `exec`, so the file stays open for as long as the holder lives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = `exec 3<"$0" || exit 9; exec sleep ${A_HOLDERS_OWN_END}`;
    // ```
    let script: String = format!("exec 3<\"$0\" || exit 9; exec sleep {A_HOLDERS_OWN_END}");
    return Command::new("sh")
        .args(["-c", script.as_str(), file.as_str()])
        .current_dir(Path::new("/"))
        .spawn()
        .unwrap_or_else(|error| {
            panic!("the child holding a file of the clone open starts: {error}");
        });
}

/// What:
///  One child of this run in a mount namespace of its own,
///  which inherited its own copy of the slot's mount and holds nothing else of the clone.
/// Why:
///  The design's third row is a copy of the mount that only another namespace holds:
///  `--propagation private` makes that copy unshared,
///  so the removal's own unmount at the slot takes this process's copy and leaves the namespace's one standing,
///  which is exactly the state the act has to end a task to free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = spawn('unshare', ['--mount', '--propagation', 'private', 'sleep', '600']);
/// ```
fn a_child_in_a_mount_namespace_of_its_own() -> Child {
    return Command::new("unshare")
        .args([
            "--mount",
            "--propagation",
            "private",
            "sleep",
            A_HOLDERS_OWN_END,
        ])
        .spawn()
        .unwrap_or_else(|error| {
            panic!("the child in a mount namespace of its own starts: {error}");
        });
}

/// What:
///  One child of this run that holds nothing at all.
/// Why:
///  A run has to say what the act spared and not only what it ended,
///  and a neighbour of the run's own is the one process the act is nearest to:
///  it stands in this process's namespace and its session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bystander = spawn('sleep', [A_HOLDERS_OWN_END]);
/// ```
fn a_bystander_of_the_run() -> Child {
    return Command::new("sleep")
        .arg(A_HOLDERS_OWN_END)
        .spawn()
        .expect("the run's own bystander starts");
}

/// What:
///  What became of one child of this run,
///  named by its command word,
///  and whether it was already gone before the arm ended it.
/// Why:
///  The reading the record needs is which program the act ended and which it spared,
///  so the word and the ending are read before the arm's own cleanup,
///  and the child is ended and reaped here whatever the arm then proves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const word = theWordOf(child.pid);
/// const wasGone = child.exitCode !== null;
/// if (!wasGone) child.kill();
/// child.wait();
/// return { word, endedBeforeTheRead: wasGone };
/// ```
fn what_became_of(child: &mut Child) -> (String, bool) {
    let word: String = the_word_of(child.id());
    let already_gone: bool = match child.try_wait() {
        Ok(Some(_status)) => true,
        Ok(None) => false,
        Err(_refused) => false,
    };
    if !already_gone {
        let _asked: std::io::Result<()> = child.kill();
    }
    let _waited: std::io::Result<ExitStatus> = child.wait();
    return (word, already_gone);
}

/// What:
///  The line the act printed for one holder it ended,
///  or `none` when the command's own words name no ending.
/// Why:
///  The one durable trace of an ended holder is the sentence the act prints,
///  and the record has to carry that sentence and not the arm's summary of it.
///  The sentence reads "two forces were given, so this removal ended process
///  <number> (<command>) in mount namespace <identity>, <why> (<result>)"
///  (`src/native/worktree_clone_forced_removal/the_acts_shapes_and_endings.rs`,
///  `the_line_of_one_ending`),
///  and the search read an older wording of it,
///  so every record said `none` even where the act had ended a holder
///  (the release read's M6).
///  The clause is the one the refusal sentences do not carry,
///  so a refusal is never read as an ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = said.split('\n').find((one) => one.includes(THE_ENDING_CLAUSE)) ?? 'none';
/// ```
fn the_acts_own_line(said: &str) -> String {
    for line in said.lines() {
        if line.contains(THE_ENDING_CLAUSE) {
            return line.trim().to_string();
        }
    }
    return String::from("none");
}

/// What:
///  Run the typed command at the slot beside the handler that answers its unmount request,
///  and read every fact the record needs.
/// Why:
///  The subject is the command a person types,
///  so the words are `git worktree remove --force --force <slot>` through the program the driver built,
///  and the handler runs beside it because a removal files one unmount request
///  and waits for its answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sweeper = arm.startTheSweeper();
/// const said = arm.wrapperGit(['worktree', 'remove', '--force', '--force', shown(slot)]);
/// arm.stopTheSweeper(sweeper);
/// ```
fn the_typed_command(
    arm: &Arm,
    number: usize,
    shape: &str,
    held: &mut Child,
    bystander: &mut Child,
) -> TheReading {
    let slot: PathBuf = arm.place.slot.clone();
    let sweeper: Child = arm.start_the_sweeper();
    let removed: std::process::Output = arm.wrapper_git(&[
        "worktree",
        "remove",
        "--force",
        "--force",
        shown(slot.as_path()),
    ]);
    arm.stop_the_sweeper(sweeper);
    let said: String = Arm::said(&removed);
    let (holder_word, holder_ended): (String, bool) = what_became_of(held);
    let (bystander_word, bystander_ended): (String, bool) = what_became_of(bystander);
    let clone_stands: bool = arm.exists(arm.clone.as_str());
    let mounted_at_the_slot: bool = mount_row(slot.as_path()).is_some();
    let plans: usize = arm.plan_entries();
    let exit: Option<i32> = removed.status.code();
    // What: the pool's own answer about the clone after the command, which is the fact a report's words have to agree
    //       with.
    // Why:  an arm that read a line alone could not say whether anything was destroyed, and this reading is taken before
    //       the arm's own cleanup touches the pool.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cloneAfter = arm.exists(arm.clone) ? 'stands' : 'gone';
    // ```
    let presence: &str = if clone_stands { "stands" } else { "gone" };
    let act_line: String = the_acts_own_line(said.as_str());
    // What: the ending each of the run's two children was read in, as words the record quotes unchanged.
    // Why:  the record has to say which program was already gone when the arm read it and which the arm itself ended,
    //       and a word built here is the one sentence both the log and the record carry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ending = (gone: boolean) => gone ? 'ended-before-the-read' : 'alive-when-read';
    // ```
    let holder_state: &str = if holder_ended {
        "ended-before-the-read"
    } else {
        "alive-when-read"
    };
    let bystander_state: &str = if bystander_ended {
        "ended-before-the-read"
    } else {
        "alive-when-read"
    };
    let mount_state: &str = if mounted_at_the_slot { "yes" } else { "no" };
    let exit_word: String = match exit {
        Some(code) => code.to_string(),
        None => String::from("signal"),
    };
    let mut line: String = format!("REMOVAL-FORCE arm={number} holder-shape={shape}");
    line.push_str(format!(" holder-word={holder_word} holder-after={holder_state}").as_str());
    line.push_str(format!(" bystander-word={bystander_word}").as_str());
    line.push_str(format!(" bystander-after={bystander_state} exit={exit_word}").as_str());
    line.push_str(format!(" clone-after={presence}").as_str());
    line.push_str(format!(" mounted-at-the-slot-after={mount_state}").as_str());
    line.push_str(format!(" plan-after={plans} act-line={act_line}").as_str());
    return TheReading {
        line,
        exit,
        holder_ended,
        clone_stands,
        mounted_at_the_slot,
        plans,
        said,
    };
}

/// What:
///  Print one arm's whole reading before the arm judges any of it,
///  and take the arm's own fixture away.
/// Why:
///  The driver greps this arm's line out of the log,
///  and a run whose assertion failed still has to leave the command's own words
///  for the person reading the record,
///  so the log is written first and the pool goes last.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(reading.line);
/// console.log('said-begin'); console.log(reading.said); console.log('said-end');
/// arm.tearDown();
/// ```
fn print_the_reading_and_take_the_fixture_away(
    arm: &Arm,
    number: usize,
    reading: &TheReading,
) {
    println!("{}", reading.line);
    println!("REMOVAL-FORCE arm={number} said-begin");
    println!("{}", reading.said);
    println!("REMOVAL-FORCE arm={number} said-end");
    // What: the clone's mount is this arm's own and no removal unmounted it on
    //       the two shapes whose holder refused the unmount.
    // Why:  the pool cannot go while a mount of it stands, and a machine left
    //       with a mounted dataset is the next arm's wreckage.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (mountRow(arm.place.slot) !== undefined) unmountAt(arm.place.slot);
    // ```
    if mount_row(arm.place.slot.as_path()).is_some() {
        unmount_at(arm.place.slot.as_path());
    }
    arm.tear_down();
}

/// What:
///  Arm 7a:
///  a child of the run whose working directory is the clone,
///  and the typed command at that clone with two forces.
/// Why:
///  A task of the same account working inside the clone is a path holder,
///  and no production code lists a process by its working directory,
///  so what two forces do here is the reading the alpha.58 read's sixteenth
///  finding predicted from the code and no run had shown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = aChildWhoseWorkingDirectoryIs(slot);
/// const said = arm.wrapperGit(['worktree', 'remove', '--force', '--force', shown(slot)]);
/// ```
#[test]
fn zfs_removal_force_guest_a_working_directorys_arm() {
    if !in_the_guest() {
        return;
    }
    let arm: Arm = Arm::make(THE_WORKING_DIRECTORYS_POOL);
    arm.attach_at_the_slot();
    let mut held: Child = a_child_whose_working_directory_is(arm.place.slot.as_path());
    let mut bystander: Child = a_bystander_of_the_run();
    let reading: TheReading = the_typed_command(
        &arm,
        THE_WORKING_DIRECTORYS_POOL,
        "working-directory",
        &mut held,
        &mut bystander,
    );
    print_the_reading_and_take_the_fixture_away(&arm, THE_WORKING_DIRECTORYS_POOL, &reading);
    assert!(
        !reading.holder_ended,
        "a working directory in the clone is not a holder any production code lists, so two forces end nothing and the unmount refuses: {}",
        reading.line
    );
    assert_ne!(
        reading.exit,
        Some(0),
        "the removal stopped where the unmount was refused and did not finish: {}",
        reading.line
    );
    assert!(
        reading.clone_stands && reading.mounted_at_the_slot,
        "the clone and its mount stand after the stop: {}",
        reading.line
    );
}

/// What:
///  Arm 7b:
///  a child of the run that holds a file of the clone open,
///  and the typed command at that clone with two forces.
/// Why:
///  An open file is the second way a task keeps a mount busy,
///  and the release lists no process by its open files either,
///  so this arm is the same reading as the working directory's with the other kind of handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = aChildHoldingAFileIn(slot);
/// const said = arm.wrapperGit(['worktree', 'remove', '--force', '--force', shown(slot)]);
/// ```
#[test]
fn zfs_removal_force_guest_an_open_files_arm() {
    if !in_the_guest() {
        return;
    }
    let arm: Arm = Arm::make(THE_OPEN_FILES_POOL);
    arm.attach_at_the_slot();
    let mut held: Child = a_child_holding_a_file_in(arm.place.slot.as_path());
    let mut bystander: Child = a_bystander_of_the_run();
    let reading: TheReading = the_typed_command(
        &arm,
        THE_OPEN_FILES_POOL,
        "open-file",
        &mut held,
        &mut bystander,
    );
    print_the_reading_and_take_the_fixture_away(&arm, THE_OPEN_FILES_POOL, &reading);
    assert!(
        !reading.holder_ended,
        "a file of the clone held open is not a holder any production code lists, so two forces end nothing and the unmount refuses: {}",
        reading.line
    );
    assert_ne!(
        reading.exit,
        Some(0),
        "the removal stopped where the unmount was refused and did not finish: {}",
        reading.line
    );
    assert!(
        reading.clone_stands && reading.mounted_at_the_slot,
        "the clone and its mount stand after the stop: {}",
        reading.line
    );
}

/// What:
///  Arm 7c:
///  a child of the run in a mount namespace of its own,
///  which is the only thing left holding a copy of the slot's mount once the removal unmounts this process's one,
///  and the typed command at that clone with two forces.
/// Why:
///  The scan names that namespace and the pool answers `busy` until its copy
///  is freed,
///  but the child holds the clone through no path of its own:
///  its working directory is outside the clone and it has no file of it open.
///  The weighing ends a task only where a read shows it holds the clone,
///  so it marks this one `DoesNotHold` and refuses the whole act for that
///  namespace
///  (`src/native/worktree_clone_forced_removal/the_tasks_the_act_weighs.rs`),
///  after this removal unmounted the clone at the slot and wrote its plan.
///  So the arm asserts what the weighing does and the state it leaves:
///  the command refused, the refusal names the holder's own namespace and its
///  reason, no process was ended, the clone's dataset stands, nothing is
///  mounted at the slot, and the plan stands.
///  What it asserted before was the opposite of that in every fact,
///  which was true of the wrapper of `012c437ae4` and false since the weighing
///  `420f1a8050` replaced it (the release read's M6).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = aChildInAMountNamespaceOfItsOwn();
/// expect(waitForItsOwnNamespace(held.pid)).toBe(true);
/// const said = arm.wrapperGit(['worktree', 'remove', '--force', '--force', shown(slot)]);
/// expect(ended(held)).toBe(false);
/// expect(said.status).toBe(REFUSED_EXIT_CODE);
/// expect(said.words).toContain(THE_REFUSALS_REASON);
/// ```
#[test]
fn zfs_removal_force_guest_a_holders_namespaces_arm() {
    if !in_the_guest() {
        return;
    }
    let arm: Arm = Arm::make(THE_NAMESPACES_POOL);
    arm.attach_at_the_slot();
    let mut held: Child = a_child_in_a_mount_namespace_of_its_own();
    let own: bool = wait_for_its_own_namespace(held.id());
    // What: the identity the kernel gave the holder's namespace, read before the removal runs.
    // Why:  the refusal the act prints names the namespace its scan saw and never the process, so an arm that asserted
    //  the reason alone would pass on a refusal about another holder's namespace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const namespace = readlinkSync(`/proc/${held.pid}/ns/mnt`);
    // ```
    let namespace: String = match the_mount_namespace_of(held.id()) {
        Some(identity) => identity,
        None => String::from("a namespace the kernel would not name"),
    };
    let mut bystander: Child = a_bystander_of_the_run();
    let reading: TheReading = the_typed_command(
        &arm,
        THE_NAMESPACES_POOL,
        "own-mount-namespace",
        &mut held,
        &mut bystander,
    );
    print_the_reading_and_take_the_fixture_away(&arm, THE_NAMESPACES_POOL, &reading);
    assert!(
        own,
        "the holder has a mount namespace of its own before the removal runs: {}",
        reading.line
    );
    assert!(
        !reading.holder_ended,
        "the act ends no task no read shows to hold the clone, so this holder is alive after the command: {}",
        reading.line
    );
    assert_eq!(
        reading.exit,
        Some(REFUSED_EXIT_CODE),
        "the act refused the whole namespace, so the command ended in a refusal and finished no removal: {}",
        reading.line
    );
    assert!(
        reading.said.contains(THE_REFUSALS_REASON),
        "the command printed the weighing's own refusal for a namespace no task of which holds the clone: {}",
        reading.line
    );
    assert!(
        reading.said.contains(namespace.as_str()),
        "the refusal names the mount namespace the holder stands in ({namespace}): {}",
        reading.line
    );
    assert!(
        reading.clone_stands,
        "a refusal destroys nothing, so the clone's dataset stands: {}",
        reading.line
    );
    assert!(
        !reading.mounted_at_the_slot,
        "this removal unmounted the clone at the slot before it weighed the holders, and the refusal leaves it unmounted: {}",
        reading.line
    );
    assert!(
        reading.plans > 0,
        "the destruction plan this removal wrote before the act stands after the refusal: {}",
        reading.line
    );
}

/// What:
///  A control that the arm's reading of the act's own line finds the sentence
///  the act prints for one ending,
///  and does not take a refusal for one.
/// Why:
///  That reading is the whole of the `act-line` field a record carries,
///  and it searched for a wording the sentence stopped using,
///  so a record said `none` where the act had ended a holder
///  (the release read's M6).
///  Both samples are built the way their producers build them,
///  and no committed run of these arms has printed an ending since the sentence
///  changed,
///  so they are written here rather than quoted from a log:
///  the ending from `the_line_of_one_ending`
///  (`src/native/worktree_clone_forced_removal/the_acts_shapes_and_endings.rs`)
///  and the refusal from the `cannot_end` call in `the_tasks_the_act_weighs`
///  (`src/native/worktree_clone_forced_removal/the_tasks_the_act_weighs.rs`),
///  each with this control's own numbers and paths filled in.
///  It runs on every machine and needs no guest, because its subject is one
///  string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theActsOwnLine(anEnding)).toBe(anEnding);
/// expect(theActsOwnLine(aRefusal)).toBe('none');
/// ```
#[test]
fn the_act_lines_search_finds_the_sentence_the_act_prints_for_an_ending() {
    // What: one ending as `the_line_of_one_ending` builds it, with this control's numbers filled in.
    // Why:  the search has to find it where the act printed it, and no other line of the command's words may be taken
    //  for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ending = 'two forces were given, so this removal ended process 42119 (sleep) in mount namespace mnt:[4026532001], which held the clone at /slot through its working directory (exited-after-the-ask)';
    // ```
    let ending: &str = "two forces were given, so this removal ended process 42119 (sleep) in mount namespace mnt:[4026532001], which held the clone at /slot through its working directory (exited-after-the-ask)";
    // What: one refusal as the weighing builds it, in the same words a run of the third arm printed.
    // Why:  a refusal is not an ending, and the search must answer `none` for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refused = `two forces were given, and this removal could not name the processes that hold the clone in mount namespace mnt:[4026532363]: the clone stands at /slot and no task of that namespace is shown to hold it, so ending nothing is the whole of what this act may do there, and this build has no route that unmounts inside a namespace. Nothing was ended and nothing else was changed`;
    // ```
    let refused: &str = "two forces were given, and this removal could not name the processes that hold the clone in mount namespace mnt:[4026532363]: the clone stands at /slot and no task of that namespace is shown to hold it, so ending nothing is the whole of what this act may do there, and this build has no route that unmounts inside a namespace. Nothing was ended and nothing else was changed";
    assert_eq!(
        the_acts_own_line(ending),
        ending,
        "the record carries the act's own sentence for an ending, whole"
    );
    assert_eq!(
        the_acts_own_line(refused),
        "none",
        "a refusal is no ending, so the record names none"
    );
}
