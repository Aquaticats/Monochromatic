//! Only a press of one of the notice's own buttons calls the app.

/// Imports the list the callback writes into.
use std::sync::{
    Arc,
    Mutex,
};

/// Imports what is tested.
use super::hear;
/// Imports what a press calls.
use crate::what_every_system_shares::press::on_press;
/// Imports what Windows reports of a toast.
use crate::windows::posted_toast::Heard;

#[test]
fn a_button_of_the_notice_calls_and_the_body_or_another_key_does_not() {
    let pressed: Arc<Mutex<Vec<String>>> = Arc::default();
    let record = Arc::clone(&pressed);
    let call = on_press(move |key: &str| record.lock().expect("no other holder").push(key.to_string()));
    let keys = vec!["learn".to_string()];
    for arguments in ["body", "", "button:other", "button:learn"] {
        hear(&Heard::Pressed(arguments.to_string()), &keys, Some(&call));
    }
    hear(&Heard::Dismissed, &keys, Some(&call));
    assert_eq!(*pressed.lock().expect("no other holder"), ["learn"]);
}
