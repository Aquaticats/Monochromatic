//! Which held pieces go when the room is full.

/// Import the record of one held file.
/// What:
///     `super::` is the parent module,
///     the crate's own `lib.rs`;
///     the braces take two names from one module.
/// Why:
///     Pieces are dropped from the record,
///     around the leading reader's place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { State, pieceOf } from './held_pieces';
/// ```
use super::held_pieces::{
    State,
    piece_of,
};

/// The one change that takes pieces away.
impl State {
    /// Drops pieces until the room holds them,
    /// the least useful first:
    /// those well behind the leading place,
    /// then those farthest ahead.
    /// A piece somebody waits for stays.
    pub(super) fn make_room(&mut self) {
        let keep_from = piece_of(self.leading_at).saturating_sub(1);
        while self.pieces.len() as u64 > self.room_pieces() {
            let mut victim: Option<u64> = None;
            for &index in self.pieces.keys() {
                let mut asked = false;
                for &(wanted, _) in &self.wanted {
                    asked = asked || wanted == index;
                }
                if asked {
                    continue;
                }
                // Keys come in rising order: the first one behind is the farthest behind,
                // and without any behind the last one is the farthest ahead.
                victim = Some(index);
                if index < keep_from {
                    break;
                }
            }
            let Some(index) = victim else {
                return;
            };
            if let Some(piece) = self.pieces.remove(&index) {
                self.held_bytes -= piece.len();
                self.runs.remove(index);
            }
        }
    }
}
