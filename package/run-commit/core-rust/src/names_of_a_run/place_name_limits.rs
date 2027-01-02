//! What:
//!     The length and suffix limits one place hands in for its names.
//! Why:
//!     This crate names no provider;
//!     the provider side passes its own limits.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/run-commit/place-name-limits.ts
//! ```

/// One place's name limits and suffix widths.
pub struct PlaceNameLimits {
    /// Longest machine name after `mvm-` (or the full name where mvm adds no prefix).
    pub machine_name_max_chars: usize,
    /// Longest template or disk name after `mvm-` where mvm adds its prefix.
    pub template_name_max_chars: usize,
    /// Hexadecimal digits in the random suffix of a machine name.
    pub machine_random_hex_digits: usize,
    /// Hexadecimal digits of the worktree digest in a template name.
    pub template_hash_hex_digits: usize,
}
