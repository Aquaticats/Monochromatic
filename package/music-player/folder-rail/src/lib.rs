//! The folder rail shared by the desktop and Android music players.
//!
//! What:
//! this crate files folder names into the writing-system sections and cells of the folder picker's rail,
//! folds accented Latin leading letters under their plain letter (D216),
//! and computes the shortest rail offset that shows the letters whose folders are in view (D206).
//! It knows neither Slint nor Android,
//! so both apps can call one copy of the rule.
//! Why:
//! the desktop and Android players used to keep the rail model and the follow rule twice,
//! and the accented Latin rule differed between them;
//! one crate owns the answers and their table of cases.

/// What:
/// `pub mod folder_rail;` declares the rail sections,
/// cells,
/// script ranges and cell labels.
/// Why:
/// the picker needs one model for which section and letter each folder name stands under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as folderRail from "./folder_rail";
/// ```
pub mod folder_rail;

/// What:
/// `pub mod latin_initial;` declares the folding of an accented Latin initial to its plain base letter.
/// Why:
/// the rail and a loose track's letter page share one accented-letter rule (D216).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as latinInitial from "./latin_initial";
/// ```
pub mod latin_initial;

/// What:
/// `pub mod rail_follow;` declares the rule that chooses where the letter rail scrolls to show the letters in view.
/// Why:
/// the names list and the rail scroll apart,
/// so one pure rule keeps their positions together (D206).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as railFollow from "./rail_follow";
/// ```
pub mod rail_follow;

/// What:
/// `pub use folder_rail::{...};` offers the rail types and builder at the crate root.
/// Why:
/// the desktop and Android callers name `folder_rail::rail_for` and its records without a second module hop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { RailCell, RailScript, RailSection, railFor, scriptOf } from "./folder_rail";
/// ```
pub use folder_rail::{
    RailCell,
    RailScript,
    RailSection,
    rail_for,
    script_of,
};

/// What:
/// `pub use rail_follow::{...};` offers the follow record and rule at the crate root.
/// Why:
/// the picker hands drawn cell bounds to `rail_offset_showing_letters` and reads `RailLetterPlace`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { RailLetterPlace, railOffsetShowingLetters } from "./rail_follow";
/// ```
pub use rail_follow::{
    RailLetterPlace,
    rail_offset_showing_letters,
};

/// What:
/// `#[cfg(feature = "uniffi")] pub mod uniffi_ffi;` declares the UniFFI surface module.
/// Why:
/// the Android app binds to the shared rail model,
/// folding and follow rule through UniFFI's JNI backend,
/// while the desktop app keeps calling the Rust functions directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The generated binding module exports the shared functions and records.
/// ```
#[cfg(feature = "uniffi")]
pub mod uniffi_ffi;

// What:
// `#[cfg(feature = "uniffi")] uniffi::setup_scaffolding!();` declares this crate's UniFFI namespace.
// Why:
// the JNI backend reads the namespace and generated scaffolding from the crate's exported metadata;
// the macro is behind the feature so the desktop builds no UniFFI code.
//
// In TS you'd write (pseudocode):
// ```ts
// // No direct equivalent: the binding generator reads the module's exported metadata instead.
// ```
#[cfg(feature = "uniffi")]
uniffi::setup_scaffolding!();
