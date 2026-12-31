//! UniFFI surface of the shared theme color roles behind the `uniffi` feature.
//!
//! What:
//! `derive_roles` takes one optional 8-bit root color and returns both derived schemes as UniFFI records,
//! so the Android app reads the same role values the desktop derives.
//! Why:
//! the crate owns the OKLCH math and both role tables;
//! Android keeps only its platform accent reader and its Material slot mapping,
//! and calls this function through the generated JNI bindings.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function deriveRoles(root: Srgb8 | null): ThemePalette { return deriveRolesImpl(root); }
//! ```

/// What:
///     `use crate::oklch::Srgb8;` imports the 8-bit display color record.
/// Why:
///     UniFFI exports this type as a Kotlin record,
///     so the accepted root color and every returned role channel use one shared value type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Srgb8 } from "./oklch";
/// ```
use crate::oklch::Srgb8;

/// What:
///     `use crate::ThemePalette;` imports the record holding both derived schemes.
/// Why:
///     the exported function returns it without redefining the scheme's fields at the boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ThemePalette } from "./lib";
/// ```
use crate::ThemePalette;

/// What:
///     `pub fn derive_roles(root: Option<Srgb8>) -> ThemePalette` exposes the shared derivation to Kotlin.
///     `Option<Srgb8>` is Rust's "value or nothing",
///     like `T | undefined`,
///     so `None` stands for the device exposing no accent.
/// Why:
///     Android calls it at app start and on an accent change,
///     so both schemes come from the one shared crate instead of a Kotlin copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function deriveRoles(root: Srgb8 | null): ThemePalette { return deriveRolesImpl(root); }
/// ```
#[uniffi::export]
pub fn derive_roles(root: Option<Srgb8>) -> ThemePalette {
    // What:     `crate::derive_roles(root)` delegates to the crate's own derivation and returns its palette.
    // Why:      UniFFI only wraps the existing function; the derivation stays in one place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return deriveRolesImpl(root);
    // ```
    return crate::derive_roles(root);
}
