//! Unit tests for WebDriver raw-key planning.

/// The key mapping and planning code under test.
use super::*;

/// Explicit Shift and the following letter press in order and release in reverse.
#[test]
fn plans_explicit_shift_then_key() {
    let shift = key_name::resolve("shift").expect("shift key code");
    let a = char_to_key('a').expect("a key code").0;
    let sequence = plan_press_keys(&['\u{e008}', 'a']).expect("plan shift+a");
    assert_eq!(sequence.presses, vec![shift, a]);
    assert_eq!(sequence.releases, vec![a, shift]);
}

/// An uppercase character brings its own left Shift around the key.
#[test]
fn plans_automatic_shift_for_uppercase() {
    let a = char_to_key('A').expect("A key code");
    let sequence = plan_press_keys(&['A']).expect("plan A");
    assert_eq!(sequence.presses, vec![LEFT_SHIFT_EVDEV, a.0]);
    assert_eq!(sequence.releases, vec![a.0, LEFT_SHIFT_EVDEV]);
}

/// A held right Shift prevents a second automatic left Shift.
#[test]
fn uses_an_already_held_right_shift() {
    let right_shift = key_name::resolve("rshift").expect("right shift code");
    let a = char_to_key('A').expect("A key code");
    let sequence = plan_press_keys(&['\u{e050}', 'A']).expect("plan right shift+A");
    assert_eq!(sequence.presses, vec![right_shift, a.0]);
    assert_eq!(sequence.releases, vec![a.0, right_shift]);
}

/// The Insert+v Orca shortcut maps to Insert then v in press and reverse release order.
#[test]
fn maps_orca_insert_v_shortcut() {
    let insert = key_name::resolve("insert").expect("insert code");
    let v = char_to_key('v').expect("v code").0;
    let sequence = plan_press_keys(&['\u{e016}', 'v']).expect("plan insert+v");
    assert_eq!(sequence.presses, vec![insert, v]);
    assert_eq!(sequence.releases, vec![v, insert]);
}

/// Unsupported private-use and off-layout keys fail before any key is sent.
#[test]
fn rejects_unsupported_keys() {
    assert!(plan_press_keys(&['\u{e000}']).is_err());
    assert!(plan_press_keys(&['\u{e0ff}']).is_err());
    assert!(plan_press_keys(&['\u{1f600}']).is_err());
}
