//! What:
//!     One file of a recipe:
//!     its relative path,
//!     bytes,
//!     digest and execute permission.
//! Why:
//!     A caller copies these bytes into the guest and the digest covers all of them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // recipe-file.ts
//! export type RecipeFile = { path: string; executable: boolean; bytes: Uint8Array; sha256: string };
//! ```

/// What:
///     `struct RecipeFile` holds one file read from a recipe,
///     whether it is a script or a support file.
///     The sibling of `Recipe`,
///     which holds every file and the chosen target.
/// Why:
///     The reader returns the bytes a bake copies and the facts the digest covers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecipeFile = { path: string; executable: boolean; bytes: Uint8Array; sha256: string };
/// ```
#[derive(Debug, Eq, PartialEq)]
pub struct RecipeFile {
    /// What:
    ///     `path: String` is the file's path inside the recipe folder with `/` separators.
    ///     Its sibling `&str` would borrow from a path that no longer lives here.
    /// Why:
    ///     A single script keeps its file name and a folder keeps each relative path.
    pub path: String,
    /// What:
    ///     `executable: bool` is whether any execute bit is set on the file.
    ///     The sibling `u32` would hold a whole mode,
    ///     whose read and write bits are not what a machine runs.
    /// Why:
    ///     Changing a file from runnable to not runnable changes its recipe digest.
    pub executable: bool,
    /// What:
    ///     `bytes: Vec<u8>` owns every byte of the file.
    ///     Its sibling `&[u8]` would borrow from a file that must outlive the read.
    /// Why:
    ///     A bake copies these bytes into the guest.
    pub bytes: Vec<u8>,
    /// What:
    ///     `sha256: String` is the lower-case hexadecimal SHA-256 of `bytes`.
    ///     Its sibling `[u8; 32]` would hold raw digest bytes that the canonical JSON cannot carry whole.
    /// Why:
    ///     The recipe digest covers each file's content digest rather than its bytes again.
    pub sha256: String,
}
