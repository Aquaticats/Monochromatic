/**
 The releases, digests and system packages the dev-tools image recipe holds.

 This module is the one owner of every release an image made from the recipe
 names. The rented machine recipe in
 `package/git-policy/cli.container-tests/src/remote_prepare_machine_constants.rs`
 and `remote_prepare_downloaded_release_constants.rs` keeps its own copies, and
 a unit test checks that the releases the two share agree with this file.

 @module
 */

import {
  readToolchainPins,
  type DownloadedRelease,
} from './backend/run-commit/toolchain-pins.ts';
import {
  cargoShadowReleaseInLock,
  type CargoShadowRelease,
} from './dev-tools-recipe-cargo-shadow.ts';

export {
  DEV_TOOLS_GUEST_SCRIPT_PATH,
  DEV_TOOLS_MANIFEST_PATH,
  DEV_TOOLS_ROOT,
} from './dev-tools-recipe-paths.ts';

//region Releases

/**
 Git release the image builds from source, as the rented machine builds it.
 */
export const GIT_RELEASE = '2.56.1';

/**
 Git source tarball address, recorded from
 `package/git-policy/cli.container-tests/src/remote_prepare_downloaded_release_constants.rs`.
 */
export const GIT_TARBALL_URL: string =
  `https://www.kernel.org/pub/software/scm/git/git-${GIT_RELEASE}.tar.xz`;

/**
 Git source tarball sha256, recorded from
 `package/git-policy/cli.container-tests/src/remote_prepare_downloaded_release_constants.rs`.
 */
export const GIT_TARBALL_SHA256 = 'f0b0bf89264b9bd2e1c640363e7529643989da76281600473c50745cd34a607f';

/**
 Git manual pages tarball address, recorded from the same Rust constants file.
 */
export const GIT_MANPAGES_TARBALL_URL: string =
  `https://www.kernel.org/pub/software/scm/git/git-manpages-${GIT_RELEASE}.tar.xz`;

/**
 Git manual pages tarball sha256, recorded from the same Rust constants file.
 */
export const GIT_MANPAGES_TARBALL_SHA256 = '6ea093f15745a9ac85fe1b1d4fe488413d54e68d0fcb10bab62f047f362cf6de';

/**
 git-lfs release the image installs, as the rented machine installs it.
 */
export const GIT_LFS_RELEASE = '3.8.1';

/**
 git-lfs archive address, recorded from the same Rust constants file.
 */
export const GIT_LFS_TARBALL_URL: string =
  `https://github.com/git-lfs/git-lfs/releases/download/v${GIT_LFS_RELEASE}/git-lfs-linux-amd64-v${GIT_LFS_RELEASE}.tar.gz`;

/**
 git-lfs archive sha256, recorded from the same Rust constants file.
 */
export const GIT_LFS_TARBALL_SHA256 = 'e72cf723a4a660438862282e8aecf3885fc8123e88bfcad534cf6b941a354b75';

/**
 OpenSSH release the image builds from source, as the rented machine builds it.
 */
export const OPENSSH_RELEASE = '10.6p2';

/**
 OpenSSH archive address, recorded from the same Rust constants file.
 */
export const OPENSSH_TARBALL_URL: string =
  `https://cdn.openbsd.org/pub/OpenBSD/OpenSSH/portable/openssh-${OPENSSH_RELEASE}.tar.gz`;

/**
 OpenSSH archive sha256, recorded from the same Rust constants file.
 */
export const OPENSSH_TARBALL_SHA256 = '9ae44872090cf2f06b3cf9ff147e7f16f309671340763ed2f99248398ae29d5b';

/**
 Static podman release the image installs, as the rented machine installs it.
 */
export const PODMAN_RELEASE = '6.2.1';

/**
 Static podman archive address, recorded from the same Rust constants file.
 */
export const PODMAN_TARBALL_URL: string =
  `https://github.com/mgoltzsche/podman-static/releases/download/v${PODMAN_RELEASE}/podman-linux-amd64.tar.gz`;

/**
 Static podman archive sha256, recorded from the same Rust constants file.
 */
export const PODMAN_TARBALL_SHA256 = 'e95435d3ad37be41ec00a6b10ea5063563c9f8b485da47fbb1cbc21eb102464f';

/**
 rustup install program release, as the rented machine pins it.
 */
export const RUSTUP_INIT_RELEASE = '1.29.3';

/**
 rustup install program address, recorded from the same Rust constants file.
 */
