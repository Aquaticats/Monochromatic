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
//!  the task sets no working directory in the clone,
//!  and it holds no file of it,
//!  so the read shows it holding nothing,
//!  and the act ends nothing and refuses the whole namespace,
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
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::{
    own_group,
    spawn_owned,
};
use git_policy_cli::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Stdio,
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
///  The pool the arm about a shell whose own working directory is the clone builds.
/// Why:
///  The same reason as the other three:
///  one pool per arm.
///  This arm's number is its pool's,
///  as the three above are,
///  and 16 is the next the driver's own list holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SHELLS_POOL = 16;
/// ```
const THE_SHELLS_POOL: usize = 16;

/// What:
///  The pool the arm about a holder the command may end builds:
///  a task of this account holding the clone from a unit of its own.
/// Why:
///  The same reason as the other four:
///  one pool per arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_ENDABLE_HOLDERS_POOL = 17;
/// ```
const THE_ENDABLE_HOLDERS_POOL: usize = 17;

/// What:
///  The pool the positive control builds:
///  the same words at a slot nothing holds.
/// Why:
///  The same reason as the other five:
///  one pool per arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_NOTHING_HOLDS_POOL = 18;
/// ```
const THE_NOTHING_HOLDS_POOL: usize = 18;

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
///  How long the reap of one child of this run may take once the arm has ended it.
/// Why:
///  `what_became_of` asks for a child's status after killing it,
///  and a child the kernel had already finished answers at the first look;
///  this is the arm's own backstop,
///  the same shape as the arm states for a holder's own mount namespace:
///  a process the kernel will not let go must fail the arm by name rather than hold the run.
///  It is far below `A_HOLDERS_OWN_END`,
///  which is the holder's own ten-minute end and no bound for a reap,
///  and it is the deadline the arm already states for a start that never stood,
///  `THE_NAMESPACES_OWN_DEADLINE`,
///  rather than a second number a reader has to compare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_REAPS_OWN_DEADLINE: Duration = THE_NAMESPACES_OWN_DEADLINE;
/// ```
const THE_REAPS_OWN_DEADLINE: Duration = THE_NAMESPACES_OWN_DEADLINE;

/// What:
///  How long a wait for the session the arm's shell leads may take,
///  which is a stop for a shell that never became a session leader,
///  and never a deadline the guest is expected to meet.
/// Why:
///  The same shape as a holder's own namespace above,
///  and the same bound:
///  `spawn` answers once the program is exec'd,
///  `setsid` makes the session and the group between its own start and the `sh` it execs,
///  so a group handed to `own_group` before that call stands is this process's own,
///  which `own_group` refuses.
///  So the two waits share one bound and one reason,
///  rather than two numbers a reader has to compare.
///  Measured in the guest:
///  the arm's own line says how long this wait took on the run that took it
///  (`REMOVAL-FORCE arm=16 session-led-after-ms=…`),
///  and the run this file was written for answered it in a few milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SESSIONS_OWN_DEADLINE: Duration = THE_NAMESPACES_OWN_DEADLINE;
/// ```
const THE_SESSIONS_OWN_DEADLINE: Duration = THE_NAMESPACES_OWN_DEADLINE;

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
///  The record names the sentence the act printed for an ending,
///  and not the arm's summary of it,
///  so the search reads the clause the sentence is built with
///  (`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_acts_shapes_and_endings.rs`,
///  `the_line_of_one_ending`):
///  `two forces were given, so this removal ended process`.
///  It searched for an older wording,
///  and answered `none` for every ending the act made
///  (the release read's M6).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_ENDING_CLAUSE = 'so this removal ended process ';
/// ```
const THE_ENDING_CLAUSE: &str = "so this removal ended process ";

/// What:
///  The clause the weighing's refusal carries its reason with,
///  for a namespace whose tasks hold nothing.
/// Why:
///  The arm asserts the refusal the act prints and not a summary of it,
///  and the clause is copied from the sentence's producer
///  (`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_tasks_the_act_weighs.rs`,
///  the `cannot_end` call in `the_tasks_the_act_weighs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_REFUSALS_REASON = 'no task of that namespace is shown to hold it';
/// ```
const THE_REFUSALS_REASON: &str = "no task of that namespace is shown to hold it";

/// What:
///  The kind the refusal names a shell the command was started from as.
/// Why:
///  The arm asserts the sentence the command prints and not a summary of it,
///  and the words are copied from the branch that answers them
///  (`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_sentences_of_a_stop_before_the_plan.rs`,
///  `AHolderTheCommandMayNotEnd::said`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SHELLS_KIND = 'the shell this command was started from';
/// ```
const THE_SHELLS_KIND: &str = "the shell this command was started from";

/// What:
///  The one act the refusal says frees a shell the command was started from.
/// Why:
///  The owner chose a refusal that names both the holder and the way out,
///  so an arm that asserted the kind alone would pass on a sentence that told
///  a person to end a job when the act that frees a shell is to leave it.
///  The words are `AHolderTheCommandMayNotEnd::the_way_out`'s
///  (`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_sentences_of_a_stop_before_the_plan.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SHELLS_WAY_OUT = 'this command cannot end the shell it was started from, …';
/// ```
const THE_SHELLS_WAY_OUT: &str = "this command cannot end the shell it was started from, so leave the worktree in that shell, or close it, and start the same line from a shell outside the worktree";

/// What:
///  The clause a refusal made before the plan prints what it left alone.
/// Why:
///  A person's next act depends on the clone standing at its slot,
///  with no plan written,
///  and the sentence says so:
///  the arm reads that clause rather than trusting the status alone
///  (`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_refusal_sentences.rs`,
///  `what_the_removal_has_changed`,
///  its `NothingYet` half).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_NOTHING_WAS_CHANGED = 'Nothing was changed and nothing was ended: …';
/// ```
const THE_NOTHING_WAS_CHANGED: &str = "Nothing was changed and nothing was ended: the clone, its snapshots and the Git registration are as they were";

/// What:
///  The words the refusal puts in front of the line a person runs again.
/// Why:
///  The owner's answer makes the sentence name the line to run again,
///  and that is the whole of what a person does next,
///  so the arm reads the label and the words together.
///  The clause is `the_refusal_of_a_holder_the_command_may_not_end_by_name`'s
///  (`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_sentences_of_a_stop_before_the_plan.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_WAYS_FORWARD = 'Ways forward: ';
/// ```
const THE_WAYS_FORWARD: &str = "Ways forward: ";

/// What:
///  The words of the person's command,
///  which the refusal prints as the line to run again.
/// Why:
///  The arm types these words,
///  so the line the sentence names is the line it typed,
///  and not a second spelling of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_COMMANDS_LINE = 'git worktree remove --force --force';
/// ```
const THE_COMMANDS_LINE: &str = "git worktree remove --force --force";

