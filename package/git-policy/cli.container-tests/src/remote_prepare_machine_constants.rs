//! What:
//!  Constants of the everyday preparation and the machine paths the rented gate uses.
//! Why:
//!  The preparation script,
//!  gate script,
//!  gate preparation and PID-namespace controls name the same paths,
//!  releases and packages.
//!  Captured from `native-rented-machine-prepare.ts` and `native-rented-machine-command-the-action-words.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { RENTED_BTRFS_ROOT, RENTED_MACHINE_PACKAGES, RENTED_REPOSITORY_DIR, ... } from './native-rented-machine-prepare.ts';
//! ```

/// What:
///  `RENTED_BTRFS_ROOT` is the btrfs fixture root mounted on a rented machine.
/// Why:
///  The subvolume controls require a btrfs root and read this environment path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_BTRFS_ROOT = `${RENTED_MACHINE_ROOT}/btrfs-fixture`;
/// ```
pub const RENTED_BTRFS_ROOT: &str = "/home/ubuntu/git-policy-cli-rented/btrfs-fixture";

/// What:
///  `RENTED_BTRFS_IMAGE` is the sparse file mounted as the btrfs fixture root.
/// Why:
///  The preparation truncates,
///  formats and mounts this image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_BTRFS_IMAGE = `${RENTED_BTRFS_ROOT}.image`;
/// ```
pub const RENTED_BTRFS_IMAGE: &str = "/home/ubuntu/git-policy-cli-rented/btrfs-fixture.image";

/// What:
///  `RENTED_BTRFS_IMAGE_SIZE` is the sparse btrfs image size.
/// Why:
///  truncate takes this text and it costs only what fixtures write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_BTRFS_IMAGE_SIZE = '16G';
/// ```
pub const RENTED_BTRFS_IMAGE_SIZE: &str = "16G";

/// What:
///  `RENTED_BTRFS_MODULES_ROOT` holds built btrfs modules per running kernel release.
/// Why:
///  A later preparation on the same kernel loads the modules from here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_BTRFS_MODULES_ROOT = '/opt/btrfs-modules';
/// ```
pub const RENTED_BTRFS_MODULES_ROOT: &str = "/opt/btrfs-modules";

/// What:
///  `RENTED_KERNEL_SOURCE_SITE` is the kernel.org base address for source tarballs and sums.
/// Why:
///  The btrfs module build downloads the running release's source there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_KERNEL_SOURCE_SITE = KERNEL_SOURCE_SITE; // 'https://cdn.kernel.org/pub/linux/kernel'
/// ```
pub const RENTED_KERNEL_SOURCE_SITE: &str = "https://cdn.kernel.org/pub/linux/kernel";

/// What:
///  `RENTED_GIT_PREFIX` is where the built Git release is installed.
/// Why:
///  The action scripts put this prefix's bin first on PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_GIT_PREFIX = '/opt/git';
/// ```
pub const RENTED_GIT_PREFIX: &str = "/opt/git";

/// What:
///  `RUSTUP_INIT_RELEASE` is the rustup installer release the guest recipe pins.
/// Why:
///  The preparation installs the same installer release.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUSTUP_INIT_RELEASE = '1.29.3';
/// ```
pub const RUSTUP_INIT_RELEASE: &str = "1.29.3";

/// What:
///  `RUSTUP_INIT_URL` is the installer's own archive address for that release.
/// Why:
///  The preparation downloads and checks this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUSTUP_INIT_URL = `https://static.rust-lang.org/rustup/archive/${RUSTUP_INIT_RELEASE}/x86_64-unknown-linux-gnu/rustup-init`;
/// ```
pub const RUSTUP_INIT_URL: &str =
    "https://static.rust-lang.org/rustup/archive/1.29.3/x86_64-unknown-linux-gnu/rustup-init";

/// What:
///  `RUSTUP_INIT_SHA256` is the published digest of that installer.
/// Why:
///  The preparation refuses an installer whose digest differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUSTUP_INIT_SHA256 = 'b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55';
/// ```
pub const RUSTUP_INIT_SHA256: &str =
    "b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55";

/// What:
///  `NEXTEST_DOWNLOAD_URL` is the base address of prebuilt cargo-nextest releases.
/// Why:
///  The preparation appends the pinned release and `linux` to this address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEXTEST_DOWNLOAD_URL = 'https://get.nexte.st';
/// ```
pub const NEXTEST_DOWNLOAD_URL: &str = "https://get.nexte.st";

/// What:
///  `RENTED_NODE_PREFIX` is where the locked Node release is unpacked.
/// Why:
///  The gate scripts and preparation link node,
///  npm and npx from this prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_NODE_PREFIX = `${RENTED_MACHINE_ROOT}/node`;
/// ```
pub const RENTED_NODE_PREFIX: &str = "/home/ubuntu/git-policy-cli-rented/node";

