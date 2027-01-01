//! What:
//!  Four guest arms of an add that was cut off:
//!  one cut off after its own clean step settles by itself,
//!  a removal or an add a person types succeeds while the service's try is held open,
//!  and a repeated add keeps a person's edits after a try that wrote `cloned` and gave way.
//! Why:
//!  The clean removes an empty folder of the checkout,
//!  which once counted as somebody's edit for good,
//!  a try once held the slot's claim against the removal a person typed,
//!  and a resumed fill once reset a tree edited after the marker.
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
    Stdio,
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

/// Where a held try stops:
/// at whichever proof step it passes first,
/// the unmount step of an untouched copy or the comparison of a copy that changed.
/// Why both:
///  a killed add's copy counts as untouched on one run and as changed on another,
///  by what the pool had written when the add recorded it.
const WHICHEVER_PROOF_STEP_COMES_FIRST: &str = "untouched-before-unmount,recovery-comparison";

/// A try whose first look meets a live slot claim waits and still makes the held try once the claim is released.
/// A command asks about the add before a claim stands;
/// the test process then holds the slot claim while a commit wakes the service and its try looks,
/// and gives it back:
/// the try is not dropped with the claim still standing.
#[test]
fn a_try_that_meets_a_live_slot_claim_waits_and_still_makes_its_held_try() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    let name: &str = "unfinished-claim-held";
    fixture.clear_the_slot(name);
    an_add_killed_after(&fixture, name, "restore");
    let release: PathBuf = a_release(name);
    // No service route stands here, so this asks for the try and queues its record without starting one.
    let mut asking: Command =
        fixture.wrapper_command_at(fixture.root.as_path(), &["worktree", "list"]);
    let asking_child: Child = spawn_owned(&mut asking).expect("the asking command starts");
    fixture.serve_the_real_handler_until_end(&asking_child);
    let asked: Output = output_of_the_started_child(asking_child);
    assert!(asked.status.success());
    let home: PathBuf = git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder(fixture.common().as_path());
    let mut claim = match git_policy_cli::converting_the_main_checkout::single_owner_claim::take_claim(
        home.as_path(),
        git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::claim_prefix(name).as_os_str(),
    ) {
        Ok(git_policy_cli::converting_the_main_checkout::single_owner_claim::ClaimOutcome::Held(claim)) => claim,
        _ => panic!("the test takes the slot claim"),
    };
    // The commit wakes the service, which finds the queued ask and meets this live claim.
    let mut waking: Command = fixture.the_waking_command_with(
        &["commit", "--allow-empty", "--quiet", "--message=upkeep"],
        WHICHEVER_PROOF_STEP_COMES_FIRST,
        release.as_path(),
    );
    let waking_child: Child = spawn_owned(&mut waking).expect("the waking commit starts");
    fixture.serve_the_real_handler_until_end(&waking_child);
    let woken: Output = output_of_the_started_child(waking_child);
    assert!(
        woken.status.success(),
        "{}",
        String::from_utf8_lossy(woken.stderr.as_slice())
    );
    std::thread::sleep(
        git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::HAND_OVER_GREETING_WAIT,
    );
    claim.release().expect("the test gives the slot claim back");
    fixture.serve_the_real_handler_until("the held try", &|| {
        return release.with_extension("waiting").exists();
    });
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the recovery");
    fixture.serve_the_real_handler_until("the end of the try", &|| {
        let attempt: String = fixture.the_try_of(name);
        return attempt.contains("state=done") || attempt.contains("state=stays");
    });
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
    an_add_killed_after(&fixture, name, "leave-outs");
    fixture.select_recovery_program();
    let release: PathBuf = a_release(name);
    // Held while the try holds the slot's claim.
    let asked: Output = fixture
        .a_command_that_wakes_the_service(WHICHEVER_PROOF_STEP_COMES_FIRST, release.as_path());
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

