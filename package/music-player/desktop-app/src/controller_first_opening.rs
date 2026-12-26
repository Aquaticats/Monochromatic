//! Opening a folder whose list is not known yet.

/// Import everything the parent module imports,
/// the controller among it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * from './controller_music_folder';
/// ```
use super::*;
/// What:
///     `PreparedList` is a list with its pages,
///     made on the thread that walked the folder.
/// Why:
///     the list is prepared on the thread that read it,
///     not by the controller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreparedList } from './prepared_track_list';
/// ```
use crate::prepared_track_list::PreparedList;

/// The controller's first opening of a folder.
impl Controller {
    /// What:
    ///     `begin_first_opening` walks a folder whose list is not known yet and shows its rows while they are found.
    ///     `match` picks the arm of the shape `pending.kind` has,
    ///     as a `switch` on a tagged union does.
    /// Why:
    ///     The walk of a large library takes a long time,
    ///     and nothing of the private cache is needed for it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// beginFirstOpening(pending: PendingOpen, answer: OpenAnswer): void
    /// ```
    pub(crate) fn begin_first_opening(
        &mut self,
        pending: PendingOpen,
        answer: &OpenAnswer,
    ) {
        let root: PathBuf = pending.root;
        self.begin_opening_without_the_cache(&root);
        let then: (Option<PathBuf>, bool) = match pending.kind {
            PendingOpenKind::Restore {
                selected,
                position,
                playback_mode,
                place,
            } => {
                // A sleeping cache means the folder can hold its own levels;
                // an old sealed name is ignored rather than waking the cache and asking the keychain.
                let mut place_for_restore = place;
                if self.peaks.is_asleep() {
                    place_for_restore.holds_sealed_track = false;
                }
                // A place the session knows only by hash, newer than the folder's, is chosen once the list is there.
                let (chosen, chosen_position) = match self
                    .await_the_last_place(&root, answer, &place_for_restore, false)
                {
                    Some(last_position) => (None, last_position),
                    None => self.choose_restored_place(
                        &root,
                        answer,
                        selected,
                        position,
                        &place_for_restore,
                    ),
                };
                self.queue.set_display_root(Some(root.clone()));
                self.queue.set_playback_mode(playback_mode);
                let sealed: bool = chosen.is_none()
                    && place_for_restore.holds_sealed_track
                    && self.music_folder_start.place_awaiting_the_walk.is_none();
                // `Some(...)` is the present form of `Option`: a restore is waiting.
                self.music_folder_start.first_restore = Some(FirstRestore {
                    selected: chosen,
                    position: chosen_position,
                    playback_mode,
                    sealed,
                });
                (None, false)
            }
            PendingOpenKind::OpenRoot {
                select,
                play,
                place,
                load_at_once,
            } => {
                if select.is_none() {
                    let _position = self.await_the_last_place(&root, answer, &place, play);
                }
                if load_at_once && let Some(song) = select.as_ref() {
                    self.press_the_song_while_the_list_comes(song, play);
                }
                (select, play)
            }
        };
        self.ask_plain_open(root, Some(then));
    }

    /// The plain folder open path,
    /// unchanged for a library without a device cache file.
    pub(crate) fn open_root_plain(
        &mut self,
        root: PathBuf,
        select: Option<PathBuf>,
        play: bool,
    ) {
        self.open_root_plain_loading(root, select, play, false);
    }

    /// A visit's plain folder open:
    /// its named song is loaded before the walk starts.
    pub(crate) fn open_root_plain_with_the_named_song_at_once(
        &mut self,
        root: PathBuf,
        select: Option<PathBuf>,
        play: bool,
    ) {
        self.open_root_plain_loading(root, select, play, true);
    }

    /// The plain folder open path,
    /// with or without loading the named song before the walk starts.
    fn open_root_plain_loading(
        &mut self,
        root: PathBuf,
        select: Option<PathBuf>,
        play: bool,
        load_at_once: bool,
    ) {
        // No library in the folder can hold the levels, so the private cache does.
        self.peaks.wake_up();
        self.begin_opening_without_the_cache(&root);
        self.tell_whether_levels_need_the_keyring();
        if load_at_once && let Some(song) = select.as_ref() {
            self.press_the_song_while_the_list_comes(song, play);
        }
        // The walk runs on a thread of its own; `install_plain_open` takes its answer.
        self.ask_plain_open(root, Some((select, play)));
    }

    /// Install the list a plain open's walk found.
    /// `look` is what the walk saw of a folder,
    /// for the library facts;
    /// `then` is the track to select and whether to play,
    /// or `None` when only the list is wanted.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// installPlainOpen(tracks: string[], look?: [ObservedFile[], boolean], then?: [string | undefined, boolean]): void
    /// ```
    pub(crate) fn install_plain_open(
        &mut self,
        list: PreparedList,
        look: Option<(Vec<ObservedFile>, crate::drive_answer::Gaps)>,
        then: Option<(Option<PathBuf>, bool)>,
    ) {
        let Some(root) = self.source_root.clone() else {
            return;
        };
        if let Some((observed, gaps)) = look {
            self.submit_plain_look(&root, observed, gaps);
        }
        // Until here the list of the folder that was left could still be pressed and played,
        // and its facts answered for it: the table holds only as many levels as fit.
        // This list has no facts of a device cache file, so the map is emptied.
        self.replace_known_facts(Default::default());
        // Names and pages are relative to the new folder from the moment its list is installed.
        self.queue.set_display_root(Some(root.clone()));
        // `take` empties the `Option` and hands out what was in it.
        if let Some(restore) = self.music_folder_start.first_restore.take() {
            self.install_cached_restore(
                &root,
                list,
                restore.selected,
                restore.position,
                restore.playback_mode,
            );
            if restore.sealed {
                self.restore_a_sealed_place(&root, restore.position);
            }
            self.choose_the_place_that_awaited_the_walk(&root, true);
            self.start_queue_measurement();
            return;
        }
        self.queue.install(list);
        let Some((select, play)) = then else {
            return;
        };
        self.emit(Update::Library(self.queue.shared_tracks()));
        self.emit(Update::Queue(self.queue.names()));
        self.emit_source_root();
        match select {
            Some(sel) => match self.queue.position_of_path(&sel) {
                Some(idx) => {
                    self.queue.play_index(idx);
                    let ok = self.load_current();
                    if !self.open_given_up {
                        self.set_playing(play && ok);
                    }
                }
                None => {
                    self.queue.clear_selection();
                    self.emit_no_track();
                    self.set_playing(false);
                }
            },
            None => {
                if play && self.queue.current_path().is_some() {
                    let ok = self.load_current();
                    if !self.open_given_up {
                        self.set_playing(ok);
                    }
                } else {
                    self.queue.clear_selection();
                    self.emit_no_track();
                    self.set_playing(false);
                }
            }
        }
        self.choose_the_place_that_awaited_the_walk(&root, true);
        self.start_queue_measurement();
    }
}
