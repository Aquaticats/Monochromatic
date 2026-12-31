//! What:
//!  The typed refusal of the split printed manifest names reading.
//! Why:
//!  A placement data file that cannot be read stops round eight before it can answer,
//!  and callers keep one typed error with the sentence the reading would print.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // throw new Error(message);
//! ```

crate::message_only_error!(
    /// What:
    ///  A reading of the split printed manifest names that could not answer,
    ///  in the plain `Error` form the TypeScript throws.
    /// Why:
    ///  Round eight returns its reading or this refusal,
    ///  so a caller tells a missing data file from a tree that read not done.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type SplitPrintedManifestNamesReadError = Error & { message: string };
    /// ```
    SplitPrintedManifestNamesReadError,
    "Error"
);