/// An add a person types succeeds,
/// finishes and exits 0 while the service's try is held open.
#[test]
fn a_typed_add_takes_the_claim_from_a_held_try_and_finishes() {
    if !guest() {
        return;
    }
    let mut fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    let name: &str = "unfinished-add-wins";
    fixture.clear_the_slot(name);
    an_add_killed_after(&fixture, name, "leave-outs");
    fixture.select_recovery_program();
    let release: PathBuf = a_release(name);
    let asked: Output = fixture
        .a_command_that_wakes_the_service(WHICHEVER_PROOF_STEP_COMES_FIRST, release.as_path());
    assert!(asked.status.success());
    fixture.serve_the_real_handler_until("the held try", &|| {
        return release.with_extension("waiting").exists();
    });
    let mut command: Command = fixture.add_command(name, None);
    let child: Child = spawn_owned(&mut command).expect("the typed add starts");
    fixture.serve_the_real_handler_until_end(&child);
    let finished: Output = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(finished.stderr.as_slice()).into_owned();
    assert_eq!(
        finished.status.code(),
        Some(0),
        "the typed add finishes and exits 0: {said}"
    );
    let record = fixture
        .binding(name)
        .expect("the finished add has a binding");
    assert_eq!(
        record.phase,
        git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase::Filled,
        "the add resumed from its record and finished"
    );
    assert!(
        std::fs::symlink_metadata(fixture.home().join(format!("{name}.give-way"))).is_err(),
        "the word to give way is gone afterwards"
    );
    assert!(
        !fixture.the_try_of(name).contains("state=stays"),
        "the try that gave way is not remembered as failed: {}",
        fixture.the_try_of(name)
    );
    fixture.clear_the_slot(name);
}

/// An add typed again refuses and keeps the tracked edit and the new file a person wrote in the slot
/// after the fill's marker and before the leave-out,
/// when a try wrote `cloned` and gave way.
/// The stop before the leave-out is the moment `marker_is_ours` decides whether to prove the tree;
/// a stop after the leave-out lets the leave-out's own second-trash refusal keep the edits instead.
#[test]
fn an_add_typed_again_keeps_a_persons_edits_after_a_try_gave_way() {
    if !guest() {
        return;
    }
    let mut fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    let name: &str = "unfinished-kept-edits";
    fixture.clear_the_slot(name);
    let held: PathBuf = PathBuf::from("/root/zfs-unfinished-kept-marker-release");
    let _stale: std::io::Result<()> = std::fs::remove_file(held.with_extension("waiting"));
    let mut first: Command = fixture.add_command(name, None);
    first
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", "marker-published")
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", held.as_os_str());
    let mut first_child: Child = spawn_owned(&mut first).expect("the add starts");
    fixture.serve_the_real_handler_until("the marker hold", &|| {
        return held.with_extension("waiting").exists();
    });
    first_child
        .kill()
        .expect("the add is killed after its marker and before its leave-outs");
    let killed: Output = output_of_the_started_child(first_child);
    assert_eq!(killed.status.signal(), Some(libc::SIGKILL));
    let slot: PathBuf = fixture.slot(name);
    let tracked: PathBuf = slot.join("plain.txt");
    let edited: &[u8] = b"edited by a person after the marker\n";
    std::fs::write(tracked.as_path(), edited).expect("the tracked edit is saved");
    let added: PathBuf = slot.join("written-by-a-person.txt");
    let written: &[u8] = b"written by a person after the marker\n";
    std::fs::write(added.as_path(), written).expect("the new file is written");
    assert!(fixture.unmount(name), "the clone was mounted");
    fixture.select_recovery_program();
    let release: PathBuf = a_release(name);
    let asked: Output = fixture.a_command_that_wakes_the_service_while_nothing_mounts(
        "cloned-recorded",
        release.as_path(),
    );
    assert!(asked.status.success());
    fixture.wait_without_serving_the_handler("the held try", &|| {
        return release.with_extension("waiting").exists();
    });
    assert_eq!(
        fixture
            .binding(name)
            .expect("the unfinished record stands")
            .phase
            .word(),
        "cloned",
        "the try wrote the cloned phase for the unmounted clone"
    );
    assert!(
        !fixture.mounted_at(slot.as_path()),
        "the clone is unmounted before the typed add starts"
    );
    let mut command: Command = fixture.add_command(name, None);
    let child: Child = spawn_owned(&mut command).expect("the typed add starts");
    fixture.serve_the_real_handler_until_end(&child);
    let finished: Output = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(finished.stderr.as_slice()).into_owned();
    eprintln!("the typed add said: {said}");
    assert_eq!(
        std::fs::read(tracked.as_path()).expect("the tracked edit stands"),
        edited,
        "the tracked edit stands after the add answered ({:?}): {said}",
        finished.status.code()
    );
    assert_eq!(
        std::fs::read(added.as_path()).expect("the new file stands"),
        written,
        "the new file stands after the add answered ({:?}): {said}",
        finished.status.code()
    );
    assert!(
        !finished.status.success(),
        "the add refuses and keeps the tree instead of filling over the person's changes: {said}"
    );
    assert!(
        said.contains("the add cannot prove that the worktree"),
        "the add refuses because it cannot prove the edited tree: {said}"
    );
    fixture.clear_the_slot(name);
}

