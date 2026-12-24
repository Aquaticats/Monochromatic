//! What:
//! The words of the one refusal of a removal that this cleanup reads.
//! Why:
//! Podman refuses to remove an image a container holds,
//! which keeps the image and is no failure of the pass.
//! Whether an image still exists is not read from words:
//! `podman image exists` answers it with its exit status (`lean_podman_real.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const IN_USE = 'image is in use by a container';
//! ```

/// The words of a Podman refusal that says a container holds the image,
/// measured on podman 6.1.3 (2026-11-08).
pub const IN_USE: &str = "image is in use by a container";
