//! What:
//!     The window as Rust code,
//!     written by Slint from the files in `ui` when the program is built.
//! Why:
//!     That code does not follow this repository's rules.
//!     In a module of its own it can be left out of them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from './generated/app.ts';
//! ```

slint::include_modules!();
