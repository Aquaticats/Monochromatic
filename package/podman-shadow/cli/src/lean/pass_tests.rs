//! The tests of a whole pass over a stand-in `podman`.
//! No process of this computer is judged:
//! the step over pause
//! processes and the question whether a build runs read an empty folder in place of the process table.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

use monochromatic_old_leftover_removal::clock::uptime_seconds;

use super::{
    PASS_RAN,
    Pass,
    SOMETHING_FAILED,
    lock_the_pass,
    run_pass,
};
use crate::lean::pause_processes::PauseEnvironment;
use crate::lean::test_support::{
    DAY,
    scratch,
};
use crate::remembered_checkouts::{
    read_remembered_checkouts,
    remember_checkout,
};

/// A repository,
/// a state directory,
/// a stand-in `podman` and an empty process table of one test.
struct World {
    /// The folder all of it lies in.
    folder: tempfile::TempDir,
}

/// The wall clock in seconds since 1970.
fn wall() -> i64 {
    return SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|since| return i64::try_from(since.as_secs()).expect("a second"))
        .expect("a clock after 1970");
}

impl World {
    /// A world whose stand-in answers with the `case` arms given;
    /// `$STATE` in them is a folder it may write to.
    fn new(arms: &str) -> World {
        let folder: tempfile::TempDir = scratch();
        let root: PathBuf = folder.path().to_path_buf();
        fs::create_dir_all(root.join("repository")).expect("repository");
        fs::create_dir_all(root.join("proc")).expect("proc");
        fs::create_dir_all(root.join("stand-in")).expect("stand-in");
        let made = Command::new("git")
            .args(["init", "--quiet"])
            .arg(root.join("repository"))
            .status()
            .expect("start git");
        assert!(made.success(), "git init");
        fs::write(
            root.join("podman"),
            format!(
                "#!/bin/sh\nSTATE='{state}'\nprintf '%s\\n' \"$*\" >> \"$STATE/calls\"\ncase \"$*\" in\n{arms}\n*) exit 99 ;;\nesac\n",
                state = root.join("stand-in").display()
            ),
        )
        .expect("write the stand-in");
        fs::set_permissions(root.join("podman"), fs::Permissions::from_mode(0o755))
            .expect("executable");
        return World {
            folder,
        };
    }

    /// A path in the world.
    fn at(
        &self,
        name: &str,
    ) -> PathBuf {
        return self.folder.path().join(name);
    }

    /// One pass,
    /// and what it said.
    fn pass(
        &self,
        dry_run: bool,
    ) -> (u8, String) {
        return self.pass_with(dry_run, "podman", "repository");
    }

    /// One pass with the named program and repository.
    fn pass_with(
        &self,
        dry_run: bool,
        program: &str,
        repository: &str,
    ) -> (u8, String) {
        let pass: Pass = Pass {
            dry_run,
            limit: Duration::from_secs(120),
            repository: Some(self.at(repository)),
            state: Some(self.at("state")),
        };
        return self.run_the_pass(&pass, program);
    }

    /// One pass without `--repository`,
    /// reading the remembered checkouts.
    fn pass_without_repository(
        &self,
        dry_run: bool,
    ) -> (u8, String) {
        let pass: Pass = Pass {
            dry_run,
            limit: Duration::from_secs(120),
            repository: None,
            state: Some(self.at("state")),
        };
        return self.run_the_pass(&pass, "podman");
    }

    /// Runs one stated pass against the named stand-in.
    fn run_the_pass(
        &self,
        pass: &Pass,
        program: &str,
    ) -> (u8, String) {
        let mut pause: PauseEnvironment<'static> = PauseEnvironment::real();
        pause.proc_root = self.at("proc");
        pause.runtime_folders = Vec::new();
        let mut said: Vec<String> = Vec::new();
        let status: u8 = run_pass(pass, &self.at(program), &pause, &mut |line| {
            said.push(line.to_string());
        });
        return (status, said.join("\n"));
    }

    /// Every call the stand-in got.
    fn calls(&self) -> String {
        return fs::read_to_string(self.at("stand-in").join("calls")).unwrap_or_default();
    }
}

/// The arms of a Podman with nothing in it.
const EMPTY: &str = "info*) echo /nowhere ;;\nimages*|ps*|'volume ls'*) echo '[]' ;;";

