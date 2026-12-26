//! The warning about a folder that cannot be written follows what a write really did.

use super::*;
use crate::command::Update;

/// A folder with a complete library,
/// and a controller that records whether each warning update said something.
/// `refused` is the switch that refuses the listening writes.
fn controller_over_a_complete_library(
    tag: &str,
    refused: &Arc<AtomicBool>,
) -> (
    TempTree,
    PathBuf,
    Controller,
    Arc<std::sync::Mutex<Vec<bool>>>,
) {
    crate::session::disposable_session_path();
    let tree = TempTree::new(tag);
    let (root, app, home) = (tree.path("library"), tree.path("app"), tree.path("home"));
    put_fixture(&root.join("a.flac"), "tone.flac");
    write_long_wav(&root.join("b.wav"), 30);
    std::fs::create_dir_all(&home).expect("the home folder");
    seed_library(&root, &app, &home, &["a.flac", "b.wav"], None);
    let notices: Arc<std::sync::Mutex<Vec<bool>>> = Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink = Arc::clone(&notices);
    let mut controller = Controller::new(
        Box::new(move |update| {
            if let Update::FolderWriteNotice(view) = update {
                sink.lock().expect("the notices").push(view.is_some());
            }
        }),
        None,
        CacheHandle::open_degraded(),
    );
    controller.music_folder_test_paths = Some((app, home));
    let (append_flag, new_flag) = (Arc::clone(refused), Arc::clone(refused));
    let answer = |flag: &AtomicBool, path: &Path| {
        if flag.load(Ordering::SeqCst) && path.to_string_lossy().contains("listening") {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "stand-in",
            ));
        }
        return Ok(());
    };
    controller.music_folder_test_hooks = Some(Arc::new(DesktopTestHooks {
        on_open_read: None,
        before_append: Some(Box::new(move |path| return answer(&append_flag, path))),
        before_new_file: Some(Box::new(move |path| return answer(&new_flag, path))),
        on_cache_operation: None,
    }));
    return (tree, root, controller, notices);
}

#[test]
fn a_listening_write_that_fails_warns_and_one_that_works_clears_the_warning() {
    let refused = Arc::new(AtomicBool::new(true));
    let (_tree, root, mut controller, notices) =
        controller_over_a_complete_library("warn-listening", &refused);
    controller.handle_command(Command::OpenRoot {
        root: root.clone(),
        select: Some(root.join("b.wav")),
        play: false,
    });
    wait_until(
        &mut controller,
        |state| return state.source.is_some() && state.music_folder_start.integrated_looks > 0,
        "the track",
    );
    controller.handle_command(Command::Seek(12.0));
    controller.handle_command(Command::WindowLostFront);
    wait_until(
        &mut controller,
        |state| return state.music_folder_start.folder_writable == Some(false),
        "the refusal",
    );
    assert_eq!(
        notices.lock().expect("the notices").last(),
        Some(&true),
        "the warning is shown"
    );
    refused.store(false, Ordering::SeqCst);
    controller.handle_command(Command::Seek(14.0));
    controller.handle_command(Command::WindowLostFront);
    wait_until(
        &mut controller,
        |state| return state.music_folder_start.folder_writable == Some(true),
        "a write that worked",
    );
    assert_eq!(
        notices.lock().expect("the notices").last(),
        Some(&false),
        "the warning is gone"
    );
}

#[test]
fn an_opening_that_writes_nothing_says_nothing_about_the_folder_and_lets_measuring_begin() {
    let refused = Arc::new(AtomicBool::new(false));
    let (_tree, root, mut controller, notices) =
        controller_over_a_complete_library("warn-empty-flush", &refused);
    controller.handle_command(Command::OpenRoot {
        root: root.clone(),
        select: None,
        play: false,
    });
    wait_until(
        &mut controller,
        |state| return state.music_folder_start.integrated_looks > 0,
        "the look",
    );
    assert_eq!(
        *notices.lock().expect("the notices"),
        Vec::<bool>::new(),
        "no write, so no word"
    );
    assert!(
        controller.music_folder_start.folder_writable.is_some(),
        "measuring does not wait for a write"
    );
}
