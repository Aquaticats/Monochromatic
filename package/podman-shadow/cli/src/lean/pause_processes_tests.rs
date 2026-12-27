//! What:
//! The pass on pause processes,
//! on a stand-in for the process table:
//! files and links laid out as `/proc` lays them out,
//! and a kernel that records its signals instead of sending them.
//! Why:
//! Each condition of "dead" has a test that takes only that condition away from a dead one.
//! The stand-in says nothing about the real kernel;
//! the forms it copies are those of `/proc` (`status`,
//! `stat`,
//! `ns/user`) and of Podman's `catatonit -P` (`pkg/rootless/rootless_linux.c`,
//! `do_pause`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('a dead pause process is ended', ...)
//! ```

/// The pass and the types a stand-in implements.
use super::{
    Held,
    Kernel,
    PauseEnvironment,
    Scope,
    end_dead_pause_processes,
};
/// A folder removed when the test ends.
use crate::lean::test_support::scratch;
/// A deadline far away,
/// and one that has passed.
use monochromatic_old_leftover_removal::deadline::Deadline;
/// What:
///     `Cell` and `RefCell` let a value be changed through a shared borrow;
///     `Rc` is a shared owner.
/// Why:
///     The stand-in kernel records what the pass did to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: any object can be changed.
/// ```
use std::cell::RefCell;
/// The map of namespaces above a process.
use std::collections::HashMap;
/// Files and links.
use std::fs;
/// Makes a symbolic link.
use std::os::unix::fs::symlink;
/// The borrowed and the owned path.
use std::path::{
    Path,
    PathBuf,
};
/// The shared list of signals.
use std::rc::Rc;
/// The flag a test sets to say the time is up.
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// A span of time.
use std::time::Duration;

/// The account of the stand-in.
const ACCOUNT: u32 = 1000;
/// Ticks in a second of the stand-in.
const TICKS: u64 = 100;
/// Seconds since the stand-in computer started.
const UPTIME: u64 = 100_000;
/// An age well over the bound.
const OLD: u64 = 2 * crate::lean::age_bars::PAUSE_PROCESS_MINIMUM_AGE_SECONDS;
/// The pause process the tests judge.
const PAUSE: i32 = 500;

/// A change the stand-in makes when a handle is taken.
type OnHold = Box<dyn Fn()>;

/// The stand-in kernel.
#[derive(Default)]
struct StandInKernel {
    /// The numbers signalled.
    ended: Rc<RefCell<Vec<i32>>>,
    /// The namespaces above each process.
    above: HashMap<i32, Vec<String>>,
    /// What happens between the first look and the second.
    on_hold: Option<OnHold>,
}

/// A stand-in handle.
struct StandInHeld {
    /// The number it names.
    pid: i32,
    /// Where signals are recorded.
    ended: Rc<RefCell<Vec<i32>>>,
}

/// Records instead of signalling.
impl Held for StandInHeld {
    fn end(&self) -> Result<(), String> {
        self.ended.borrow_mut().push(self.pid);
        return Ok(());
    }
}

/// Answers from the stand-in.
impl Kernel for StandInKernel {
    fn hold(
        &self,
        pid: i32,
    ) -> Result<Box<dyn Held>, String> {
        if let Some(change) = &self.on_hold {
            change();
        }
        return Ok(Box::new(StandInHeld {
            pid,
            ended: Rc::clone(&self.ended),
        }));
    }

    fn user_namespaces_above(
        &self,
        _proc_root: &Path,
        pid: i32,
    ) -> std::io::Result<Vec<String>> {
        return Ok(self.above.get(&pid).cloned().unwrap_or_default());
    }
}

/// One process of the stand-in table.
struct Entry {
    pid: i32,
    name: &'static str,
    arguments: Vec<String>,
    user: &'static str,
    mount: &'static str,
    uid: u32,
    age: u64,
}

/// A stand-in computer.
struct World {
    folder: tempfile::TempDir,
    kernel: StandInKernel,
}

