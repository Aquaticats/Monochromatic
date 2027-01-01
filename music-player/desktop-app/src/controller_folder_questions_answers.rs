//! Applying one folder answer to the controller's queue.

/// Import the parent module's names,
/// including the answer type and controller state.
use super::*;

/// Applying the drive's answers to the queue.
impl Controller {
    /// Apply one answer to the queue as it stands now.
    pub(super) fn apply_folder_answer(
        &mut self,
        answer: Answer,
    ) {
        match answer {
            Answer::Batch {
                first_index,
                names,
                paths,
                walk_waits,
            } => {
                self.take_walked_batch(first_index, names, paths, walk_waits);
            }
            Answer::Walked {
                relisted,
                observed,
                chunks,
                drive,
            } => {
                self.folder_questions.in_flight = None;
                // The whole folder was walked again: ask the watcher whether the system refused it.
                self.note_walk_ended();
                self.apply_walk(relisted, observed, chunks, drive);
                self.ask_next_folder_question();
            }
            Answer::Planned {
                tracks,
                dirty,
                plan,
                list,
                observed,
                drive,
            } => {
                self.folder_questions.in_flight = None;
                // `Arc::ptr_eq` asks whether both point at the same list,
                // like `===`.
                let same_list: bool = Arc::ptr_eq(&tracks, &self.queue.shared_tracks());
                // Dropped before the edit,
                // so that the queue owns its list alone and edits it without a copy.
                drop(tracks);
                if same_list {
                    self.apply_planned_changes(plan, list, &observed, drive);
                    self.ask_next_folder_question();
                } else {
                    // The list made for the old one is freed on another thread.
                    crate::prepared_track_list::free_elsewhere(list);
                    tracing::debug!(
                        "the list changed while the paths were planned; they are asked again"
                    );
                    self.ask_what_changed(Change::Paths(dirty));
                }
            }
            Answer::Gone => self.folder_went_away(),
            Answer::Opened {
                list,
                observed,
                gaps,
                was_folder,
            } => {
                let Some(question) = self.folder_questions.in_flight.take() else {
                    return;
                };
                // The plain open walked the folder when it was a folder: ask the watcher whether it was refused.
                if was_folder {
                    self.note_walk_ended();
                }
                let pressed: Option<PathBuf> = self.folder_questions.pressed.take();
                self.forget_walked_rows();
                if let Some(then) = question.open {
                    // The opened folder itself denied: it is waited for, and opened again when it may be read.
                    let denied_root: Option<PathBuf> = match self.source_root.as_ref() {
                        Some(root) if gaps.opened_folder_denied => Some(root.clone()),
                        _ => None,
                    };
                    let play: bool = matches!(then, Some((_, true)));
                    let look = if was_folder {
                        Some((observed, gaps))
                    } else {
                        None
                    };
                    if pressed.is_some() {
                        self.keep_the_press_in_the_list(list, look);
                    } else {
                        self.install_plain_open(list, look, then);
                    }
                    if let Some(root) = denied_root {
                        self.wait_for_a_denied_folder(root, play);
                    }
                }
                self.ask_next_folder_question();
            }
        }
    }
}
