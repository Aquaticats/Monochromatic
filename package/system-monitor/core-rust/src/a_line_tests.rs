//! What:
//!     The controls of `a_line.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('FirstPlace', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './a_line.ts';
/// ```
use super::*;

/// Everything about one device stands together,
/// and two devices of a kind tell the same things in the same order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('places go by device first', () => ...);
/// ```
#[test]
fn places_go_by_device_first() {
    let in_order: [FirstPlace; 11] = [
        FirstPlace::of(Part::Processor, "", Shows::Use),
        FirstPlace::of(Part::Processor, "", Shows::Temperature),
        FirstPlace::of(Part::GraphicsCard, "0000:03:00.0", Shows::Use),
        FirstPlace::of(Part::GraphicsCard, "0000:03:00.0", Shows::Fan),
        FirstPlace::of(Part::GraphicsCard, "0000:0e:00.0", Shows::Use),
        // What is about all disks comes before the first of them.
        FirstPlace::of(Part::Disk, "", Shows::Waiting),
        FirstPlace::of(Part::Disk, "sda", Shows::Speed),
        FirstPlace::of(Part::Network, "wlan0", Shows::Temperature),
        FirstPlace::of(Part::Loopback, "lo", Shows::Speed),
        FirstPlace::of_thread(9, Shows::Clock),
        FirstPlace::of_thread(10, Shows::Use),
    ];
    // `windows` yields each pair of neighbours.
    for pair in in_order.windows(2) {
        assert!(pair[0] < pair[1], "{pair:?}");
    }
}
