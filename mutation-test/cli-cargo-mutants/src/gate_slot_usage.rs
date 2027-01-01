//! What:
//!  Exact usage text printed with every rejected gate slot option.
//! Why:
//!  Captured rejection messages include this text byte for byte.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { gateSlotUsage } from './gate-slot.ts';
//! ```

/// What:
///  Static usage text of the gate slot limiter.
///  `&str` borrows the compiled text (sibling `String`).
/// Why:
///  Every option error and the CLI's usage output name the accepted flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gateSlotUsage = 'Usage: gate-slot.ts ...';
/// ```
pub const GATE_SLOT_USAGE: &str = concat!(
    "Usage: gate-slot.ts [--slot-count <count>] [--lock-dir <dir>] [--poll-interval-ms <ms>] [--notice-interval-ms <ms>] [--] <command> [arguments...]\n",
    "\n",
    "Takes one of the host-wide slots at once when one is free, otherwise waits until a holder releases one (or dies),\n",
    "runs the command in it at the lowest nice priority with inherited stdio, and exits with the command status.\n",
    "While every slot is held it writes a notice naming the holders, and repeats it at the notice interval.\n",
    "The poll interval only bounds how long the wait goes without looking again; a release wakes it at once.\n",
    "The slot count defaults to $GATE_SLOT_COUNT, then 6; the lock directory to\n",
    "$GATE_SLOT_DIRECTORY, then <home>/temp/agent/gate-slots.",
);
