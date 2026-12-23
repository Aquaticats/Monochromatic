//! What:
//!  Sidecar tests for the chosen guest record.
//! Why:
//!  The test builds a chosen guest from the real record type and reads both public fields back.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('chosen keeps the guest name and log folder', () => { expect(chosen.name).toBe('guest-a'); });
//! ```

/// Import every item of the parent module,
/// so the test builds a chosen guest from the real record type.
use super::*;

/// What:
///  Builds a chosen guest and checks its name and log folder read back unchanged.
/// Why:
///  The record's two public fields are what every guest script step reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('chosen keeps the guest name and log folder', () => { expect(chosen.name).toBe('guest-a'); });
/// ```
#[test]
fn chosen_keeps_the_guest_name_and_log_folder() {
    let chosen: GuestChosen = GuestChosen {
        name: String::from("guest-a"),
        log_dir: String::from("/logs"),
    };
    assert_eq!(chosen.name, "guest-a");
    assert_eq!(chosen.log_dir, "/logs");
}
