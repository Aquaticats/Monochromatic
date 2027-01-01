//! What:
//!  What the add's finish says about the watches after a clone's fill:
//!  a slot whose directory object changed,
//!  a slot that still names the object the record holds,
//!  a slot that cannot be read,
//!  a record that names no slot identity,
//!  and where in the finish that line stands.
//! Why:
//!  An inotify watch belongs to the directory object it was set on,
//!  and a clone's mount covers the folder Git registered at the slot
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Dependency repair and watchers").
//!  So the watches a person's editor set before the mount,
//!  and Git's fsmonitor daemon's,
//!  see none of the clone's writes,
//!  and step 21's whole part of the repair is the sentence that names them
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 21).
//!  A mount costs privilege,
//!  so every control here hands the comparison a value instead:
//!  the recorded identity of a fixture folder,
//!  and a path that another folder takes over,
//!  which is the same shape for a watch that a mount has.
//!  The finish must go on answering what it answered before,
//!  so the last control reads the file for where the line stands,
//!  and for what nothing of it can end.

use super::the_line_about_the_watches;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::FolderIdentity;
use std::path::PathBuf;

/// What:
///  A fixture root holding the slot and the folder that takes the slot's path,
///  with the identity the record holds for the slot.
/// Why:
///  The record's identity is taken while the slot is empty,
///  and before anything covers it,
///  which is the moment `step_slot` takes it in a real add.
///  A folder can be renamed over only an empty one,
///  so the stand-in tree holds what a mount would bring.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scene = (name) => { const root = fixture(name); const slot = join(root, 'slot'); const mounted = join(root, 'mounted'); mkdir(slot); mkdir(mounted); return { root, slot, mounted, recorded: FolderIdentity.ofFolder(slot) }; }
/// ```
fn a_scene(name: &str) -> (PathBuf, PathBuf, PathBuf, FolderIdentity) {
    let root: PathBuf = fixture(name);
    let slot: PathBuf = root.join("slot");
    let mounted: PathBuf = root.join("mounted");
    std::fs::create_dir(slot.as_path()).expect("the slot");
    std::fs::create_dir(mounted.as_path()).expect("the tree that takes the slot's path");
    let recorded: FolderIdentity =
        FolderIdentity::of_folder(slot.as_path()).expect("the slot's identity");
    return (root, slot, mounted, recorded);
}

/// What:
///  A slot whose tree was replaced names another directory object,
///  so the add prints the comparison's own sentence,
///  which names the slot and both watchers.
/// Why:
///  This is the state every add the route serves is in:
///  the fill leaves the clone mounted over the slot,
///  and a watch an editor set on the empty slot before it,
///  which is the covered folder,
///  sees no write in the clone's tree.
///  A person who is not told edits a folder that the slot no longer names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { root, slot, mounted, recorded } = aScene('finish-watches-blind'); rename(mounted, slot);
/// const line = theLineAboutTheWatches(slot, recorded); expect(line).toContain(slot); expect(line).toContain('git fsmonitor--daemon status'); remove(root);
/// ```
#[test]
fn a_slot_whose_directory_object_changed_prints_the_sentence_for_the_watches() {
    let (root, slot, mounted, recorded) = a_scene("finish-watches-blind");
    std::fs::rename(mounted.as_path(), slot.as_path()).expect("the tree takes the slot's path");
    // What: the line the finish prints for this slot and this recorded identity, ...
    // Why:  the recorded object is covered, so every watch set before the replacement is blind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = theLineAboutTheWatches(slot, recorded);
    // ```
    let answered: Option<String> = the_line_about_the_watches(slot.as_path(), Some(recorded));
    let line: String = answered.expect("a sentence for the person");
    // What: the slot's own path as the person typed it,
    //  which the sentence names, ...
    // Why:  a reader must know which folder to reopen,
    //  and a sentence about "the worktree" alone is not one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line).toContain(slot);
    // ```
    let named: String = slot.display().to_string();
    assert!(
        line.contains(named.as_str()),
        "the sentence names the slot: {line}"
    );
    for needle in [
        "editor",
        "git fsmonitor--daemon status",
        "git fsmonitor--daemon stop",
    ] {
        assert!(
            line.contains(needle),
            "the sentence gives the person {needle:?} to act on: {line}"
        );
    }
    assert!(
        line.ends_with('\n'),
        "the line ends where the add's own lines end: {line:?}"
    );
    remove(root.as_path());
}

/// What:
///  A slot that still names the object the record holds writes nothing about the watches.
/// Why:
///  An add whose mount is gone is not a reason to ask a person to reopen an editor,
///  and a line that appeared anyway would teach readers to ignore it.
///  The same call is the control of the one above:
///  one fixture,
///  one recorded identity,
///  and one difference made between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { root, slot, recorded } = aScene('finish-watches-same'); expect(theLineAboutTheWatches(slot, recorded)).toBeUndefined(); remove(root);
/// ```
#[test]
fn a_slot_that_still_names_its_recorded_object_says_nothing_about_the_watches() {
    let (root, slot, _mounted, recorded) = a_scene("finish-watches-same");
    assert_eq!(
        the_line_about_the_watches(slot.as_path(), Some(recorded)),
        None,
        "an unmoved slot asks nobody to reopen a watcher"
    );
    remove(root.as_path());
}

