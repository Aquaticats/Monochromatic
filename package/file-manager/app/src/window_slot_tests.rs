// Unit tests for `crate::window_slot`. Exempt from require-rustdoc/max-lines because the file
// name ends in `_tests.rs`.

use std::cell::Cell;
use std::rc::Rc;

use super::WindowSlot;

struct FakeWindow {
    presented: Rc<Cell<u32>>,
}

fn present_fake(window: &FakeWindow) {
    window.presented.set(window.presented.get() + 1);
}

#[test]
fn activation_reuses_the_open_window_and_close_drops_it() {
    let slot: WindowSlot<FakeWindow> = WindowSlot::new();
    let count = Rc::new(Cell::new(0));
    assert!(!slot.present_open(present_fake));
    slot.store(FakeWindow {
        presented: Rc::clone(&count),
    });
    assert!(slot.present_open(present_fake));
    assert!(slot.present_open(present_fake));
    assert_eq!(count.get(), 2);
    slot.close();
    assert!(!slot.present_open(present_fake));
    assert_eq!(count.get(), 2);
    let after_close = Rc::new(Cell::new(0));
    slot.store(FakeWindow {
        presented: Rc::clone(&after_close),
    });
    assert!(slot.present_open(present_fake));
    assert_eq!(after_close.get(), 1);
}
