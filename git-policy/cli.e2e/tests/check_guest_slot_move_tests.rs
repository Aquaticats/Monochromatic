//! What:
//!  Captured-case,
//!  marker-guard and real CLI caller tests for the slot-state guest driver port.
//! Why:
//!  The reference corpus pins the TypeScript outcomes,
//!  the marker guard holds the arm lines to the driver's list,
//!  and the binary tests exercise the runnable CLI over inert stand-ins.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node e2e/slot-state-and-move-refusal-guest.ts <step> [--name <guest>] ...
//! ```

use monochromatic_empty_home as _;

mod check_guest_slot_move_support;

#[path = "check_guest_slot_move_tests/build_cases.rs"]
mod build_cases;

#[path = "check_guest_slot_move_tests/cli_caller_cases.rs"]
mod cli_caller_cases;

#[path = "check_guest_slot_move_tests/fixture_cases.rs"]
mod fixture_cases;

#[path = "check_guest_slot_move_tests/marker_guard_cases.rs"]
mod marker_guard_cases;
