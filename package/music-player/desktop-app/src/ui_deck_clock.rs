//! Paint desktop clock times with the tabular figures in the player's bundled Inter font.
//! Screen readers and the slider keep the ordinary clock text.
//! Replace this adapter with the OpenType feature when Slint supports it.
//! See `doc/troubleshooting/slint-tabular-clock-digits.md`.

/// Slint passes formatted times and receives the glyph string in this type.
use slint::SharedString;

/// Map a formatted time to the private characters assigned to Inter's `tnum` glyphs.
pub(super) fn inter_clock(value: SharedString) -> SharedString {
    return value.chars().map(tabular_glyph).collect();
}

/// InterVariable.ttf assigns consecutive private code points to the ten tabular digits.
/// The colon has a separate alternate.
fn tabular_glyph(character: char) -> char {
    /// Character map of `zero.tf` through `nine.tf` in the bundled font.
    const TABULAR: [char; 10] = [
        '\u{e071}', '\u{e072}', '\u{e073}', '\u{e074}', '\u{e075}', '\u{e076}', '\u{e077}',
        '\u{e078}', '\u{e079}', '\u{e07a}',
    ];
    return match character {
        '0'..='9' => TABULAR[character as usize - '0' as usize],
        ':' => '\u{e095}',
        other => other,
    };
}