/// A Git command typed in a filled clone's bare folder after its unmount asks for the mount back,
/// waits for it,
/// and runs in the mounted worktree;
/// when a stray entry keeps the mount from coming back,
/// the command is refused in one line.
#[test]
fn a_command_in_an_unmounted_clone_asks_for_the_mount_and_refuses_when_it_cannot_come_back() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    let name: &str = "unmounted-command";
    fixture.clear_the_slot(name);
    let added: Output = fixture.run_add(name);
    assert!(
        added.status.success(),
        "the add failed: {}",
        String::from_utf8_lossy(added.stderr.as_slice())
    );
    let slot: PathBuf = fixture.slot(name);
    std::fs::write(slot.join("plain.txt"), b"edited in the clone\n")
        .expect("a tracked edit in the mounted clone");
    assert!(
        fixture.unmount(name),
        "the clone was mounted before the unmount"
    );
    assert!(
        !fixture.mounted_at(slot.as_path()),
        "the clone is unmounted"
    );
    assert!(
        !slot.join("plain.txt").exists(),
        "the bare folder below the mount shows no tracked file"
    );
    let clone: String = fixture.clone(name);
    let before_request: String = fixture.intent_value(clone.as_str());
    assert!(
        before_request.ends_with(":mount"),
        "the add left its mount request: {before_request}"
    );
    let mut command: Command =
        fixture.wrapper_command_at(slot.as_path(), &["status", "--porcelain"]);
    let child: Child = spawn_owned(&mut command).expect("the command in the bare folder starts");
    fixture.wait_without_serving_the_handler("the command writes its own mount request", &|| {
        return fixture.intent_value(clone.as_str()) != before_request;
    });
    let requested: String = fixture.intent_value(clone.as_str());
    assert!(
        requested.ends_with(":mount"),
        "the command asked for the mount: {requested}"
    );
    assert_ne!(
        requested, before_request,
        "the command wrote a fresh request nonce"
    );
    fixture.serve_the_real_handler_until_end(&child);
    let ran: Output = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(ran.stderr.as_slice()).into_owned();
    let listed: String = String::from_utf8_lossy(ran.stdout.as_slice()).into_owned();
    assert!(ran.status.success(), "the command failed: {said}");
    assert_eq!(
        listed, " M plain.txt\n",
        "the command read the mounted worktree: {said}"
    );
    assert!(
        fixture.mounted_at(slot.as_path()),
        "the clone was mounted back at its slot"
    );
    assert_eq!(
        std::fs::read(slot.join("plain.txt")).expect("the tracked edit stands"),
        b"edited in the clone\n",
        "the command changed nothing in the mounted tree"
    );
    fixture.clear_the_slot(name);

    let blocked: &str = "unmounted-command-blocked";
    fixture.clear_the_slot(blocked);
    let added_blocked: Output = fixture.run_add(blocked);
    assert!(
        added_blocked.status.success(),
        "the second add failed: {}",
        String::from_utf8_lossy(added_blocked.stderr.as_slice())
    );
    let blocked_slot: PathBuf = fixture.slot(blocked);
    assert!(
        fixture.unmount(blocked),
        "the second clone was mounted before the unmount"
    );
    std::fs::write(blocked_slot.join("stranger.txt"), b"kept\n")
        .expect("a stray entry in the bare folder");
    let refused: Output =
        fixture.run_wrapper_at_with_handler(blocked_slot.as_path(), &["status", "--porcelain"]);
    let refused_said: String = String::from_utf8_lossy(refused.stderr.as_slice()).into_owned();
    assert_ne!(
        refused.status.code(),
        Some(0),
        "the command ran: {refused_said}"
    );
    assert_eq!(
        refused_said.lines().count(),
        1,
        "one line, not many: {refused_said}"
    );
    assert!(refused_said.contains("is not mounted"), "{refused_said}");
    assert!(refused_said.contains("no file is lost"), "{refused_said}");
    // What: the line for files in the bare folder names the command that moves them aside whole and mounts the clone.
    // Why:  the file refusal has its own way forward; `Type the same command again` and `doctor` belong to the empty-folder line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(refused_said).toContain('cancel-worktree-removal');
    // ```
    assert!(
        refused_said.contains("cancel-worktree-removal"),
        "{refused_said}"
    );
    assert!(
        refused_said.contains(blocked_slot.to_string_lossy().as_ref()),
        "the printed command names the slot's path: {refused_said}"
    );
    assert!(
        refused_said.contains("moves those files aside whole and mount"),
        "{refused_said}"
    );
    assert!(
        !fixture.mounted_at(blocked_slot.as_path()),
        "no mount covered the stray entry"
    );
    assert_eq!(
        std::fs::read(blocked_slot.join("stranger.txt")).expect("the stray entry stands"),
        b"kept\n",
        "the stray entry was not changed"
    );
    // What: the printed command, read from between the backticks the refusal prints it in.
    // Why:  running the exact text the person reads proves the way forward it names works.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const printed = refused_said.split('Type `')[1].split('`')[0];
    // ```
    let printed_start: usize = refused_said
        .find("Type `")
        .expect("the refusal prints the command after Type")
        + "Type `".len();
    let printed_end: usize = refused_said[printed_start..]
        .find('`')
        .expect("the printed command ends at a backtick")
        + printed_start;
    let printed: &str = &refused_said[printed_start..printed_end];
    assert!(
        printed.starts_with("git monochromatic-git-policy-cli cancel-worktree-removal -- "),
        "the printed command is the cancel command: {printed}"
    );
    // What: a shell that runs the printed command from the main checkout with the fixture's environment.
    // Why:  the refusal tells the person to type it from there, and the handler must answer its mount request.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawnOwned(bash, ['-c', printed], { cwd: fixture.root, env: fixtureEnvironment });
    // await fixture.serveTheRealHandlerUntilEnd(child);
    // ```
    let mut shell: Command = Command::new("/bin/bash");
    shell
        .current_dir(fixture.root.as_path())
        .env_clear()
        .env(
            "PATH",
            format!("{}:/usr/bin:/bin", fixture.bin_folder().display()),
        )
        .env("HOME", fixture.home_folder())
        .env("XDG_RUNTIME_DIR", fixture.runtime_folder())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG,
        )
        .env("GIT_AUTHOR_NAME", "Fixture")
        .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_NAME", "Fixture")
        .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .args(["-c", printed]);
    // What: the shell running the printed command, started in a group of its own so its pattern stands.
    // Why:  the arm owns this child and ends it however the arm ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const running = spawnOwned(&shell);
    // ```
    let running: Child = spawn_owned(&mut shell).expect("the printed command starts");
    fixture.serve_the_real_handler_until_end(&running);
    let cancelled: Output = output_of_the_started_child(running);
    let cancelled_said: String = String::from_utf8_lossy(cancelled.stderr.as_slice()).into_owned();
    assert!(cancelled.status.success(), "{cancelled_said}");
    assert!(
        fixture.mounted_at(blocked_slot.as_path()),
        "the printed cancel command mounts the clone at its slot: {cancelled_said}"
    );
    // What: the kept folder the cancel command names in its report.
    // Why:  the stray file moved there whole and is not hidden inside the mounted clone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = cancelled_said.split('were moved to ')[1].split(', where')[0];
    // ```
    let kept_start: usize = cancelled_said
        .find("were moved to ")
        .expect("the cancel report names the kept folder")
        + "were moved to ".len();
    let kept_end: usize = cancelled_said[kept_start..]
        .find(", where")
        .expect("the kept folder's path ends before the report's next words")
        + kept_start;
    let kept: PathBuf = PathBuf::from(&cancelled_said[kept_start..kept_end]);
    assert_eq!(
        std::fs::read(kept.join("stranger.txt").as_path())
            .expect("the stray entry is kept in the named folder"),
        b"kept\n",
        "the stray entry was moved aside whole"
    );
    assert!(
        !blocked_slot.join("stranger.txt").exists(),
        "the bare folder's stray entry no longer stands before the mounted clone"
    );
    // What: remove the fixture's kept folder after its file was checked.
    // Why:  the next control on this guest expects the checkout's trash parent to hold only its own kept folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rmSync(kept, { recursive: true });
    // ```
    std::fs::remove_dir_all(kept.as_path()).expect("the fixture's kept folder goes");
    fixture.clear_the_slot(blocked);
}

