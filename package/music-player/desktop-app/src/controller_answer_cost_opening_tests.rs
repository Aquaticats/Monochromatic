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
    let (previous, request) = open_with(
        &tree,
        DesktopTestHooks {
            on_open_read: None,
            before_append: None,
            before_new_file: Some(Box::new(|_| {
                std::thread::sleep(Duration::from_secs(2));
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
    // The old worker is now inside its slow write, or on its way there.
    let started = Instant::now();
    let next = MusicFolderLibrary::open_after(request, std::thread::current(), Some(previous));
    let waited = started.elapsed();
    // Dropping the old worker on this thread would take its whole bounded wait, a quarter of a second.
    assert!(
        waited < Duration::from_millis(150),
        "the caller waited {waited:?}"
    );
    assert!(matches!(next_event(&next), MusicFolderEvent::Opened(Ok(_))));
}
