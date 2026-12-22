//! What:
//!  Constants of the releases a rented machine downloads and installs.
//! Why:
//!  The downloaded-release line builders and the preparation script spell the
//!  same account,
//!  paths,
//!  releases,
//!  addresses and digests.
//!  Captured from `package/git-policy/cli/bin/native-rented-machine-preparation-downloaded-releases.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { RENTED_GIT_RELEASE, RENTED_MACHINE_ROOT, ... } from './native-rented-machine-preparation-downloaded-releases.ts';
//! ```

/// What:
///  `RENTED_MACHINE_ACCOUNT` is the Ubuntu image's login account that owns the rented tree.
/// Why:
///  Every chown and runuser line names the same account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_MACHINE_ACCOUNT = 'ubuntu';
/// ```
pub const RENTED_MACHINE_ACCOUNT: &str = "ubuntu";

/// What:
///  `RENTED_ACCOUNT_HOME` is that account's home directory.
/// Why:
///  The toolchain,
///  tree and build folder all live below this path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_ACCOUNT_HOME = `/home/${RENTED_MACHINE_ACCOUNT}`;
/// ```
pub const RENTED_ACCOUNT_HOME: &str = "/home/ubuntu";

/// What:
///  `RENTED_MACHINE_ROOT` is the folder a rented machine keeps this crate's build and logs in.
/// Why:
///  Every machine path derives from this literal root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_MACHINE_ROOT = `${RENTED_ACCOUNT_HOME}/git-policy-cli-rented`;
/// ```
pub const RENTED_MACHINE_ROOT: &str = "/home/ubuntu/git-policy-cli-rented";

/// What:
///  `RENTED_GIT_RELEASE` is the Git release the preparation builds.
/// Why:
///  Its tarball and manual pages share this release name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_GIT_RELEASE = '2.56.1';
/// ```
pub const RENTED_GIT_RELEASE: &str = "2.56.1";

/// What:
///  `RENTED_GIT_TARBALL_URL` is the kernel.org address of that Git release.
/// Why:
///  The preparation downloads and checks this archive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_GIT_TARBALL_URL = `https://www.kernel.org/pub/software/scm/git/git-${RENTED_GIT_RELEASE}.tar.xz`;
/// ```
pub const RENTED_GIT_TARBALL_URL: &str =
    "https://www.kernel.org/pub/software/scm/git/git-2.56.1.tar.xz";

/// What:
///  `RENTED_GIT_TARBALL_SHA256` is the published digest of that Git tarball.
/// Why:
///  The preparation refuses an archive whose digest differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_GIT_TARBALL_SHA256 = 'f0b0bf89264b9bd2e1c640363e7529643989da76281600473c50745cd34a607f';
/// ```
pub const RENTED_GIT_TARBALL_SHA256: &str =
    "f0b0bf89264b9bd2e1c640363e7529643989da76281600473c50745cd34a607f";

/// What:
///  `RENTED_GIT_MANPAGES_TARBALL_URL` is the address of the released Git manual pages.
/// Why:
///  The built Git carries no manual pages of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_GIT_MANPAGES_TARBALL_URL = `https://www.kernel.org/pub/software/scm/git/git-manpages-${RENTED_GIT_RELEASE}.tar.xz`;
/// ```
pub const RENTED_GIT_MANPAGES_TARBALL_URL: &str =
    "https://www.kernel.org/pub/software/scm/git/git-manpages-2.56.1.tar.xz";

/// What:
///  `RENTED_GIT_MANPAGES_TARBALL_SHA256` is the published digest of those manual pages.
/// Why:
///  The manual-page install checks the archive before unpacking it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_GIT_MANPAGES_TARBALL_SHA256 = '6ea093f15745a9ac85fe1b1d4fe488413d54e68d0fcb10bab62f047f362cf6de';
/// ```
pub const RENTED_GIT_MANPAGES_TARBALL_SHA256: &str =
    "6ea093f15745a9ac85fe1b1d4fe488413d54e68d0fcb10bab62f047f362cf6de";

/// What:
///  `RENTED_GIT_MANPAGES_DIRECTORY` is where the built Git's manual pages are unpacked.
/// Why:
///  man-db searches this local tree before the distribution's pages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_GIT_MANPAGES_DIRECTORY = '/usr/local/share/man';
/// ```
pub const RENTED_GIT_MANPAGES_DIRECTORY: &str = "/usr/local/share/man";

/// What:
///  `RENTED_GIT_LFS_RELEASE` is the git-lfs release the rented controls were written against.
/// Why:
///  The hook bytes and refusal text differ from the distribution's older package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_GIT_LFS_RELEASE = '3.8.1';
/// ```
pub const RENTED_GIT_LFS_RELEASE: &str = "3.8.1";

/// What:
///  `RENTED_GIT_LFS_PREFIX` is where the git-lfs release is installed.
/// Why:
///  /usr/bin/git-lfs links to this prefix's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_GIT_LFS_PREFIX = '/opt/git-lfs';
/// ```
pub const RENTED_GIT_LFS_PREFIX: &str = "/opt/git-lfs";

