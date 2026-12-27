//! Tests through the engine of a saved folder that hangs,
//! is away and comes back,
//! or is away while another folder is chosen,
//! each with the session file before and after

/// Import the engine and its messages.
use crate::command::{
    Command,
    PlaybackMode,
    Update,
};
/// Import the engine.
use crate::engine::Engine;
/// Import the cache handle that needs no keystore.
use crate::peakcache::CacheHandle;
/// Import the session record.
use crate::session::Session;
/// Import what a look finds.
use crate::waiting_for_a_folder::Looked;
/// Import the hang limit a wait for another thread gives up after.
use monochromatic_waiting_in_tests::A_HANG;
/// Import the owned path type.
use std::path::PathBuf;
/// Import the lock around the gate the default folder's finder waits at.
use std::sync::Mutex;
/// Import the flag that says the finder was let go.
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// Import the channel that collects updates.
use std::sync::mpsc::{
    self,
    Receiver,
};
/// Import the clock.
use std::time::{
    Duration,
    Instant,
};

/// A fresh scratch folder.
/// The look at one path named on the command line.
fn look_at_named_path(path: &std::path::Path) -> Looked {
    return crate::named_paths::look_at_named_paths(&[path.to_path_buf()]);
}

fn scratch(label: &str) -> PathBuf {
    let root: PathBuf = crate::test_scratch::scratch_root().join(format!(
        "mp_away_{label}_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("the clock is after the Unix epoch")
            .as_nanos()
    ));
    std::fs::create_dir_all(&root).expect("the scratch folder is created");
    return root;
}

/// Put one audio file into `folder`,
/// creating it.
fn put_track(folder: &std::path::Path) {
    std::fs::create_dir_all(folder).expect("the folder is created");
    let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    // The 1.2 s fixture: the saved place of 1.0 s lies inside it, and a place past a track's end restores as its start.
    std::fs::copy(
        manifest.join("fixture").join("seek.flac"),
        folder.join("tone.flac"),
    )
    .expect("the fixture track is copied");
}

/// Write the session a last run left:
/// a folder,
/// a track,
/// a position and a mode.
fn session_before(root: &std::path::Path) -> Session {
    crate::session::disposable_session_path();
    let before = Session {
        source_root: Some(root.to_path_buf()),
        last_place: Some(crate::session::PlaceByHash {
            track: crate::session::hash_of_a_track(b"tone.flac"),
            position_secs: 1.0,
            written_at_nanos: 1,
        }),
        position_secs: 1.0,
        position_written_at_nanos: Some(1),
        playback_mode: PlaybackMode::Repeat,
        ..Session::default()
    };
    before.save().expect("the session before is written");
    return before;
}

/// An engine without sound whose updates arrive on a channel.
fn engine() -> (Engine, Receiver<Update>) {
    let (out, updates) = mpsc::channel::<Update>();
    let engine = Engine::spawn_with_cache_and_audio(
        move |update| {
            let _ = out.send(update);
        },
        CacheHandle::open_degraded(),
        |_worker| {
            return Err(crate::error::PlayerError::Audio(
                "no device in this test".to_string(),
            ));
        },
    );
    return (engine, updates);
}

/// The start a saved session asks for.
fn start(
    engine: &Engine,
    session: &Session,
) {
    engine.send(Command::RestoreWhenThere {
        root: session.source_root.clone().expect("a saved folder"),
        position: session.position_secs,
        playback_mode: session.playback_mode,
    });
}

/// Wait for an update that `wanted` accepts,
/// until the wait counts as a hang.
fn wait_for(
    updates: &Receiver<Update>,
    wanted: impl Fn(&Update) -> bool,
) -> Update {
    let deadline = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    let mut others: Vec<String> = Vec::new();
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        let update = match updates.recv_timeout(left) {
            Ok(update) => update,
            Err(error) => panic!("the wanted update did not arrive ({error}); got {others:?}"),
        };
        if wanted(&update) {
            return update;
        }
        others.push(match update {
            Update::NowPlaying {
                index,
                name,
                ..
            } => format!("NowPlaying {index:?} {name}"),
            Update::Playing(on) => format!("Playing {on}"),
            Update::Queue(names) => format!("Queue {names:?}"),
            Update::Reading {
                name,
            } => format!("Reading {name}"),
            Update::SourceRoot(name) => format!("SourceRoot {name:?}"),
            Update::FolderAway {
                name,
                answering,
            } => format!("FolderAway {name} {answering}"),
            Update::FolderDenied {
                name,
            } => format!("FolderDenied {name}"),
            _ => "other".to_string(),
        });
    }
}

