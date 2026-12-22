//! What:
//!  Unit checks of the driver error class names and sentences.
//! Why:
//!  The captured fixture comparisons depend on plain and guest-driver names staying apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(error.name).toBe('GuestDriverError');
//! ```

use super::*;

/// Every constructor keeps its captured class name and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new GuestDriverError('x').name === 'GuestDriverError';
/// ```
#[test]
fn error_constructors_keep_their_type_names() {
    let plain = CheckGuestSlotMoveError::plain(String::from("plain sentence"));
    assert_eq!(plain.name(), "Error");
    assert_eq!(plain.message(), "plain sentence");
    let guest = CheckGuestSlotMoveError::guest_driver(String::from("guest sentence"));
    assert_eq!(guest.name(), "GuestDriverError");
    assert_eq!(guest.message(), "guest sentence");
    let native = CheckGuestSlotMoveError::from(NativeVerificationError::new("copy sentence"));
    assert_eq!(native.name(), "NativeVerificationError");
    assert_eq!(native.message(), "copy sentence");
    assert_eq!(native.to_string(), "copy sentence");
}
