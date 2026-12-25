//! What:
//!     The controls of `graphics_cards.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('GraphicsCards', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './graphics_cards.ts';
/// ```
use super::*;

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
#[test]
fn a_card_goes_by_the_name_it_is_sold_under() {
    for (model, name) in [
        (
            Some("Navi 33 [Radeon RX 7600/7600 XT/7600M XT/7600S/7700S / PRO W7600]"),
            "RX 7600",
        ),
        (Some("GeForce RTX 4070"), "RTX 4070"),
        // Without its brand this could be anything.
        (Some("Granite Ridge [Radeon 610M]"), "Radeon 610M"),
        (Some("Raphael"), "Raphael"),
        (Some("AD104 [unclosed"), "AD104 [unclosed"),
        (None, "Graphics card"),
    ] {
        assert_eq!(short_name(model), name);
    }
}

#[test]
fn every_card_of_this_computer_has_a_name_for_its_sensors() {
    let mut cards: GraphicsCards = GraphicsCards::default();
    assert!(cards.names().is_empty(), "nothing was looked for yet");
    let mut sheet: Sheet = Sheet::default();
    cards.read(&mut sheet);
    // A test computer may have no card, and then there is no line either.
    for line in sheet.lines() {
        let address: &str = line.key.split('/').nth(1).unwrap_or_default();
        assert!(cards.names().contains_key(address));
    }
}
