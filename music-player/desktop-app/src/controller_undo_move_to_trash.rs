//! Remembering where a chosen song stopped when it left for the trash,
//! and choosing it again at that second when Undo puts it back (D209).

/// Import the borrowed path type.
/// What:
///     `Path` is a read-only view of a file path;
///     its sibling `PathBuf` owns one.
/// Why:
///     A recorded arrival and a recorded departure are looked up by path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;
/// Import the owned path type.
/// What:
///     `PathBuf` owns its bytes;
///     its sibling `Path` only borrows them.
/// Why:
///     The remembered path must outlive the call that saw the file leave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;

/// Import the controller these methods extend.
/// What:
///     `Controller` is the player's state on the engine thread.
/// Why:
///     Both records belong to one controller and change on its thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Controller } from './controller';
/// ```
use crate::controller::Controller;

/// Where chosen songs stopped when they left and which returned songs await choosing.
/// What:
///     `UndoState` holds two lists of `(path, second)` pairs:
///     the places chosen songs stopped at when they left the list,
///     and the songs Undo put back that still wait for their row to appear.
/// Why:
///     The window thread cannot know the audible second,
///     and an Undo command can arrive before or after the file watcher lists the restored row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UndoState = { leftWhenChosen: [string, number][]; awaitingChoice: [string, number][] };
/// ```
#[derive(Default)]
pub(crate) struct UndoState {
    /// Chosen songs that left the list,
    /// with the second each stopped at.
    pub(crate) left_while_chosen: Vec<(PathBuf, f64)>,
    /// Songs Undo put back,
    /// waiting for their row at the given second.
    pub(crate) awaiting_choice: Vec<(PathBuf, f64)>,
}

/// Methods of `Controller` that remember and restore a trashed chosen song.
impl Controller {
    /// Remember the second at which the chosen song `path` stopped when it left the list.
    /// Why:
    /// Undo of this song chooses it again at that second;
    /// an older record of the same path is replaced so the latest departure counts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// noteChosenSongLeft(path: string, stoppedAt: number): void { this.leftWhileChosen = [...this.leftWhileChosen.filter(([p]) => p !== path), [path, stoppedAt]]; }
    /// ```
    pub(crate) fn note_the_chosen_song_that_left(
        &mut self,
        path: &Path,
        stopped_at: f64,
    ) {
        if !stopped_at.is_finite() {
            return;
        }
        // What:     The loop swaps every other record to the front and shortens the list.
        // Why:      it drops every older record of this path without a closure over `path`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let kept = 0;
        // for (let read = 0; read < leftWhileChosen.length; read++) {
        //   if (leftWhileChosen[read][0] !== path) { [leftWhileChosen[kept], leftWhileChosen[read]] = [leftWhileChosen[read], leftWhileChosen[kept]]; kept++; }
        // }
        // leftWhileChosen.length = kept;
        // ```
        let mut kept_count: usize = 0;
        for read_index in 0..self.undo.left_while_chosen.len() {
            let keep: bool = self.undo.left_while_chosen[read_index].0.as_path() != path;
            if keep {
                self.undo.left_while_chosen.swap(kept_count, read_index);
                kept_count += 1;
            }
        }
        self.undo.left_while_chosen.truncate(kept_count);
        self.undo
            .left_while_chosen
            .push((path.to_path_buf(), stopped_at.max(0.0)));
    }

    /// Undo put the file back:
    /// queue the chosen song it brought back for choosing,
    /// and refresh an opened-songs list so its row returns.
    /// Why:
    /// The restored path can differ from the trashed path,
    /// and the newest row is the one that names the song now.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// restoredFromTrash(trashed: string, restored: string): void { const secs = take(leftWhileChosen, trashed); if (secs !== undefined) awaitingChoice.push([restored, secs]); chooseBroughtBack(); if (sourceIsOpenedSongs) refreshOpenedSongs(); }
    /// ```
    pub(crate) fn restored_from_trash(
        &mut self,
        trashed: &Path,
        restored: &Path,
    ) {
        let mut stopped_at: Option<f64> = None;
        let mut kept_count: usize = 0;
        // What:     The loop takes the first record of `trashed` out and keeps every other record in order.
        // Why:      Undo chooses the song again at the second its first departure stopped at.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let stoppedAt: number | undefined;
        // let kept = 0;
        // for (let read = 0; read < leftWhileChosen.length; read++) {
        //   if (stoppedAt === undefined && leftWhileChosen[read][0] === trashed) { stoppedAt = leftWhileChosen[read][1]; continue; }
        //   swap(leftWhileChosen, kept++, read);
        // }
        // leftWhileChosen.length = kept;
        // ```
        for read_index in 0..self.undo.left_while_chosen.len() {
            let is_trashed: bool = self.undo.left_while_chosen[read_index].0.as_path() == trashed;
            let secs: f64 = self.undo.left_while_chosen[read_index].1;
            if stopped_at.is_none() && is_trashed {
                stopped_at = Some(secs);
                continue;
            }
            self.undo.left_while_chosen.swap(kept_count, read_index);
            kept_count += 1;
        }
        self.undo.left_while_chosen.truncate(kept_count);
        if let Some(secs) = stopped_at {
            self.undo
                .awaiting_choice
                .push((restored.to_path_buf(), secs));
        }
        self.choose_the_songs_brought_back();
        if self.source_is_opened_songs {
            self.refresh_opened_songs();
        }
    }

    /// Choose every song Undo brought back whose row is now in the queue,
    /// at its stopped second and paused.
    /// Why:
    /// Undo may answer before or after the list refresh,
    /// and choosing stops whatever plays now and leaves Play to go on from that second.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// chooseTheSongsBroughtBack(): void { while (const [path, secs] = takeFirstPresent(awaitingChoice, queue)) { selectRow(indexOf(path)); if (loaded) seek(secs); } }
    /// ```
    pub(crate) fn choose_the_songs_brought_back(&mut self) {
        loop {
            let mut ready: Option<(usize, PathBuf, f64)> = None;
            for (at, (path, secs)) in self.undo.awaiting_choice.iter().enumerate() {
                if self.queue.position_of_path(path).is_some() {
                    ready = Some((at, path.clone(), *secs));
                    break;
                }
            }
            let Some((at, path, secs)) = ready else {
                return;
            };
            self.undo.awaiting_choice.remove(at);
            let Some(index) = self.queue.position_of_path(&path) else {
                continue;
            };
            // A row click selects and loads paused, stopping whatever plays now (D124).
            self.select_row(index);
            if self.open_given_up {
                return;
            }
            if self.source.is_some() && self.queue.current_index() == Some(index) {
                let place: f64 = self.restore_position(secs);
                if place > 0.0 {
                    self.seek(place);
                }
            }
        }
    }
}
