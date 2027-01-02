//! What:
//!     The releases the dev-tools image recipe pins without the lock:
//!     the versions,
//!     addresses and sha256 digests of Git,
//!     git-lfs,
//!     OpenSSH,
//!     the static podman archive and the rustup installer,
//!     plus the Rust target triple of each architecture.
//! Why:
//!     A recipe pin is either read from `chromapm.lock.json` or recorded here,
//!     and every line that downloads a release needs its address and digest
//!     from one place.
//!     This file only builds values;
//!     no file is read and no program is started.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // dev-tools-recipe-pins.ts, the constants and shapes above devToolsPinsOf
//! ```

/// Import the architecture type of the folder's systems file,
/// because each architecture has its own release addresses and target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DevToolsArchitecture } from './dev-tools-recipe-systems.ts';
/// ```
use super::systems_the_recipe_prepares::DevToolsArchitecture;

/// Import the download row shape of the lock reading folder,
/// because one pinned release has the same three fields there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DownloadedRelease } from './backend/run-commit/toolchain-lock-read.ts';
/// ```
use crate::tool_releases_from_the_lock::DownloadedRelease;

/// What:
///     The Git release the image builds from source,
///     as the rented machine builds it.
/// Why:
///     The address and manual-pages address both carry this version word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIT_RELEASE = '2.56.1';
/// ```
const GIT_RELEASE: &str = "2.56.1";

/// What:
///     The sha256 of the Git source tarball.
/// Why:
///     The recipe checks the downloaded archive against this digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIT_TARBALL_SHA256 = 'f0b0...';
/// ```
const GIT_TARBALL_SHA256: &str = "f0b0bf89264b9bd2e1c640363e7529643989da76281600473c50745cd34a607f";

/// What:
///     The sha256 of the Git manual pages tarball.
/// Why:
///     The recipe checks the downloaded manual pages against this digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIT_MANPAGES_TARBALL_SHA256 = '6ea0...';
/// ```
const GIT_MANPAGES_TARBALL_SHA256: &str =
    "6ea093f15745a9ac85fe1b1d4fe488413d54e68d0fcb10bab62f047f362cf6de";

/// What:
///     The git-lfs release the image installs.
/// Why:
///     Both architecture archive addresses carry this version word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIT_LFS_RELEASE = '3.8.1';
/// ```
const GIT_LFS_RELEASE: &str = "3.8.1";

/// What:
///     The sha256 of the x64 git-lfs archive.
/// Why:
///     The x64 recipe checks the downloaded archive against this digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIT_LFS_TARBALL_SHA256 = 'e72c...';
/// ```
const GIT_LFS_TARBALL_SHA256: &str =
    "e72cf723a4a660438862282e8aecf3885fc8123e88bfcad534cf6b941a354b75";

/// What:
///     The sha256 of the arm64 git-lfs archive.
/// Why:
///     The arm64 recipe checks the downloaded archive against this digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIT_LFS_ARM64_TARBALL_SHA256 = '6789...';
/// ```
const GIT_LFS_ARM64_TARBALL_SHA256: &str =
    "67895dd77b63329796bc5efdd47b57f218e1f7b98717ebaf936a8238dbcaec0f";

/// What:
///     The OpenSSH release the image builds from source.
/// Why:
///     Its archive address carries this version word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPENSSH_RELEASE = '10.6p2';
/// ```
const OPENSSH_RELEASE: &str = "10.6p2";

/// What:
///     The sha256 of the OpenSSH source archive.
/// Why:
///     The recipe checks the downloaded archive against this digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPENSSH_TARBALL_SHA256 = '9ae4...';
/// ```
const OPENSSH_TARBALL_SHA256: &str =
    "9ae44872090cf2f06b3cf9ff147e7f16f309671340763ed2f99248398ae29d5b";

