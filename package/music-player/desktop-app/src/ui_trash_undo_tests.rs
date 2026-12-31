//! Window tests of Undo after moving the playing song to the trash.
//!
//! What:
//! a real window wired to a real engine and a trash that moves files in a scratch folder,
//! driven by a real Delete key and a real click on the Undo button.
//! Why:
//! D209 says Undo chooses the playing song again at its place,
//! paused,
//! and a test of the function behind the window would miss the marked row,
//! the line under the title and the seek bar a listener meets.

use std::path::{
    Path,
    PathBuf,
};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{
    Duration,
    Instant,
};

use i_slint_backend_testing::{
    AccessibleLiveness,
    AccessibleRole,
    ElementHandle,
};
use music_player::command::{
    Command,
    Update,
};
use music_player::engine::Engine;
use music_player::keymap::ShortcutAction;
use slint::platform::{
    PointerEventButton,
    WindowEvent,
};
use slint::{
    ComponentHandle,
    LogicalPosition,
    Model,
};

use crate::AppWindow;
use crate::ui_screen::{
    read_screen,
    update_state,
};
use crate::ui_screen_view::ScreenState;
use crate::ui_test_shortcuts::press;
use crate::ui_test_support::{
    init_platform,
    settle,
};
use crate::ui_trash::{
    Trash,
    replace_trash,
};

/// How long a test waits for the engine and the trash thread to answer.
/// Why:
/// the file watcher debounces a folder change,
/// and a loaded machine can take longer than a second.
const PATIENCE: Duration = Duration::from_secs(30);

/// Seconds the playing song had reached before it was moved to the trash.
const STOPPED_AT: f64 = 4.0;

/// Length of each invented test tone in seconds.
const TONE_SECONDS: u32 = 12;

/// Sample rate of each invented test tone.
const RATE: u32 = 8_000;

/// The relative path of the song the test plays and trashes.
const SECOND: &str = "Album/02 Harbor.wav";

/// The song the trash moves are copied from,
/// in the scratch folder.
fn write_tone_wav(
    path: &Path,
    hz: f64,
) {
    let frames: u32 = RATE * TONE_SECONDS;
    let data_bytes: u32 = frames * 2;
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16_u32.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&RATE.to_le_bytes());
    bytes.extend_from_slice(&(RATE * 2).to_le_bytes());
    bytes.extend_from_slice(&2_u16.to_le_bytes());
    bytes.extend_from_slice(&16_u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_bytes.to_le_bytes());
    for n in 0..frames {
        let phase = 2.0 * std::f64::consts::PI * hz * f64::from(n) / f64::from(RATE);
        let sample = (phase.sin() * 8_000.0) as i16;
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    std::fs::write(path, bytes).expect("the test tone is written");
}

/// A trash that moves files into a scratch trash folder of its own.
/// Why:
/// the production trash is the person's own,
/// and the test needs the file to leave and come back under its control.
struct FolderTrash {
    /// Folder holding the moved files until Undo.
    folder: PathBuf,
}

impl FolderTrash {
    /// Where `path` lies in the test's trash folder.
    fn place_of(
        &self,
        path: &Path,
    ) -> PathBuf {
        let name = path.file_name().expect("a song has a file name");
        return self.folder.join(name);
    }
}

/// A trash that answers with the failure of a song in a folder chosen in the system dialog.
struct ChosenFolderTrash;

impl Trash for ChosenFolderTrash {
    /// Refuses the move with the sentence the player words for that failure.
    fn move_to_trash(
        &self,
        path: &Path,
    ) -> Result<bool, crate::ui_files::FileActionError> {
        let name = path
            .file_name()
            .expect("a song has a file name")
            .to_string_lossy()
            .into_owned();
        let failure = monochromatic_trash_and_put_back::MoveFailure::ChosenFolder;
        return Err(crate::ui_files::FileActionError::Trash(
            crate::ui_files::move_sentence(
                music_player::system_trash_name::THIS_SYSTEM,
                &name,
                &failure,
            ),
        ));
    }