/// Whether the update says the folder is away.
fn says_away(update: &Update) -> bool {
    return matches!(
        update,
        Update::FolderAway {
            answering: true,
            ..
        }
    );
}

#[test]
fn a_quit_while_the_folder_is_away_leaves_the_session_as_it_was() {
    let root = scratch("kept").join("Music");
    let before = session_before(&root);
    let (engine, updates) = engine();
    start(&engine, &before);
    wait_for(&updates, says_away);
    engine.quit();
    let after = Session::load();
    assert_eq!(after, before);
}

#[test]
fn a_folder_that_comes_back_opens_paused_at_its_track() {
    let root = scratch("returns").join("Music");
    let before = session_before(&root);
    let (engine, updates) = engine();
    start(&engine, &before);
    wait_for(&updates, says_away);
    put_track(&root);
    wait_for(&updates, |update| {
        return matches!(
            update,
            Update::NowPlaying {
                index: Some(0),
                ..
            }
        );
    });
    wait_for(&updates, |update| matches!(update, Update::Playing(false)));
    engine.quit();
    let after = Session::load();
    assert_eq!(after.source_root, Some(root));
    assert_eq!(after.position_secs, 1.0, "the saved position was sought");
    assert_eq!(after.playback_mode, PlaybackMode::Repeat);
}

#[test]
fn another_folder_chosen_while_one_is_away_is_saved_and_the_first_never_opens() {
    let base = scratch("chosen");
    let away = base.join("Music");
    let other = base.join("Other");
    put_track(&other);
    let before = session_before(&away);
    let (engine, updates) = engine();
    start(&engine, &before);
    wait_for(&updates, says_away);
    engine.send(Command::OpenRoot {
        root: other.clone(),
        select: None,
        play: false,
    });
    wait_for(&updates, |update| matches!(update, Update::Queue(_)));
    put_track(&away);
    // Longer than the rest between two looks, so a wait still running would have opened it.
    std::thread::sleep(crate::waiting_for_a_folder::LOOK_AGAIN_AFTER + Duration::from_millis(500));
    assert!(
        updates
            .try_iter()
            .all(|update| return !matches!(update, Update::Reading { name } if name == "Music")),
        "the folder that was waited for is not opened any more"
    );
    engine.quit();
    assert_eq!(Session::load().source_root, Some(other));
}

#[test]
fn a_denied_saved_folder_is_said_to_be_denied_and_opens_once_it_may_be_read() {
    if crate::drive_answer::tests::rights_cannot_be_taken_away() {
        return;
    }
    let root = scratch("denied").join("Music");
    put_track(&root);
    let before = session_before(&root);
    let locked = crate::drive_answer::tests::Locked::new(&root);
    let (engine, updates) = engine();
    start(&engine, &before);
    wait_for(
        &updates,
        |update| matches!(update, Update::FolderDenied { name } if name == "Music"),
    );
    drop(locked);
    wait_for(&updates, |update| {
        return matches!(
            update,
            Update::NowPlaying {
                index: Some(0),
                ..
            }
        );
    });
    engine.quit();
    assert_eq!(
        Session::load().position_secs,
        1.0,
        "the saved position was sought"
    );
}

#[test]
fn a_chosen_folder_that_is_denied_is_said_to_be_denied_and_opens_once_it_may_be_read() {
    if crate::drive_answer::tests::rights_cannot_be_taken_away() {
        return;
    }
    crate::session::disposable_session_path();
    let root = scratch("chosen_denied").join("Music");
    put_track(&root);
    let locked = crate::drive_answer::tests::Locked::new(&root);
    let (engine, updates) = engine();
    engine.send(Command::OpenRoot {
        root: root.clone(),
        select: None,
        play: false,
    });
    let told = |update: &Update| {
        return matches!(
            update,
            Update::Unplayable(_) | Update::FolderWriteNotice(Some(_))
        );
    };
    wait_for(&updates, |update| {
        assert!(!told(update), "a denial is told by the window alone");
        return matches!(update, Update::FolderDenied { name } if name == "Music");
    });
    // Longer than the rest between two looks, so anything the denied opening leads to has happened.
    std::thread::sleep(crate::waiting_for_a_folder::LOOK_AGAIN_AFTER + Duration::from_millis(500));
    assert!(
        !updates.try_iter().any(|update| return told(&update)),
        "and nothing follows"
    );
    drop(locked);
    wait_for(
        &updates,
        |update| matches!(update, Update::Queue(names) if names.len() == 1),
    );
    engine.quit();
}

