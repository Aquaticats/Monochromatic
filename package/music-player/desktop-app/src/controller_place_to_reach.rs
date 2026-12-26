//! The place a song is to go on from,
//! kept from the moment it is asked for until the song stands there,
//! so that a drive that gives no answer costs nobody their place

/// Import the engine thread's owner of the queue,
/// the open song and the session.
/// What:
///     `Controller` is the one type whose methods the engine thread runs.
/// Why:
///     The place belongs to the song the queue has selected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Controller } from './controller';
/// ```
use crate::controller::Controller;

/// What:
///     `impl Controller` adds methods to the type from this file.
/// Why:
///     Restoring,
///     seeking,
///     Play and every save share these few lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods of class Controller
/// ```
impl Controller {
    /// What:
    ///     Notes that the selected song is to go on from `secs`.
    ///     A number that is no time (`NaN`) is not noted.
    /// Why:
    ///     Opening the song and moving in it both wait for the drive,
    ///     and a newer command or a quit can end that wait.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// notePlaceToReach(secs: number): void
    /// ```
    pub(crate) fn note_the_place_to_reach(
        &mut self,
        secs: f64,
    ) {
        if !secs.is_finite() {
            return;
        }
        // What:     `let Some(path) = ... else { ... }` takes the path out of an `Option`, Rust's "value or nothing",
        //           or leaves; `clone()` copies the path to keep.
        // Why:      The place counts only while this very song is selected.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (currentPath === undefined) { this.placeToReach = undefined; return; }
        // this.placeToReach = [currentPath, secs];
        // ```
        let Some(path) = self.queue.current_path() else {
            self.place_to_reach = None;
            return;
        };
        self.place_to_reach = Some((path.clone(), secs));
    }

    /// What:
    ///     The place of the selected song that is worth saving:
    ///     the one it is still to reach,
    ///     or else the one that is heard.
    /// Why:
    ///     A song whose drive gives no answer stands at its start,
    ///     and saving that would lose the person's place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// placeToSave(): number
    /// ```
    pub(crate) fn place_to_save(&self) -> f64 {
        // `if let ... && let ...` goes on only when both hold a value; `*secs` reads the number behind the borrow.
        if let Some((path, secs)) = self.place_to_reach.as_ref()
            && let Some(current) = self.queue.current_path()
            && path == current
        {
            return *secs;
        }
        return self.audible_secs();
    }

    /// What:
    ///     Moves the loaded song to the place it is still to reach,
    ///     when there is one.
    ///     `take()` empties the note and hands out what it held.
    /// Why:
    ///     Play after a wait that was ended goes on where the person left off.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// goToPlaceToReach(): void
    /// ```
    pub(crate) fn go_to_the_place_to_reach(&mut self) {
        let Some((path, secs)) = self.place_to_reach.take() else {
            return;
        };
        // `Some(&path)` is the same shape `current_path` answers with: a borrowed path, or nothing.
        if self.queue.current_path() == Some(&path) {
            let place: f64 = self.restore_position(secs);
            self.seek(place);
        }
    }
}