    /// Nothing was moved,
    /// so there is nothing to put back.
    fn put_back(
        &self,
        path: &Path,
    ) -> Result<PathBuf, crate::ui_files::FileActionError> {
        return Ok(path.to_path_buf());
    }
}

impl Trash for FolderTrash {
    /// Move the song into the scratch trash folder.
    fn move_to_trash(
        &self,
        path: &Path,
    ) -> Result<bool, crate::ui_files::FileActionError> {
        std::fs::create_dir_all(&self.folder).expect("the trash folder is created");
        let place = self.place_of(path);
        if let Err(error) = std::fs::rename(path, &place) {
            return Err(crate::ui_files::FileActionError::Trash(error.to_string()));
        }
        // As the production move records, so the window does not report this file as removed by someone else.
        let _ = crate::ui_files::record_moved(
            path,
            monochromatic_trash_and_put_back::Trashed::without_a_way_back(path.to_path_buf()),
        );
        return Ok(true);
    }

    /// Put the song back where it lay.
    fn put_back(
        &self,
        path: &Path,
    ) -> Result<PathBuf, crate::ui_files::FileActionError> {
        let place = self.place_of(path);
        if let Err(error) = std::fs::rename(&place, path) {
            return Err(crate::ui_files::FileActionError::Restore(error.to_string()));
        }
        return Ok(path.to_path_buf());
    }
}

/// A window wired to a running engine,
/// its updates,
/// and the scratch library.
struct Player {
    app: AppWindow,
    engine: Option<Rc<Engine>>,
    updates: std::sync::mpsc::Receiver<Update>,
    root: PathBuf,
    base: PathBuf,
    trash_folder: PathBuf,
}

impl Drop for Player {
    /// Stop the engine and the trash thread,
    /// and remove the scratch library.
    fn drop(&mut self) {
        let _ = crate::ui_trash::finish_within(Duration::from_millis(500));
        if let Some(engine) = self.engine.as_ref() {
            engine.quit();
        }
        drop(self.engine.take());
        std::fs::remove_dir_all(&self.base).ok();
    }
}

impl Player {
    /// Build a window and engine over three invented songs.
    fn new(tag: &str) -> Player {
        init_platform();
        update_state(|state| {
            *state = ScreenState::default();
        });
        crate::keystore_notices::reset_for_test();
        crate::ui_settings::replace_saver(|_track_rows, _playing| return Ok(()));
        crate::ui_settings::replace_auto_play_saver(|_enabled| return Ok(()));
        crate::ui_text_size::replace_saver(|_sizes| return Ok(()));
        crate::ui_app_volume::replace_saver(|_percent| return Ok(()));
        let base = crate::test_scratch::scratch_root()
            .join(format!("mp-undo-window-{}-{tag}", std::process::id()));
        let root = base.join("music");
        let trash_folder = base.join("trash");
        std::fs::create_dir_all(root.join("Album")).expect("the song folder is created");
        for (name, hz) in [
            ("01 Ember.wav", 220.0),
            ("02 Harbor.wav", 330.0),
            ("03 Quiet.wav", 440.0),
        ] {
            write_tone_wav(&root.join("Album").join(name), hz);
        }
        let (updates_out, updates) = std::sync::mpsc::channel();
        let engine = Rc::new(Engine::spawn_without_a_sound_output(move |update| {
            let _ = updates_out.send(update);
        }));
        let app = AppWindow::new().expect("the window builds on the testing backend");
        app.window()
            .set_size(slint::LogicalSize::new(1_000.0, 800.0));
        app.global::<crate::Theme>().set_scheme_override(1);
        crate::ui_wire::wire(&app, &engine);
        app.show().expect("the window shows");
        app.window()
            .dispatch_event(WindowEvent::WindowActiveChanged(true));
        replace_trash(Arc::new(FolderTrash {
            folder: trash_folder.clone(),
        }) as Arc<dyn Trash>);
        crate::ui_screen::project(&app);
        settle();
        return Player {
            app,
            engine: Some(engine),
            updates,
            root,
            base,
            trash_folder,
        };
    }

    /// Send one command to the engine.
    fn send(
        &self,
        command: Command,
    ) {
        self.engine.as_ref().expect("the engine runs").send(command);
    }

