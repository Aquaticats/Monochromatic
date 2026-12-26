//! The toast activator class accepts a body or button activation and returns success.

use windows::Win32::UI::Notifications::INotificationActivationCallback;
use windows::core::HSTRING;

use super::ToastActivator;

#[test]
fn the_activator_accepts_a_body_or_button_activation() {
    let activator: INotificationActivationCallback = ToastActivator.into();
    for arguments in ["body", "button:pause", ""] {
        let result = unsafe {
            activator.Activate(
                &HSTRING::from("Monochromatic.Test"),
                &HSTRING::from(arguments),
                &[],
            )
        };
        assert!(result.is_ok(), "{arguments:?}: {result:?}");
    }
}
