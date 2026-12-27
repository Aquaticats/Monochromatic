//! Installing the walked list around the song pressed before the walk ended.
//!
//! What:
//! The pressed or visited song stays current by its path,
//! and the list takes its place without loading it again.
//! Why:
//! a press or a visit must not restart the sound or jump the position when the walk ends.

/// Import the names of the parent module,
/// the controller and the types the walk's answer carries.
use super::*;

/// Methods of `Controller` that keep the pressed song in the walked list.
impl Controller {
    /// Install a plain open's list around the track pressed while it was walked,
    /// without loading it again.
    pub(crate) fn keep_the_press_in_the_list(
        &mut self,
        list: PreparedList,
        look: Option<(Vec<ObservedFile>, Gaps)>,
    ) {
        let Some(root) = self.source_root.clone() else {
            return;
        };
        if let Some((observed, gaps)) = look {
            self.submit_plain_look(&root, observed, gaps);
        }
        // What was saved for this folder gives way to what the person pressed.
        self.music_folder_start.first_restore = None;
        self.music_folder_start.place_awaiting_the_walk = None;
        self.folder_questions.pressed_in_walked_rows = false;
        // A plain opening has no device cache, so the facts of the folder before do not count here.
        self.replace_known_facts(Default::default());
        // The queue's current track, which Next may have moved on from the pressed one.
        let kept: Option<PathBuf> = self.queue.current_path().cloned();
        let held: Held = self.take_what_was_held();
        self.queue.set_display_root(Some(root));
        self.queue.install(list);
        let found: Option<usize> = match kept.as_ref() {
            Some(path) => self.queue.position_of_path(path),
            None => None,
        };
        match found {
            Some(index) => {
                // As after the walk, the list stands on the page of the song that is current.
                let _selected = self.queue.play_index(index);
            }
            None => {
                // A song that could not be opened is answered now that the list no longer holds it.
                let refused: Option<PathBuf> = match kept.as_ref() {
                    Some(path) => match self.waiting_failures.chosen.take() {
                        Some(failed) if &failed == path => Some(failed),
                        Some(failed) => {
                            self.waiting_failures.chosen = Some(failed);
                            None
                        }
                        None => None,
                    },
                    None => None,
                };
                self.queue.clear_selection();
                self.unload_track();
                if let Some(path) = refused {
                    let no_sound = std::mem::take(&mut self.waiting_failures.chosen_no_sound);
                    if no_sound {
                        self.answer_no_sound_choice(&path);
                    } else {
                        self.answer_unplayable_choice(&path);
                    }
                    self.emit_now_playing(&path, 0.0);
                    self.set_playing(false);
                }
            }
        }
        self.emit_source_root();
        self.emit_reconciled();
        self.start_queue_measurement();
        self.answer_what_was_held(held);
    }
}
