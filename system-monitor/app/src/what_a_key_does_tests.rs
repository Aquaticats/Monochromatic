//! What:
//!     The controls of `what_a_key_does.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('pressKey', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './what_a_key_does.ts';
/// ```
use super::*;
/// Lines and pages for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { IN_A_ROW, line, orderOf, pageOf, pageWith } from './lines_for_tests.ts';
/// ```
use crate::lines_for_tests::{
    IN_A_ROW,
    line,
    order_of,
    page_of,
    page_with,
};
/// What a number counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Unit } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::Unit;

/// No key held down.
const NONE: Held = Held {
    shift: false,
    control: false,
    alt: false,
};

/// Shift held down.
const SHIFT: Held = Held {
    shift: true,
    control: false,
    alt: false,
};

/// Control held down.
const CONTROL: Held = Held {
    shift: false,
    control: true,
    alt: false,
};

/// Alt held down.
const ALT: Held = Held {
    shift: false,
    control: false,
    alt: true,
};

/// Control and Shift held down.
const CONTROL_SHIFT: Held = Held {
    shift: true,
    control: true,
    alt: false,
};

/// Alt and Shift held down.
const ALT_SHIFT: Held = Held {
    shift: true,
    control: false,
    alt: true,
};

/// Presses one key after another with the same keys held down.
fn press(
    page: &mut Page,
    keys: &[Key],
    held: Held,
) {
    for key in keys {
        assert!(page.press_key(*key, held), "{key:?}");
    }
}

/// An arrow goes to the next graph and selects it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('arrows walk and select', () => ...);
/// ```
#[test]
fn arrows_walk_and_select() {
    // Two full rows and two graphs more.
    let mut page: Page = page_of(2 * IN_A_ROW + 2);
    let row: i32 = IN_A_ROW as i32;
    let last: i32 = 2 * row + 1;
    press(&mut page, &[Key::Right, Key::Right], NONE);
    assert_eq!((page.current(), page.selected()), (Some(2), vec![2]));
    press(&mut page, &[Key::Down], NONE);
    assert_eq!(page.current(), Some(2 + row));
    // The last row has no graph below this one, so the closest of it takes over.
    press(&mut page, &[Key::Down], NONE);
    assert_eq!(page.current(), Some(last));
    press(&mut page, &[Key::Down, Key::Right], NONE);
    assert_eq!(page.current(), Some(last));
    press(&mut page, &[Key::Up, Key::Left], NONE);
    assert_eq!(page.current(), Some(row));
    press(&mut page, &[Key::End], NONE);
    assert_eq!(page.current(), Some(last));
    press(&mut page, &[Key::Home, Key::Left, Key::Up], NONE);
    assert_eq!((page.current(), page.selected()), (Some(0), vec![0]));
}

/// Page Down goes one window further.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a page is a window high', () => ...);
/// ```
#[test]
fn a_page_is_a_window_high() {
    let mut page: Page = page_of(100);
    press(&mut page, &[Key::PageDown], NONE);
    let row: i32 = IN_A_ROW as i32;
    assert_eq!(page.current(), Some(i32::from(WHOLE_PAGE) * row));
    press(&mut page, &[Key::PageDown], NONE);
    // There is less than a window left, so it stops in the last row.
    assert_eq!(page.current(), Some(99 / row * row));
    press(&mut page, &[Key::PageUp, Key::PageUp], NONE);
    assert_eq!(page.current(), Some(0));
}

/// With Shift the selection grows,
/// and with Control only the outline moves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('shift reaches and control only looks', () => ...);
/// ```
#[test]
fn shift_reaches_and_control_only_looks() {
    let mut page: Page = page_of(2 * IN_A_ROW);
    press(&mut page, &[Key::Right], NONE);
    press(&mut page, &[Key::Right, Key::Down], SHIFT);
    let below: Vec<i32> = (1..=2 + IN_A_ROW as i32).collect();
    assert_eq!(page.selected(), below);
    press(&mut page, &[Key::Up], SHIFT);
    assert_eq!(page.selected(), [1, 2]);
    press(&mut page, &[Key::Right, Key::Right], CONTROL);
    assert_eq!((page.current(), page.selected()), (Some(4), vec![1, 2]));
    press(&mut page, &[Key::Space], CONTROL);
    assert_eq!(page.selected(), [1, 2, 4]);
    press(&mut page, &[Key::Space], CONTROL);
    assert_eq!(page.selected(), [1, 2]);
}

/// Everything can be selected,
/// or everything else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('all or the others can be selected', () => ...);
/// ```
#[test]
fn all_or_the_others_can_be_selected() {
    let mut page: Page = page_of(4);
    press(&mut page, &[Key::Right], NONE);
    press(&mut page, &[Key::A], CONTROL_SHIFT);
    assert_eq!(page.selected(), [0, 2, 3]);
    press(&mut page, &[Key::A], CONTROL);
    assert_eq!(page.selected(), [0, 1, 2, 3]);
}