/// What:
///  A slot whose own path cannot be read is reported in one line,
///  which says what could not be read,
///  and not with the sentence for a blind watch.
/// Why:
///  The comparison cannot tell whether the watches are blind there,
///  and silence would read as "they still see the tree".
///  The person learns the folder and the read that failed,
///  and nothing of the add depends on this line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { root, slot, recorded } = aScene('finish-watches-unreadable'); rmdir(slot);
/// const line = theLineAboutTheWatches(slot, recorded); expect(line).toContain('cannot be said'); remove(root);
/// ```
#[test]
fn a_slot_that_cannot_be_read_says_that_the_watches_cannot_be_judged() {
    let (root, slot, _mounted, recorded) = a_scene("finish-watches-unreadable");
    std::fs::remove_dir(slot.as_path()).expect("the slot goes");
    let line: String = the_line_about_the_watches(slot.as_path(), Some(recorded))
        .expect("a line that says what could not be read");
    assert!(
        line.contains("cannot be said"),
        "the line says the comparison could not be made: {line}"
    );
    assert!(
        line.contains(slot.display().to_string().as_str()),
        "the line names the slot whose path could not be read: {line}"
    );
    remove(root.as_path());
}

/// What:
///  A record that names no slot identity is reported the same way,
///  because there is no object to compare the path with.
/// Why:
///  A record at an early phase holds no identity yet,
///  and a comparison against nothing would answer "still the same tree",
///  and hide the blindness it was asked about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { root, slot } = aScene('finish-watches-no-identity'); expect(theLineAboutTheWatches(slot, undefined)).toContain('cannot be said'); remove(root);
/// ```
#[test]
fn a_record_that_names_no_slot_identity_says_that_the_watches_cannot_be_judged() {
    let (root, slot, _mounted, _recorded) = a_scene("finish-watches-no-identity");
    let line: String = the_line_about_the_watches(slot.as_path(), None)
        .expect("a line that says no identity was recorded");
    assert!(
        line.contains("cannot be said"),
        "the line says the comparison could not be made: {line}"
    );
    assert!(
        line.contains(slot.display().to_string().as_str()),
        "the line names the slot whose record holds no identity: {line}"
    );
    remove(root.as_path());
}

/// What:
///  The line a file is asked for,
///  its comment lines left out,
///  joined into one text with no whitespace at all.
/// Why:
///  A control over a file's shape must not read the words a doc comment spends on it,
///  and `rustfmt` breaks one call over other lines in this crate,
///  which a comparison of positions would otherwise count as another call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const codeOnly = (text) => text.split('\n').filter((line) => !line.trimStart().startsWith('//')).join('\n').split(/\s+/).join('')
/// ```
fn the_code_of_a_file(text: &str) -> String {
    let mut code: Vec<&str> = Vec::new();
    for line in text.lines() {
        if line.trim_start().starts_with("//") {
            continue;
        }
        code.push(line);
    }
    let joined: String = code.join("\n");
    let words: Vec<&str> = joined.split_whitespace().collect();
    return words.join("");
}

/// What:
///  The add's finish says the line after it repaired the worktree,
///  and before it writes the record's last phase,
///  and nothing of the line can end the add.
/// Why:
///  The fill is verified by then,
///  and the slot shows the tree the fill left,
///  which is the only moment the two objects can be compared.
///  The add's status and its records are the fill's and the record's own:
///  the comparison answers a line and never a refusal,
///  and a body that propagated one would end an add whose records name a phase it never wrote.
///  The file is read rather than run because the finish needs a pool,
///  a claim and a record home this host cannot give it,
///  and because the claim is about where the call stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const code = theCodeOfAFile(read('add_route_run_end.rs'));
/// const call = code.indexOf('=the_line_about_the_watches(');
/// expect(code.indexOf('repair_copied_folder(')).toBeLessThan(call);
/// expect(call).toBeLessThan(code.indexOf('record.phase=Phase::Filled'));
/// expect(code.slice(call, code.indexOf(';', call))).not.toContain('?');
/// expect(code).toContain('->Option<String>');
/// ```
#[test]
fn the_finish_says_the_line_after_the_repair_and_never_fails_the_add_for_it() {
    let code: String = the_code_of_a_file(include_str!("add_route_run_end.rs"));
    let call: usize = code
        .find("=the_line_about_the_watches(")
        .expect("the finish asks the comparison for its line");
    let repair: usize = code
        .find("repair_the_worktree(steps)")
        .expect("the finish supplies package repair to the hand-over");
    assert!(
        code.contains("repair_copied_folder("),
        "the callback must invoke the package repair"
    );
    let phase: usize = code
        .find("record.phase=Phase::Filled")
        .expect("the finish writes the record's last phase");
    assert!(
        repair < call,
        "the comparison stands after the repair, so a person reads it beside the repaired worktree"
    );
    assert!(
        call < phase,
        "the comparison stands before the record's last phase, so the add's records are the same with or without it"
    );
    let statement: &str = &code[call..];
    let end: usize = statement.find(';').expect("the call is one statement");
    assert!(
        !statement[..end].contains('?'),
        "the line cannot end the add, because the finish propagates nothing from it: {}",
        &statement[..end]
    );
    assert!(
        code.contains("->Option<String>"),
        "the comparison answers a line for the person and no refusal, so a run of it cannot change the add's status"
    );
}