/// Lays the stand-in out.
impl World {
    /// A table holding only this run.
    fn new() -> World {
        let folder: tempfile::TempDir = scratch();
        let proc_root: PathBuf = folder.path().join("proc");
        fs::create_dir_all(proc_root.join("self/ns")).expect("make the table");
        fs::create_dir_all(proc_root.join("net")).expect("make net");
        symlink("user:[1]", proc_root.join("self/ns/user")).expect("link");
        symlink("mnt:[1]", proc_root.join("self/ns/mnt")).expect("link");
        fs::write(proc_root.join("uptime"), format!("{UPTIME}.42 0.00\n")).expect("write");
        fs::write(folder.path().join("catatonit"), "program").expect("write");
        return World {
            folder,
            kernel: StandInKernel::default(),
        };
    }

    fn proc_root(&self) -> PathBuf {
        return self.folder.path().join("proc");
    }

    /// The account's own runtime folder.
    fn runtime_folder(&self) -> PathBuf {
        return self.folder.path().join("run");
    }

    /// Writes one process.
    fn add(
        &self,
        entry: &Entry,
    ) {
        write_entry(
            &self.proc_root(),
            &self.folder.path().join("catatonit"),
            entry,
        );
    }

    /// Writes a `pause.pid` into a runtime folder.
    fn name(
        &self,
        folder: &Path,
        pid: i32,
    ) {
        fs::create_dir_all(folder.join("libpod/tmp")).expect("make");
        fs::write(folder.join("libpod/tmp/pause.pid"), pid.to_string()).expect("write");
    }

    /// What the pass reads of this stand-in.
    fn environment(&self) -> PauseEnvironment<'_> {
        return PauseEnvironment {
            proc_root: self.proc_root(),
            own_uid: ACCOUNT,
            catatonit_programs: vec![self.folder.path().join("catatonit")],
            podman_programs: Vec::new(),
            runtime_folders: vec![self.runtime_folder()],
            ticks_per_second: TICKS,
            kernel: &self.kernel,
        };
    }

    /// Runs the pass and answers its summary and the numbers signalled.
    fn pass(
        &self,
        scope: &Scope,
        dry_run: bool,
        limit: Duration,
    ) -> (String, Vec<i32>) {
        let environment: PauseEnvironment<'_> = self.environment();
        let lines: Vec<String> =
            end_dead_pause_processes(&environment, scope, dry_run, &Deadline::after(limit));
        let mut ended: Vec<i32> = self.kernel.ended.borrow().clone();
        ended.sort_unstable();
        return (lines.join("\n"), ended);
    }

    /// The pass a run makes.
    fn run(&self) -> (String, Vec<i32>) {
        return self.pass(&Scope::Every, false, Duration::from_secs(600));
    }
}

/// Writes the files of one process.
fn write_entry(
    proc_root: &Path,
    program: &Path,
    entry: &Entry,
) {
    let folder: PathBuf = proc_root.join(entry.pid.to_string());
    fs::create_dir_all(folder.join("ns")).expect("make");
    fs::create_dir_all(folder.join("fd")).expect("make");
    let uid: u32 = entry.uid;
    fs::write(
        folder.join("status"),
        format!(
            "Name:\t{}\nState:\tS (sleeping)\nUid:\t{uid}\t{uid}\t{uid}\t{uid}\nKthread:\t0\n",
            entry.name
        ),
    )
    .expect("write");
    let mut command_line: Vec<u8> = Vec::new();
    for argument in &entry.arguments {
        command_line.extend_from_slice(argument.as_bytes());
        command_line.push(0);
    }
    fs::write(folder.join("cmdline"), command_line).expect("write");
    let start: u64 = (UPTIME - entry.age) * TICKS;
    // The fields between the name and the start time are zeros: the pass reads only the start time.
    fs::write(
        folder.join("stat"),
        format!("{} (a ) name) S{} {start} 0\n", entry.pid, " 0".repeat(18)),
    )
    .expect("write");
    for (link, target) in [
        ("ns/user", PathBuf::from(entry.user)),
        ("ns/mnt", PathBuf::from(entry.mount)),
        ("exe", program.to_path_buf()),
        ("cwd", PathBuf::from("/")),
    ] {
        let at: PathBuf = folder.join(link);
        if at.symlink_metadata().is_err() {
            symlink(target, at).expect("link");
        }
    }
}