export const RUSTUP_INIT_URL: string =
  `https://static.rust-lang.org/rustup/archive/${RUSTUP_INIT_RELEASE}/x86_64-unknown-linux-gnu/rustup-init`;

/**
 rustup install program sha256, recorded from the same Rust constants file.
 */
export const RUSTUP_INIT_SHA256 = 'b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55';

/**
 `cargo-nextest` archive sha256 for the locked release: the tarball
 `https://get.nexte.st/<release>/linux` downloaded into scratch on 2026-12-23,
 whose bytes `sha256sum` hashed as this value. The lock row has no artifact
 digest, so this record is what the recipe checks each download against.
 */
export const NEXTEST_TARBALL_SHA256 = '4168dffaa1d41dd9490c7027e4f59fe654d0a139cebcc96bf418d42c7c4b0e31';

/**
 Ubuntu packages the recipe installs: the union of the rented machine's
 `RENTED_MACHINE_PACKAGES`, the ZFS guest's `UBUNTU_GUEST_PACKAGES`, the C
 compiler packages `run-commit` needs, `ca-certificates`, `curl` and
 `uidmap` for the downloads, TLS and rootless Podman, and `zip` for the
 Android invented-library test tool's APK assembly. The apt `git-lfs` package
 stays out because the recipe installs its pinned release and that package's
 post-install `git config --system` fails inside a rootless Podman build.
 */
export const DEV_TOOLS_PACKAGES: readonly string[] = [
  'acl',
  'autoconf',
  'automake',
  'bash',
  'bc',
  'bison',
  'btrfs-progs',
  'build-essential',
  'ca-certificates',
  'curl',
  'dash',
  'dwarves',
  'fish',
  'flex',
  'g++',
  'gawk',
  'gcc',
  'git',
  'git-man',
  'kmod',
  'ksh',
  'libaio-dev',
  'libattr1-dev',
  'libblkid-dev',
  'libc6-dev',
  'libcurl4-openssl-dev',
  'libelf-dev',
  'libexpat1-dev',
  'libssl-dev',
  'libtirpc-dev',
  'libtool',
  'libudev-dev',
  'libzstd-dev',
  'lsof',
  'make',
  'man-db',
  'openssh-client',
  'openssh-server',
  'pkg-config',
  'python3',
  'python3-packaging',
  'strace',
  'uidmap',
  'uuid-dev',
  'xz-utils',
  'zlib1g-dev',
  'zip',
  'zsh',
];

/**
 The packages the recipe installs on CachyOS, named as pacman names them.
 `build-essential` is `base-devel`, `g++` is part of `gcc`, `libc6-dev` is
 part of `glibc`, `git-man` is part of `git`, `libcurl4-openssl-dev` is part
 of `curl`, `libelf-dev` is `libelf`, `openssh-server` is part of `openssh`,
 `libblkid-dev` and `uuid-dev` are `util-linux-libs`, `dwarves` is
 `pahole`, `pkg-config` is `pkgconf`, `python3` is `python`, `uidmap` is
 `shadow`, `xz-utils` is `xz`, and `zlib` stays out because CachyOS ships
 `zlib-ng-compat` in its place
 (doc/troubleshooting/cachyos-image-package-and-tool-differences.md).
 */
export const DEV_TOOLS_CACHYOS_PACKAGES: readonly string[] = [
  'acl',
  'autoconf',
  'automake',
  'attr',
  'base-devel',
  'bash',
  'bc',
  'bison',
  'btrfs-progs',
  'ca-certificates',
  'curl',
  'dash',
  'expat',
  'fish',
  'flex',
  'gawk',
  'gcc',
  'git',
  'glibc',
  'kmod',
  'ksh',
  'libaio',
  'libelf',
  'libtool',
  'libtirpc',
  'lsof',
  'make',
  'man-db',
  'openssh',
  'openssl',
  'pahole',
  'pkgconf',
  'python',
  'python-packaging',
  'shadow',
  'strace',
  'systemd-libs',
  'util-linux-libs',
  'xz',
  'zlib-ng-compat',
  'zip',
  'zsh',
  'zstd',
];

/**
 Ubuntu packages that let an image start virtual machines of its own: QEMU, UEFI
 firmware for its guests, and what mvm's own libvirt backend asks a computer for
 (`virsh`, `qemu-img`, a session daemon, `virtiofsd` for the shared folder and
 `bsdtar` for the ReactOS image). Only images whose machines can have `/dev/kvm`
 hold them (`dev-tools-virtualization.ts`).
 */
