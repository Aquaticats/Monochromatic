// Unit tests for `crate::window_slot`. Exempt from require-rustdoc/max-lines because the file
// name ends in `_tests.rs`.

use std::cell::Cell;

use super::WindowSlot;

#[test]
fn activation_reuses_the_open_window_and_close_drops_it() {
    let slot: WindowSlot<u32> = WindowSlot::new();
    let built = Cell::new(0u32);
    let presented = Cell::new(0u32);
    slot.activate(
        || {
            built.set(built.get() + 1);
            return 7;
        },
        |_| {
            presented.set(presented.get() + 1);
        },
    );
    slot.activate(
        || {
            built.set(built.get() + 1);
            return 8;
        },
        |_| {
            presented.set(presented.get() + 1);
        },
    );
    assert_eq!(built.get(), 1);
    assert_eq!(presented.get(), 1);
    slot.close();
    slot.activate(
        || {
            built.set(built.get() + 1);
            return 9;
        },
        |_| {
            presented.set(presented.get() + 1);
        },
    );
    assert_eq!(built.get(), 2);
    assert_eq!(presented.get(), 1);
}
