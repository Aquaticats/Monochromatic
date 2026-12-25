//! The choice of the next piece is the one that looking at every piece in turn makes.
//! Many invented courses of a reading are played on the record,
//! with seeks,
//! waiting readers,
//! dropped pieces,
//! failed reads,
//! other rooms and a file that grows or shrinks,
//! and after every step both ways are asked.

/// Import the record and what goes with it.
/// What:
///     `use super::*` brings in everything the parent file,
///     `held_pieces.rs`,
///     declares or imports.
/// Why:
///     The test drives the record itself,
///     with no thread and no drive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as heldPieces from './held_pieces';
/// ```
use super::*;

/// What:
///     The way `next_wanted` chose before the runs were kept:
///     every piece of a range is looked up in turn.
/// Why:
///     It is the statement of the order that must stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nextWantedByLooking(state: State): number | undefined
/// ```
fn next_wanted_by_looking(state: &State) -> Option<u64> {
    // `if let Some(x) = ...` runs only when there is a value; `Some(index)` wraps it again.
    if let Some(index) = state.asked(true) {
        return Some(index);
    }
    let leading = piece_of(state.leading_at);
    if state.ahead {
        for index in [leading, leading + 1] {
            if state.missing(index) {
                return Some(index);
            }
        }
        let reserve_end = leading + PIECES_BEFORE_OTHERS.min(state.room_pieces() - 1);
        // `a..b` is the numbers from `a` up to but not `b`.
        for index in leading + 2..reserve_end {
            if state.missing(index) && state.known_to_fail(index).is_none() {
                return Some(index);
            }
        }
    }
    if let Some(index) = state.asked(false) {
        return Some(index);
    }
    if !state.ahead {
        // `None` is "nothing".
        return None;
    }
    let count = state.piece_count();
    let room = state.room_pieces();
    if count <= room {
        // `.chain` walks the second range after the first.
        for index in (leading..count).chain(0..leading.min(count)) {
            if state.missing(index) {
                return Some(index);
            }
        }
        return None;
    }
    for index in leading..count.min(leading + room - 1) {
        if state.missing(index) {
            return Some(index);
        }
    }
    return None;
}

/// What:
///     A small generator of numbers that look random and are the same on every run
///     (xorshift).
/// Why:
///     A failing course can be played again from its seed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Invented { constructor(private state: bigint) {} below(bound: number): number }
/// ```
struct Invented(u64);

/// Drawing numbers.
impl Invented {
    /// A number from 0 up to but not `bound`.
    fn below(
        &mut self,
        bound: u64,
    ) -> u64 {
        // `&mut self` borrows the generator to change it; `self.0` is its only field.
        // `^=` is exclusive or, `<<` and `>>` shift the bits.
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        return self.0 % bound;
    }
}

/// How often the courses reached the cases the comparison is for.
struct Reached {
    /// A piece before the leading place was chosen when the whole file fits.
    from_the_start: u64,
    /// A piece was chosen while the file does not fit.
    without_fitting: u64,
    /// A piece was dropped for room.
    dropped: u64,
    /// Nothing was chosen.
    nothing: u64,
}