export const DEV_TOOLS_VIRTUALIZATION_PACKAGES: readonly string[] = [
  'libarchive-tools',
  'libvirt-clients',
  'libvirt-daemon',
  'libvirt-daemon-driver-qemu',
  'ovmf',
  'qemu-system-x86',
  'qemu-utils',
  'virtiofsd',
];

/**
 The same tools as {@link DEV_TOOLS_VIRTUALIZATION_PACKAGES}, named as pacman
 names them: `virsh` and the daemons are all part of `libvirt`, `bsdtar` is
 part of `libarchive`, and `qemu-base` brings `qemu-img`.
 */
export const DEV_TOOLS_CACHYOS_VIRTUALIZATION_PACKAGES: readonly string[] = [
  'edk2-ovmf',
  'libarchive',
  'libvirt',
  'qemu-base',
  'virtiofsd',
];

//endregion Releases

//region Shapes

/**
 One downloaded archive and the digest its bytes must match.
 */
export type DevToolsRelease = {
  /**
   Version word a marker lists for the release.
   */
  readonly release: string;
  /**
   Address the archive is downloaded from.
   */
  readonly url: string;
  /**
   Recorded sha256 of the archive.
   */
  readonly sha256: string;
};

/**
 Every pinned release and component one dev-tools image holds.
 */
export type DevToolsRecipePins = {
  readonly node: DownloadedRelease;
  readonly pnpm: DownloadedRelease;
  readonly pants: DownloadedRelease;
  readonly linter: DownloadedRelease;
  readonly nextest: DevToolsRelease;
  readonly cargoShadow: CargoShadowRelease;
  readonly podman: DevToolsRelease;
  readonly rustupInit: DevToolsRelease;
  readonly git: DevToolsRelease;
  readonly gitManpages: DevToolsRelease;
  readonly gitLfs: DevToolsRelease;
  readonly openssh: DevToolsRelease;
  readonly rust: {
    readonly release: string;
    readonly components: readonly string[];
  };
};

//endregion Shapes

//region Reading

/**
 Reads every release the recipe holds from the repository's lock file and the
 recorded constants above.

 @param root - folder holding `chromapm.lock.json`

 @param lockText - lock text to read instead of the folder's own file

 @returns releases, addresses and digests

 @throws Error when the lock cannot be read or lacks a field the recipe needs

 @example
 ```ts
 const pins = await devToolsPinsOf({ root: process.cwd() });
 ```
 */
export async function devToolsPinsOf({
  root,
  lockText,
}: {
  readonly root: string;
  readonly lockText?: string;
},): Promise<DevToolsRecipePins> {
  /**
   Pins the lock file owns, including the Linux x64 artifacts.
   */
  const { pins, } = await readToolchainPins({
    root,
    ...((lockText === undefined) ? {} : { lockText, }),
  },);
  /**
   The locked prebuilt `cargo-shadow` release.
   */
  const cargoShadow = await cargoShadowReleaseInLock({
    root,
    ...((lockText === undefined) ? {} : { lockText, }),
  },);
  return {
    cargoShadow,
    git: {
      release: GIT_RELEASE,
      sha256: GIT_TARBALL_SHA256,
      url: GIT_TARBALL_URL,
    },
    gitLfs: {
      release: GIT_LFS_RELEASE,
      sha256: GIT_LFS_TARBALL_SHA256,
      url: GIT_LFS_TARBALL_URL,
    },
    gitManpages: {
      release: GIT_RELEASE,
      sha256: GIT_MANPAGES_TARBALL_SHA256,
      url: GIT_MANPAGES_TARBALL_URL,
    },
    linter: pins.linter,
    nextest: {
      release: pins.nextest
        .release,
      sha256: NEXTEST_TARBALL_SHA256,
      url: pins.nextest
        .url,
    },
    node: pins.node,
    openssh: {
      release: OPENSSH_RELEASE,
      sha256: OPENSSH_TARBALL_SHA256,
      url: OPENSSH_TARBALL_URL,
    },
    pants: pins.pants,
    podman: {
      release: PODMAN_RELEASE,
      sha256: PODMAN_TARBALL_SHA256,
      url: PODMAN_TARBALL_URL,
    },
    pnpm: pins.pnpm,
    rust: {
      components: pins.rust
        .components,
      release: pins.rust
        .release,
    },
    rustupInit: {
      release: RUSTUP_INIT_RELEASE,
      sha256: RUSTUP_INIT_SHA256,
      url: RUSTUP_INIT_URL,
    },
  };
}

//endregion Reading