/// A shell standing in the bare folder while another command mounts the clone enters the mounted
/// tree on its next command and applies a patch there,
/// both in the shell's own folder and below it.
#[test]
fn a_shell_in_the_bare_folder_enters_the_mounted_tree_on_its_next_command() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    std::fs::create_dir_all(fixture.root.join("nested").as_path()).expect("the nested folder");
    std::fs::write(fixture.root.join("nested").join("deep.txt"), b"deep\n")
        .expect("a tracked file below the worktree root");
    fixture.git(&["add", "nested/deep.txt"]);
    // A second round on the same guest finds the file already committed.
    fixture.git(&["commit", "--allow-empty", "--quiet", "--message=add nested"]);
    let name: &str = "shell-in-bare-folder";
    fixture.clear_the_slot(name);
    let added: Output = fixture.run_add(name);
    assert!(
        added.status.success(),
        "the add failed: {}",
        String::from_utf8_lossy(added.stderr.as_slice())
    );
    let slot: PathBuf = fixture.slot(name);
    assert!(
        fixture.unmount(name),
        "the clone was mounted before the unmount"
    );
    assert!(
        !fixture.mounted_at(slot.as_path()),
        "the clone is unmounted"
    );
    let patch: PathBuf = fixture.home_folder().join("shell-apply.patch");
    std::fs::write(
        patch.as_path(),
        b"diff --git a/applied.txt b/applied.txt\nnew file mode 100644\n--- /dev/null\n+++ b/applied.txt\n@@ -0,0 +1 @@\n+applied\ndiff --git a/nested/applied-deep.txt b/nested/applied-deep.txt\nnew file mode 100644\n--- /dev/null\n+++ b/nested/applied-deep.txt\n@@ -0,0 +1 @@\n+applied deep\n",
    )
    .expect("the patch file is written outside the slot");
    let gate: PathBuf = slot.join("gate");
    let script: String = format!(
        "while [ ! -f '{}' ]; do sleep 0.05; done\ngit apply '{}'",
        gate.display(),
        patch.display()
    );
    let mut shell: Command = Command::new("/bin/bash");
    shell
        .current_dir(slot.as_path())
        .env_clear()
        .env(
            "PATH",
            format!("{}:/usr/bin:/bin", fixture.bin_folder().display()),
        )
        .env("HOME", fixture.home_folder())
        .env("XDG_RUNTIME_DIR", fixture.runtime_folder())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG,
        )
        .env("GIT_AUTHOR_NAME", "Fixture")
        .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_NAME", "Fixture")
        .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .args(["-c", script.as_str()]);
    let child: Child = spawn_owned(&mut shell).expect("the shell starts");
    let mounting: Output =
        fixture.run_wrapper_at_with_handler(slot.as_path(), &["status", "--porcelain"]);
    let mounting_said: String = String::from_utf8_lossy(mounting.stderr.as_slice()).into_owned();
    assert!(
        mounting.status.success(),
        "the mounting command failed: {mounting_said}"
    );
    assert!(
        fixture.mounted_at(slot.as_path()),
        "another command mounted the clone"
    );
    std::fs::write(gate.as_path(), b"go\n").expect("the gate file is written in the mounted clone");
    fixture.serve_the_real_handler_until_end(&child);
    let finished: Output = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(finished.stderr.as_slice()).into_owned();
    assert!(
        finished.status.success(),
        "the shell command failed: {said}"
    );
    let mounted_applied: String = std::fs::read_to_string(slot.join("applied.txt"))
        .expect("the patch's root file in the mounted clone");
    let mounted_deep: String =
        std::fs::read_to_string(slot.join("nested").join("applied-deep.txt"))
            .expect("the patch's nested file in the mounted clone");
    assert!(fixture.unmount(name), "the clone can be unmounted");
    let bare_applied: Option<String> = std::fs::read_to_string(slot.join("applied.txt")).ok();
    let bare_deep: Option<String> =
        std::fs::read_to_string(slot.join("nested").join("applied-deep.txt")).ok();
    assert_eq!(
        mounted_applied, "applied\n",
        "the patch wrote into the mounted clone; the bare folder held {bare_applied:?}"
    );
    assert_eq!(
        mounted_deep, "applied deep\n",
        "the patch wrote the nested file into the mounted clone; the bare folder held {bare_deep:?}"
    );
    assert!(
        bare_applied.is_none(),
        "the patch wrote into the bare folder below the mount: {bare_applied:?}"
    );
    assert!(
        bare_deep.is_none(),
        "the patch wrote the nested file into the bare folder below the mount: {bare_deep:?}"
    );
    fixture.clear_the_slot(name);
}