#[test]
fn a_podman_that_is_not_there_is_said_once_and_nothing_is_asked_of_it() {
    let world: World = World::new(EMPTY);
    let (status, said) = world.pass_with(false, "no-such-podman", "repository");
    assert_eq!(status, SOMETHING_FAILED, "{said}");
    assert_eq!(said.matches("it cannot be used").count(), 1, "{said}");
    assert!(!said.contains("podman failure"), "{said}");
}

#[test]
fn a_podman_that_refuses_is_said_once_and_no_list_is_asked() {
    let world: World = World::new("info*) echo 'Error: storage is locked' >&2; exit 125 ;;");
    let (status, said) = world.pass(false);
    assert_eq!(status, SOMETHING_FAILED, "{said}");
    assert!(said.contains("storage is locked"), "{said}");
    assert_eq!(
        world.calls(),
        "info --format {{.Store.GraphRoot}}\n",
        "{said}"
    );
}

#[test]
fn a_folder_of_no_repository_judges_nothing_and_says_how_to_name_one() {
    let world: World = World::new(EMPTY);
    let (status, said) = world.pass_with(false, "podman", "no-such-folder");
    assert_eq!(status, SOMETHING_FAILED, "{said}");
    assert!(said.contains("--repository"), "{said}");
    assert!(!world.calls().contains("images"), "{}", world.calls());
}

#[test]
fn a_pass_over_nothing_ends_with_zero() {
    let world: World = World::new(EMPTY);
    let (status, said) = world.pass(false);
    assert_eq!(status, PASS_RAN, "{said}");
    assert!(said.contains("podman: removed 0 images"), "{said}");
}

#[test]
fn a_second_pass_does_nothing_while_one_holds_the_lock_and_a_dry_run_needs_none() {
    let world: World = World::new(EMPTY);
    let held = lock_the_pass(&world.at("state"))
        .expect("the lock")
        .expect("free");
    let (status, said) = world.pass(false);
    assert_eq!(status, PASS_RAN, "{said}");
    assert!(said.contains("another pass is running"), "{said}");
    assert_eq!(world.calls(), "", "{said}");
    let (_, dry) = world.pass(true);
    assert!(dry.contains("podman: would remove 0 images"), "{dry}");
    drop(held);
    let (_, after) = world.pass(false);
    assert!(after.contains("podman: removed 0 images"), "{after}");
}

#[test]
fn an_unreadable_clock_record_stops_every_removal() {
    let world: World = World::new(EMPTY);
    fs::create_dir_all(world.at("state")).expect("state");
    fs::write(world.at("state").join("clock"), "not a record\n").expect("record");
    let (status, said) = world.pass(false);
    assert_eq!(status, SOMETHING_FAILED, "{said}");
    assert!(
        said.contains("nothing is judged and nothing is removed"),
        "{said}"
    );
    assert_eq!(world.calls(), "", "{said}");
}

/// A stopped container that ended eight days ago is the one user of a volume made then;
/// the volume is dangling only
/// once the container is removed.
fn a_stopped_container_that_alone_mounts_a_volume() -> World {
    let ended: i64 = wall() - 8 * DAY;
    let row: String = format!(
        "[{{\"Id\":\"c1\",\"ImageID\":\"0123456789ab\",\"Created\":{ended},\"State\":\"exited\",\"Command\":[\"true\"],\"Names\":[\"worker\"],\"StartedAt\":{ended},\"ExitedAt\":{ended},\"Exited\":true}}]"
    );
    let volume: &str = "[{\"Name\":\"cache\",\"CreatedAt\":\"2000-01-01T00:00:00Z\"}]";
    let arms: String = format!(
        "info*) echo /nowhere ;;\n\
         images*) echo '[]' ;;\n\
         *'--filter volume=cache'*) echo '{row}' ;;\n\
         ps*) echo '{row}' ;;\n\
         'volume ls --filter dangling=true'*) if [ -e \"$STATE/removed\" ]; then echo '{volume}'; else echo '[]'; fi ;;\n\
         'volume ls'*) echo '{volume}' ;;\n\
         'container inspect --size'*) echo 4096 ;;\n\
         'container inspect'*) echo 'exited {ended} {ended}' ;;\n\
         'rm c1') : > \"$STATE/removed\" ;;\n\
         'volume rm cache') : ;;"
    );
    return World::new(&arms);
}

