//! What:
//!  Repository names,
//!  build-argument names,
//!  public tags and exported host paths of the test base images.
//! Why:
//!  The lock/tag logic and the Containerfile naming rules both read these values,
//!  and keeping them in one sibling lets those files depend one way only.
//!  Captured from `package/git-policy/cli/bin/native-test-base-the-base-image.ts`
//!  and `package/git-policy/cli/bin/native-test-base.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import * as base from './native-test-base-the-base-image.ts';
//! ```

/// Import path types for the exported host paths.
use std::path::{
    Path,
    PathBuf,
};

/// Repository of the gate's base image.
pub const GATE_REPOSITORY: &str = "localhost/git-policy-native-test-base";
/// Repository of the end-to-end suite's base image.
pub const END_TO_END_REPOSITORY: &str = "localhost/cli-git-concurrent-e2e";
/// Build-argument name carrying the browserslist data lock text.
pub const BROWSERSLIST_DATA_LOCK_ARGUMENT: &str = "BROWSERSLIST_DATA_LOCK";
/// Build-argument name carrying the browserslist download program text.
pub const BROWSERSLIST_DATA_DOWNLOAD_ARGUMENT: &str = "BROWSERSLIST_DATA_DOWNLOAD";
/// Build-argument name carrying the locked Rust toolchain name.
pub const RUST_TOOLCHAIN_BUILD_ARGUMENT_NAME: &str = "RUST_TOOLCHAIN";
/// Temporary directory the Podman build environment uses.
pub const PODMAN_BUILD_TEMP_DIRECTORY: &str = "/dev/shm";
/// File name of the toolchain lock at the repository root.
pub const LOCK_FILE_NAME: &str = "chromapm.lock.json";
/// Name of the build argument that carries the CachyOS image reference.
pub const CACHYOS_IMAGE_BUILD_ARGUMENT_NAME: &str = "CACHYOS_IMAGE";
/// CachyOS image for the plain x86-64 level,
/// on its latest tag.
pub const CACHYOS_IMAGE_PLAIN: &str = "docker.io/cachyos/cachyos:latest";
/// CachyOS image for the v3 level,
/// on its latest tag.
pub const CACHYOS_IMAGE_V3: &str = "docker.io/cachyos/cachyos-v3:latest";
/// CachyOS image for the v4 level,
/// on its latest tag.
pub const CACHYOS_IMAGE_V4: &str = "docker.io/cachyos/cachyos-v4:latest";
/// Every image reference the resolver may name,
/// in the order diagnostics list them.
pub const CACHYOS_IMAGES_LATEST: [&str; 3] =
    [CACHYOS_IMAGE_V4, CACHYOS_IMAGE_V3, CACHYOS_IMAGE_PLAIN];
/// Prefix of an image ID printed by `podman image inspect`.
pub(crate) const DIGEST_PREFIX: &str = "sha256:";
/// Brace-opened variable form of the base image build argument.
pub(crate) const BASE_IMAGE_ARGUMENT_INSTRUCTION: &str = "ARG CACHYOS_IMAGE";
/// Instruction prefix that starts a Containerfile stage.
pub(crate) const FROM_INSTRUCTION: &str = "FROM ";
/// Digest marker refused in base image references and Containerfile text.
pub(crate) const DIGEST_MARKER: &str = "@sha256:";
/// Number of hexadecimal digits kept in an image tag.
pub(crate) const TAG_HASH_LENGTH: usize = 12;
/// Number of hexadecimal digits in a bare image ID.
pub(crate) const IMAGE_ID_DIGITS: usize = 64;

/// The repository root,
/// found from this crate's manifest directory so no working directory matters.
pub fn repository_root() -> PathBuf {
    let manifest_directory: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root: &Path = manifest_directory
        .ancestors()
        .nth(3)
        .expect("the sidecar crate sits three directories below the repository root");
    return root.to_path_buf();
}

/// Absolute path of the gate base Containerfile.
pub fn gate_containerfile_path() -> PathBuf {
    return repository_root().join("package/git-policy/cli/native-test-base.Containerfile");
}

/// Absolute path of the repository's browserslist data lock.
pub fn browserslist_data_lock_path() -> PathBuf {
    return repository_root().join("browserslist-data.lock.json");
}

/// Absolute path of the browserslist data download program.
pub fn browserslist_data_download_path() -> PathBuf {
    return repository_root()
        .join("package/git-policy/cli/native-test-base/browserslist-data-download.py");
}

/// Absolute path of the end-to-end base Containerfile.
pub fn end_to_end_containerfile_path() -> PathBuf {
    return repository_root().join("package/git-policy/cli/e2e/concurrent-commits.Containerfile");
}