/// What:
///     The static podman release the image installs.
/// Why:
///     Both architecture archive addresses carry this version word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PODMAN_RELEASE = '6.2.1';
/// ```
const PODMAN_RELEASE: &str = "6.2.1";

/// What:
///     The sha256 of the x64 static podman archive.
/// Why:
///     The x64 recipe checks the downloaded archive against this digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PODMAN_TARBALL_SHA256 = 'e954...';
/// ```
const PODMAN_TARBALL_SHA256: &str =
    "e95435d3ad37be41ec00a6b10ea5063563c9f8b485da47fbb1cbc21eb102464f";

/// What:
///     The sha256 of the arm64 static podman archive.
/// Why:
///     The arm64 recipe checks the downloaded archive against this digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PODMAN_ARM64_TARBALL_SHA256 = '8379...';
/// ```
const PODMAN_ARM64_TARBALL_SHA256: &str =
    "8379c337701ec827bc86916478ba8953aca9992d0a08bc6b85a9de72e352f857";

/// What:
///     The rustup installer release.
/// Why:
///     Both architecture installer addresses carry this version word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUSTUP_INIT_RELEASE = '1.29.3';
/// ```
const RUSTUP_INIT_RELEASE: &str = "1.29.3";

/// What:
///     The sha256 of the x64 rustup installer.
/// Why:
///     The x64 recipe checks the downloaded installer against this digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUSTUP_INIT_SHA256 = 'b1c8...';
/// ```
const RUSTUP_INIT_SHA256: &str = "b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55";

/// What:
///     The sha256 of the arm64 rustup installer.
/// Why:
///     The arm64 recipe checks the downloaded installer against this digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUSTUP_INIT_ARM64_SHA256 = '9f60...';
/// ```
const RUSTUP_INIT_ARM64_SHA256: &str =
    "9f608c142e0e38a78957d0661ba1dfaf0b6fb37184cfaa4b9a0aa57af6184282";

/// What:
///     The Rust toolchain rows of the recipe:
///     the version word,
///     the component names and the target triple of the chosen architecture.
///     The siblings a reader might expect are a plain tuple or
///     `DownloadedRelease`,
///     which has no component list or target much less the release-only
///     kind.
/// Why:
///     The recipe installs the toolchain by these three fields together,
///     and keeping them in one type lets the struct below hold one field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readonly rust: {
///   readonly release: string;
///   readonly components: readonly string[];
///   readonly target: string;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DevToolsRustPins {
    /// The toolchain's own version word.
    pub release: String,
    /// The Rust components the lock names.
    pub components: Vec<String>,
    /// The Rust target triple of the chosen architecture.
    pub target: String,
}

/// What:
///     Every pinned release and component one dev-tools image holds.
/// Why:
///     The recipe script and its digest read all rows by these names,
///     and a missing or changed field must fail the comparison test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DevToolsRecipePins = {
///   readonly architecture: DevToolsArchitecture;
///   readonly node: DownloadedRelease;
///   /* one field per row */
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DevToolsRecipePins {
    /// The architecture every archive in this reading must run on.
    pub architecture: DevToolsArchitecture,
    /// Node's download row.
    pub node: DownloadedRelease,
    /// pnpm's download row.
    pub pnpm: DownloadedRelease,
    /// Pants' download row.
    pub pants: DownloadedRelease,
    /// The repository linter's download row.
    pub linter: DownloadedRelease,
    /// The `cargo-nextest` archive row of the lock.
    pub nextest: DownloadedRelease,
    /// The prebuilt `cargo-shadow` release row of the lock.
    pub cargo_shadow: DownloadedRelease,
    /// The static podman row this file pins.
    pub podman: DownloadedRelease,
    /// The rustup installer row this file pins.
    pub rustup_init: DownloadedRelease,
    /// The Git source row this file pins.
    pub git: DownloadedRelease,
    /// The Git manual pages row this file pins.
    pub git_manpages: DownloadedRelease,
    /// The git-lfs row this file pins for the architecture.
    pub git_lfs: DownloadedRelease,
    /// The OpenSSH source row this file pins.
    pub openssh: DownloadedRelease,
    /// The PowerShell 7 row of the lock.
    pub pwsh: DownloadedRelease,
    /// The age row of the lock.
    pub age: DownloadedRelease,
    /// The file-enforcer row of the lock.
    pub file_enforcer: DownloadedRelease,
    /// The cargo-binstall row of the lock.
    pub cargo_binstall: DownloadedRelease,
    /// The slint-viewer version word of the lock.
    /// The lock names no archive for it.
    pub slint_viewer: String,
    /// The dylint-link version word of the lock.
    /// The lock names no archive for it.
    pub dylint_link: String,
    /// The ripgrep row of the lock.
    pub ripgrep: DownloadedRelease,
    /// The sops row of the lock.
    pub sops: DownloadedRelease,
    /// The Rust toolchain rows of the lock and architecture.
    pub rust: DevToolsRustPins,
}

