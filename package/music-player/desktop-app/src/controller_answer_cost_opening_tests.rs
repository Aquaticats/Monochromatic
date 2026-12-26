//! Tests that opening a library or handing back kept records answers without waiting on an old worker.

/// Import the parent test module's helpers and imports.
use super::*;

/// Open a library in a fresh tree with the given hooks and wait for the opening answer.
fn open_with(
    tree: &TempTree,
    hooks: DesktopTestHooks,
) -> (MusicFolderLibrary, OpenRequest) {
    let root = tree.path("library");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("library");
    std::fs::create_dir_all(&home).expect("home");
    let request = OpenRequest {
        saved_folder: None,
        opened_folder: root,
        app_folder: tree.path("app"),
        home_folder: home,
        identity: crate::peakcache::cache_identity(),
    };
    let library = MusicFolderLibrary::open_with_hooks(
        request.clone(),
        std::thread::current(),
        Arc::new(hooks),
        None,
    );
    assert!(matches!(
        next_event(&library),
        MusicFolderEvent::Opened(Ok(_))
    ));
    return (library, request);
}

#[test]
fn an_unwritable_folder_hands_back_each_waiting_record_once() {
    let tree = TempTree::new("answer-kept");
    let (library, _request) = open_with(
        &tree,
        DesktopTestHooks {
            on_open_read: None,
            before_append: Some(Box::new(|_| {
                return Err(std::io::ErrorKind::PermissionDenied.into());
            })),
            before_new_file: Some(Box::new(|_| {
                return Err(std::io::ErrorKind::PermissionDenied.into());
            })),
            on_cache_operation: None,
        },
    );
    let kept_after_look = |files: Vec<ObservedFile>| {
        library
            .look(
                FolderLook {
                    opened_folder: Vec::new(),
                    files,
                    ended_without_error: true,
                },
                1,
            )
            .expect("look");
        let MusicFolderEvent::Looked(Ok(answer)) = next_event(&library) else {
            panic!("the look was not answered");
        };
        let flush = answer.flush.expect("a flush");
        assert!(flush.failure.is_some());
        return flush.kept.len();
    };
    assert_eq!(kept_after_look(vec![made_up(1), made_up(2)]), 2);
    assert_eq!(kept_after_look(vec![made_up(1), made_up(2), made_up(3)]), 1);
}

#[test]
fn the_next_library_opens_without_making_the_caller_wait_for_the_old_one() {
    let tree = TempTree::new("answer-old-worker");
    let (entered_tx, entered_rx) = std::sync::mpsc::channel::<()>();
    let (release_tx, release_rx) = std::sync::mpsc::channel::<()>();
    let release_guard = Arc::new(Mutex::new(release_rx));
    let finished = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let finished_in_hook = Arc::clone(&finished);
    let (previous, request) = open_with(
        &tree,
        DesktopTestHooks {
            on_open_read: None,
            before_append: None,
            before_new_file: Some(Box::new(move |_| {
                let _ = entered_tx.send(());
                let _ = release_guard.lock().expect("release lock").recv();
                finished_in_hook.store(true, std::sync::atomic::Ordering::SeqCst);
                return Ok(());
            })),
            on_cache_operation: None,
        },
    );
    previous
        .look(
            FolderLook {
                opened_folder: Vec::new(),
                files: vec![made_up(1)],
                ended_without_error: true,
            },
            1,
        )
        .expect("look");
    assert!(
        entered_rx
            .recv_timeout(crate::time_limits_for_tests::A_HANG)
            .is_ok(),
        "the old worker reached its slow write"
    );
    let timed_out = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let flag = Arc::clone(&timed_out);
    let escape = release_tx.clone();
    let (stop_tx, stop_rx) = std::sync::mpsc::channel::<()>();
    let guard = std::thread::spawn(move || {
        if stop_rx
            .recv_timeout(crate::time_limits_for_tests::A_HANG)
            .is_err()
        {
            flag.store(true, std::sync::atomic::Ordering::SeqCst);
            let _ = escape.send(());
        }
    });
    let closed_on = previous.closing_thread_in_a_test();
    let next = MusicFolderLibrary::open_after(request, std::thread::current(), Some(previous));
    let opened = next_event(&next);
    let still_held = !finished.load(std::sync::atomic::Ordering::SeqCst);
    let dropped_by = *closed_on
        .lock()
        .expect("the closing thread cell is readable");
    let _ = stop_tx.send(());
    guard.join().expect("the guard thread finishes");
    assert!(
        !timed_out.load(std::sync::atomic::Ordering::SeqCst),
        "opening the next library waited for the old worker's write"
    );
    assert!(
        still_held,
        "the old worker's write was still held when the next library opened"
    );
    assert!(
        matches!(dropped_by, Some(id) if id != std::thread::current().id()),
        "the caller thread dropped the old worker instead of another thread"
    );
    release_tx.send(()).expect("the old worker's write waits");
    assert!(matches!(opened, MusicFolderEvent::Opened(Ok(_))));
}