/// A dead pause process:
/// old,
/// alone in its namespaces,
/// named by nothing.
fn pause_process(
    pid: i32,
    user: &'static str,
    mount: &'static str,
) -> Entry {
    return Entry {
        pid,
        name: "catatonit",
        arguments: vec![String::from("catatonit"), String::from("-P")],
        user,
        mount,
        uid: ACCOUNT,
        age: OLD,
    };
}

/// Some other program of the account.
fn program(
    pid: i32,
    name: &'static str,
    user: &'static str,
    mount: &'static str,
) -> Entry {
    return Entry {
        pid,
        name,
        arguments: vec![String::from(name)],
        user,
        mount,
        uid: ACCOUNT,
        age: OLD,
    };
}

/// A world with one dead pause process.
fn a_dead_one() -> World {
    let world: World = World::new();
    world.add(&pause_process(PAUSE, "user:[10]", "mnt:[10]"));
    return world;
}

/// Asserts that nothing was signalled and that the summary names the reason.
fn assert_kept(
    world: &World,
    reason: &str,
) {
    let (summary, ended) = world.run();
    assert_eq!(ended, Vec::<i32>::new(), "{summary}");
    assert!(summary.contains(reason), "{reason}: {summary}");
}

#[test]
fn a_dead_pause_process_is_ended() {
    let (summary, ended) = a_dead_one().run();
    assert_eq!(ended, vec![PAUSE], "{summary}");
    assert!(summary.contains("ended 1; kept 0"), "{summary}");
}

#[test]
fn a_dry_run_signals_nothing_and_counts_what_it_would_end() {
    let world: World = a_dead_one();
    let (summary, ended) = world.pass(&Scope::Every, true, Duration::from_secs(600));
    assert_eq!(ended, Vec::<i32>::new(), "{summary}");
    assert!(summary.contains("would end 1; kept 0"), "{summary}");
}

#[test]
fn one_named_by_the_account_runtime_folder_stays() {
    let world: World = a_dead_one();
    world.name(&world.runtime_folder(), PAUSE);
    assert_kept(&world, "1 named by a pause.pid");
}

#[test]
fn one_named_in_a_folder_a_process_works_in_stays() {
    let world: World = a_dead_one();
    let other: PathBuf = world.folder.path().join("elsewhere");
    world.name(&other, PAUSE);
    fs::create_dir_all(other.join("deep/below")).expect("make");
    let shell: Entry = program(600, "fish", "user:[1]", "mnt:[1]");
    world.add(&shell);
    fs::remove_file(world.proc_root().join("600/cwd")).expect("remove");
    symlink(other.join("deep/below"), world.proc_root().join("600/cwd")).expect("link");
    assert_kept(&world, "1 named by a pause.pid");
}

#[test]
fn one_named_in_a_folder_of_a_bound_socket_stays() {
    let world: World = a_dead_one();
    let other: PathBuf = world.folder.path().join("sockets");
    world.name(&other, PAUSE);
    fs::write(
        world.proc_root().join("net/unix"),
        format!(
            "Num RefCount Protocol Flags Type St Inode Path\n0: 2 0 0 1 1 7 {}/bus\n",
            other.display()
        ),
    )
    .expect("write");
    assert_kept(&world, "1 named by a pause.pid");
}