/// What:
///     Builds one owned download row from a borrowed release word,
///     an owned address and a borrowed digest.
/// Why:
///     Every pinned row of this file is the same three fields,
///     so one builder keeps their spelling and copying in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function releaseOf(release: string, url: string, sha256: string): DownloadedRelease {
///   return { release, sha256, url };
/// }
/// ```
fn release_of(
    release: &str,
    url: String,
    sha256: &str,
) -> DownloadedRelease {
    // What:     `DownloadedRelease { ... }` constructs the row; `.to_string()`
    //           copies each borrowed constant into the owned field.
    // Why:      The row outlives the call and owns its texts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { release, sha256, url };
    // ```
    return DownloadedRelease {
        release: release.to_string(),
        url,
        sha256: sha256.to_string(),
    };
}

/// What:
///     The Git source row with the address built from its release word.
/// Why:
///     The recipe downloads Git from that one address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { release: GIT_RELEASE, url: `https://www.kernel.org/.../git-${GIT_RELEASE}.tar.xz`, sha256: GIT_TARBALL_SHA256 }
/// ```
pub(super) fn git_release() -> DownloadedRelease {
    let url = format!("https://www.kernel.org/pub/software/scm/git/git-{GIT_RELEASE}.tar.xz");
    return release_of(GIT_RELEASE, url, GIT_TARBALL_SHA256);
}

/// What:
///     The Git manual pages row with the address built from its release word.
/// Why:
///     The recipe downloads the manual pages from that one address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { release: GIT_RELEASE, url: `https://www.kernel.org/.../git-manpages-${GIT_RELEASE}.tar.xz`, sha256: GIT_MANPAGES_TARBALL_SHA256 }
/// ```
pub(super) fn git_manpages_release() -> DownloadedRelease {
    let url =
        format!("https://www.kernel.org/pub/software/scm/git/git-manpages-{GIT_RELEASE}.tar.xz");
    return release_of(GIT_RELEASE, url, GIT_MANPAGES_TARBALL_SHA256);
}

/// What:
///     The git-lfs row for one architecture.
/// Why:
///     x64 and arm64 use different archive names and digests,
///     and the recipe picks the row by the architecture it prepares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// architecture === 'arm64'
///   ? { release: GIT_LFS_RELEASE, url: GIT_LFS_ARM64_TARBALL_URL, sha256: GIT_LFS_ARM64_TARBALL_SHA256 }
///   : { release: GIT_LFS_RELEASE, url: GIT_LFS_TARBALL_URL, sha256: GIT_LFS_TARBALL_SHA256 }
/// ```
pub(super) fn git_lfs_release(architecture: DevToolsArchitecture) -> DownloadedRelease {
    let (name, sha256) = match architecture {
        DevToolsArchitecture::Arm64 => ("arm64", GIT_LFS_ARM64_TARBALL_SHA256),
        DevToolsArchitecture::X64 => ("amd64", GIT_LFS_TARBALL_SHA256),
    };
    let url = format!(
        "https://github.com/git-lfs/git-lfs/releases/download/v{GIT_LFS_RELEASE}/git-lfs-linux-{name}-v{GIT_LFS_RELEASE}.tar.gz"
    );
    return release_of(GIT_LFS_RELEASE, url, sha256);
}

