//! The screen reader a session can host (`--screen-reader`).

/// Which screen reader the session starts and isolates.
///
/// What:
///      `pub enum ScreenReaderChoice { Orca }`.
///  A closed set of screen readers;
///  `Orca` is the only value this version accepts.
/// Why:
///       The configuration,
///      the startup code,
///      and the control answers name one
///  typed choice instead of a raw string that could be misspelled later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScreenReaderChoice = "orca";
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenReaderChoice {
    /// The Orca screen reader on the host.
    Orca,
}

/// Parsing the `--screen-reader` value.
impl ScreenReaderChoice {
    /// Turn a command-line value into the screen reader it names.
    ///
    /// What:
    ///      `pub fn parse(value: &str) -> Result<Self, String>`.
    ///  `"orca"` becomes [`ScreenReaderChoice::Orca`];
    ///  every other value is an error naming the valid values.
    /// Why:
    ///       The parser unit tests and the runtime message share one list of valid names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function parseScreenReader(value: string): ScreenReaderChoice {
    ///   if (value === "orca") return "orca";
    ///   throw new Error(`unknown screen reader ${value}; valid values are: orca`);
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// Fails with a message naming the value and the valid values when `value` is not `orca`.
    pub fn parse(value: &str) -> Result<Self, String> {
        if value == "orca" {
            // What: `Self::Orca` is the single variant accepted by the parser.
            // Why:  The CLI grammar lists the same word in `value_parser`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return "orca";
            // ```
            return Ok(Self::Orca);
        }
        // What: `Err(format!(...))` builds the borrowed-free error string for clap or a caller.
        // Why:  An unknown name must fail before any helper starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`unknown screen reader ${value}; valid values are: orca`);
        // ```
        return Err(format!(
            "unknown screen reader {value:?}; valid values are: orca"
        ));
    }
}

/// Unit tests for the screen reader value parser.
#[cfg(test)]
#[path = "screen_reader_choice_tests.rs"]
mod tests;
