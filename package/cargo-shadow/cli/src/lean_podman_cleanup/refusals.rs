//! What:
//! The words of the refusals of a removal that this cleanup reads.
//! Why:
//! Podman refuses to remove an image a container holds,
//! and a container that runs or that another one depends on,
//! each of which keeps the thing and is no failure of the pass.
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

/// The words of the refusal of a plain `podman rm` for a container that runs or is paused
/// (`checkReadyForRemoval` in `libpod/container_internal.go` of Podman 6.2.1).
pub const RUNNING_REFUSAL: &str = "running or paused containers cannot be removed";

/// The words of the refusal of a plain `podman rm` for a container another one depends on
/// (`removeContainer` in `libpod/runtime_ctr.go` of Podman 6.2.1).
pub const DEPENDENTS_REFUSAL: &str = "has dependent containers";