#[test]
fn a_volume_a_container_that_stays_also_mounts_is_not_named() {
    let world: World = a_stopped_container_that_alone_mounts_a_volume();
    // The same stand-in, in which a second, running container mounts the volume too.
    let script: String = fs::read_to_string(world.at("podman")).expect("the stand-in");
    let both: String = script.replacen(
        "*'--filter volume=cache'*) echo '[",
        "*'--filter volume=cache'*) echo '[{\"Id\":\"c2\",\"State\":\"running\"},",
        1,
    );
    assert_ne!(script, both, "the arm was found");
    fs::write(world.at("podman"), both).expect("the stand-in");
    let (status, said) = world.pass(true);
    assert_eq!(status, PASS_RAN, "{said}");
    assert!(
        said.contains("1 stopped containers and 0 volumes"),
        "{said}"
    );
}

#[test]
fn a_dry_run_names_the_volume_that_becomes_free_with_its_container_and_removes_nothing() {
    let world: World = a_stopped_container_that_alone_mounts_a_volume();
    let (status, said) = world.pass(true);
    assert_eq!(status, PASS_RAN, "{said}");
    assert!(
        said.contains("1 stopped containers and 1 volumes"),
        "{said}"
    );
    assert!(!world.calls().contains("rm "), "{}", world.calls());
}

#[test]
fn a_pass_removes_the_stopped_container_and_then_its_volume() {
    let world: World = a_stopped_container_that_alone_mounts_a_volume();
    let (status, said) = world.pass(false);
    assert_eq!(status, PASS_RAN, "{said}");
    assert!(
        said.contains("removed 0 images, 0 working containers, 1 stopped containers and 1 volumes"),
        "{said}"
    );
    let calls: String = world.calls();
    assert!(
        calls.contains("\nrm c1\n") && calls.contains("volume rm cache"),
        "{calls}"
    );
}

/// A stand-in that lists an image eight days old and a newer one of another tag of the same repository.
fn two_named_images() -> World {
    let old: i64 = wall() - 8 * DAY;
    let new: i64 = wall() - 60;
    let images: String = format!(
        "[{{\"Id\":\"aaaaaaaaaaaa\",\"Names\":[\"localhost/fixture:old\"],\"Created\":{old}}},{{\"Id\":\"bbbbbbbbbbbb\",\"Names\":[\"localhost/fixture:new\"],\"Created\":{new}}}]"
    );
    return World::new(&format!(
        "info*) echo /nowhere ;;\nimages*) echo '{images}' ;;\nps*|'volume ls'*) echo '[]' ;;\n'image inspect'*localhost/fixture:old) echo sha256:aaaaaaaaaaaa ;;\n'image inspect'*) echo sha256:bbbbbbbbbbbb ;;\n'image exists'*) : ;;"
    ));
}

/// Leaves a clock record as if the last pass read the two clocks that long ago.
fn record_the_clock(
    world: &World,
    wall_ago: i64,
    uptime_ago: i64,
) {
    fs::create_dir_all(world.at("state")).expect("state");
    let uptime: i64 = uptime_seconds().expect("the boot clock");
    fs::write(
        world.at("state").join("clock"),
        format!(
            "podman-lean clock 1\nwall {}\nuptime {}\nskew 0\n",
            wall() - wall_ago,
            uptime - uptime_ago
        ),
    )
    .expect("record");
}

#[test]
fn a_pass_weighs_an_image_on_the_corrected_clock_and_not_the_wall_clock() {
    let world: World = two_named_images();
    record_the_clock(&world, 60, 60);
    let (_, ordinary) = world.pass(true);
    assert!(
        ordinary.contains("podman: would remove 1 images"),
        "{ordinary}"
    );
    record_the_clock(&world, 2 * DAY + 60, 60);
    let (_, stepped) = world.pass(true);
    assert!(
        stepped.contains("podman: would remove 0 images"),
        "{stepped}"
    );
    assert!(
        stepped.contains("an image, a container or a volume"),
        "{stepped}"
    );
}

