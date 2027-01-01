//! What:
//!  Shared readers and disposable case builders for the slot-state guest tests.
//! Why:
//!  Every fixture case and CLI caller test needs the same isolated case folders and stand-ins.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { fixture, freshCase, environmentVariables } from './support';
//! ```

pub mod case;
pub mod fixture_io;
pub mod markers;
pub mod run_cases;
