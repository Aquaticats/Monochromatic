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

mod lock_fields;
mod locked_releases;
mod pin_digests;
mod the_pins;
mod toolchain_pins;

pub use lock_fields::{
    TOOLCHAIN_LOCK_FILE_NAME,
    text_in_lock,
};
pub use locked_releases::download_in_lock;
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