#[test]
fn an_image_that_is_gone_when_the_pass_comes_to_it_is_counted_and_not_reported_as_kept() {
    let created: i64 = wall() - 8 * DAY;
    let mut rows: Vec<String> = Vec::new();
    for id in ["cccccccccccc", "dddddddddddd", "eeeeeeeeeeee"] {
        rows.push(format!(
            "{{\"Id\":\"{id}\",\"Names\":null,\"Created\":{created}}}"
        ));
    }
    let images: String = format!("[{}]", rows.join(","));
    // Removing the first image takes the second with it; the third is refused with a made-up failure.
    let world: World = World::new(&format!(
        "info*) echo /nowhere ;;\nimages*) echo '{images}' ;;\nps*|'volume ls'*) echo '[]' ;;\n\
         'rmi cccccccccccc') : > \"$STATE/taken\" ;;\n\
         'image exists dddddddddddd') [ ! -e \"$STATE/taken\" ] ;;\n'image exists'*) : ;;\n\
         'image inspect --format {{{{json .RepoTags}}}}'*) echo '[]' ;;\n\
         'image inspect'*dddddddddddd) if [ -e \"$STATE/taken\" ]; then echo 'Error: image not known' >&2; exit 125; fi; echo sha256:dddddddddddd ;;\n\
         'image inspect'*eeeeeeeeeeee) echo 'Error: a made-up storage failure' >&2; exit 125 ;;\n\
         'image inspect'*cccccccccccc) echo sha256:cccccccccccc ;;"
    ));
    let (status, said) = world.pass(false);
    assert_eq!(status, PASS_RAN, "{said}");
    assert!(said.contains("removed 1 images"), "{said}");
    assert!(
        said.contains("1 images were gone when this run came to them"),
        "{said}"
    );
}

/// A checkout folder with a `.git` folder and one BUILD file whose text is `source_text`.
fn checkout_naming(
    world: &World,
    name: &str,
    source_text: &str,
) -> PathBuf {
    let folder: PathBuf = world.at(name);
    fs::create_dir_all(folder.join(".git")).expect(".git");
    fs::write(folder.join("BUILD"), source_text).expect("BUILD");
    remember_checkout(&world.at("state"), &folder).expect("remember");
    return folder.canonicalize().expect("canonical");
}

/// A stand-in listing two old named images that sources can keep
/// and two young images of the same repositories so the old ones are not the newest.
fn two_repositories_with_old_and_young() -> World {
    let old: i64 = wall() - 8 * DAY;
    let now: i64 = wall() - 60;
    let images: String = format!(
        "[{{\"Id\":\"aaaaaaaaaaaa\",\"Names\":[\"localhost/a:old\"],\"Created\":{old}}},\
         {{\"Id\":\"bbbbbbbbbbbb\",\"Names\":[\"localhost/b:old\"],\"Created\":{old}}},\
         {{\"Id\":\"cccccccccccc\",\"Names\":[\"localhost/a:new\"],\"Created\":{now}}},\
         {{\"Id\":\"dddddddddddd\",\"Names\":[\"localhost/b:new\"],\"Created\":{now}}}]"
    );
    return World::new(&format!(
        "info*) echo /nowhere ;;\nimages*) echo '{images}' ;;\nps*|'volume ls'*) echo '[]' ;;\n\
         'image inspect'*localhost/a:old) echo sha256:aaaaaaaaaaaa ;;\n\
         'image inspect'*localhost/b:old) echo sha256:bbbbbbbbbbbb ;;\n\
         'image inspect --format {{{{json .RepoTags}}}}'*) echo '[\"localhost/kept:new\"]' ;;\n\
         'image inspect'*cccccccccccc|'image inspect'*dddddddddddd) echo sha256:cccccccccccc ;;\n\
         'image exists'*) : ;;"
    ));
}

#[test]
fn with_no_checkout_remembered_nothing_with_a_name_goes() {
    let old: i64 = wall() - 8 * DAY;
    let now: i64 = wall() - 60;
    let images: String = format!(
        "[{{\"Id\":\"aaaaaaaaaaaa\",\"Names\":[\"localhost/a:old\"],\"Created\":{old}}},\n         {{\"Id\":\"bbbbbbbbbbbb\",\"Names\":[\"localhost/a:new\"],\"Created\":{now}}}]"
    );
    let volume: &str = "[{\"Name\":\"cache\",\"CreatedAt\":\"2000-01-01T00:00:00Z\"}]";
    let world: World = World::new(&format!(
        "info*) echo /nowhere ;;\nimages*) echo '{images}' ;;\nps*) echo '[]' ;;\n\
         'volume ls --filter dangling=true'*) echo '{volume}' ;;\n\
         'volume ls'*) echo '{volume}' ;;"
    ));
    let (status, said) = world.pass_without_repository(true);
    assert_eq!(status, PASS_RAN, "{said}");
    assert!(said.contains("would remove 0 images"), "{said}");
    assert!(said.contains("and 0 volumes"), "{said}");
    assert!(said.contains("no checkout remembered"), "{said}");
}

#[test]
fn two_checkouts_that_each_name_another_image_keep_both() {
    let world: World = two_repositories_with_old_and_young();
    checkout_naming(&world, "checkout-a", "localhost/a:old");
    checkout_naming(&world, "checkout-b", "localhost/b:old");
    let (status, said) = world.pass_without_repository(true);
    assert_eq!(status, PASS_RAN, "{said}");
    assert!(said.contains("would remove 0 images"), "{said}");
    assert!(said.contains("2 named by the sources"), "{said}");
}

