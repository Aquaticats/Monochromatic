//! Opening a folder whose list is not known yet.

/// Import everything the parent module imports,
/// the controller among it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * from './controller_music_folder';
/// ```
use super::*;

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
        self.replace_known_facts(std::collections::HashMap::new());
        self.begin_opening_without_the_cache(&root);
        let then: (Option<PathBuf>, bool) = match pending.kind {
            PendingOpenKind::Restore {
                selected,
                position,
                volume,
                playback_mode,
                place,
            } => {
                let (chosen, chosen_position) =
                    self.choose_restored_place(&root, answer, selected, position, &place);
                self.queue.set_display_root(Some(root.clone()));
                self.queue.set_playback_mode(playback_mode);
                let sealed: bool = chosen.is_none() && place.holds_sealed_track;
                // `Some(...)` is the present form of `Option`: a restore is waiting.
                self.music_folder_start.first_restore = Some(FirstRestore {
                    selected: chosen,
                    position: chosen_position,
                    volume,
                    playback_mode,
                    sealed,
                });
                (None, false)
            }
            PendingOpenKind::OpenRoot {
                select,
                play,
                ..
            } => (select, play),
        };
        self.ask_plain_open(root, Some(then));
    }
}
