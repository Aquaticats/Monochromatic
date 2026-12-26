//! What:
//!     The program Monochromatic System Monitor.
//! Why:
//!     Everything it does is in the library beside this file,
//!     where it can be tested.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { run } from './lib.ts';
//! await run();
//! ```

/// What:
///     Starts the program.
///     An error is printed with everything that led to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await run();
/// ```
fn main() -> anyhow::Result<()> {
    return system_monitor_app::run();
}