#[test]
fn an_unreadable_checkout_keeps_all_named_images_and_names_itself() {
    let world: World = two_repositories_with_old_and_young();
    checkout_naming(&world, "checkout-a", "localhost/a:old");
    let unreadable: PathBuf = checkout_naming(&world, "checkout-b", "localhost/b:old");
    fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o0))
        .expect("make the checkout unreadable");
    let (status, said) = world.pass_without_repository(true);
    fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o755))
        .expect("restore the checkout");
    assert_eq!(status, PASS_RAN, "{said}");
    assert!(said.contains("would remove 0 images"), "{said}");
    assert!(said.contains(&unreadable.display().to_string()), "{said}");
    assert!(said.contains("could not be read"), "{said}");
    assert!(
        said.contains("2 a remembered checkout could not be read"),
        "{said}"
    );
}

#[test]
fn a_removed_checkout_is_forgotten_while_another_still_keeps_its_name() {
    let world: World = two_repositories_with_old_and_young();
    checkout_naming(&world, "checkout-a", "localhost/a:old");
    let removed: PathBuf = checkout_naming(&world, "checkout-b", "localhost/b:old");
    let record: PathBuf = crate::remembered_checkouts::record_file_of(&world.at("state"), &removed);
    fs::remove_dir_all(&removed).expect("remove the checkout");
    let (status, said) = world.pass_without_repository(true);
    assert_eq!(status, PASS_RAN, "{said}");
    assert!(!record.exists(), "the removed checkout's record stays");
    let left = read_remembered_checkouts(&world.at("state")).expect("read");
    assert_eq!(left.len(), 1, "{left:?}");
    assert!(said.contains("would remove 1 images"), "{said}");
}

#[test]
fn a_checkout_that_went_with_its_parent_folder_is_forgotten() {
    let world: World = two_repositories_with_old_and_young();
    checkout_naming(&world, "checkout-a", "localhost/a:old");
    let parent: PathBuf = world.at("gone-parent");
    let removed: PathBuf = parent.join("checkout-b");
    fs::create_dir_all(removed.join(".git")).expect(".git");
    fs::write(removed.join("BUILD"), "localhost/b:old").expect("BUILD");
    remember_checkout(&world.at("state"), &removed).expect("remember");
    let canonical: PathBuf = removed.canonicalize().expect("canonical");
    let record: PathBuf =
        crate::remembered_checkouts::record_file_of(&world.at("state"), &canonical);
    fs::remove_dir_all(&parent).expect("remove the parent");
    let (status, said) = world.pass_without_repository(true);
    assert_eq!(status, PASS_RAN, "{said}");
    assert!(
        !record.exists(),
        "the record stayed while its parent was gone on the same mount"
    );
    assert!(said.contains("would remove 1 images"), "{said}");
    assert!(!said.contains(&canonical.display().to_string()), "{said}");
}

#[test]
fn a_staged_file_left_in_the_records_folder_does_not_hide_another_checkout() {
    let world: World = two_repositories_with_old_and_young();
    checkout_naming(&world, "checkout-a", "localhost/a:old");
    let records_folder: PathBuf = world.at("state").join("checkouts");
    fs::create_dir_all(&records_folder).expect("records folder");
    fs::write(records_folder.join(".tmpLeftover"), b"").expect("staged leftover");
    let (status, said) = world.pass_without_repository(true);
    assert_eq!(status, PASS_RAN, "{said}");
    assert!(said.contains("would remove 1 images"), "{said}");
    assert!(
        !said.contains("a remembered checkout could not be read"),
        "{said}"
    );
}

#[test]
fn an_empty_record_at_a_records_name_does_not_hide_another_checkout() {
    let world: World = two_repositories_with_old_and_young();
    checkout_naming(&world, "checkout-a", "localhost/a:old");
    let records_folder: PathBuf = world.at("state").join("checkouts");
    fs::create_dir_all(&records_folder).expect("records folder");
    let empty_record: PathBuf = records_folder.join("0000000000000001");
    fs::write(&empty_record, b"").expect("empty record");
    let (status, said) = world.pass_without_repository(true);
    assert_eq!(status, PASS_RAN, "{said}");
    assert!(said.contains("would remove 1 images"), "{said}");
    assert!(
        !said.contains("a remembered checkout could not be read"),
        "{said}"
    );
}
