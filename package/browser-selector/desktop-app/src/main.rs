//! Presents the chooser for a single URL or local file supplied by the desktop,
//! in a process of its own.
//!
//! The picker server (`picker_server.rs`) shows the same window for the requests of a client;
//! what both do stands in the library (`lib.rs`),
//! and this program's own steps in `picker_on_its_own.rs` there.

/// What:
///     The operating system starts this function when it runs the selector.
///     `anyhow::Result<()>` is "done,
///     or any failure with its explanation".
///     `browser_selector::` is this package's library.
/// Why:
///     The CLI should report a failure if the picker cannot start at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// run(); // a failure ends the program with a diagnostic
/// ```
fn main() -> anyhow::Result<()> {
    return browser_selector::picker_on_its_own::run();
}