/// What:
///     The OpenSSH source row with the address built from its release word.
/// Why:
///     The recipe downloads OpenSSH from that one address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { release: OPENSSH_RELEASE, url: `https://cdn.openbsd.org/.../openssh-${OPENSSH_RELEASE}.tar.gz`, sha256: OPENSSH_TARBALL_SHA256 }
/// ```
pub(super) fn openssh_release() -> DownloadedRelease {
    let url = format!(
        "https://cdn.openbsd.org/pub/OpenBSD/OpenSSH/portable/openssh-{OPENSSH_RELEASE}.tar.gz"
    );
    return release_of(OPENSSH_RELEASE, url, OPENSSH_TARBALL_SHA256);
}

/// What:
///     The static podman row for one architecture.
/// Why:
///     x64 and arm64 use different archive names and digests,
///     and the recipe picks the row by the architecture it prepares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// architecture === 'arm64'
///   ? { release: PODMAN_RELEASE, url: PODMAN_ARM64_TARBALL_URL, sha256: PODMAN_ARM64_TARBALL_SHA256 }
///   : { release: PODMAN_RELEASE, url: PODMAN_TARBALL_URL, sha256: PODMAN_TARBALL_SHA256 }
/// ```
pub(super) fn podman_release(architecture: DevToolsArchitecture) -> DownloadedRelease {
    let (name, sha256) = match architecture {
        DevToolsArchitecture::Arm64 => ("arm64", PODMAN_ARM64_TARBALL_SHA256),
        DevToolsArchitecture::X64 => ("amd64", PODMAN_TARBALL_SHA256),
    };
    let url = format!(
        "https://github.com/mgoltzsche/podman-static/releases/download/v{PODMAN_RELEASE}/podman-linux-{name}.tar.gz"
    );
    return release_of(PODMAN_RELEASE, url, sha256);
}

/// What:
///     The rustup installer row for one architecture.
/// Why:
///     x64 and arm64 use different installer addresses and digests,
///     and the recipe picks the row by the architecture it prepares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// architecture === 'arm64'
///   ? { release: RUSTUP_INIT_RELEASE, url: RUSTUP_INIT_ARM64_URL, sha256: RUSTUP_INIT_ARM64_SHA256 }
///   : { release: RUSTUP_INIT_RELEASE, url: RUSTUP_INIT_URL, sha256: RUSTUP_INIT_SHA256 }
/// ```
pub(super) fn rustup_init_release(architecture: DevToolsArchitecture) -> DownloadedRelease {
    let (triple, sha256) = match architecture {
        DevToolsArchitecture::Arm64 => ("aarch64-unknown-linux-gnu", RUSTUP_INIT_ARM64_SHA256),
        DevToolsArchitecture::X64 => ("x86_64-unknown-linux-gnu", RUSTUP_INIT_SHA256),
    };
    let url = format!(
        "https://static.rust-lang.org/rustup/archive/{RUSTUP_INIT_RELEASE}/{triple}/rustup-init"
    );
    return release_of(RUSTUP_INIT_RELEASE, url, sha256);
}

/// What:
///     The Rust target triple of one architecture.
/// Why:
///     The recipe installs the toolchain for this triple and names it in
///     `pins.rust.target`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// RUST_TARGET_OF[architecture]
/// ```
pub(super) fn rust_target_of(architecture: DevToolsArchitecture) -> &'static str {
    return match architecture {
        DevToolsArchitecture::Arm64 => "aarch64-unknown-linux-gnu",
        DevToolsArchitecture::X64 => "x86_64-unknown-linux-gnu",
    };
}