/// What:
///  The report's own clause for the clone two forces destroyed.
/// Why:
///  A finished removal's report says the read was paid,
///  and that the destroy ran,
///  and the arm reads the report's sentence rather than its own summary of it.
///  The words are `TheRemovalDone::lines`' own first line
///  (`src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/removal_report.rs:168`),
///  and the arm reads them with the pool's own dataset name after them,
///  so a report about another clone could not pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_DESTROYED_CLAUSE = 'is destroyed, with';
/// ```
const THE_DESTROYED_CLAUSE: &str = "is destroyed, with";

/// What:
///  The file a shell standing in the clone keeps the command's whole words in,
///  under the arm's own folder and outside the clone it holds.
/// Why:
///  A clone that holds a file of itself is held through a second handle,
///  and this arm's subject is a shell whose only handle is its working directory,
///  so the words and the status land beside the pool's image and not in the slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_COMMANDS_WORDS_FILE = 'the-commands-words';
/// ```
const THE_COMMANDS_WORDS_FILE: &str = "the-commands-words";

/// What:
///  The file a shell standing in the clone keeps the command's exit status in.
/// Why:
///  A shell that stayed alive after the command cannot hand its own status back,
///  and it holds the clone instead,
///  so the status is the one file the shell writes after the command ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_COMMANDS_STATUS_FILE = 'the-commands-status';
/// ```
const THE_COMMANDS_STATUS_FILE: &str = "the-commands-status";

/// What:
///  How long an arm waits for the shell it started to finish the command.
/// Why:
///  A removal that reached a real pool and a real unmount request takes tens of seconds,
///  as this guest measured,
///  and the wait is a stop for a shell that never finished the line,
///  and not a deadline the guest is expected to meet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_COMMANDS_OWN_DEADLINE: Duration = Duration::from_secs(180);
/// ```
const THE_COMMANDS_OWN_DEADLINE: Duration = Duration::from_secs(180);