// A named path that is not a file that is there never opens the folder above it.
#[test]
fn a_named_path_opens_the_folder_above_only_for_a_file_that_is_there() {
    let base = scratch("named");
    let music = base.join("Music");
    put_track(&music);
    assert_eq!(
        look_at_named_path(&music.join("tone.flac")),
        Looked::Found {
            root: music.clone(),
            select: Some(music.join("tone.flac"))
        }
    );
    assert_eq!(
        look_at_named_path(&music),
        Looked::Found {
            root: music.clone(),
            select: None
        }
    );
    assert_eq!(
        look_at_named_path(&base.join("Drive")),
        Looked::Away,
        "a drive that is gone"
    );
    assert_eq!(
        look_at_named_path(&music.join("gone.flac")),
        Looked::Away,
        "a missing file in a folder"
    );
}

#[test]
fn a_named_path_the_system_denies_is_denied_and_nothing_above_it_is_opened() {
    if crate::drive_answer::tests::rights_cannot_be_taken_away() {
        return;
    }
    let base = scratch("named_denied");
    let drive = base.join("Drive");
    put_track(&drive);
    let _locked = crate::drive_answer::tests::Locked::new(&drive);
    assert_eq!(
        look_at_named_path(&drive),
        Looked::Denied,
        "the folder itself"
    );
    assert_eq!(
        look_at_named_path(&drive.join("tone.flac")),
        Looked::Denied,
        "a file behind the denial"
    );
    // A folder that lists and may not be searched: asking what is in it is refused, while it could be opened
    // itself. This is what a denied drive looks like from the folder above it. Windows has no such folder.
    #[cfg(unix)]
    {
        let above = base.join("Volumes");
        put_track(&above.join("Stick"));
        let _listed_only = crate::drive_answer::tests::Locked::without_search(&above);
        assert_eq!(
            look_at_named_path(&above.join("Stick")),
            Looked::Denied,
            "not taken for a file in the folder above"
        );
    }
}

// The whole way from the command: the path is waited for under its own name, and its folder is not listed.
#[test]
fn a_named_drive_that_is_gone_is_waited_for_under_its_own_name() {
    crate::session::disposable_session_path();
    let base = scratch("named_gone");
    put_track(&base.join("Other"));
    let (engine, updates) = engine();
    engine.send(Command::OpenNamed {
        paths: vec![base.join("Drive")],
        start_playing: false,
        auto_play: false,
        playback_mode: PlaybackMode::InOrder,
    });
    wait_for(&updates, |update| {
        assert!(
            !matches!(update, Update::Queue(_) | Update::Reading { .. }),
            "nothing is read"
        );
        return matches!(update, Update::FolderAway { name, answering: true } if name == "Drive");
    });
    engine.quit();
}

#[test]
fn a_folder_that_does_not_answer_is_said_to_be_not_answering() {
    crate::session::disposable_session_path();
    let (engine, updates) = engine();
    let (let_go, waited) = mpsc::channel::<()>();
    *DEFAULT_FOLDER_FINDS_UPON.lock().expect("the gate") = Some(waited);
    DEFAULT_FOLDER_FIND_RETURNED.store(false, Ordering::Release);
    engine.send(Command::RestoreDefault {
        find: a_default_folder_found_never_answers_until_let_go,
        playback_mode: PlaybackMode::InOrder,
    });
    let update = wait_for(&updates, |update| {
        return matches!(update, Update::FolderAway { .. });
    });
    assert!(
        matches!(
            update,
            Update::FolderAway {
                answering: false,
                ..
            }
        ),
        "the folder that does not answer was told as answering"
    );
    engine.quit();
    assert!(
        !DEFAULT_FOLDER_FIND_RETURNED.load(Ordering::Acquire),
        "the quit does not wait for the look"
    );
    drop(let_go);
    drop(engine);
}

/// The gate the finder of the system's default folder waits at,
/// put there by the test of a folder that does not answer.
static DEFAULT_FOLDER_FINDS_UPON: Mutex<Option<Receiver<()>>> = Mutex::new(None);

/// Whether the finder of the system's default folder has returned,
/// set once the test lets it go.
static DEFAULT_FOLDER_FIND_RETURNED: AtomicBool = AtomicBool::new(false);

