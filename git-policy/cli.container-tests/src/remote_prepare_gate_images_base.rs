//! What:
//!  The derived gate base image record and the locked toolchain reader.
//! Why:
//!  The base build records its tag and ID and reads the lock's compiler,
//!  while the derived build and stage live in their own module.
//!  Captured from `native-rented-gate-images.ts` and `native-test-base.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // ensureTheBase({ pulled })
//! ```

/// What:
/// imports the toolchain lock reader.
/// Why:
/// the gate base installs the locked Rust toolchain.
use crate::container_image_base_image::{
    LockedRustToolchainError,
    locked_rust_toolchain_from_text,
};
/// What:
/// imports the base lock and toolchain argument constant names.
/// Why:
/// the base image reads chromapm.lock.json and passes RUST_TOOLCHAIN.
use crate::container_image_base_image_constants::LOCK_FILE_NAME;
/// What:
/// imports the verification refusal type.
/// Why:
/// a missing or malformed lock refuses with NativeVerificationError.
use crate::remote_prepare_verification_error::NativeVerificationError;
/// What:
/// imports path types.
/// Why:
/// the lock path and repository root are filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `TestBase` is a derived base image and how it was reached.
/// Why:
///  The build context and containers start from its ID and tag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestBase = PulledCachyos & { readonly id: string; readonly tag: string; readonly built: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestBase {
    /// Content-addressed ID of the derived base.
    pub id: String,
    /// Tag naming the derived base inputs.
    pub tag: String,
    /// Whether this call built it.
    pub built: bool,
    /// Image reference the pull used.
    pub cachyos_image: String,
    /// Image ID of the pulled base.
    pub cachyos_image_id: String,
}

/// What:
///  `locked_rust_toolchain` reads the pinned toolchain from the root lock.
/// Why:
///  The gate base installs the lock's own dated nightly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function lockedRustToolchain(): Promise<string>
/// ```
pub(crate) fn locked_rust_toolchain(
    repository_root: &Path
) -> Result<String, NativeVerificationError> {
    let lock_path: PathBuf = repository_root.join(LOCK_FILE_NAME);
    let text: String = match std::fs::read_to_string(lock_path.as_path()) {
        Ok(value) => value,
        Err(error) => {
            return Err(NativeVerificationError::new(format!(
                "The gate's base image installs the Rust toolchain chromapm.lock.json records rather than the distribution's, and no lock was usable: {error}. Run this from inside the repository that holds the lock."
            )));
        }
    };
    match locked_rust_toolchain_from_text(text.as_str()) {
        Ok(toolchain) => return Ok(toolchain),
        Err(error) => {
            let reason: String = match error {
                LockedRustToolchainError::NotJson {
                    source,
                } => source.to_string(),
                LockedRustToolchainError::MissingToolchain => {
                    String::from("chromapm.lock.json has no tools.rust.version string")
                }
            };
            return Err(NativeVerificationError::new(format!(
                "The gate's base image installs the Rust toolchain chromapm.lock.json records rather than the distribution's, and no lock was usable: {reason}. Run this from inside the repository that holds the lock."
            )));
        }
    }
}