/// What:
///  `RENTED_GIT_LFS_TARBALL_URL` is the release's Linux archive address.
/// Why:
///  The preparation downloads and verifies this archive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_GIT_LFS_TARBALL_URL = `https://github.com/git-lfs/git-lfs/releases/download/v${RENTED_GIT_LFS_RELEASE}/git-lfs-linux-amd64-v${RENTED_GIT_LFS_RELEASE}.tar.gz`;
/// ```
pub const RENTED_GIT_LFS_TARBALL_URL: &str =
    "https://github.com/git-lfs/git-lfs/releases/download/v3.8.1/git-lfs-linux-amd64-v3.8.1.tar.gz";

/// What:
///  `RENTED_GIT_LFS_TARBALL_SHA256` is the published digest of that git-lfs archive.
/// Why:
///  A different archive stops the preparation before it installs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_GIT_LFS_TARBALL_SHA256 = 'e72cf723a4a660438862282e8aecf3885fc8123e88bfcad534cf6b941a354b75';
/// ```
pub const RENTED_GIT_LFS_TARBALL_SHA256: &str =
    "e72cf723a4a660438862282e8aecf3885fc8123e88bfcad534cf6b941a354b75";

/// What:
///  `RENTED_PNPM_PREFIX` is where the locked pnpm release is unpacked.
/// Why:
///  /usr/local/bin/pnpm links to this prefix's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_PNPM_PREFIX = `${RENTED_MACHINE_ROOT}/pnpm`;
/// ```
pub const RENTED_PNPM_PREFIX: &str = "/home/ubuntu/git-policy-cli-rented/pnpm";

/// What:
///  `RENTED_PANTS_PREFIX` is where the locked Pants executable is installed.
/// Why:
///  /usr/local/bin/pants and /usr/bin/pants link to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_PANTS_PREFIX = `${RENTED_MACHINE_ROOT}/pants`;
/// ```
pub const RENTED_PANTS_PREFIX: &str = "/home/ubuntu/git-policy-cli-rented/pants";

/// What:
///  `RENTED_LAUNCHER_PATH` is where the environment launcher command is installed.
/// Why:
///  The gate scripts and checks start `launcher` by name from this path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_LAUNCHER_PATH = '/usr/local/bin/launcher';
/// ```
pub const RENTED_LAUNCHER_PATH: &str = "/usr/local/bin/launcher";

/// What:
///  `RENTED_ENVIRONMENT_LAUNCHER_ENTRY` is the launcher's built entry point inside the unpacked tree.
/// Why:
///  The installed launcher command delegates to this Node program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_ENVIRONMENT_LAUNCHER_ENTRY = `${RENTED_MACHINE_ROOT}/repository/package/environment/launcher/dist/final/node/bin.mjs`;
/// ```
pub const RENTED_ENVIRONMENT_LAUNCHER_ENTRY: &str =
    "/home/ubuntu/git-policy-cli-rented/repository/package/environment/launcher/dist/final/node/bin.mjs";

/// What:
///  `RENTED_OPENSSH_PREFIX` is the prefix the OpenSSH release is built into.
/// Why:
///  The terminal controls start this sshd and never the machine's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_OPENSSH_PREFIX = '/opt/openssh';
/// ```
pub const RENTED_OPENSSH_PREFIX: &str = "/opt/openssh";

/// What:
///  `RENTED_OPENSSH_PRIVSEP_PATH` is the privilege separation directory inside that prefix.
/// Why:
///  Keeping it inside the prefix leaves the machine's own directories untouched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_OPENSSH_PRIVSEP_PATH = `${RENTED_OPENSSH_PREFIX}/var/empty`;
/// ```
pub const RENTED_OPENSSH_PRIVSEP_PATH: &str = "/opt/openssh/var/empty";

/// What:
///  `RENTED_OPENSSH_RELEASE` is the OpenSSH release a rented machine builds.
/// Why:
///  Its sshd accepts the PerSourcePenalties keyword the terminal controls write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_OPENSSH_RELEASE = '10.6p2';
/// ```
pub const RENTED_OPENSSH_RELEASE: &str = "10.6p2";

/// What:
///  `RENTED_OPENSSH_TARBALL_URL` is the release's portable archive address.
/// Why:
///  The preparation downloads and verifies this archive before building.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_OPENSSH_TARBALL_URL = `https://cdn.openbsd.org/pub/OpenBSD/OpenSSH/portable/openssh-${RENTED_OPENSSH_RELEASE}.tar.gz`;
/// ```
pub const RENTED_OPENSSH_TARBALL_URL: &str =
    "https://cdn.openbsd.org/pub/OpenBSD/OpenSSH/portable/openssh-10.6p2.tar.gz";

/// What:
///  `RENTED_OPENSSH_TARBALL_SHA256` is the published digest of that OpenSSH archive.
/// Why:
///  The preparation refuses an archive whose digest differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_OPENSSH_TARBALL_SHA256 = '9ae44872090cf2f06b3cf9ff147e7f16f309671340763ed2f99248398ae29d5b';
/// ```
pub const RENTED_OPENSSH_TARBALL_SHA256: &str =
    "9ae44872090cf2f06b3cf9ff147e7f16f309671340763ed2f99248398ae29d5b";
