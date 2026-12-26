//! Tests for the macOS Keychain adapter that never show a dialog.

use super::*;

#[test]
fn quiet_keychain_turns_user_interaction_off_and_restores_it() {
    unsafe {
        SecKeychainSetUserInteractionAllowed(1);
    }
    {
        let _quiet = enter_quiet_interaction().expect("quiet interaction can be entered");
        assert_eq!(
            user_interaction_allowed(),
            Some(false),
            "the quiet guard turns legacy keychain interaction off"
        );
    }
    assert_eq!(
        user_interaction_allowed(),
        Some(true),
        "the quiet guard restores interaction to what it was"
    );
    unsafe {
        SecKeychainSetUserInteractionAllowed(0);
    }
    {
        let _quiet = enter_quiet_interaction().expect("quiet interaction can be entered");
    }
    assert_eq!(
        user_interaction_allowed(),
        Some(false),
        "the quiet guard leaves an already disabled setting disabled"
    );
    unsafe {
        SecKeychainSetUserInteractionAllowed(1);
    }
}