/// Give the drive's answer only once the test lets it go,
/// as a drive that does not answer does.
fn a_default_folder_found_never_answers_until_let_go() -> Option<std::path::PathBuf> {
    if let Some(waited) = DEFAULT_FOLDER_FINDS_UPON.lock().expect("the gate").take() {
        // A quit that waits for this look ends at A_HANG instead of hanging the test for ever.
        let _ = waited.recv_timeout(A_HANG);
    }
    DEFAULT_FOLDER_FIND_RETURNED.store(true, Ordering::Release);
    return None;
}

#[test]
fn a_quit_while_the_saved_track_is_not_yet_found_keeps_the_position() {
    let root = scratch("searching");
    let stored = Session {
        position_secs: 41.0,
        ..session_before(&root)
    };
    let mut controller = crate::controller::Controller::new(
        Box::new(|_update| {}),
        None,
        CacheHandle::open_degraded(),
    );
    controller.source_root = Some(root.clone());
    let next = Session {
        position_secs: 0.0,
        ..stored.clone()
    };
    let kept = controller.keeping_what_is_not_known(stored, next);
    assert_eq!(kept.position_secs, 41.0);
}

/// The record a last run left about the drive of `root`,
/// with no identity:
/// the mark alone decides,
/// on the real mounts of this computer.
fn remember_drive(
    root: &std::path::Path,
    below_of: &std::path::Path,
    mark: Option<&str>,
) {
    use crate::drive_of_the_folder::Drives;
    let mounts = crate::drive_of_the_folder::ThisComputer.mounts();
    crate::drive_of_the_folder::store(
        &crate::identity::config_dir().expect("the test profile"),
        &crate::drive_of_the_folder::Remembered {
            folder: root.to_path_buf(),
            below_mount: crate::drive_of_the_folder::below_mount(&mounts, below_of),
            mark: mark.map(str::to_string),
            ..crate::drive_of_the_folder::Remembered::default()
        },
    );
}

#[test]
fn a_folder_back_under_another_path_opens_at_its_saved_place() {
    let base = scratch("moved");
    let before_path = base.join("gone").join("Music");
    let now = base.join("back").join("Music");
    put_track(&now);
    let mark = crate::drive_of_the_folder::ensure_mark(
        &now.join(crate::music_folder_cache::CACHE_FOLDER_NAME),
    )
    .expect("a mark");
    let now_real = std::fs::canonicalize(&now).expect("the folder resolves");
    let before = session_before(&before_path);
    remember_drive(&before_path, &now_real, Some(&mark));
    let (engine, updates) = engine();
    start(&engine, &before);
    wait_for(&updates, |update| {
        return matches!(
            update,
            Update::NowPlaying {
                index: Some(0),
                ..
            }
        );
    });
    wait_for(&updates, |update| matches!(update, Update::Playing(false)));
    engine.quit();
    let after = Session::load();
    let found: PathBuf = crate::drive_of_the_folder::without_the_long_form(now_real);
    assert_eq!(
        after.source_root,
        Some(found),
        "the session follows the drive"
    );
    assert_eq!(after.position_secs, 1.0, "the saved position was sought");
}

/// Give `root` a mark that is not the remembered one.
fn mark_of_another(root: &std::path::Path) -> PathBuf {
    let hidden = root.join(crate::music_folder_cache::CACHE_FOLDER_NAME);
    std::fs::create_dir_all(&hidden).expect("the hidden folder");
    let mark = hidden.join(crate::drive_of_the_folder::MARK_FILE_NAME);
    std::fs::write(&mark, "ffffffffffffffffffffffffffffffff\n").expect("the mark");
    return mark;
}

#[test]
fn another_folder_at_the_saved_path_is_not_opened_and_nothing_is_written_into_it() {
    let root = scratch("another-drive").join("Music");
    put_track(&root);
    let mark = mark_of_another(&root);
    let before = session_before(&root);
    remember_drive(&root, &root, Some("0123456789abcdef0123456789abcdef"));
    let (engine, updates) = engine();
    start(&engine, &before);
    wait_for(&updates, says_away);
    engine.quit();
    assert_eq!(Session::load(), before);
    assert_eq!(
        std::fs::read_to_string(mark).expect("the mark"),
        "ffffffffffffffffffffffffffffffff\n"
    );
    let hidden =
        std::fs::read_dir(root.join(crate::music_folder_cache::CACHE_FOLDER_NAME)).expect("listed");
    assert_eq!(hidden.count(), 1, "nothing was written beside it");
}