    /// Deliver one trash answer,
    /// apply every engine update that has arrived,
    /// and settle the window.
    fn pump(&mut self) {
        crate::ui_trash::deliver(&self.app);
        while let Ok(update) = self.updates.try_recv() {
            crate::ui_screen::apply_update(&self.app, &update);
        }
        settle();
    }

    /// Wait until `holds` is true,
    /// pumping the thread's mail meanwhile.
    fn wait_until(
        &mut self,
        what: &str,
        mut holds: impl FnMut(&Player) -> bool,
    ) {
        let deadline = Instant::now() + PATIENCE;
        loop {
            self.pump();
            if holds(self) {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "timed out waiting for {what}; title {:?}, subtitle {:?}, row {:?}, playing {}, position {}, message shown {}",
                self.app.get_deck_title(),
                self.app.get_deck_subtitle(),
                self.app.get_current_index(),
                self.app.get_playing(),
                self.app.get_position(),
                self.app.get_feedback_items().iter().next().is_some(),
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// The visible element with an id.
    fn visible_element(
        &self,
        id: &str,
    ) -> ElementHandle {
        return ElementHandle::find_by_element_id(&self.app, id)
            .find(|element| return element.size().width > 0.0 && element.size().height > 0.0)
            .expect("the element is drawn");
    }

    /// The visible accessible element with a label,
    /// as a screen reader finds it.
    fn visible_label(
        &self,
        label: &str,
    ) -> ElementHandle {
        return ElementHandle::find_by_accessible_label(&self.app, label)
            .find(|element| return element.size().width > 0.0 && element.size().height > 0.0)
            .expect("the control is drawn");
    }
}

/// Click the left pointer button at an element's middle.
fn left_click_element(
    app: &AppWindow,
    element: &ElementHandle,
) {
    let position = element.absolute_position();
    let size = element.size();
    let point = LogicalPosition::new(
        position.x + size.width / 2.0,
        position.y + size.height / 2.0,
    );
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position: point,
    });
    app.window().dispatch_event(WindowEvent::PointerPressed {
        position: point,
        button: PointerEventButton::Left,
    });
    app.window().dispatch_event(WindowEvent::PointerReleased {
        position: point,
        button: PointerEventButton::Left,
    });
    settle();
}

/// Whether the message offering Undo is on the screen.
fn undo_message_shown(app: &AppWindow) -> bool {
    return app.get_feedback_items().iter().any(|item| {
        return item.action_label.as_str() == "Undo"
            && item.text.to_string().contains("02 Harbor.wav");
    });
}

/// What a listener meets when Delete asks to trash a song of a folder chosen in the system dialog.
#[test]
fn deleting_a_song_of_a_chosen_folder_says_to_choose_music_or_put_it_there() {
    let mut player = Player::new("chosen-folder");
    let second = player.root.join(SECOND);
    player.send(Command::OpenRoot {
        root: player.root.clone(),
        select: Some(second.clone()),
        play: false,
    });
    player.wait_until("the chosen song to show in the window", |seen| {
        return seen.app.get_current_index() == 1
            && seen.app.get_deck_title().as_str() == "02 Harbor"
            && !seen.app.get_playing();
    });
    replace_trash(Arc::new(ChosenFolderTrash) as Arc<dyn Trash>);
    press(&player.app, ShortcutAction::FocusTracks);
    settle();
    press(&player.app, ShortcutAction::RowTrash);
    let failure = monochromatic_trash_and_put_back::MoveFailure::ChosenFolder;
    let expected = crate::ui_files::move_sentence(
        music_player::system_trash_name::THIS_SYSTEM,
        "02 Harbor.wav",
        &failure,
    );
    player.wait_until("the sentence about the chosen folder", |seen| {
        return seen
            .app
            .get_feedback_items()
            .iter()
            .any(|item| return item.text.as_str() == expected);
    });
    assert!(second.exists(), "the song stays where it is");
    let spoken = player.visible_label(&expected);
    assert_eq!(
        spoken.accessible_live_region(),
        Some(AccessibleLiveness::Polite),
        "a screen reader hears the sentence when it appears"
    );
    assert!(
        player
            .app
            .get_feedback_items()
            .iter()
            .all(|item| return item.action_label.is_empty()),
        "nothing offers Undo, because nothing was moved"
    );
}

/// What a listener meets after the playing song is moved to the trash and Undo is pressed.
#[test]
fn undo_chooses_the_trashed_playing_song_again_paused_at_its_second() {
    let mut player = Player::new("playing");
    let second = player.root.join(SECOND);
    player.send(Command::OpenRoot {
        root: player.root.clone(),
        select: Some(second.clone()),
        play: false,
    });
    player.wait_until("the chosen song to show in the window", |seen| {
        return seen.app.get_current_index() == 1
            && seen.app.get_deck_title().as_str() == "02 Harbor"
            && !seen.app.get_playing();
    });
    // Focus the track list, where the ring starts on the chosen row, then play it with Enter.
    press(&player.app, ShortcutAction::FocusTracks);
    settle();
    press(&player.app, ShortcutAction::ListActivate);
    player.wait_until("the song to play", |seen| return seen.app.get_playing());
    player.send(Command::Seek(STOPPED_AT));
    player.wait_until("the song to stand at its second", |seen| {
        return (f64::from(seen.app.get_position()) - STOPPED_AT).abs() < 0.05;
    });
    // Delete moves the row under the ring, the playing song, to the trash.
    press(&player.app, ShortcutAction::RowTrash);
    player.wait_until("the file to move to the scratch trash", |seen| {
        return !second.exists() && seen.trash_folder.join("02 Harbor.wav").exists();
    });
    player.wait_until("the Undo message to show", |seen| {
        return undo_message_shown(&seen.app);
    });
    player.wait_until("the moved song to leave the chosen row", |seen| {
        return seen.app.get_current_index() == -1
            && !seen.app.get_playing()
            && seen.app.get_position() == 0.0;
    });

    // Press Undo with the pointer on the message's Undo control.
    let undo = player.visible_element("FeedbackOverlay::action-target");
    left_click_element(&player.app, &undo);
    player.wait_until("the file to be put back", |seen| {
        return second.exists() && !seen.trash_folder.join("02 Harbor.wav").exists();
    });
    player.wait_until(
        "the song to be chosen again at its second, paused",
        |seen| {
            return seen.app.get_current_index() == 1
                && seen.app.get_playing() == false
                && seen.app.get_deck_title().as_str() == "02 Harbor"
                && (f64::from(seen.app.get_position()) - STOPPED_AT).abs() < 0.05;
        },
    );

    assert!(
        player.app.get_deck_subtitle().starts_with("2 of 3"),
        "the line under the title names the restored row: {:?}",
        player.app.get_deck_subtitle()
    );
    assert_eq!(
        player.app.get_position_text().as_str(),
        crate::format_time(STOPPED_AT)
    );
    let selected_rows: Vec<ElementHandle> =
        ElementHandle::find_by_element_id(&player.app, "TrackListPane::row-touch")
            .filter(|row| {
                return row.size().width > 0.0 && row.accessible_item_selected() == Some(true);
            })
            .collect();
    assert_eq!(
        selected_rows.len(),
        1,
        "one row is marked as the chosen song"
    );
    assert!(
        selected_rows[0]
            .accessible_label()
            .is_some_and(|label| return label.starts_with("02 Harbor")),
        "a screen reader is told the restored song is the marked row"
    );
    assert_eq!(
        selected_rows[0].accessible_role(),
        Some(AccessibleRole::ListItem)
    );
    assert_eq!(
        read_screen().current_index,
        Some(1),
        "the window state marks the restored row"
    );

    // Play goes on from that second.
    let play = player.visible_label("Play");
    left_click_element(&player.app, &play);
    player.wait_until("Play to start the restored song", |seen| {
        return seen.app.get_playing();
    });
    assert_eq!(player.app.get_current_index(), 1);
    assert_eq!(player.app.get_deck_title().as_str(), "02 Harbor");
    assert!(
        (f64::from(player.app.get_position()) - STOPPED_AT).abs() < 0.05,
        "Play did not start again at the beginning: {}",
        player.app.get_position()
    );
}
