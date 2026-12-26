//! Only a press of one of the notice's own buttons calls the app.

/// What:
///     `Arc` is a pointer that several owners share,
///     also across threads;
///     its sibling `Rc` is for one thread only.
/// Why:
///     The callback and the test share the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object reference is shared.
/// ```
use std::sync::Arc;

/// What:
///     `Mutex` is the standard library's lock:
///     one holder at a time reaches the value inside.
///     Its sibling `RwLock` lets many read at once.
/// Why:
///     The callback writes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: one thread, so there is nothing to lock.
/// ```
use std::sync::Mutex;

/// What:
///     `hear` acts on what was heard of a notice.
/// Why:
///     The function under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hear } from './poster';
/// ```
use super::hear;

/// What:
///     `on_press` makes an `OnPress` of a function.
/// Why:
///     The test makes its own callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { onPress } from '../what_every_system_shares/press';
/// ```
use crate::what_every_system_shares::press::on_press;

/// What:
///     `Heard` is what Windows reports of a toast.
/// Why:
///     The test says what Windows heard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Heard } from './posted_toast';
/// ```
use crate::windows::posted_toast::Heard;

/// What:
///     `#[test]` marks a function the test runner calls;
///     the test fails when it panics.
/// Why:
///     Only our buttons may call the app.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('name', () => {});
/// ```
#[test]
fn a_button_of_the_notice_calls_and_the_body_or_another_key_does_not() {
    // What:
    //     `Mutex` is a lock around a value: `.lock()` waits for it and hands out a guard, and dropping the guard releases it.
    // Why:
    //     The pressed keys are recorded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Built in: one thread, so nothing to lock.
    // ```
    let pressed: Arc<Mutex<Vec<String>>> = Arc::default();
    // What:
    //     `Arc::clone(&x)` makes one more pointer to the same value; nothing inside is copied.
    // Why:
    //     The callback takes its own pointer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const same = x;
    // ```
    let record = Arc::clone(&pressed);
    // What:
    //     `|input| ...` is a function written in place; `move` before it makes it take the variables it uses with it instead of borrowing them.
    // Why:
    //     It records each key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // (input) => ...
    // ```
    let call = on_press(move |key: &str| {
        record
            .lock()
            .expect("no other holder")
            .push(key.to_string())
    });
    let keys = vec!["learn".to_string()];
    // What:
    //     `for x in list` runs the block once for each item.
    // Why:
    //     Each thing a press could report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const x of list) {}
    // ```
    for arguments in ["body", "", "button:other", "button:learn"] {
        hear(&Heard::Pressed(arguments.to_string()), &keys, Some(&call));
    }
    hear(&Heard::Dismissed, &keys, Some(&call));
    // What:
    //     `.expect("words")` takes the success value out, and ends the test with those words on a failure.
    // Why:
    //     Only the one button is in the list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // A throw fails the test by itself.
    // ```
    assert_eq!(*pressed.lock().expect("no other holder"), ["learn"]);
}

/// A press on the body presses no button;
/// Windows opens the toast click scheme for the body.
#[test]
fn a_click_on_the_body_presses_no_button() {
    let pressed = Mutex::new(Vec::<String>::new());
    let call = on_press(|key: &str| {
        pressed
            .lock()
            .expect("no other holder")
            .push(key.to_string())
    });
    let keys = vec!["body".to_string()];
    hear(&Heard::Pressed("body".to_string()), &keys, Some(&call));
    assert!(pressed.lock().expect("no other holder").is_empty());
}