/// What:
///  `RENTED_LINTER_PREFIX` is where the locked repository linter is unpacked.
/// Why:
///  The gate preparation links monochromatic-lint from this prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_LINTER_PREFIX = `${RENTED_MACHINE_ROOT}/monochromatic-lint`;
/// ```
pub const RENTED_LINTER_PREFIX: &str = "/home/ubuntu/git-policy-cli-rented/monochromatic-lint";

/// What:
///  `RENTED_PODMAN_RELEASE` is the static podman release a rented gate installs.
/// Why:
///  Ubuntu's own podman lacks `pull --policy=newer`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_PODMAN_RELEASE = '6.2.1';
/// ```
pub const RENTED_PODMAN_RELEASE: &str = "6.2.1";

/// What:
///  `RENTED_PODMAN_TARBALL_URL` is that static podman archive's address.
/// Why:
///  The gate preparation downloads and checks this archive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_PODMAN_TARBALL_URL = `https://github.com/mgoltzsche/podman-static/releases/download/v${RENTED_PODMAN_RELEASE}/podman-linux-amd64.tar.gz`;
/// ```
pub const RENTED_PODMAN_TARBALL_URL: &str =
    "https://github.com/mgoltzsche/podman-static/releases/download/v6.2.1/podman-linux-amd64.tar.gz";

/// What:
///  `RENTED_PODMAN_TARBALL_SHA256` is the published digest of that podman archive.
/// Why:
///  The gate preparation refuses an archive whose digest differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_PODMAN_TARBALL_SHA256 = 'e95435d3ad37be41ec00a6b10ea5063563c9f8b485da47fbb1cbc21eb102464f';
/// ```
pub const RENTED_PODMAN_TARBALL_SHA256: &str =
    "e95435d3ad37be41ec00a6b10ea5063563c9f8b485da47fbb1cbc21eb102464f";

/// What:
///  `RENTED_MACHINE_PACKAGES` is the ordered Debian package list the preparation asks dpkg for.
/// Why:
///  One list asks what is missing and installs only what is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_MACHINE_PACKAGES = ['bash', 'bc', ..., 'zsh'] as const;
/// ```
pub const RENTED_MACHINE_PACKAGES: [&str; 26] = [
    "bash",
    "bc",
    "bison",
    "btrfs-progs",
    "build-essential",
    "dash",
    "fish",
    "flex",
    "git",
    "git-lfs",
    "git-man",
    "kmod",
    "ksh",
    "libcurl4-openssl-dev",
    "libelf-dev",
    "libexpat1-dev",
    "libssl-dev",
    "lsof",
    "man-db",
    "openssh-client",
    "openssh-server",
    "python3",
    "strace",
    "xz-utils",
    "zlib1g-dev",
    "zsh",
];

/// What:
///  `RENTED_REPOSITORY_DIR` is the folder inside a rented machine the worktree snapshot unpacks into.
/// Why:
///  Every action replaces this tree whole and builds from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_REPOSITORY_DIR = `${RENTED_MACHINE_ROOT}/repository`;
/// ```
pub const RENTED_REPOSITORY_DIR: &str = "/home/ubuntu/git-policy-cli-rented/repository";

/// What:
///  `RENTED_TARGET_DIR` is the build folder kept beside the replaced tree.
/// Why:
///  A second call reuses the compile output from this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_TARGET_DIR = `${RENTED_MACHINE_ROOT}/target`;
/// ```
pub const RENTED_TARGET_DIR: &str = "/home/ubuntu/git-policy-cli-rented/target";

/// What:
///  `RENTED_CRATE_DIR` is the wrapper crate's folder inside that tree.
/// Why:
///  The gate script and controls run from this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_CRATE_DIR = `${RENTED_REPOSITORY_DIR}/package/git-policy/cli`;
/// ```
pub const RENTED_CRATE_DIR: &str =
    "/home/ubuntu/git-policy-cli-rented/repository/package/git-policy/cli";

/// What:
///  `RENTED_SIDECAR_DIR` is the fuzz sidecar's folder inside that tree.
/// Why:
///  The check action compiles the sidecar in this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_SIDECAR_DIR = `${RENTED_REPOSITORY_DIR}/package/git-policy/cli.fuzz`;
/// ```
pub const RENTED_SIDECAR_DIR: &str =
    "/home/ubuntu/git-policy-cli-rented/repository/package/git-policy/cli.fuzz";

/// What:
///  `SIDECAR_CHECK_WORDS` is the sidecar's own `lint.types` cargo compile words.
/// Why:
///  The check action runs these words after the crate's own cargo line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIDECAR_CHECK_WORDS = ['cargo', 'check', '--all-targets', '--locked', '--offline'];
/// ```
pub const SIDECAR_CHECK_WORDS: [&str; 5] = [
    "cargo",
    "check",
    "--all-targets",
    "--locked",
    "--offline",
];