/// What:
///  The finish waits for the unmount thread the capture read started,
///  and prepares and asks a fallback unmount beside the repair only when no such thread ran.
/// Why:
///  The ordinary add starts the unmount as soon as the capture is read,
///  so the finish only joins that thread
///  after its repair;
///  a resumed add or an add that could not start the unmount still asks it beside the repair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(code).toContain('unmount_started.take()');
/// expect(code).toContain('push_the_unmount_answer(steps,started.join())');
/// expect(code).toContain('run_beside_caller((UnmountOnItsOwnThread{');
/// ```
#[test]
fn the_finish_waits_for_the_unmount_started_beside_the_fill() {
    let code: String = the_code_of_a_file(include_str!("add_route_run_end.rs"));
    let started: usize = code
        .find("unmount_started.take()")
        .expect("the finish takes the unmount thread the capture read started");
    let joined: usize = code
        .find("push_the_unmount_answer(steps,started.join())")
        .expect("the finish waits for that thread's answer and records its line");
    let repair: usize = code
        .find("repair_the_worktree(steps)")
        .expect("the finish supplies package repair to the hand-over");
    let watch: usize = code
        .find("the_line_about_the_watches(steps.route.destination.as_path(),record.slot_identity)")
        .expect("the finish still asks the watches comparison for its line");
    let phase: usize = code
        .find("record.phase=Phase::Filled")
        .expect("the finish writes the record's last phase");
    assert!(
        repair < started && started < joined && joined < watch && watch < phase,
        "the repair runs on the calling thread while the unmount thread settles, and both answer before the watches line and the filled record"
    );
    assert!(
        code.contains("ask_the_unmount_on_its_own_thread"),
        "the thread asks the helper for the unmount the capture read prepared"
    );
}

/// What:
///  The finish prepares its fallback unmount before starting another thread,
///  asks it beside the repair,
///  and records the line before the filled phase.
/// Why:
///  An add that did not start the unmount as soon as its capture was read still runs it beside the repair,
///  and a request the proofs refuse ends the add before any repair writes into the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(code.indexOf('prepare_origin_snapshot_unmount(')).toBeLessThan(code.indexOf('run_beside_caller('));
/// expect(code.slice(prepare, beside)).toContain('?;');
/// expect(code).toContain('ask_the_unmount_on_its_own_thread');
/// ```
#[test]
fn the_finish_prepares_its_fallback_unmount_before_the_repair_and_waits_for_both() {
    let code: String = the_code_of_a_file(include_str!("add_route_run_end.rs"));
    let prepare: usize = code
        .find("prepare_origin_snapshot_unmount(")
        .expect("the finish forms the fallback unmount request before starting the repair");
    let beside: usize = code
        .find("run_beside_caller(")
        .expect("the fallback unmount is asked on a scoped thread beside the repair");
    assert!(
        code[beside..].starts_with("run_beside_caller((UnmountOnItsOwnThread{"),
        "the other thread takes the unmount and the calling thread the repair, because the add's timing record keeps only the steps of the calling thread"
    );
    assert!(
        prepare < beside,
        "the fallback unmount request is formed before the repair starts, so its refusal leaves the worktree unwritten"
    );
    assert!(
        code[prepare..beside].contains("?;") || code[prepare..beside].contains("?,"),
        "the prepared unmount is checked with the question mark that stops the add before the repair runs"
    );
    assert!(
        code.contains("ask_the_unmount_on_its_own_thread"),
        "the thread beside the repair asks the helper for the unmount the finish prepared"
    );
}

/// What:
///  The finish starts an unmount only when no unmount thread ran,
///  the attempt left one pending and the mount folder still stands.
/// Why:
///  A resumed add or an add with no mounted snapshot asked no unmount for the fill and must ask none now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(code).toContain('ifunmount_started.is_none()&&unmount_pending&&origin_snapshot_mount_path(record.nonce.as_str()).is_dir()');
/// ```
#[test]
fn the_finish_asks_no_unmount_when_the_attempt_left_none_pending() {
    let code: String = the_code_of_a_file(include_str!("add_route_run_end.rs"));
    assert!(
        code.contains(
            "ifunmount_started.is_none()&&unmount_pending&&origin_snapshot_mount_path(record.nonce.as_str()).is_dir()"
        ),
        "the finish prepares a fallback unmount only when no unmount thread ran and the mount folder still stands"
    );
}