/// What:
///  The program that makes a session of its own for the shell an arm starts.
/// Why:
///  The refusal's third kind is the shell the command was started from,
///  and the kernel names that shell by the session it leads,
///  so the shell has to lead one:
///  a child of the test process inherits the session the guest's own start gave it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SESSION_MAKER = '/usr/bin/setsid';
/// ```
const THE_SESSION_MAKER: &str = "/usr/bin/setsid";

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
///  The arm proves a holder's namespace is not this process's,
///  before it asks the removal anything.
///  It asserts afterwards that the act's refusal names that holder's identity,
///  so one read answers both,
///  and neither keeps a second spelling of the link.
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
///  A holder's own namespace tells this arm which of the shapes it measures,
///  and its identity is what the assertion about the refusal compares.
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
///  Wait,
///  bounded,
///  until one child of the run leads a session of its own,
///  and answer how long that took in milliseconds.
/// Why:
///  `setsid` makes the session and the process group after `spawn` answered,
///  and before the `sh` it execs,
///  so a group read at the first ask can still be this test process's own;
///  and `own_group` refuses a number that is not the child's own group.
///  The kernel gives a process its session and its group in one call,
///  so a session the child leads is the group it leads,
///  which is why this wait reads the session this arm already reads for its assertion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const began = Date.now(); while (Date.now() - began < deadline) { if (sessionOf(pid) === pid) return Date.now() - began; await sleep(20); } return undefined;
/// ```
fn wait_for_the_session_it_leads(pid: u32) -> Option<u128> {
    let began: Instant = Instant::now();
    let deadline: Instant = began + THE_SESSIONS_OWN_DEADLINE;
    while Instant::now() < deadline {
        if the_session_of(pid) == Some(pid) {
            return Some(began.elapsed().as_millis());
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    return None;
}

/// What:
///  One child of this run that keeps a working directory inside the clone.
/// Why:
///  A working directory inside a mount is one of the two ways a task keeps a mount busy,
///  and it is the commonest holder of a clone:
///  a shell standing in the slot.
///  The arm owns it (`spawn_owned`),
///  so it leads a process group of its own and the test thread's fixtures end it however the arm ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = spawn('sleep', [A_HOLDERS_OWN_END], { cwd: slot });
/// ```
fn a_child_whose_working_directory_is(slot: &Path) -> Child {
    let mut command: Command = Command::new("sleep");
    command.arg(A_HOLDERS_OWN_END).current_dir(slot);
    return spawn_owned(&mut command).unwrap_or_else(|error| {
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
///  The arm owns it (`spawn_owned`),
///  so it leads a process group of its own and the test thread's fixtures end it however the arm ends.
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
    let mut command: Command = Command::new("sh");
    command
        .args(["-c", script.as_str(), file.as_str()])
        .current_dir(Path::new("/"));
    return spawn_owned(&mut command).unwrap_or_else(|error| {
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
///  The arm owns it (`spawn_owned`),
///  so it leads a process group of its own and the test thread's fixtures end it however the arm ends.
///  `unshare` takes the mount namespace of the child it becomes and leaves the group and the parent-death signal
///  `spawn_owned` set alone,
///  which is what the arm's reading of its own namespace rests on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = spawn('unshare', ['--mount', '--propagation', 'private', 'sleep', '600']);
/// ```
fn a_child_in_a_mount_namespace_of_its_own() -> Child {
    let mut command: Command = Command::new("unshare");
    command.args([
        "--mount",
        "--propagation",
        "private",
        "sleep",
        A_HOLDERS_OWN_END,
    ]);
    return spawn_owned(&mut command).unwrap_or_else(|error| {
        panic!("the child in a mount namespace of its own starts: {error}");
    });
}

/// What:
///  One child of this run that holds nothing at all.
/// Why:
///  A run has to say what the act spared and not only what it ended,
///  and a neighbour of the run's own is the one process the act is nearest to:
///  it stands in this process's namespace and its session.
///  The arm owns it (`spawn_owned`),
///  so it leads a process group of its own and the test thread's fixtures end it however the arm ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bystander = spawn('sleep', [A_HOLDERS_OWN_END]);
/// ```
fn a_bystander_of_the_run() -> Child {
    let mut command: Command = Command::new("sleep");
    command.arg(A_HOLDERS_OWN_END);
    return spawn_owned(&mut command).expect("the run's own bystander starts");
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
    // What: the child is reaped by looking at it, under the arm's own deadline, so a child that will not go fails here.
    // Why:  `Child::wait` waits with no end, and an arm that could not reap a child it ended would hold the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const began = Date.now();
    // while (child.tryWait() === undefined) { if (Date.now() - began >= THE_REAPS_OWN_DEADLINE) throw new Error(); sleep(10); }
    // ```
    let began: Instant = Instant::now();
    while child.try_wait().expect("the child's state").is_none() {
        assert!(
            began.elapsed() < THE_REAPS_OWN_DEADLINE,
            "the child this arm ended was not reaped within {} seconds",
            THE_REAPS_OWN_DEADLINE.as_secs()
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    return (word, already_gone);
}

/// What:
///  The line the act printed for one holder it ended,
///  or `none` when the command's own words name no ending.
/// Why:
///  The one durable trace of an ended holder is the sentence the act prints,
///  and the record has to carry that sentence and not the arm's summary of it.
///  The sentence reads "two forces were given,
///  so this removal ended process
///  <number> (<command>) in mount namespace <identity>, <why> (<result>)"
///  (`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_acts_shapes_and_endings.rs`,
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
///  The facts one reading line carries,
///  one word each,
///  so the two ways an arm can start the command print the line one way.
/// Why:
///  The driver greps this line out of the log,
///  and the record quotes it unchanged,
///  and an arm whose command a shell started needs the same fields,
///  as one whose command the test process started,
///  so the line is built once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheReadFacts = { number: number; shape: string; holderWord: string; … };
/// ```
struct TheReadFacts<'a> {
    /// The number the arm prints,
    /// which is its pool's.
    number: usize,
    /// The holder's shape,
    /// in the words the record groups the arms by.
    shape: &'a str,
    /// The kernel's word for the holder,
    /// or `none` for an arm whose scene has no holder.
    holder_word: &'a str,
    /// Whether the holder was already gone when the arm read it.
    holder_state: &'a str,
    /// The kernel's word for the bystander.
    bystander_word: &'a str,
    /// Whether the bystander was already gone when the arm read it.
    bystander_state: &'a str,
    /// The status the command ended in.
    exit_word: &'a str,
    /// Whether the clone's dataset stands in the pool.
    presence: &'a str,
    /// Whether a mount of the clone stands at the slot.
    mount_state: &'a str,
    /// How many entries the removal's plan folder holds.
    plans: usize,
    /// The act's own line for an ending,
    /// or `none`.
    act_line: &'a str,
}

/// What:
///  One arm's reading line,
///  built from the facts the arm read.
/// Why:
///  Every field is a fact a run answered and no field is the arm's opinion,
///  so the line is the record's whole evidence of what the command did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = theLineOfOneReading(facts);
/// ```
fn the_line_of_one_reading(facts: &TheReadFacts<'_>) -> String {
    let mut line: String = format!(
        "REMOVAL-FORCE arm={} holder-shape={}",
        facts.number, facts.shape
    );
    line.push_str(
        format!(
            " holder-word={} holder-after={}",
            facts.holder_word, facts.holder_state
        )
        .as_str(),
    );
    line.push_str(format!(" bystander-word={}", facts.bystander_word).as_str());
    line.push_str(
        format!(
            " bystander-after={} exit={}",
            facts.bystander_state, facts.exit_word
        )
        .as_str(),
    );
    line.push_str(format!(" clone-after={}", facts.presence).as_str());
    line.push_str(format!(" mounted-at-the-slot-after={}", facts.mount_state).as_str());
    line.push_str(format!(" plan-after={} act-line={}", facts.plans, facts.act_line).as_str());
    return line;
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
    let line: String = the_line_of_one_reading(&TheReadFacts {
        number,
        shape,
        holder_word: holder_word.as_str(),
        holder_state,
        bystander_word: bystander_word.as_str(),
        bystander_state,
        exit_word: exit_word.as_str(),
        presence,
        mount_state,
        plans,
        act_line: act_line.as_str(),
    });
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
///  The session one process number stands in,
///  read from the kernel's own record of it.
/// Why:
///  The refusal's third kind is the shell the command was started from,
///  which the kernel names by the leader of its session,
///  so an arm that shows a scene of that kind has to read the session rather
///  than assume one.
///  The shell's own path may hold a space or a parenthesis,
///  so the fields are read after the closing parenthesis of the second field,
///  which is the only place the kernel's `stat` format allows one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const session = theSessionOf(shell.pid);   // field 6 of /proc/<pid>/stat
/// ```
fn the_session_of(pid: u32) -> Option<u32> {
    let text: String = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let after_the_name: &str = text.rsplit_once(')')?.1;
    let mut fields = after_the_name.split_whitespace();
    let _state: &str = fields.next()?;
    let _parent: &str = fields.next()?;
    let _group: &str = fields.next()?;
    return fields.next()?.parse::<u32>().ok();
}

/// What:
///  The scene one arm of this file starts:
///  a shell whose own working directory is the slot,
///  the `git` a person types,
///  and the two files the shell keeps the command's words and status in.
/// Why:
///  The shell is the arm's subject and its whole fixture at once,
///  so the words it types and the two files it writes are one value:
///  a scene built from parts would let an arm hand one arm's file to a shell,
///  and the two would disagree about what the arm measured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheSceneOfAShell = { arm: Arm; words: Path; status: Path };
/// ```
struct TheSceneOfAShell<'a> {
    /// The arm whose pool and slot the shell works in.
    arm: &'a Arm,
    /// The file the shell keeps the command's whole words in,
    /// outside the clone it holds.
    words: &'a Path,
    /// The file the shell keeps the command's exit status in.
    status: &'a Path,
}

/// What:
///  What a shell answered an arm with:
///  the shell itself that stays alive and holds the clone,
///  the status the command ended in,
///  and the command's whole words.
/// Why:
///  A shell that stayed alive to hold the clone cannot hand back its own status,
///  and the arm needs all three facts before it judges any of them,
///  so they travel together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheCommandsAnswer = { shell: Child; exit?: number; said: string };
/// ```
struct TheCommandsAnswer {
    /// The shell this arm started,
    /// alive and holding the clone.
    shell: Child,
    /// The status the command ended in,
    /// which a signal leaves nothing for.
    exit: Option<i32>,
    /// The command's own standard output and error,
    /// joined.
    said: String,
}

/// What:
///  A shell whose working directory is the slot,
///  in a session of its own,
///  which types the person's words from inside itself and stays alive holding the clone once they ended.
/// Why:
///  This is the scene the owner's answer of 2026-12-02 is about:
///  a person standing in the clone types the removal,
///  so the shell is the command's session leader and the clone's path holder at once,
///  and no process of the run makes either of those true.
///  `setsid` gives the shell a session of its own,
///  its working directory is the clone,
///  and its pause is a shell builtin reading a pipe this arm keeps open,
///  so the shell holds no file of the clone,
///  and it leaves no child behind when the arm ends it.
///  The command's words and status go to files outside the clone,
///  because a shell that held a file of the clone would hold it through a second
///  handle and the arm could not say which holder the removal met.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shell = spawn('/usr/bin/setsid', ['sh', '-c', script, git, slot, words, status], { cwd: slot });
/// ```
fn a_shell_whose_working_directory_is(scene: &TheSceneOfAShell<'_>) -> Child {
    let slot: PathBuf = scene.arm.place.slot.clone();
    let git: PathBuf = scene.arm.the_git_a_person_types();
    // What: the shell's own script, whose `$0` is the `git` a person types, `$1` the slot, `$2` the words' file and
    //       `$3` the status's file.
    // Why:  the pause is `read` of a pipe this arm holds open, so the holder the removal meets is the shell itself and
    //  not a child of it, and a shell ended by the arm takes no second process with it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = 'cd "$1"; "$0" worktree remove --force --force "$1" >"$2" 2>&1; printf \'%s\' "$?" >"$3"; read -r the_end';
    // ```
    let script: String = String::from(
        "cd \"$1\"; \"$0\" worktree remove --force --force \"$1\" >\"$2\" 2>&1; printf '%s' \"$?\" >\"$3\"; read -r the_end",
    );
    let mut command: Command = scene
        .arm
        .a_command_of_the_persons(slot.as_path(), Path::new(THE_SESSION_MAKER));
    command.args([
        "sh",
        "-c",
        script.as_str(),
        shown(git.as_path()),
        shown(slot.as_path()),
        shown(scene.words),
        shown(scene.status),
    ]);
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // What: the shell itself, whose process group the test owns once the shell leads it.
    // Why:  `spawn_owned` would make the child lead a process group of its own, and `setsid` cannot lead a session when it
    //  already leads a group: it would fork a second process, and the session would belong to that one rather than to the
    //  shell this arm reads and ends. `setsid` makes the shell lead a session and a group in one call, and that call
    //  stands after `spawn` answered, so the group is only the shell's once the session is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shell = command.spawn()!; const led = waitForTheSessionItLeads(shell.pid); const ms = led ?? theShellThatNeverLed(shell); ownGroup(shell);
    // ```
    // What: the shell's own start, its wait, and the group this test then owns.
    // Why:  `checking_the_source_tree_against_the_rules`'s ownership rule reads `own_group` on the start's line or the three after it,
    //  and this arm needs its wait between the two,
    //  so the next four lines are written to fit that window rather than excusing a site that is owned.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shell = command.spawn(); const led = waitForTheSessionItLeads(shell.pid);
    // if (!led) theShellThatNeverLed(shell); ownGroup(shell);
    // ```
    let mut shell: Child = command.spawn().expect("the clone's shell starts");
    let led: Option<u128> = wait_for_the_session_it_leads(shell.id());
    let led_after_ms: u128 = led.unwrap_or_else(|| the_shell_that_never_led(&mut shell));
    own_group(&shell);
    println!("REMOVAL-FORCE arm={THE_SHELLS_POOL} session-led-after-ms={led_after_ms}");
    return shell;
}

/// What:
///  End a shell that never led the session the arm reads,
///  and fail with what was waited for,
///  which is what the kernel says of the process rather than the arm's guess.
/// Why:
///  `own_group` may only be handed a group the child leads,
///  so a shell that never called `setsid` is ended here instead of being handed over,
///  and the run says which program the arm started and what became of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theShellThatNeverLedItsSession(shell: Child): never { const word = whatBecameOf(shell).word; throw new Error(`… within ${deadline} s: the kernel answered ${word}`); }
/// ```
fn the_shell_that_never_led(shell: &mut Child) -> ! {
    let (word, _gone): (String, bool) = what_became_of(shell);
    panic!(
        "the shell the arm started leads a session of its own within {} s, which is the session this arm reads and the process group it hands to `own_group`, so that group dies with the test: the kernel answered {word}",
        THE_SESSIONS_OWN_DEADLINE.as_secs_f64()
    );
}

/// What:
///  Whether a shell an arm started finished the command within the arm's own deadline.
/// Why:
///  The shell writes the status file once the command ends and then holds the clone,
///  so the file's arrival is the only news that the command finished,
///  and a removal that never finished would otherwise hold the arm for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (Date.now() < deadline) { if (existsSync(status)) return true; await sleep(50); }
/// return false;
/// ```
fn wait_for_the_status(status: &Path) -> bool {
    let deadline: Instant = Instant::now() + THE_COMMANDS_OWN_DEADLINE;
    while Instant::now() < deadline {
        if status.exists() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    return false;
}

/// What:
///  Type the person's words in a shell whose working directory is the clone,
///  and read what the command answered.
/// Why:
///  The command must be started by the shell and not by the test process,
///  so the handler's sweep runs beside the shell,
///  and the shell's own files carry the words and the status back.
///  The shell is left alive and holding,
///  because the arm reads the holder's state after the command and ends it itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sweeper = arm.startTheSweeper();
/// const shell = aShellWhoseWorkingDirectoryIs({ arm, words, status });
/// waitForTheStatus(status);
/// arm.stopTheSweeper(sweeper);
/// return { shell, exit: Number(readFileSync(status)), said: readFileSync(words) };
/// ```
fn the_command_from_a_shell_standing_in_the_clone(arm: &Arm) -> TheCommandsAnswer {
    let words: PathBuf = arm.root.join(THE_COMMANDS_WORDS_FILE);
    let status: PathBuf = arm.root.join(THE_COMMANDS_STATUS_FILE);
    let _stale_words: std::io::Result<()> = std::fs::remove_file(words.as_path());
    let _stale_status: std::io::Result<()> = std::fs::remove_file(status.as_path());
    let sweeper: Child = arm.start_the_sweeper();
    // What: the shell itself, whose pause reads a pipe this arm holds, so the shell outlives the call and holds the
    //       clone until the arm ends it.
    // Why:  the holder has to be alive when the arm reads what the command did, and a shell that ended with the command
    //  would leave the arm no holder to read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shell = aShellWhoseWorkingDirectoryIs({ arm, words, status });
    // ```
    let mut shell: Child = a_shell_whose_working_directory_is(&TheSceneOfAShell {
        arm,
        words: words.as_path(),
        status: status.as_path(),
    });
    let _kept_stdin: Option<std::process::ChildStdin> = shell.stdin.take();
    let answered: bool = wait_for_the_status(status.as_path());
    arm.stop_the_sweeper(sweeper);
    let exit: Option<i32> = std::fs::read_to_string(status.as_path())
        .ok()
        .and_then(|text| return text.trim().parse::<i32>().ok());
    let said: String = std::fs::read_to_string(words.as_path()).unwrap_or_else(|error| {
        panic!(
            "the command's own words are kept at {}: {error}",
            words.display()
        )
    });
    assert!(
        answered,
        "the shell finished the command within {} s: {said}",
        THE_COMMANDS_OWN_DEADLINE.as_secs_f64()
    );
    return TheCommandsAnswer {
        shell,
        exit,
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
///  The scan names that namespace,
///  and the pool answers `busy` until its copy is freed,
///  but the child holds the clone through no path of its own:
///  its working directory is outside the clone,
///  and it has no file of it open.
///  The weighing ends a task only where a read shows it holds the clone,
///  so it marks this one `DoesNotHold`,
///  and refuses the whole act for that namespace
///  (`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_tasks_the_act_weighs.rs`),
///  after this removal unmounted the clone at the slot and wrote its plan.
///  So the arm asserts what the weighing does and the state it leaves:
///  the command refused,
///  the refusal names the holder's own namespace and its reason,
///  no process was ended,
///  the clone's dataset stands,
///  nothing is mounted at the slot,
///  and the plan stands.
///  What it asserted before was the opposite of that in every fact,
///  which was true of the wrapper of `012c437ae4`,
///  and false since the weighing `420f1a8050` replaced it
///  (the release read's M6).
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
///  Arm 16:
///  a shell whose own working directory is the clone,
///  which types the person's two-force words from inside itself,
///  and then the same words from outside it once that shell ended.
/// Why:
///  This is the holder the owner's answer of 2026-12-02 is about:
///  the shell the command was started from (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///  "A two-force removal stops and names its own shell").
///  The command may not end it,
///  so the removal stops before it touches the clone,
///  names the holder and the line to run again,
///  and exits 1,
///  and the person who closes that shell and runs the same line finishes it.
///  No arm of this driver typed that scene before:
///  the three above start a child of the test process,
///  which is neither the command's session leader,
///  nor a task of the unit that asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shell = aShellWhoseWorkingDirectoryIs({ arm, words, status });   // setsid, cwd = slot
/// expect(exit).toBe(1); expect(said).toContain('the shell this command was started from');
/// const again = arm.wrapperGit(['worktree', 'remove', '--force', '--force', shown(slot)]);
/// expect(again.status).toBe(0); expect(arm.exists(arm.clone)).toBe(false);
/// ```
#[test]
fn zfs_removal_force_guest_a_shell_standing_in_the_clones_arm() {
    if !in_the_guest() {
        return;
    }
    let arm: Arm = Arm::make(THE_SHELLS_POOL);
    arm.attach_at_the_slot();
    let mut bystander: Child = a_bystander_of_the_run();
    let answered: TheCommandsAnswer = the_command_from_a_shell_standing_in_the_clone(&arm);
    let TheCommandsAnswer {
        mut shell,
        exit,
        said,
    } = answered;
    // What: the session the shell leads, read from the kernel before the arm ends it, and the shell's own number.
    // Why:  the refusal's whole claim is that this holder is the shell the command was started from, which the kernel
    //  names by its session leader, and an arm whose shell led no session would be measuring another kind of holder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shellPid = shell.pid; const session = theSessionOf(shellPid);
    // ```
    let shell_pid: u32 = shell.id();
    let session: Option<u32> = the_session_of(shell_pid);
    let (holder_word, holder_ended): (String, bool) = what_became_of(&mut shell);
    let (bystander_word, bystander_ended): (String, bool) = what_became_of(&mut bystander);
    let clone_stands: bool = arm.exists(arm.clone.as_str());
    let mounted_at_the_slot: bool = mount_row(arm.place.slot.as_path()).is_some();
    let plans: usize = arm.plan_entries();
    let act_line: String = the_acts_own_line(said.as_str());
    let presence: &str = if clone_stands { "stands" } else { "gone" };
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
    let line: String = the_line_of_one_reading(&TheReadFacts {
        number: THE_SHELLS_POOL,
        shape: "shell-in-the-clone",
        holder_word: holder_word.as_str(),
        holder_state,
        bystander_word: bystander_word.as_str(),
        bystander_state,
        exit_word: exit_word.as_str(),
        presence,
        mount_state,
        plans,
        act_line: act_line.as_str(),
    });
    let reading: TheReading = TheReading {
        line,
        exit,
        holder_ended,
        clone_stands,
        mounted_at_the_slot,
        plans,
        said,
    };
    println!("{}", reading.line);
    println!("REMOVAL-FORCE arm={THE_SHELLS_POOL} said-begin");
    println!("{}", reading.said);
    println!("REMOVAL-FORCE arm={THE_SHELLS_POOL} said-end");
    assert_eq!(
        session,
        Some(shell_pid),
        "the shell this arm started leads the session the command was started in: {}",
        reading.line
    );
    assert_eq!(
        reading.exit,
        Some(REFUSED_EXIT_CODE),
        "the command stopped with the status of an unfinished removal rather than ending the shell: {}",
        reading.line
    );
    assert!(
        reading.said.contains(THE_SHELLS_KIND),
        "the refusal names the holder as the shell this command was started from: {}",
        reading.line
    );
    assert!(
        reading.said.contains(THE_SHELLS_WAY_OUT),
        "the refusal names the act that frees that shell: {}",
        reading.line
    );
    assert!(
        reading.said.contains(THE_WAYS_FORWARD)
            && reading.said.contains(THE_COMMANDS_LINE)
            && reading.said.contains(shown(arm.place.slot.as_path())),
        "the refusal names the same words to run again from a shell outside the worktree: {}",
        reading.line
    );
    assert!(
        reading.said.contains(THE_NOTHING_WAS_CHANGED),
        "the refusal says the clone, its snapshots and the registration are as they were: {}",
        reading.line
    );
    assert!(
        !reading.holder_ended,
        "the command does not end the shell it was started from, so the shell is alive when the arm reads it: {}",
        reading.line
    );
    assert!(
        !bystander_ended,
        "no bystander of the run is ended: {}",
        reading.line
    );
    assert!(
        reading.clone_stands && reading.mounted_at_the_slot,
        "a refusal made before the plan leaves the clone mounted at its slot: {}",
        reading.line
    );
    assert_eq!(
        reading.plans, 0,
        "no destruction plan was written before the refusal: {}",
        reading.line
    );
    assert_eq!(
        act_line, "none",
        "the refusal is no ending, so the command names none: {}",
        reading.line
    );
    // What: the second run the refusal named, typed from a shell whose working directory is outside the worktree now
    //       that the shell that held it ended.
    // Why:  the owner's answer says a person who closes that shell or leaves the folder and runs the same line finishes
    //  the removal, and only a run says whether the sentence's promise holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sweeper = arm.startTheSweeper(); const again = arm.wrapperGit(words); arm.stopTheSweeper(sweeper);
    // ```
    let sweeper: Child = arm.start_the_sweeper();
    let again: std::process::Output = arm.wrapper_git(&[
        "worktree",
        "remove",
        "--force",
        "--force",
        shown(arm.place.slot.as_path()),
    ]);
    arm.stop_the_sweeper(sweeper);
    let words: String = Arm::said(&again);
    let clone_after: bool = arm.exists(arm.clone.as_str());
    let slot_after: bool = arm.place.slot.exists();
    let mounted_after: bool = mount_row(arm.place.slot.as_path()).is_some();
    let clone_word: &str = if clone_after { "stands" } else { "gone" };
    let slot_word: &str = if slot_after { "stands" } else { "gone" };
    let mounted_word: &str = if mounted_after { "yes" } else { "no" };
    println!(
        "REMOVAL-FORCE arm={THE_SHELLS_POOL} after-the-shell-ended exit={:?} clone-after={clone_word} slot-after={slot_word} mounted-after={mounted_word} said={words}",
        again.status.code()
    );
    assert_eq!(
        again.status.code(),
        Some(0),
        "the same line from a shell outside the worktree finishes the removal: {words}"
    );
    assert!(
        !clone_after,
        "the clone's dataset is gone by the pool's own list: {words}"
    );
    assert!(
        !slot_after,
        "the slot folder went with the removal: {words}"
    );
    if mount_row(arm.place.slot.as_path()).is_some() {
        unmount_at(arm.place.slot.as_path());
    }
    arm.tear_down();
}

/// What:
///  The positive control:
///  the same words at a slot nothing holds,
///  which pays the read and finishes in the command,
///  with the bystander spared.
/// Why:
///  The refusal's arm and this one differ in one fact,
///  the holder,
///  so a read that refused every removal would fail here rather than pass there,
///  and a probe that could not show the difference would prove nothing
///  (`AGENTS.md` rule `QPC`).
///  The report's own clause for the dataset it destroyed says the read was paid,
///  and that the destroy ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nothing = arm.wrapperGit(words);
/// expect(nothing.status).toBe(0); expect(arm.exists(arm.clone)).toBe(false);
/// ```
#[test]
fn zfs_removal_force_guest_a_slot_nothing_holds_arm() {
    if !in_the_guest() {
        return;
    }
    let arm: Arm = Arm::make(THE_NOTHING_HOLDS_POOL);
    arm.attach_at_the_slot();
    let mut bystander: Child = a_bystander_of_the_run();
    let sweeper: Child = arm.start_the_sweeper();
    let removed: std::process::Output = arm.wrapper_git(&[
        "worktree",
        "remove",
        "--force",
        "--force",
        shown(arm.place.slot.as_path()),
    ]);
    arm.stop_the_sweeper(sweeper);
    let said: String = Arm::said(&removed);
    let (bystander_word, bystander_ended): (String, bool) = what_became_of(&mut bystander);
    let clone_stands: bool = arm.exists(arm.clone.as_str());
    let mounted_at_the_slot: bool = mount_row(arm.place.slot.as_path()).is_some();
    let plans: usize = arm.plan_entries();
    let exit: Option<i32> = removed.status.code();
    let act_line: String = the_acts_own_line(said.as_str());
    // What: whether the slot folder still stands, read before the arm takes its own fixture away.
    // Why:  the fixture's own removal deletes the folder it made, so a reading taken after it would answer `gone` for
    //  every removal and prove nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const slotStands = existsSync(slot);
    // ```
    let slot_stands: bool = arm.place.slot.exists();
    let presence: &str = if clone_stands { "stands" } else { "gone" };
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
    let line: String = the_line_of_one_reading(&TheReadFacts {
        number: THE_NOTHING_HOLDS_POOL,
        shape: "nothing-holds-it",
        holder_word: "none",
        holder_state: "no-holder",
        bystander_word: bystander_word.as_str(),
        bystander_state,
        exit_word: exit_word.as_str(),
        presence,
        mount_state,
        plans,
        act_line: act_line.as_str(),
    });
    let reading: TheReading = TheReading {
        line,
        exit,
        holder_ended: false,
        clone_stands,
        mounted_at_the_slot,
        plans,
        said,
    };
    print_the_reading_and_take_the_fixture_away(&arm, THE_NOTHING_HOLDS_POOL, &reading);
    assert_eq!(
        reading.exit,
        Some(0),
        "a slot nothing holds pays the read and finishes in the command: {}",
        reading.line
    );
    assert!(
        reading.said.contains(THE_DESTROYED_CLAUSE) && reading.said.contains(arm.clone.as_str()),
        "the report names the dataset two forces destroyed ({}): {}",
        arm.clone,
        reading.line
    );
    assert!(
        !reading.clone_stands,
        "the clone's dataset is gone by the pool's own list: {}",
        reading.line
    );
    assert!(
        !bystander_ended,
        "the read ends no bystander of the run: {}",
        reading.line
    );
    assert_eq!(
        act_line, "none",
        "nothing was held, so no ending is named: {}",
        reading.line
    );
    assert!(
        !reading.mounted_at_the_slot,
        "nothing is mounted at the slot once the removal finished: {}",
        reading.line
    );
    assert!(!slot_stands, "the slot folder went with the removal");
}

/// What:
///  The unit the arm about a holder the command may end starts,
///  named for the arm's own pool,
///  so a leftover of one arm is no other arm's holder.
/// Why:
///  The state this arm needs is a task of this account in its own control group,
///  outside the command's unit and outside its control group,
///  which is the half of the never-end set a removal may end,
///  and the guest's manager is what gives a task a unit of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_ENDABLE_HOLDERS_UNIT = 'dm-removal-force-holder-17';
/// ```
const THE_ENDABLE_HOLDERS_UNIT: &str = "dm-removal-force-holder-17";

/// What:
///  The program the guest's manager starts a task in a unit of its own with.
/// Why:
///  A unit is the manager's own record,
///  and no file a test writes makes one:
///  the guest runs a manager of its own,
///  which is the machine the rules allow a control to ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_UNIT_MAKER = '/usr/bin/systemd-run';
/// ```
const THE_UNIT_MAKER: &str = "/usr/bin/systemd-run";

/// What:
///  The program that ends every task of one unit of the guest's manager.
/// Why:
///  An arm owns the holder it asked the manager for,
///  so the arm ends it on every path it takes,
///  and the unit's own name is the one the arm made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_UNIT_ENDER = '/usr/bin/systemctl';
/// ```
const THE_UNIT_ENDER: &str = "/usr/bin/systemctl";

/// What:
///  How long an arm waits for the guest's manager to start the unit it asked for.
/// Why:
///  The manager answers in milliseconds on an idle guest,
///  and the wait is a stop for a manager that never started the unit rather than
///  a deadline the guest is expected to meet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_UNITS_OWN_DEADLINE: Duration = Duration::from_secs(60);
/// ```
const THE_UNITS_OWN_DEADLINE: Duration = Duration::from_secs(60);

/// What:
///  The folder the guest's own manager files one service unit's control group in.
/// Why:
///  The manager's own file is how an arm names the process it asked for,
///  without starting a second program to ask,
///  and the file's rows are the unit's tasks rather than a number a report guessed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const group = theUnitsControlGroup('dm-removal-force-holder-17');   // /sys/fs/cgroup/system.slice/….service/cgroup.procs
/// ```
fn the_units_control_group(unit: &str) -> PathBuf {
    return PathBuf::from(format!(
        "/sys/fs/cgroup/system.slice/{unit}.service/cgroup.procs"
    ));
}

/// What:
///  Every process number the guest's manager lists in one unit,
///  in the order its own file gives them,
///  and nothing when the unit is gone.
/// Why:
///  An arm that read its holder's ending from this file reads the manager's own answer,
///  so a unit that ended and a process the removal ended are told apart,
///  from a read the arm did not make itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tasks = readFileSync(group, 'utf8').split('\n').filter(Boolean).map(Number);
/// ```
fn the_units_processes(unit: &str) -> Vec<u32> {
    let Ok(text) = std::fs::read_to_string(the_units_control_group(unit)) else {
        return Vec::new();
    };
    let mut tasks: Vec<u32> = Vec::new();
    for line in text.lines() {
        let trimmed: &str = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Ok(pid) = trimmed.parse::<u32>() {
            tasks.push(pid);
        }
    }
    return tasks;
}

/// What:
///  Start one task of this account in a unit of its own,
///  holding the clone through its working directory,
///  and answer the process number the guest's manager gave it.
/// Why:
///  The holder has to stand outside the command's unit,
///  and outside its control group,
///  which is what makes it a holder the removal may end,
///  and it has to hold the clone through a path so the removal's read finds it.
///  The manager's command ends by itself once the unit runs,
///  so the arm owns it and reaps it here rather than in a second program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const started = spawn('/usr/bin/systemd-run', ['--unit', unit, '--collect', '--working-directory', slot, 'sleep', '600']);
/// const pid = waitForTheUnit(unit);
/// ```
fn a_holder_in_a_unit_of_its_own(slot: &Path) -> u32 {
    let mut command: Command = Command::new(THE_UNIT_MAKER);
    command.args([
        "--unit",
        THE_ENDABLE_HOLDERS_UNIT,
        "--collect",
        "--quiet",
        "--working-directory",
        shown(slot),
        "sleep",
        A_HOLDERS_OWN_END,
    ]);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut started: Child = spawn_owned(&mut command).unwrap_or_else(|error| {
        panic!("the guest's own manager is asked for a unit of its own: {error}")
    });
    let deadline: Instant = Instant::now() + THE_UNITS_OWN_DEADLINE;
    let mut held: Option<u32> = None;
    while Instant::now() < deadline {
        held = the_units_processes(THE_ENDABLE_HOLDERS_UNIT)
            .first()
            .copied();
        if held.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    if !wait_for_the_manager_client(&mut started) {
        let (word, _gone): (String, bool) = what_became_of(&mut started);
        panic!(
            "the guest's own manager answers `{THE_UNIT_MAKER} --unit {THE_ENDABLE_HOLDERS_UNIT}` within {} s: the kernel answered {word}",
            THE_UNITS_OWN_DEADLINE.as_secs_f64()
        );
    }
    let Some(pid) = held else {
        panic!(
            "the guest's own manager gave a task of this account a unit of its own within {} s: {THE_UNIT_MAKER} finished and {THE_ENDABLE_HOLDERS_UNIT}.service lists no task",
            THE_UNITS_OWN_DEADLINE.as_secs_f64()
        );
    };
    return pid;
}

/// What:
///  Wait,
///  bounded,
///  until one program the arm started has finished by itself,
///  and answer whether it did.
/// Why:
///  `what_became_of` ends the child at once when it is still running,
///  and a manager's client ended mid-call never sends the signal it was started for,
///  which left the arm's cleanup waiting a minute for a unit no one asked to end.
///  So a call whose whole work is the manager's is given time to finish,
///  and `what_became_of` ends it only after that bound passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (Date.now() < deadline) { if (child.exitCode !== null) return true; await sleep(20); } return false;
/// ```
fn wait_for_the_manager_client(child: &mut Child) -> bool {
    let deadline: Instant = Instant::now() + THE_UNITS_OWN_DEADLINE;
    while Instant::now() < deadline {
        if let Ok(Some(_status)) = child.try_wait() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    return false;
}

/// What:
///  End every task of the unit this arm started and wait until the manager lists none.
/// Why:
///  The arm owns the holder it asked the guest's manager for,
///  and a holder that outlived its arm would hold a clone in its own folder,
///  which the arm's cleanup could not remove,
///  so it ends on every path,
///  whether the removal ended it first or not.
///  The unit's own name is the one the arm made,
///  so no other round's or arm's job is touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawnSync('/usr/bin/systemctl', ['--no-ask-password', 'kill', '--signal=SIGKILL', unit]);
/// while (theUnitsProcesses(unit).length > 0 && Date.now() < deadline) await sleep(50);
/// ```
fn end_the_unit_the_arm_started() {
    if the_units_processes(THE_ENDABLE_HOLDERS_UNIT).is_empty() {
        return;
    }
    let mut kill: Command = Command::new(THE_UNIT_ENDER);
    kill.args([
        "--no-ask-password",
        "kill",
        "--signal=SIGKILL",
        format!("{THE_ENDABLE_HOLDERS_UNIT}.service").as_str(),
    ]);
    kill.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut ended: Child = spawn_owned(&mut kill).unwrap_or_else(|error| {
        panic!("the guest's manager is asked to end the arm's own unit: {error}")
    });
    if !wait_for_the_manager_client(&mut ended) {
        let (word, _gone): (String, bool) = what_became_of(&mut ended);
        panic!(
            "the guest's manager answers `{THE_UNIT_ENDER} kill --signal=SIGKILL {THE_ENDABLE_HOLDERS_UNIT}.service` within {} s, so the signal is not sent: the kernel answered {word}",
            THE_UNITS_OWN_DEADLINE.as_secs_f64()
        );
    }
    let deadline: Instant = Instant::now() + THE_UNITS_OWN_DEADLINE;
    while Instant::now() < deadline {
        if the_units_processes(THE_ENDABLE_HOLDERS_UNIT).is_empty() {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!(
        "the arm ended its own unit within {} s: {THE_ENDABLE_HOLDERS_UNIT} still lists the tasks {tasks:?}",
        THE_UNITS_OWN_DEADLINE.as_secs_f64(),
        tasks = the_units_processes(THE_ENDABLE_HOLDERS_UNIT)
    );
}

/// What:
///  Arm 17:
///  a task of this account in a unit of its own,
///  holding the clone through its working directory,
///  and the typed command at that clone with two forces.
/// Why:
///  The order's other state is a holder the command may end:
///  the owner's answer of 2026-11-30 puts the endings in place before the plan,
///  for every holder the removal may end (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///  "The order of a two-force removal (issue 6793)").
///  A task in a unit of its own is no task of the unit that asked,
///  and no ancestor of the command,
///  so it is the half the removal ends rather than refuses,
///  and only a run says whether the unmount it frees then lets the removal finish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = aHolderInAUnitOfItsOwn(slot);
/// const said = arm.wrapperGit(words);
/// expect(said.status).toBe(0); expect(isRunning(held)).toBe(false);
/// ```
#[test]
fn zfs_removal_force_guest_a_holder_the_command_may_end_arm() {
    if !in_the_guest() {
        return;
    }
    let arm: Arm = Arm::make(THE_ENDABLE_HOLDERS_POOL);
    arm.attach_at_the_slot();
    let mut bystander: Child = a_bystander_of_the_run();
    let held: u32 = a_holder_in_a_unit_of_its_own(arm.place.slot.as_path());
    // What: the word the kernel has for the holder and the folder it holds, read before the command runs.
    // Why:  the arm's claim is that this holder holds the clone through a path, and a holder that ended or that stood
    //  elsewhere would make the reading mean something else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const word = theWordOf(held); const at = readlinkSync(`/proc/${held}/cwd`);
    // ```
    let holder_word: String = the_word_of(held);
    let holder_at: Option<PathBuf> = std::fs::read_link(format!("/proc/{held}/cwd")).ok();
    let sweeper: Child = arm.start_the_sweeper();
    let removed: std::process::Output = arm.wrapper_git(&[
        "worktree",
        "remove",
        "--force",
        "--force",
        shown(arm.place.slot.as_path()),
    ]);
    arm.stop_the_sweeper(sweeper);
    let said: String = Arm::said(&removed);
    let (bystander_word, bystander_ended): (String, bool) = what_became_of(&mut bystander);
    let holder_stands: bool = the_units_processes(THE_ENDABLE_HOLDERS_UNIT).contains(&held);
    let clone_stands: bool = arm.exists(arm.clone.as_str());
    let mounted_at_the_slot: bool = mount_row(arm.place.slot.as_path()).is_some();
    let plans: usize = arm.plan_entries();
    let slot_stands: bool = arm.place.slot.exists();
    let exit: Option<i32> = removed.status.code();
    let act_line: String = the_acts_own_line(said.as_str());
    let presence: &str = if clone_stands { "stands" } else { "gone" };
    let holder_state: &str = if holder_stands {
        "alive-when-read"
    } else {
        "ended-before-the-read"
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
    let line: String = the_line_of_one_reading(&TheReadFacts {
        number: THE_ENDABLE_HOLDERS_POOL,
        shape: "unit-of-its-own",
        holder_word: holder_word.as_str(),
        holder_state,
        bystander_word: bystander_word.as_str(),
        bystander_state,
        exit_word: exit_word.as_str(),
        presence,
        mount_state,
        plans,
        act_line: act_line.as_str(),
    });
    // What: the reading's own facts,
    //       carried before the arm ends its holder and takes its fixture away,
    //       so every assertion below judges what the command did.
    // Why:  the arm's cleanup ends the unit and takes the mount down,
    //       and a reading taken after that would answer `gone` for every holder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reading = { line, exit, holderEnded: !holderStands, cloneStands, mountedAtTheSlot, plans, said };
    // ```
    let reading: TheReading = TheReading {
        line,
        exit,
        holder_ended: !holder_stands,
        clone_stands,
        mounted_at_the_slot,
        plans,
        said,
    };
    println!("{}", reading.line);
    println!("REMOVAL-FORCE arm={THE_ENDABLE_HOLDERS_POOL} said-begin");
    println!("{}", reading.said);
    println!("REMOVAL-FORCE arm={THE_ENDABLE_HOLDERS_POOL} said-end");
    // What: the arm's own holder and the clone's mount, ended and taken down before any assertion runs.
    // Why:  the reading is complete at this point, and a removal that refused the holder leaves the mount a task of the
    //  clone still holds, which the arm's own cleanup could not take down: ending the unit first makes every path
    //  clean, and the assertions then judge the facts this arm already captured.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // endTheUnitTheArmStarted(); if (mountRow(slot)) unmountAt(slot); arm.tearDown();
    // ```
    end_the_unit_the_arm_started();
    if mount_row(arm.place.slot.as_path()).is_some() {
        unmount_at(arm.place.slot.as_path());
    }
    arm.tear_down();
    assert_eq!(
        holder_at.as_deref(),
        Some(arm.place.slot.as_path()),
        "the holder stands in the clone through its own working directory before the removal runs: {}",
        reading.line
    );
    assert_eq!(
        reading.exit,
        Some(0),
        "two forces end the holder in place and the removal finishes: {}",
        reading.line
    );
    assert!(
        reading.holder_ended,
        "the act ends the holder the read passed rather than sparing it: {}",
        reading.line
    );
    assert!(
        act_line.contains(format!("ended process {held}").as_str()),
        "the report names the ending of process {held}: {}",
        reading.line
    );
    assert!(
        act_line.contains(THE_ENDING_CLAUSE),
        "the report's line is the act's own sentence for an ending: {}",
        reading.line
    );
    assert!(
        !reading.clone_stands,
        "the unmount the ending freed let the destroy run, so the clone's dataset is gone: {}",
        reading.line
    );
    assert!(
        !reading.mounted_at_the_slot,
        "nothing is mounted at the slot after the removal: {}",
        reading.line
    );
    assert_eq!(
        reading.plans, 0,
        "the plan the removal wrote was finished and left none standing: {}",
        reading.line
    );
    assert!(
        !bystander_ended,
        "the act ends the holder the read named and no bystander: {}",
        reading.line
    );
    assert!(!slot_stands, "the slot folder went with the removal");
}

/// What:
///  A control that the arm's reading of the act's own line finds an ending:
///  the search must answer that sentence whole,
///  and it must answer `none` for a refusal.
/// Why:
///  That reading is the whole of the `act-line` field a record carries,
///  and it searched for a wording the sentence stopped using,
///  so a record said `none` where the act had ended a holder
///  (the release read's M6).
///  Both samples are built the way their producers build them,
///  and no committed run of these arms has printed an ending since then,
///  so they are written here rather than quoted from a log:
///  the ending from `the_line_of_one_ending`
///  (`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_acts_shapes_and_endings.rs`)
///  and the refusal from the `cannot_end` call in `the_tasks_the_act_weighs`
///  (`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_tasks_the_act_weighs.rs`),
///  each with this control's own numbers and paths filled in.
///  It runs on every machine and needs no guest,
///  because its subject is one string.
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
