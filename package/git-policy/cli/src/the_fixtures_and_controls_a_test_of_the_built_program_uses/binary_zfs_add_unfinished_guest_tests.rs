//! What:
//!  Two guest arms of an add that was cut off:
//!  one cut off after its own clean step settles by itself,
//!  and a removal a person types succeeds while the service's try is held open.
//! Why:
//!  The clean removes an empty folder of the checkout,
//!  which once counted as somebody's edit for good,
//!  and a try once held the slot's claim against the removal a person typed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('an add cut off after its clean settles by itself', ...);
//! test('a typed removal wins over a held try', ...);
//! ```

use super::{
    Fixture,
    guest,
    output_of_the_started_child,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use std::os::unix::process::ExitStatusExt as _;
use std::path::PathBuf;
use std::time::Instant;
use std::process::{
    Child,
    Command,
    Output,
};

/// The folder the arms' release files stand in.
const RELEASES: &str = "/root/zfs-unfinished-add-release";

/// A release file that does not stand yet.
fn a_release(name: &str) -> PathBuf {
    std::fs::create_dir_all(RELEASES).expect("the guest control folder");
    let release: PathBuf = PathBuf::from(RELEASES).join(name);
    let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let _stale_waiting: std::io::Result<()> =
        std::fs::remove_file(release.with_extension("waiting"));
    return release;
}

/// Run one add that is killed after `step`.
fn an_add_killed_after(
    fixture: &Fixture,
    name: &str,
    step: &str,
) {
    let mut command: Command = fixture.add_command(name, Some(step));
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    fixture.serve_the_real_handler_until_end(&child);
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(
        killed.status.signal(),
        Some(libc::SIGKILL),
        "{}",
        String::from_utf8_lossy(killed.stderr.as_slice())
    );
}

/// What the service did when the held try did not happen.
fn what_the_service_did(
    fixture: &Fixture,
    name: &str,
) -> String {
    let runtime: PathBuf = PathBuf::from("/run/cli-git-arm")
        .join(name)
        .join("monochromatic-git-policy-cli");
    let mut log: String = String::new();
    if let Ok(listing) = std::fs::read_dir(runtime.as_path()) {
        for entry in listing.flatten() {
            if entry
                .path()
                .extension()
                .is_some_and(|found| return found == "log")
            {
                log.push_str(
                    String::from_utf8_lossy(
                        std::fs::read(entry.path()).unwrap_or_default().as_slice(),
                    )
                    .as_ref(),
                );
            }
        }
    }
    let attempt: String = fixture.the_try_of(name);
    let record: String =
        std::fs::read_to_string(fixture.home().join(format!("{name}.binding"))).unwrap_or_default();
    let timing: String = std::fs::read_to_string(
        fixture
            .common()
            .join("monochromatic-git-policy-cli-worktree-add-timing.jsonl"),
    )
    .unwrap_or_default();
    return format!(
        "the service log:\n{log}\nthe attempt of {name}:\n{attempt}\nthe record of {name}:\n{record}\nthe timing record:\n{timing}\n"
    );
}

/// An add cut off after its restore,
/// whose clean removed an empty folder the checkout holds,
/// is rolled back by the service a command in the main checkout wakes.
#[test]
fn an_add_cut_off_after_its_clean_step_settles_by_itself() {
    if !guest() {
        return;
    }
    let mut fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    let name: &str = "unfinished-after-clean";
    fixture.clear_the_slot(name);
    let empty: PathBuf = fixture.root.join(".aws");
    std::fs::create_dir_all(empty.as_path()).expect("an empty untracked folder");
    an_add_killed_after(&fixture, name, "restore");
    assert!(
        std::fs::symlink_metadata(fixture.slot(name).join(".aws")).is_err(),
        "the add's clean removed the empty folder from the clone"
    );
    fixture.select_recovery_program();
    let release: PathBuf = a_release(name);
    let asked: Output = fixture.a_command_that_wakes_the_service("no-step", release.as_path());
    assert!(asked.status.success());
    fixture.serve_the_real_handler_until("the settle", &|| {
        return fixture.the_try_of(name).contains("state=done")
            || fixture.the_try_of(name).contains("state=stays");
    });
    let next: Output =
        fixture.run_wrapper_at_with_handler(fixture.root.as_path(), &["worktree", "list"]);
    let said: String = String::from_utf8_lossy(next.stderr.as_slice()).into_owned();
    assert!(
        said.contains(&format!("rolled back the unfinished ZFS add at `{name}`")),
        "{said}"
    );
    assert!(fixture.binding(name).is_none(), "{said}");
    std::fs::remove_dir(empty.as_path()).expect("the fixture's empty folder goes");
    fixture.clear_the_slot(name);
}

/// A removal a person types succeeds while the service's try is held open.
#[test]
fn a_typed_removal_succeeds_while_a_try_to_settle_is_held_open() {
    if !guest() {
        return;
    }
    let mut fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    let name: &str = "unfinished-removed";
    fixture.clear_the_slot(name);
    an_add_killed_after(&fixture, name, "index");
    fixture.select_recovery_program();
    let release: PathBuf = a_release(name);
    // Held while the try holds the slot's claim, at whichever proof step it passes first:
    // the untouched copy's unmount step, or the comparison of a copy that changed.
    let asked: Output = fixture.a_command_that_wakes_the_service(
        "untouched-before-unmount,recovery-comparison",
        release.as_path(),
    );
    assert!(asked.status.success());
    let started: Instant = Instant::now();
    while !release.with_extension("waiting").exists() {
        if started.elapsed() >= super::WAIT {
            panic!(
                "the held try did not happen\n{}",
                what_the_service_did(&fixture, name)
            );
        }
        fixture.run_the_real_handler();
        std::thread::sleep(super::POLL);
    }
    // The release file is never written: only the removal's word ends the try.
    let slot: PathBuf = fixture.slot(name);
    let removed: Output = fixture.run_wrapper_at_with_handler(
        fixture.root.as_path(),
        &[
            "worktree",
            "remove",
            "--force",
            "--",
            slot.to_str().expect("a text path"),
        ],
    );
    let said: String = String::from_utf8_lossy(removed.stderr.as_slice()).into_owned();
    assert!(removed.status.success(), "{said}");
    assert!(fixture.binding(name).is_none(), "{said}");
    fixture.clear_the_slot(name);
}
