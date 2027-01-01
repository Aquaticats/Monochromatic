//! What:
//!  The refusal of the lifted crate names readers.
//! Why:
//!  `liftedLibrariesOf` raises a plain `Error` for an unusable decision list,
//!  and a standing manifest read failure raises the file read error;
//!  both carry a plain `Error` class name and one sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! throw new Error(problem);
//! ```

crate::message_only_error!(
    /// What:
    ///  One plain refusal of the lifted crate names readers,
    ///  in the plain `Error` form the TypeScript throws.
    /// Why:
    ///  Every reader reports its own stable sentence,
    ///  and fixtures compare the normalized bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Error(message)
    /// ```
    LiftedCrateNamesError,
    "Error"
);
