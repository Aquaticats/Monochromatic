//! What:
//!  The controls of the words a path holder of the command's own namespace is
//!  spoken in:
//!  the word and the sentence each read answers,
//!  the bridge to the act's own words,
//!  the mount point one path stands under,
//!  and what the reads of one process say about the clone.
//! Why:
//!  A later round weighs these rows and prints a line for each ending,
//!  so the words are held here against the act's own enum in both directions:
//!  the four reads it has a word for translate,
//!  and the two it has none for say so rather than being mistaken for one of the
//!  four.
//!  Every control that reads a process writes its own fixture tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(AReadThatShowsAPathHolder.OpenFile.word()).toBe('open-file');
//! ```

use super::{
    AReadThatShowsAPathHolder,
    WhatOneTaskShows,
    the_mount_point_above,
    what_one_task_shows,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_reads_of_one_process_of_the_commands_namespace::{
    ASocketTheTableLists,
    THREADS_FOLDER,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::HowItHolds;
use std::path::{
    Path,
    PathBuf,
};

/// The clone's mount point in every control's own fixture.
const THE_CLONES_MOUNT_POINT: &str = "/srv/slot";

/// One folder of a control's own,
/// which the thread's fixtures remove however the control ends.
fn a_fixture(name: &str) -> PathBuf {
    return fixture(name);
}

/// One link at `at` that names `target`,
/// which need not exist:
/// the kernel answers a link by its target's text and never by resolving it.
fn a_link(
    target: &Path,
    at: &Path,
) {
    std::os::unix::fs::symlink(target, at).expect("a link of the control's own");
}

/// What:
///  One process folder a control made,
///  with the thread folder that places it in the command's namespace.
/// Why:
///  The reads are asked of one process and never of this machine's processes,
///  so the folder and its threads and its links are all the control's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const task = aTaskOfTheControl('one-shape', '4242');
/// ```
fn a_task_of_the_control(name: &str) -> PathBuf {
    let root: PathBuf = a_fixture(name);
    let task: PathBuf = root.join("4242");
    // What: the folder the kernel keeps the task's threads in, with the one thread every process has.
    // Why:  the read of a thread's own working directory lists this folder, and a task without it would
    //       be a blind spot instead of the process this control is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(`${task}/task/4242`, { recursive: true });
    // ```
    std::fs::create_dir_all(task.join(THREADS_FOLDER).join("4242").as_path())
        .expect("the task's own thread folder");
    std::fs::create_dir_all(task.join("fd").as_path()).expect("the task's descriptors");
    // What: the two links every live process has, which name folders outside the clone.
    // Why:  a shape's control has to leave the other reads answering "not under the clone",
    //       or the first read would answer and the shape being tested would never be reached.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // symlink('/', `${task}/cwd`); symlink('/', `${task}/root`);
    // ```
    a_link(Path::new("/"), task.join("cwd").as_path());
    a_link(Path::new("/"), task.join("root").as_path());
    a_link(Path::new("/usr/bin/sleep"), task.join("exe").as_path());
    std::fs::write(
        task.join("maps").as_path(),
        "00400000-00401000 r-xp 00000000 00:20 1234 /usr/bin/sleep\n",
    )
    .expect("the task's mappings");
    return task;
}

/// The clone's mount points in every control,
/// as this command's namespace spells them.
fn the_clones_mount_points() -> Vec<PathBuf> {
    return vec![PathBuf::from(THE_CLONES_MOUNT_POINT)];
}

/// What:
///  Each of the design's seven reads answers its own word and its own sentence.
/// Why:
///  A report names a read by one word and a sentence a person reads by other words,
///  and a later round searches the journal for these words,
///  so both spellings are held here against the list the design gives.
#[test]
fn each_read_answers_its_word_and_its_words() {
    let held: Vec<(&str, &str)> = vec![
        (
            AReadThatShowsAPathHolder::WorkingDirectory.word(),
            AReadThatShowsAPathHolder::WorkingDirectory.said(),
        ),
        (
            AReadThatShowsAPathHolder::Root.word(),
            AReadThatShowsAPathHolder::Root.said(),
        ),
        (
            AReadThatShowsAPathHolder::OpenFile.word(),
            AReadThatShowsAPathHolder::OpenFile.said(),
        ),
        (
            AReadThatShowsAPathHolder::RunningProgram.word(),
            AReadThatShowsAPathHolder::RunningProgram.said(),
        ),
        (
            AReadThatShowsAPathHolder::Mapping.word(),
            AReadThatShowsAPathHolder::Mapping.said(),
        ),
        (
            AReadThatShowsAPathHolder::Socket.word(),
            AReadThatShowsAPathHolder::Socket.said(),
        ),
    ];
    assert_eq!(
        held,
        vec![
            ("working-directory", "its working directory"),
            ("root", "its root"),
            ("open-file", "an open file"),
            ("running-program", "the program it runs"),
            ("mapping", "a mapping"),
            ("socket", "a bound socket"),
        ],
        "every read of the design's list has one word and one sentence"
    );
}

/// What:
///  The four reads the act's own enum has a word for are spelled here as that
///  enum spells them,
///  in both the word a report names and the words a sentence says.
/// Why:
///  A later round weighs these rows beside the rows the act's own read answers,
///  and two spellings of one holding would be two vocabulary entries a person
///  searches for separately.
///  The act's enum has no word for the program a process runs and none for a
///  bound socket,
///  which is why this enum is the one that carries all seven.
#[test]
fn the_four_reads_the_act_spells_are_spelled_the_same_here() {
    let pairs: [(&'static str, &'static str); 4] = [
        (
            AReadThatShowsAPathHolder::WorkingDirectory.word(),
            HowItHolds::WorkingDirectory.word(),
        ),
        (
            AReadThatShowsAPathHolder::Root.word(),
            HowItHolds::Root.word(),
        ),
        (
            AReadThatShowsAPathHolder::OpenFile.word(),
            HowItHolds::OpenFile.word(),
        ),
        (
            AReadThatShowsAPathHolder::Mapping.word(),
            HowItHolds::Mapping.word(),
        ),
    ];
    for (ours, the_acts) in pairs {
        assert_eq!(ours, the_acts, "one word for one holding");
    }
    let sentences: [(&'static str, &'static str); 4] = [
        (
            AReadThatShowsAPathHolder::WorkingDirectory.said(),
            HowItHolds::WorkingDirectory.said(),
        ),
        (
            AReadThatShowsAPathHolder::Root.said(),
            HowItHolds::Root.said(),
        ),
        (
            AReadThatShowsAPathHolder::OpenFile.said(),
            HowItHolds::OpenFile.said(),
        ),
        (
            AReadThatShowsAPathHolder::Mapping.said(),
            HowItHolds::Mapping.said(),
        ),
    ];
    for (ours, the_acts) in sentences {
        assert_eq!(ours, the_acts, "one sentence for one holding");
    }
}

/// What:
///  A path under the clone answers the mount point it stands under,
///  and a path whose name merely begins with it answers none.
/// Why:
///  A row names where the holder keeps the clone,
///  and `/srv/slot-two` is a folder of somebody else's beside it.
#[test]
fn a_path_under_the_clone_answers_its_mount_point_and_a_look_alike_answers_none() {
    let points: Vec<PathBuf> = the_clones_mount_points();
    assert_eq!(
        the_mount_point_above(Path::new("/srv/slot/sub/file"), points.as_slice()),
        Some(PathBuf::from(THE_CLONES_MOUNT_POINT))
    );
    assert_eq!(
        the_mount_point_above(Path::new(THE_CLONES_MOUNT_POINT), points.as_slice()),
        Some(PathBuf::from(THE_CLONES_MOUNT_POINT)),
        "a mount point holds itself"
    );
    assert_eq!(
        the_mount_point_above(Path::new("/srv/slot-two/file"), points.as_slice()),
        None,
        "a name that begins with the same letters is not inside it"
    );
}

/// What:
///  A task whose working directory is under the clone holds it,
///  and the row names the mount point and the read.
/// Why:
///  This is the holder the removal's sentence names as the commonest,
///  and the row is what a later round weighs.
#[test]
fn a_working_directory_under_the_clone_holds_it() {
    let task: PathBuf = a_task_of_the_control("shows-a-working-directory");
    std::fs::remove_file(task.join("cwd").as_path()).expect("the control's own link goes");
    a_link(Path::new("/srv/slot/sub"), task.join("cwd").as_path());
    assert_eq!(
        what_one_task_shows(task.as_path(), the_clones_mount_points().as_slice(), &[]),
        WhatOneTaskShows::Holds {
            how: AReadThatShowsAPathHolder::WorkingDirectory,
            mount_point: PathBuf::from(THE_CLONES_MOUNT_POINT),
        }
    );
}

/// What:
///  A task whose root is under the clone holds it.
/// Why:
///  A process chrooted into the clone keeps it held,
///  and no other read of it names the clone.
#[test]
fn a_root_under_the_clone_holds_it() {
    let task: PathBuf = a_task_of_the_control("shows-a-root");
    std::fs::remove_file(task.join("root").as_path()).expect("the control's own link goes");
    a_link(Path::new("/srv/slot"), task.join("root").as_path());
    assert_eq!(
        what_one_task_shows(task.as_path(), the_clones_mount_points().as_slice(), &[]),
        WhatOneTaskShows::Holds {
            how: AReadThatShowsAPathHolder::Root,
            mount_point: PathBuf::from(THE_CLONES_MOUNT_POINT),
        }
    );
}

/// What:
///  A task whose program is a file under the clone holds it,
///  though its working directory and root are elsewhere.
/// Why:
///  This is the one read the act's own words have no name for,
///  and a build started from inside the clone and left running is this holder.
#[test]
fn the_program_the_task_runs_under_the_clone_holds_it() {
    let task: PathBuf = a_task_of_the_control("shows-a-program");
    std::fs::remove_file(task.join("exe").as_path()).expect("the control's own link goes");
    a_link(Path::new("/srv/slot/tool"), task.join("exe").as_path());
    assert_eq!(
        what_one_task_shows(task.as_path(), the_clones_mount_points().as_slice(), &[]),
        WhatOneTaskShows::Holds {
            how: AReadThatShowsAPathHolder::RunningProgram,
            mount_point: PathBuf::from(THE_CLONES_MOUNT_POINT),
        }
    );
}

/// What:
///  A task with a descriptor on a file under the clone holds it,
///  and a descriptor on a file outside it does not.
/// Why:
///  An open file is the design's own proof of holding,
///  and a descriptor elsewhere must not make a holder.
#[test]
fn an_open_file_under_the_clone_holds_it() {
    let task: PathBuf = a_task_of_the_control("shows-an-open-file");
    a_link(
        Path::new("/etc/hostname"),
        task.join("fd").join("3").as_path(),
    );
    assert_eq!(
        what_one_task_shows(task.as_path(), the_clones_mount_points().as_slice(), &[]),
        WhatOneTaskShows::HoldsNothing {
            blind: Vec::new(),
        },
        "a descriptor outside the clone holds nothing"
    );
    a_link(
        Path::new("/srv/slot/file"),
        task.join("fd").join("4").as_path(),
    );
    assert_eq!(
        what_one_task_shows(task.as_path(), the_clones_mount_points().as_slice(), &[]),
        WhatOneTaskShows::Holds {
            how: AReadThatShowsAPathHolder::OpenFile,
            mount_point: PathBuf::from(THE_CLONES_MOUNT_POINT),
        }
    );
}

/// What:
///  A task that bound a socket whose address is under the clone holds it,
///  and a task whose socket names an address elsewhere does not.
/// Why:
///  A descriptor of a socket names an inode and no path,
///  so this is the only read that shows a socket holder,
///  and the guest arm of this round measured that such a holder refuses the
///  clone's own unmount.
#[test]
fn a_socket_bound_under_the_clone_holds_it() {
    let task: PathBuf = a_task_of_the_control("shows-a-socket");
    let elsewhere: Vec<ASocketTheTableLists> = vec![ASocketTheTableLists {
        inode: 4029193,
        at: PathBuf::from("/run/somebody.sock"),
    }];
    a_link(
        Path::new("socket:[4029193]"),
        task.join("fd").join("5").as_path(),
    );
    assert_eq!(
        what_one_task_shows(
            task.as_path(),
            the_clones_mount_points().as_slice(),
            elsewhere.as_slice()
        ),
        WhatOneTaskShows::HoldsNothing {
            blind: Vec::new(),
        },
        "a socket bound elsewhere holds nothing"
    );
    let held: Vec<ASocketTheTableLists> = vec![ASocketTheTableLists {
        inode: 4029193,
        at: PathBuf::from("/srv/slot/held.sock"),
    }];
    assert_eq!(
        what_one_task_shows(
            task.as_path(),
            the_clones_mount_points().as_slice(),
            held.as_slice()
        ),
        WhatOneTaskShows::Holds {
            how: AReadThatShowsAPathHolder::Socket,
            mount_point: PathBuf::from(THE_CLONES_MOUNT_POINT),
        }
    );
}

/// What:
///  A task with a mapping from the clone holds it,
///  through the `maps` text or through the folder of links per mapping.
/// Why:
///  A file of the clone mapped into a process holds the clone's data,
///  and the kernel answers both reads,
///  so either one is enough to name the holder.
#[test]
fn a_mapping_from_the_clone_holds_it() {
    let task: PathBuf = a_task_of_the_control("shows-a-mapping");
    std::fs::write(
        task.join("maps").as_path(),
        "7f0000000000-7f0000001000 r--p 00000000 00:20 5678 /srv/slot/a-library.so\n",
    )
    .expect("the control's mappings");
    assert_eq!(
        what_one_task_shows(task.as_path(), the_clones_mount_points().as_slice(), &[]),
        WhatOneTaskShows::Holds {
            how: AReadThatShowsAPathHolder::Mapping,
            mount_point: PathBuf::from(THE_CLONES_MOUNT_POINT),
        }
    );
    std::fs::write(
        task.join("maps").as_path(),
        "00400000-00401000 r-xp 00000000 00:20 1234 /usr/bin/sleep\n",
    )
    .expect("the control's mappings");
    std::fs::create_dir_all(task.join("map_files").as_path()).expect("the control's mapping links");
    a_link(
        Path::new("/srv/slot/a-library.so"),
        task.join("map_files").join("7f00-7f10").as_path(),
    );
    assert_eq!(
        what_one_task_shows(task.as_path(), the_clones_mount_points().as_slice(), &[]),
        WhatOneTaskShows::Holds {
            how: AReadThatShowsAPathHolder::Mapping,
            mount_point: PathBuf::from(THE_CLONES_MOUNT_POINT),
        },
        "a file under the clone the folder of mappings names is a mapping too"
    );
}

/// What:
///  A thread whose own working directory is under the clone holds it for its
///  process,
///  though the process's own working directory is elsewhere.
/// Why:
///  A thread changes its own working directory with `fchdir` without its process's,
///  and this is the one read that names the clone for such a thread.
#[test]
fn a_threads_own_working_directory_under_the_clone_holds_it() {
    let task: PathBuf = a_task_of_the_control("shows-a-thread");
    let thread: PathBuf = task.join(THREADS_FOLDER).join("4243");
    std::fs::create_dir_all(thread.as_path()).expect("another thread's folder");
    a_link(Path::new("/srv/slot/sub"), thread.join("cwd").as_path());
    assert_eq!(
        what_one_task_shows(task.as_path(), the_clones_mount_points().as_slice(), &[]),
        WhatOneTaskShows::Holds {
            how: AReadThatShowsAPathHolder::WorkingDirectory,
            mount_point: PathBuf::from(THE_CLONES_MOUNT_POINT),
        }
    );
}

/// What:
///  A task whose every read names nothing under the clone holds nothing and has no
///  blind spot beside it.
/// Why:
///  A removal leaves such a process alone,
///  and it must not refuse on a process it read whole.
#[test]
fn a_task_whose_reads_name_nothing_under_the_clone_holds_nothing() {
    let task: PathBuf = a_task_of_the_control("shows-nothing");
    assert_eq!(
        what_one_task_shows(task.as_path(), the_clones_mount_points().as_slice(), &[]),
        WhatOneTaskShows::HoldsNothing {
            blind: Vec::new(),
        }
    );
}

/// What:
///  A folder of mappings this account cannot read is a blind spot and not an
///  empty answer.
/// Why:
///  A program that hides its mappings from every reader is one that may hold the
///  clone,
///  and a removal that read that as "nothing here" would end a clone under it.
#[test]
fn a_mapping_folder_that_cannot_be_read_is_a_blind_spot() {
    let task: PathBuf = a_task_of_the_control("shows-a-blind-mapping");
    std::fs::remove_file(task.join("maps").as_path()).expect("the control's own text goes");
    std::fs::create_dir_all(task.join("maps").as_path()).expect("a folder where the text belongs");
    match what_one_task_shows(task.as_path(), the_clones_mount_points().as_slice(), &[]) {
        WhatOneTaskShows::HoldsNothing {
            blind,
        } => assert_eq!(
            blind.len(),
            1,
            "one read was refused, and one sentence names it: {blind:?}"
        ),
        other => panic!("a blind spot, not {other:?}"),
    }
}