/// The space bar turns selecting on,
/// arrows then only move,
/// and Enter adds and takes away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('selecting works from the keyboard', () => ...);
/// ```
#[test]
fn selecting_works_from_the_keyboard() {
    let mut page: Page = page_of(5);
    assert!(!page.press_key(Key::Enter, NONE), "it means nothing yet");
    press(
        &mut page,
        &[Key::Space, Key::Enter, Key::Right, Key::Right, Key::Enter],
        NONE,
    );
    assert!(page.is_selecting());
    assert_eq!(page.selected(), [0, 2]);
    // Escape ends selecting first and the selection after that.
    press(&mut page, &[Key::Escape], NONE);
    assert_eq!((page.is_selecting(), page.selected()), (false, vec![0, 2]));
    press(&mut page, &[Key::Escape], NONE);
    assert!(page.selected().is_empty());
    assert!(!page.press_key(Key::Escape, NONE), "nothing is left to end");
}

/// Alt and an arrow move the selected graphs by one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('alt moves graphs', () => ...);
/// ```
#[test]
fn alt_moves_graphs() {
    let mut page: Page = page_of(5);
    assert!(!page.press_key(Key::Right, ALT), "nothing is selected");
    press(&mut page, &[Key::Right], NONE);
    press(&mut page, &[Key::Right], SHIFT);
    press(&mut page, &[Key::Right], ALT);
    assert_eq!(order_of(&page), [0, 3, 1, 2, 4]);
    press(&mut page, &[Key::Right, Key::Right], ALT);
    assert_eq!(order_of(&page), [0, 3, 4, 1, 2]);
    press(
        &mut page,
        &[Key::Left, Key::Left, Key::Left, Key::Left],
        ALT,
    );
    assert_eq!(order_of(&page), [1, 2, 0, 3, 4]);
    assert!(!page.press_key(Key::A, ALT));
}

/// Alt,
/// Shift and an arrow resize them by a twelfth.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('alt and shift resize graphs', () => ...);
/// ```
#[test]
fn alt_and_shift_resize_graphs() {
    let mut page: Page = page_of(2);
    press(&mut page, &[Key::A], CONTROL);
    press(&mut page, &[Key::Right, Key::Down, Key::Down], ALT_SHIFT);
    let size = |of: &Page| -> (u8, u8) {
        return (
            of.arrangement().graphs[1].width,
            of.arrangement().graphs[1].height,
        );
    };
    assert_eq!(size(&page), (3, 3));
    press(
        &mut page,
        &[Key::Left, Key::Left, Key::Left, Key::Up],
        ALT_SHIFT,
    );
    assert_eq!(size(&page), (1, 2));
}

/// Every command has a key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('commands have keys', () => ...);
/// ```
#[test]
fn commands_have_keys() {
    let mut page: Page = page_with(
        ["Down", "Up"]
            .map(|name| return line("card", name, Unit::BytesPerSecond, 0))
            .to_vec(),
    );
    press(&mut page, &[Key::A], CONTROL);
    press(&mut page, &[Key::M], CONTROL_SHIFT);
    assert_eq!(page.places().len(), 2);
    press(&mut page, &[Key::M], CONTROL);
    assert_eq!(page.places().len(), 1);
    press(&mut page, &[Key::Delete], NONE);
    assert!(page.places().is_empty());
    press(&mut page, &[Key::Z, Key::Z], CONTROL);
    assert_eq!(page.places().len(), 2);
    press(&mut page, &[Key::Z], CONTROL_SHIFT);
    press(&mut page, &[Key::Y], CONTROL);
    assert!(page.places().is_empty());
    press(&mut page, &[Key::Z], CONTROL);
    press(&mut page, &[Key::A, Key::D], CONTROL);
    assert_eq!((page.places().len(), page.selected().len()), (2, 1));
    // Without Control the letters mean nothing.
    for key in [Key::A, Key::D, Key::M, Key::Y, Key::Z] {
        assert!(!page.press_key(key, NONE));
    }
}

/// An empty page takes every key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an empty page takes every key', () => ...);
/// ```
#[test]
fn an_empty_page_takes_every_key() {
    let mut page: Page = page_of(0);
    for key in [
        Key::Left,
        Key::Down,
        Key::PageUp,
        Key::End,
        Key::Delete,
        Key::Space,
    ] {
        page.press_key(key, NONE);
        page.press_key(key, CONTROL);
        page.press_key(key, SHIFT);
        page.press_key(key, ALT);
    }
    assert_eq!(page.current(), None);
}
