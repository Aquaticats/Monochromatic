//! Control that a look while a reference lock stands creates no index lock and goes on to no other step.
use super::*;
use super::support_tests::*;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::Wake;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::Held;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use tokio::sync::mpsc::{
    UnboundedReceiver,
    UnboundedSender,
};

#[test]
fn while_a_reference_lock_stands_no_look_creates_the_index_lock() {
    let (root, repo, context) = world("held-service-ref-lock");
    let _held: Held = hold_a_commit(&context, repo.as_path(), 1, FIRST, HELD_ONE, "held one");
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    std::fs::write(lock.as_path(), b"").expect("the reference lock");
    let index_lock: PathBuf = repo.join(".git/index.lock");
    let (sender, _receiver): (UnboundedSender<Wake>, UnboundedReceiver<Wake>) =
        tokio::sync::mpsc::unbounded_channel();
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let mut counted: bool = false;
    let mut service: HeldService = HeldService::at_start(&[]);
    let first: HeldWait = service.look(
        &context,
        None,
        Some(repo.join(".git").as_path()),
        &sender,
        &busy,
        &mut counted,
    );
    assert!(first.has_waiting);
    // A settlement goes past this point only to take the index lock.
    let went_on: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let seen: Rc<Cell<bool>> = Rc::clone(&went_on);
    hooks::set(
        "held-after-readiness",
        Rc::new(move || {
            seen.set(true);
        }),
    );
    for _ in 0..50 {
        service.grow(true);
        service.pause_due();
        let _looked: HeldWait = service.look(
            &context,
            None,
            Some(repo.join(".git").as_path()),
            &sender,
            &busy,
            &mut counted,
        );
        assert!(
            !index_lock.exists(),
            "a look while the reference lock stands creates no index lock"
        );
    }
    hooks::clear();
    assert!(
        !went_on.get(),
        "no look goes on to take the index lock while the reference lock stands"
    );
    assert!(lock.exists(), "the reference lock is left where it is");
    remove(root.as_path());
}
