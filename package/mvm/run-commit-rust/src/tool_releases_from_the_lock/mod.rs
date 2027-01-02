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
//! - `lock_on_main.rs`:
//!   what the lock on `main` is from what Git answered.

mod lock_fields;
mod lock_on_main;
mod locked_releases;
mod pin_digests;
mod the_pins;
mod toolchain_pins;

pub use lock_fields::{
    TOOLCHAIN_LOCK_FILE_NAME,
    text_in_lock,
};
pub use lock_on_main::lock_text_on_main;
pub use locked_releases::{
    download_in_lock,
    lock_artifact_of,
};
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
pub use toolchain_pins::{
    PODMAN_RELEASE,
    read_toolchain_pins,
};
