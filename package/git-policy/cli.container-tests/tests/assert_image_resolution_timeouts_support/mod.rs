//! What:
//!  Support modules for the held image resolution timeout controls.
//! Why:
//!  The controls replay TypeScript-captured cases through `fuzz_base_image_with`,
//!  observe the stand-in's child process while a call is held,
//!  and assert that the resolver leaves no child process behind.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { runHeldCase } from './assert-image-resolution-timeouts-support.ts';
//! ```

pub mod case_fixture;
pub mod process_table;
pub mod replay;
pub mod standin;
