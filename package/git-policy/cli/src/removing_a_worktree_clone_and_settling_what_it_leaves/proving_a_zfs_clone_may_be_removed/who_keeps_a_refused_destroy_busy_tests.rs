//! What:
//!  Controls for the search for who keeps a refused dataset busy,
//!  over a process folder the control writes itself,
//!  and once over this machine's own with a child that stands in the place.
//! Why:
//!  A search that misses a holder leaves a person with "busy" and nothing to do,
//!  and one that says nobody holds it says more than it read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(theLinesAbout(whoKeepsItBusy(search))).toContain('nsenter');
//! ```

use super::{
    AKeeper,
    AWayOfKeeping,
    SEARCH_BOUND,
    TheRefusedDestroySearch,
    WhoKeepsItBusy,
    the_holders_to_record,
    who_keeps_it_busy,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::held_worktree_record::{
    hold_of,
    holders_alive,
    record_held_worktree,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_words_about_who_keeps_a_dataset_busy::the_lines_about;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// The worktree the searches ask about,
/// with a space in its name as a mount table writes it escaped.
const PLACE: &str = "/w/my repo/.claude/worktrees/one";

/// The dataset the pool refused.
const DATASET: &str = "tank/wt/one";

/// The searching command's own mount and user namespaces.
const OURS: (&str, &str) = ("mnt:[1]", "user:[1]");

/// One process of a control's process folder:
/// where it stands,
/// its two namespaces and its mount table.
fn a_process(
    proc_root: &Path,
    pid: u32,
    cwd: &str,
    namespaces: (&str, &str),
    table: &str,
) -> PathBuf {
    let process: PathBuf = proc_root.join(pid.to_string());
    for folder in ["ns", "fd", "task"] {
        std::fs::create_dir_all(process.join(folder)).expect("the process folder");
    }
    symlink(cwd, process.join("cwd")).expect("cwd");
    symlink("/", process.join("root")).expect("root");
    symlink("/usr/bin/sh", process.join("exe")).expect("exe");
    symlink(namespaces.0, process.join("ns/mnt")).expect("the mount namespace");
    symlink(namespaces.1, process.join("ns/user")).expect("the user namespace");
    std::fs::write(process.join("maps"), "").expect("maps");
    std::fs::write(process.join("comm"), format!("program{pid}\n")).expect("comm");
    std::fs::write(process.join("mountinfo"), table).expect("the mount table");
    return process;
}

/// A process folder with the searching command's own entry.
fn a_proc_root(name: &str) -> PathBuf {
    let proc_root: PathBuf = fixture(&format!("who-keeps-{name}")).join("proc");
    std::fs::create_dir_all(proc_root.join("self/ns")).expect("self");
    symlink(OURS.0, proc_root.join("self/ns/mnt")).expect("our mount namespace");
    symlink(OURS.1, proc_root.join("self/ns/user")).expect("our user namespace");
    return proc_root;
}

/// The search every control makes,
/// with the bound it states.
fn search(
    proc_root: &Path,
    place: &str,
    bound: Duration,
) -> WhoKeepsItBusy {
    return who_keeps_it_busy(&TheRefusedDestroySearch {
        proc_root,
        dataset: DATASET,
        places: &[PathBuf::from(place)],
        bound,
    });
}

/// A row of an overlay whose lower layer lies in the worktree.
/// A stand-in built the way `show_mountinfo` and `ovl_show_options` write one.
const OVERLAY_ROW: &str = "610 24 0:61 / /var/tmp/a\\040merge rw,relatime - overlay overlay rw,lowerdir=/w/my\\040repo/.claude/worktrees/one/package/build,upperdir=/var/tmp/u,workdir=/var/tmp/k\n";

#[test]
fn an_overlay_of_another_namespace_is_named_once_with_the_command_that_ends_it() {
    let proc_root: PathBuf = a_proc_root("overlay");
    for pid in [200, 201] {
        a_process(&proc_root, pid, "/home", ("mnt:[2]", "user:[2]"), OVERLAY_ROW);
    }
    let found: WhoKeepsItBusy = search(&proc_root, PLACE, SEARCH_BOUND);
    assert_eq!(found.keepers.len(), 1, "{found:?}");
    let text: String = the_lines_about(&found).join("\n");
    for said in [
        "process 200 (program200)",
        "that uses /w/my\\040repo/.claude/worktrees/one/package/build as a layer (lowerdir)",
        "`nsenter --target 200 --user --mount -- umount -- '/var/tmp/a merge'`",
        "1 other process(es) share its mount namespace",
    ] {
        assert!(text.contains(said), "{said}: {text}");
    }
    assert!(!text.contains("process 201"), "{text}");
}

#[test]
fn an_upper_and_a_work_folder_in_the_worktree_are_layers_too_and_a_like_named_folder_is_not() {
    let proc_root: PathBuf = a_proc_root("upper");
    let table: String = format!(
        "1 0 0:1 / /m rw - overlay overlay rw,lowerdir=/elsewhere,upperdir=/w/one/u,workdir=/w/one/k\n\
         2 0 0:2 / /n rw - overlay overlay rw,lowerdir=/w/one-more\n"
    );
    a_process(&proc_root, 300, "/home", OURS, table.as_str());
    let found: WhoKeepsItBusy = search(&proc_root, "/w/one", SEARCH_BOUND);
    assert_eq!(found.keepers.len(), 1, "{found:?}");
    assert_eq!(found.keepers[0].ways.len(), 2, "{found:?}");
    let text: String = the_lines_about(&found).join("\n");
    assert!(text.contains("`umount -- /m`"), "our own namespace: {text}");
    assert!(!text.contains("/n"), "{text}");
}

#[test]
fn a_process_standing_in_the_worktree_and_a_mount_of_the_dataset_are_named() {
    let proc_root: PathBuf = a_proc_root("standing");
    a_process(&proc_root, 40, PLACE, OURS, "");
    a_process(
        &proc_root,
        50,
        "/home",
        ("mnt:[5]", OURS.1),
        "9 0 0:9 / /srv/copy rw - zfs tank/wt/one rw\n8 0 0:8 / /srv/other rw - zfs tank/wt/one-more rw\n",
    );
    let found: WhoKeepsItBusy = search(&proc_root, PLACE, SEARCH_BOUND);
    let text: String = the_lines_about(&found).join("\n");
    assert!(text.contains("process 40 (program40)"), "{text}");
    assert!(text.contains("holds the worktree in its working directory"), "{text}");
    assert!(text.contains("a mount of it at /srv/copy"), "{text}");
    assert!(
        text.contains("`nsenter --target 50 --mount -- umount -- /srv/copy`"),
        "{text}"
    );
    assert!(!text.contains("/srv/other"), "{text}");
}

#[test]
fn a_search_that_names_nobody_says_what_it_could_not_read_and_never_that_nobody_holds_it() {
    let proc_root: PathBuf = a_proc_root("unread");
    let hidden: PathBuf = a_process(&proc_root, 60, "/home", ("mnt:[6]", OURS.1), "");
    std::fs::set_permissions(hidden.join("fd"), std::fs::Permissions::from_mode(0o000))
        .expect("the open files are hidden");
    std::fs::set_permissions(
        hidden.join("mountinfo"),
        std::fs::Permissions::from_mode(0o000),
    )
    .expect("the table is hidden");
    a_process(&proc_root, 70, "/home", ("mnt:[7]", OURS.1), "610 24 0:61 / /m rw - overl");
    let found: WhoKeepsItBusy = search(&proc_root, PLACE, SEARCH_BOUND);
    std::fs::set_permissions(hidden.join("fd"), std::fs::Permissions::from_mode(0o700))
        .expect("the fixture can be removed");
    assert!(found.keepers.is_empty(), "{found:?}");
    assert_eq!(
        (found.unread_processes, found.unread_tables, found.cut_rows),
        (1, 1, 2),
        "{found:?}"
    );
    let text: String = the_lines_about(&found).join("\n");
    assert!(text.contains("open files of 1 process(es), and the mount table of 1"), "{text}");
    assert!(text.contains("2 row(s)"), "{text}");
    assert!(!text.contains("nobody"), "{text}");
    assert!(!text.contains("no holder"), "{text}");
}

#[test]
fn the_bound_ends_the_search_and_is_said() {
    let proc_root: PathBuf = a_proc_root("bound");
    a_process(&proc_root, 80, PLACE, OURS, "");
    let found: WhoKeepsItBusy = search(&proc_root, PLACE, Duration::ZERO);
    assert!(found.keepers.is_empty(), "{found:?}");
    let text: String = the_lines_about(&found).join("\n");
    assert!(
        text.contains("stopped at its bound of 0 s with 1 process(es) not looked at"),
        "{text}"
    );
}

#[test]
fn a_process_folder_that_cannot_be_listed_is_said() {
    let found: WhoKeepsItBusy = search(Path::new("/nonexistent/proc"), PLACE, SEARCH_BOUND);
    let text: String = the_lines_about(&found).join("\n");
    assert!(text.contains("could not be listed"), "{text}");
}

/// The production read over this machine's own processes,
/// which also prints how long one search takes here.
#[test]
fn a_child_standing_in_a_folder_is_found_among_this_machines_processes() {
    let place: PathBuf = std::fs::canonicalize(fixture("who-keeps-live")).expect("the folder");
    let mut child = spawn_owned(
        std::process::Command::new("sleep")
            .arg("30")
            .current_dir(&place),
    )
    .expect("the child starts");
    let started: std::time::Instant = std::time::Instant::now();
    let found: WhoKeepsItBusy = search(
        Path::new("/proc"),
        place.to_str().expect("the folder is text"),
        SEARCH_BOUND,
    );
    let took: Duration = started.elapsed();
    let child_number: u32 = child.id();
    child.kill().expect("the child is ended");
    let _status = wait_within(child, Duration::from_secs(10)).expect("the child is reaped");
    println!(
        "one search of this machine took {took:?}, {} unread processes, {} unread tables",
        found.unread_processes, found.unread_tables
    );
    let mut seen: bool = false;
    for keeper in &found.keepers {
        seen |= keeper.pid == child_number;
    }
    assert!(seen, "{found:?}");
}

#[test]
fn an_overlays_hold_ends_when_the_overlay_is_gone_and_not_only_when_its_process_ends() {
    let common: PathBuf = fixture("who-keeps-record");
    let keeper = |way: AWayOfKeeping| {
        return WhoKeepsItBusy {
            keepers: vec![AKeeper {
                pid: std::process::id(),
                words: String::from("this test"),
                ways: vec![way],
                namespace: Some(String::from("mnt:[1]")),
                in_our_mount_namespace: true,
                in_another_user_namespace: false,
                others_in_the_namespace: 0,
            }],
            ..WhoKeepsItBusy::default()
        };
    };
    let places: [PathBuf; 1] = [PathBuf::from("/w/one")];
    let standing = keeper(AWayOfKeeping::Itself(
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_path_holders_the_commands_namespace_has::AReadThatShowsAPathHolder::WorkingDirectory,
    ));
    let layered = keeper(AWayOfKeeping::ALayer {
        option: String::from("lowerdir"),
        folder: PathBuf::from("/w/one/b"),
        at: PathBuf::from("/nonexistent/merge"),
    });
    for (found, alive) in [(standing, true), (layered, false)] {
        record_held_worktree(
            &common,
            "one",
            Path::new("/w/one"),
            &the_holders_to_record(&found, &places),
        )
        .expect("the record");
        let held = hold_of(&common, "one").expect("the record reads");
        assert_eq!(holders_alive(&held), alive, "{found:?}");
    }
}
