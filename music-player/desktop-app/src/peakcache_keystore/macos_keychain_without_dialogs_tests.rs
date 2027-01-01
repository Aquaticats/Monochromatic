//! Tests of the switch that keeps the keychain's dialogs away.

use super::*;

/// Whether the file-based keychain may show dialogs in this process now.
fn dialogs_allowed() -> bool {
    let mut state: u8 = 0;
    let status = unsafe { SecKeychainGetUserInteractionAllowed(&raw mut state) };
    assert_eq!(
        status, ERR_SEC_SUCCESS,
        "the system says how the switch stands"
    );
    return state != 0;
}

#[test]
fn quiet_keychain_turns_user_interaction_off_and_restores_it() {
    unsafe {
        SecKeychainSetUserInteractionAllowed(1);
    }
    {
        let _quiet = turn_keychain_dialogs_off().expect("quiet interaction can be entered");
        assert!(
            !dialogs_allowed(),
            "the quiet guard turns legacy keychain interaction off"
        );
    }
    assert!(
        dialogs_allowed(),
        "the quiet guard restores interaction to what it was"
    );
    unsafe {
        SecKeychainSetUserInteractionAllowed(0);
    }
    {
        let _quiet = turn_keychain_dialogs_off().expect("quiet interaction can be entered");
    }
    assert!(
        !dialogs_allowed(),
        "the quiet guard leaves an already disabled setting disabled"
    );
    unsafe {
        SecKeychainSetUserInteractionAllowed(1);
    }
}