#[test]
fn a_pause_file_that_holds_no_number_ends_nothing() {
    let world: World = a_dead_one();
    world.name(&world.runtime_folder(), PAUSE);
    fs::write(world.runtime_folder().join("libpod/tmp/pause.pid"), "").expect("write");
    assert_kept(&world, "nothing was ended");
}

#[test]
fn another_program_in_its_user_namespace_keeps_it() {
    let world: World = a_dead_one();
    world.add(&program(600, "conmon", "user:[10]", "mnt:[77]"));
    assert_kept(
        &world,
        "1 sharing a namespace with a process that is not a pause process",
    );
}

#[test]
fn another_program_in_its_mount_namespace_keeps_it() {
    let world: World = a_dead_one();
    world.add(&program(600, "fuse-overlayfs", "user:[77]", "mnt:[10]"));
    assert_kept(
        &world,
        "1 sharing a namespace with a process that is not a pause process",
    );
}

/// A container in a user namespace of its own,
/// below the pause process's one.
#[test]
fn a_process_in_a_namespace_below_keeps_it() {
    let mut world: World = a_dead_one();
    world.add(&program(600, "sleep", "user:[20]", "mnt:[20]"));
    world.kernel.above.insert(
        600,
        vec![String::from("user:[10]"), String::from("user:[1]")],
    );
    assert_kept(
        &world,
        "1 sharing a namespace with a process that is not a pause process",
    );
}

/// A process of a sub-user id,
/// as a container's user is,
/// keeps it like any other.
#[test]
fn a_process_of_another_user_id_in_its_namespace_keeps_it() {
    let world: World = a_dead_one();
    let mut inside: Entry = program(600, "nginx", "user:[10]", "mnt:[20]");
    inside.uid = 100_999;
    world.add(&inside);
    assert_kept(
        &world,
        "1 sharing a namespace with a process that is not a pause process",
    );
}

#[test]
fn a_podman_command_that_joined_no_namespace_keeps_all() {
    let world: World = a_dead_one();
    world.add(&program(600, "podman", "user:[1]", "mnt:[1]"));
    assert_kept(
        &world,
        "1 while a podman command has joined no namespace yet",
    );
}

#[test]
fn a_build_that_joined_no_namespace_keeps_all() {
    let world: World = a_dead_one();
    world.add(&program(600, "buildah", "user:[1]", "mnt:[1]"));
    assert_kept(
        &world,
        "1 while a podman command has joined no namespace yet",
    );
}

#[test]
fn one_younger_than_the_bound_stays() {
    let world: World = World::new();
    let mut young: Entry = pause_process(PAUSE, "user:[10]", "mnt:[10]");
    young.age = crate::lean::age_bars::PAUSE_PROCESS_MINIMUM_AGE_SECONDS - 1;
    world.add(&young);
    assert_kept(&world, "1 younger than an hour");
}

/// Without the computer's uptime no age can be computed.
#[test]
fn one_whose_age_was_not_read_stays() {
    let world: World = a_dead_one();
    fs::remove_file(world.proc_root().join("uptime")).expect("remove");
    assert_kept(&world, "1 of an age that was not read");
}

#[test]
fn one_at_the_bound_goes() {
    let world: World = World::new();
    let mut at: Entry = pause_process(PAUSE, "user:[10]", "mnt:[10]");
    at.age = crate::lean::age_bars::PAUSE_PROCESS_MINIMUM_AGE_SECONDS;
    world.add(&at);
    assert_eq!(world.run().1, vec![PAUSE]);
}

#[test]
fn several_in_one_namespace_go_together() {
    let world: World = a_dead_one();
    world.add(&pause_process(501, "user:[10]", "mnt:[10]"));
    let (summary, ended) = world.run();
    assert_eq!(ended, vec![PAUSE, 501], "{summary}");
}