/// No mark was ever saved,
/// and nothing lasting:
/// a share that cannot be written.
#[test]
fn a_folder_with_nothing_to_compare_opens_as_it_did() {
    let root = scratch("nothing-to-compare").join("Music");
    put_track(&root);
    let before = session_before(&root);
    remember_drive(&root, &root, None);
    let (engine, updates) = engine();
    start(&engine, &before);
    wait_for(&updates, |update| {
        return matches!(
            update,
            Update::NowPlaying {
                index: Some(0),
                ..
            }
        );
    });
    engine.quit();
    assert_eq!(Session::load().source_root, Some(root));
}

/// The hidden folder was deleted:
/// the folder opens at its place.
/// That a new mark is written at the open is the library worker's part,
/// tested where it runs.
#[test]
fn a_folder_whose_mark_is_gone_opens() {
    let root = scratch("mark-gone").join("Music");
    put_track(&root);
    let before = session_before(&root);
    remember_drive(&root, &root, Some("0123456789abcdef0123456789abcdef"));
    let (engine, updates) = engine();
    start(&engine, &before);
    wait_for(&updates, |update| {
        return matches!(
            update,
            Update::NowPlaying {
                index: Some(0),
                ..
            }
        );
    });
    engine.quit();
    assert_eq!(Session::load().position_secs, 1.0);
}

#[test]
fn the_session_takes_the_new_path_before_the_restore_reads_it() {
    let base = scratch("followed");
    let before_path = base.join("gone").join("Music");
    let now = base.join("back").join("Music");
    put_track(&now);
    let mark = crate::drive_of_the_folder::ensure_mark(
        &now.join(crate::music_folder_cache::CACHE_FOLDER_NAME),
    )
    .expect("a mark");
    let now_real = std::fs::canonicalize(&now).expect("the folder resolves");
    let _before = session_before(&before_path);
    remember_drive(&before_path, &now_real, Some(&mark));
    let mut controller = crate::controller::Controller::new(
        Box::new(|_update| {}),
        None,
        CacheHandle::open_degraded(),
    );
    controller.restore_when_there(before_path, 1.0);
    let deadline = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    // The wait is over once the folder was found and its restore began.
    while controller.folder_wait.is_some() {
        assert!(Instant::now() < deadline, "the folder was not found");
        controller.poll_folder_wait();
        std::thread::sleep(Duration::from_millis(10));
    }
    // Nothing has saved the session since, so this is what the restore itself reads.
    let found: PathBuf = crate::drive_of_the_folder::without_the_long_form(now_real);
    assert_eq!(Session::load().source_root, Some(found));
}

#[test]
fn another_folder_at_the_path_of_the_open_one_that_went_away_is_not_taken_back() {
    let root = scratch("gone-another").join("Music");
    put_track(&root);
    let _mark = mark_of_another(&root);
    let _before = session_before(&root);
    remember_drive(&root, &root, Some("0123456789abcdef0123456789abcdef"));
    let mut controller = crate::controller::Controller::new(
        Box::new(|_update| {}),
        None,
        CacheHandle::open_degraded(),
    );
    controller.wait_for_the_folder_again(root);
    // The first look answers at once; a wait that is over after a second took the folder.
    let deadline = Instant::now() + Duration::from_secs(1);
    while Instant::now() < deadline {
        controller.poll_folder_wait();
        assert!(
            controller.folder_wait.is_some(),
            "another folder was taken back"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

// A player started with a path, as from a file manager, keeps the mode it was left with.
#[test]
fn a_named_folder_is_opened_with_the_saved_mode() {
    crate::session::disposable_session_path();
    let base = scratch("named_settings");
    put_track(&base.join("Music"));
    let (engine, updates) = engine();
    engine.send(Command::OpenNamed {
        paths: vec![base.join("Music")],
        start_playing: false,
        auto_play: false,
        playback_mode: PlaybackMode::ShuffleAll,
    });
    wait_for(&updates, |update| return matches!(update, Update::Queue(_)));
    engine.quit();
    let saved = Session::load();
    assert_eq!(saved.playback_mode, PlaybackMode::ShuffleAll);
}

/// Tests of the place while the saved song's drive gives no answer.
#[path = "controller_place_to_reach_tests.rs"]
mod place_to_reach;
