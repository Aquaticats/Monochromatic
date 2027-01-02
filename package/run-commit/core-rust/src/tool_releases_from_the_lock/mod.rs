//! The releases and digests of the build tools,
//! read from the text of `chromapm.lock.json`.
//!
//! It replaces `package/mvm/cli/src/backend/run-commit/toolchain-lock-read.ts`,
//! `package/mvm/cli/src/backend/run-commit/toolchain-pins.ts` and
//! `package/mvm/cli/src/toolchain-lock-on-main.ts`.
//! Piece 3a of the plan.
//!
//! Nothing here reads a file,
//! starts a program,
//! asks the clock or reads an
//! environment variable:
//! what a function needs from outside comes in as an
//! argument.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `the_pins.rs`:
//!   the shapes one lock read hands back and the architecture's artifact-row word.
//! - `lock_fields.rs`:
//!   the walks and refusals that read fields,
//!   texts,
//!   environment values and
//!   name lists out of a parsed lock.
//! - `locked_releases.rs`:
//!   one download row of the lock for one architecture.
//! - `pin_digests.rs`:
//!   the two template digests,
//!   hashing the exact JSON spelling of the pinned rows.
//! - `toolchain_pins.rs`:
//!   the whole pins reading with its digests and the static podman row.
//!
//! Reading the lock on `main` stays with the caller:
//! it runs `git show refs/heads/main:./chromapm.lock.json`
//! and keeps Git's stdout only when Git exited with status 0;
//! no function here only hands its argument on for that.

/// Declare the file that reads fields out of a parsed lock.
mod lock_fields;

/// Declare the file that reads one download row of the lock.
mod locked_releases;

/// Declare the file that builds the two template digests.
mod pin_digests;

/// Declare the file that holds the shapes one lock read hands back.
mod the_pins;

/// Declare the file that reads the whole pins from one lock text.
mod toolchain_pins;

/// Re-export the lock file name and the text reader of `lock_fields.rs`:
/// the recipe pins piece reads other rows with them.
pub use lock_fields::{
    TOOLCHAIN_LOCK_FILE_NAME,
    text_in_lock,
};

/// Re-export the one download row reader of `locked_releases.rs`:
/// the recipe pins piece reads architecture rows with it.
pub use locked_releases::download_in_lock;

/// Re-export the pin shapes of `the_pins.rs`:
/// the run names the fields of one lock read.
pub use the_pins::{
    AndroidSdkPins,
    Architecture,
    DownloadedRelease,
    JavaPins,
    NextestPins,
    ReadToolchainPins,
    RustPins,
    ToolchainPins,
};
/// Re-export the static podman release and the whole pins reader of
/// `toolchain_pins.rs`:
/// the run reads the pins with it and verification names the release.
pub use toolchain_pins::{
    PODMAN_RELEASE,
    PODMAN_TARBALL_SHA256,
    read_toolchain_pins,
};