/// The chain:
/// 500 and 501 share a user namespace,
/// 501 and 502 a mount namespace.
#[test]
fn one_young_one_keeps_every_pause_process_it_is_tied_to() {
    let world: World = a_dead_one();
    world.add(&pause_process(501, "user:[10]", "mnt:[11]"));
    let mut young: Entry = pause_process(502, "user:[12]", "mnt:[11]");
    young.age = 1;
    world.add(&young);
    assert_kept(&world, "3 younger than an hour");
}

#[test]
fn one_named_one_keeps_its_whole_group() {
    let world: World = a_dead_one();
    world.add(&pause_process(501, "user:[10]", "mnt:[10]"));
    world.name(&world.runtime_folder(), 501);
    assert_kept(&world, "2 named by a pause.pid");
}

#[test]
fn a_program_with_other_arguments_is_no_pause_process() {
    let world: World = World::new();
    let mut infra: Entry = pause_process(PAUSE, "user:[10]", "mnt:[10]");
    infra.arguments = vec![String::from("/catatonit"), String::from("-P")];
    world.add(&infra);
    assert_kept(&world, "1 not shown to be a pause process");
}

#[test]
fn a_program_of_another_file_is_no_pause_process() {
    let world: World = World::new();
    fs::write(world.folder.path().join("other"), "other program").expect("write");
    let entry: Entry = pause_process(PAUSE, "user:[10]", "mnt:[10]");
    write_entry(
        &world.proc_root(),
        &world.folder.path().join("other"),
        &entry,
    );
    assert_kept(&world, "1 not shown to be a pause process");
}

/// An upgrade removes the file the process runs;
/// its path still says which it was.
#[test]
fn a_program_removed_by_an_upgrade_is_still_one() {
    let world: World = World::new();
    let removed: PathBuf = PathBuf::from(format!(
        "{} (deleted)",
        world.folder.path().join("catatonit").display()
    ));
    let entry: Entry = pause_process(PAUSE, "user:[10]", "mnt:[10]");
    write_entry(&world.proc_root(), &removed, &entry);
    assert_eq!(world.run().1, vec![PAUSE]);
}

#[test]
fn a_process_of_another_account_is_no_pause_process() {
    let world: World = World::new();
    let mut theirs: Entry = pause_process(PAUSE, "user:[10]", "mnt:[10]");
    theirs.uid = ACCOUNT + 1;
    world.add(&theirs);
    assert_kept(&world, "1 not shown to be a pause process");
}

#[test]
fn one_in_this_runs_own_mount_namespace_stays() {
    let world: World = World::new();
    world.add(&pause_process(PAUSE, "user:[10]", "mnt:[1]"));
    assert_kept(&world, "1 in this run's own namespaces");
}

#[test]
fn a_podman_program_whose_namespaces_cannot_be_read_ends_nothing() {
    let world: World = a_dead_one();
    world.add(&program(600, "conmon", "user:[10]", "mnt:[10]"));
    fs::remove_file(world.proc_root().join("600/ns/user")).expect("remove");
    // A folder where the link belongs refuses the read with another error than "gone".
    fs::create_dir(world.proc_root().join("600/ns/user")).expect("make");
    assert_kept(&world, "nothing was ended");
}

#[test]
fn a_process_table_that_cannot_be_listed_ends_nothing() {
    let world: World = a_dead_one();
    fs::remove_file(world.proc_root().join("self/ns/user")).expect("remove");
    assert_kept(&world, "nothing was ended");
}

#[test]
fn what_joins_between_the_look_and_the_signal_keeps_it() {
    let mut world: World = a_dead_one();
    let proc_root: PathBuf = world.proc_root();
    let catatonit: PathBuf = world.folder.path().join("catatonit");
    world.kernel.on_hold = Some(Box::new(move || {
        write_entry(
            &proc_root,
            &catatonit,
            &program(600, "conmon", "user:[10]", "mnt:[10]"),
        );
    }));
    assert_kept(&world, "1 changed between the first look and the signal");
}

