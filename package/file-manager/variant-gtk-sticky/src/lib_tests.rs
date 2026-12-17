// Unit tests for `crate::activate_window`. Exempt from require-rustdoc/max-lines because the file
// name ends in `_tests.rs`.

use std::cell::Cell;
use std::rc::Rc;

use file_manager::window_slot::WindowSlot;

use super::activate_window;

struct FakeWindow {
    presented: Rc<Cell<u32>>,
}

fn present_fake(window: &FakeWindow) {
    window.presented.set(window.presented.get() + 1);
}

fn counted_window(
    builds: &Rc<Cell<u32>>,
    presented: &Rc<Cell<u32>>,
) -> FakeWindow {
    builds.set(builds.get() + 1);
    return FakeWindow {
        presented: Rc::clone(presented),
    };
}

#[test]
fn repeated_activation_builds_once_and_close_allows_a_new_window() {
    let slot: WindowSlot<FakeWindow> = WindowSlot::new();
    let builds = Rc::new(Cell::new(0));
    let presented = Rc::new(Cell::new(0));
    activate_window(&slot, || return counted_window(&builds, &presented), present_fake);
    activate_window(&slot, || return counted_window(&builds, &presented), present_fake);
    activate_window(&slot, || return counted_window(&builds, &presented), present_fake);
    assert_eq!(builds.get(), 1);
    assert_eq!(presented.get(), 2);
    slot.close();
    activate_window(&slot, || return counted_window(&builds, &presented), present_fake);
    assert_eq!(builds.get(), 2);
    assert_eq!(presented.get(), 2);
}