/// One step of a course,
/// chosen by `invented`.
fn take_a_step(
    state: &mut State,
    invented: &mut Invented,
    reached: &mut Reached,
) {
    // Two more than the longest file, so places past the end come up.
    let places = state.piece_count() + 2;
    let which = invented.below(12);
    if which < 5 {
        // A read of the chosen piece ends.
        let Some(index) = state.next_to_read() else {
            return;
        };
        if invented.below(4) == 0 {
            // `.to_owned()` makes a text the record can keep.
            let why = Why {
                kind: std::io::ErrorKind::Other,
                words: "refused".to_owned(),
            };
            // `Duration::from_millis` is that many milliseconds.
            state.note_failed(index, why, Duration::from_millis(invented.below(1500)));
            return;
        }
        arrive(state, index, reached);
    } else if which == 5 {
        // A piece arrives out of turn, so that held pieces lie in many patterns.
        let index = invented.below(places);
        if state.missing(index) {
            arrive(state, index, reached);
        }
    } else if which == 6 {
        state.move_leading(invented.below(places * PIECE_BYTES as u64));
    } else if which == 7 {
        state
            .wanted
            .push((invented.below(places), invented.below(2) == 0));
    } else if which == 8 {
        if !state.wanted.is_empty() {
            // `as usize` changes the number type to the one lists are indexed with.
            let position = invented.below(state.wanted.len() as u64) as usize;
            state.wanted.swap_remove(position);
        }
    } else if which == 9 {
        // Another room; now and then one that never fills.
        state.room_bytes = if invented.below(4) == 0 {
            usize::MAX
        } else {
            invented.below(45) as usize * PIECE_BYTES
        };
    } else if which == 10 {
        state.ahead = invented.below(4) != 0;
    } else {
        // The file grows or shrinks; what is held stays.
        state.stamp = Some(Stamp {
            size: invented.below(40 * PIECE_BYTES as u64),
            modified_nanos: 1,
        });
    }
}

/// What the reading thread does with a piece that arrived.
fn arrive(
    state: &mut State,
    index: u64,
    reached: &mut Reached,
) {
    let before = state.pieces.len();
    // `Vec::new()` is an empty list of bytes: only the numbers matter here.
    state.hold(index, Vec::new());
    state.failing.clear();
    state.make_room();
    if state.pieces.len() <= before {
        reached.dropped += 1;
    }
}

/// What:
///     `#[test]` marks a test.
///     A thousand courses of two hundred steps;
///     after each step the choice and the runs are compared with what looking at each piece says.
/// Why:
///     The order in which pieces are chosen must not change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('chooses what looking at every piece chooses', () => { ... });
/// ```
#[test]
fn the_choice_is_the_one_that_looking_at_every_piece_makes() {
    let mut reached = Reached {
        from_the_start: 0,
        without_fitting: 0,
        dropped: 0,
        nothing: 0,
    };
    // `1..=1000` includes its end; a seed of 0 would only ever give 0.
    for seed in 1..=1000_u64 {
        // `wrapping_mul` multiplies and lets the number overflow, to spread the seeds apart.
        let mut invented = Invented(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let shared = Shared::new(invented.below(45) as usize * PIECE_BYTES);
        let mut state = shared.lock();
        state.stamp = Some(Stamp {
            size: invented.below(40 * PIECE_BYTES as u64),
            modified_nanos: 1,
        });
        for step in 0..200 {
            // `&mut state` lends the record behind the lock, to be changed.
            take_a_step(&mut state, &mut invented, &mut reached);
            let chosen = state.next_wanted();
            // `assert_eq!` fails unless both are equal and prints which course it was.
            assert_eq!(
                chosen,
                next_wanted_by_looking(&state),
                "seed {seed}, step {step}"
            );
            // The runs say of every place what the held pieces say.
            for from in 0..45 {
                let mut not_held = from;
                while state.pieces.contains_key(&not_held) {
                    not_held += 1;
                }
                assert_eq!(
                    state.runs.first_not_held(from),
                    not_held,
                    "from {from}, seed {seed}, step {step}"
                );
            }
            // `match` picks by whether there is a value.
            match chosen {
                Some(index) if state.piece_count() > state.room_pieces() => {
                    reached.without_fitting += u64::from(index < state.piece_count());
                }
                Some(index) => {
                    reached.from_the_start += u64::from(index < piece_of(state.leading_at));
                }
                None => reached.nothing += 1,
            }
        }
    }
    // The courses reached what they are for.
    assert!(reached.from_the_start > 1000, "{}", reached.from_the_start);
    assert!(
        reached.without_fitting > 1000,
        "{}",
        reached.without_fitting
    );
    assert!(reached.dropped > 1000, "{}", reached.dropped);
    assert!(reached.nothing > 1000, "{}", reached.nothing);
}