/// The number was given to a new pause process between the two looks.
#[test]
fn another_process_under_the_same_number_is_not_signalled() {
    let mut world: World = a_dead_one();
    let proc_root: PathBuf = world.proc_root();
    let catatonit: PathBuf = world.folder.path().join("catatonit");
    world.kernel.on_hold = Some(Box::new(move || {
        let mut newer: Entry = pause_process(PAUSE, "user:[10]", "mnt:[10]");
        newer.age = OLD - 1;
        write_entry(&proc_root, &catatonit, &newer);
    }));
    assert_kept(&world, "1 changed between the first look and the signal");
}

#[test]
fn a_passed_deadline_ends_nothing() {
    let world: World = a_dead_one();
    let (summary, ended) = world.pass(&Scope::Every, false, Duration::ZERO);
    assert_eq!(ended, Vec::<i32>::new(), "{summary}");
    assert!(summary.contains("deadline passed"), "{summary}");
}

/// The deadline passes while the first group is judged again;
/// no handle is taken for the second.
#[test]
fn no_further_group_is_signalled_once_the_deadline_has_passed() {
    static TIME_IS_UP: AtomicBool = AtomicBool::new(false);
    let mut world: World = a_dead_one();
    world.add(&pause_process(501, "user:[11]", "mnt:[11]"));
    world.kernel.on_hold = Some(Box::new(time_is_up));
    fn time_is_up() {
        TIME_IS_UP.store(true, Ordering::SeqCst);
    }
    let environment: PauseEnvironment<'_> = world.environment();
    let lines: Vec<String> = end_dead_pause_processes(
        &environment,
        &Scope::Every,
        false,
        &Deadline::passing_when(&TIME_IS_UP),
    );
    let summary: String = lines.join("\n");
    assert_eq!(*world.kernel.ended.borrow(), Vec::<i32>::new(), "{summary}");
    assert!(
        summary.contains("1 the run's deadline passed before this run came to them"),
        "{summary}"
    );
}

#[test]
fn a_folder_being_deleted_ends_its_own_pause_process_at_any_age() {
    let world: World = World::new();
    let mut young: Entry = pause_process(PAUSE, "user:[10]", "mnt:[10]");
    young.age = 1;
    world.add(&young);
    world.add(&pause_process(501, "user:[11]", "mnt:[11]"));
    let folder: PathBuf = world.folder.path().join("disposable");
    world.name(&folder, PAUSE);
    // A test runner still works inside the folder, so its pause file is found, and still does not count.
    world.add(&program(600, "nextest", "user:[1]", "mnt:[1]"));
    fs::remove_file(world.proc_root().join("600/cwd")).expect("remove");
    symlink(&folder, world.proc_root().join("600/cwd")).expect("link");
    let (summary, ended) = world.pass(
        &Scope::OfARuntimeFolderBeingDeleted(folder),
        false,
        Duration::from_secs(600),
    );
    assert_eq!(ended, vec![PAUSE], "{summary}");
}

#[test]
fn a_folder_being_deleted_keeps_a_pause_process_somebody_uses() {
    let world: World = a_dead_one();
    world.add(&program(600, "conmon", "user:[10]", "mnt:[10]"));
    let folder: PathBuf = world.folder.path().join("disposable");
    world.name(&folder, PAUSE);
    let (summary, ended) = world.pass(
        &Scope::OfARuntimeFolderBeingDeleted(folder),
        false,
        Duration::from_secs(600),
    );
    assert_eq!(ended, Vec::<i32>::new(), "{summary}");
}

#[test]
fn a_folder_being_deleted_does_not_override_another_folders_name() {
    let world: World = a_dead_one();
    world.name(&world.runtime_folder(), PAUSE);
    let folder: PathBuf = world.folder.path().join("disposable");
    world.name(&folder, PAUSE);
    let (summary, ended) = world.pass(
        &Scope::OfARuntimeFolderBeingDeleted(folder),
        false,
        Duration::from_secs(600),
    );
    assert_eq!(ended, Vec::<i32>::new(), "{summary}");
}
