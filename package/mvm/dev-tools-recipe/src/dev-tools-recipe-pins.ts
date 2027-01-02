/**
 The releases, digests and system packages the dev-tools image recipe holds.

 This module is the one owner of every release an image made from the recipe
 names. The rented machine recipe in
 `package/git-policy/cli.container-tests/src/remote_prepare_machine_constants.rs`
 and `remote_prepare_downloaded_release_constants.rs` keeps its own copies, and
 a unit test checks that the releases the two share agree with this file.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  readToolchainPins,
  type AndroidSdkPins,
  type DownloadedRelease,
  type JavaPins,
} from './toolchain-pins.ts';
import {
  downloadInLock,
  LOCK_ARTIFACT_OF,
  textInLock,
  TOOLCHAIN_LOCK_FILE_NAME,
} from './toolchain-lock-read.ts';
import {
  cargoShadowReleaseInLock,
  type CargoShadowRelease,
} from './dev-tools-recipe-cargo-shadow.ts';
import type { DevToolsArchitecture, } from './dev-tools-recipe-systems.ts';

export {
  DEV_TOOLS_GUEST_SCRIPT_PATH,
  DEV_TOOLS_MANIFEST_PATH,
  DEV_TOOLS_ROOT,
} from './dev-tools-recipe-paths.ts';
export {
  DEV_TOOLS_CACHYOS_PACKAGES,
  DEV_TOOLS_CACHYOS_QML_PACKAGES,
  DEV_TOOLS_CACHYOS_VIRTUALIZATION_PACKAGES,
  DEV_TOOLS_CACHYOS_WINDOWS_TARGET_PACKAGES,
  DEV_TOOLS_PACKAGES,
  DEV_TOOLS_QML_PACKAGES,
  DEV_TOOLS_VIRTUALIZATION_PACKAGES,
  DEV_TOOLS_WINDOWS_TARGET_PACKAGES,
} from './dev-tools-recipe-packages.ts';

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
 Git-lfs archive address for the Arm Linux build.
 */
export const GIT_LFS_ARM64_TARBALL_URL: string =
  `https://github.com/git-lfs/git-lfs/releases/download/v${GIT_LFS_RELEASE}/git-lfs-linux-arm64-v${GIT_LFS_RELEASE}.tar.gz`;

/**
 git-lfs archive sha256, recorded from the same Rust constants file.
 */
export const GIT_LFS_TARBALL_SHA256 = 'e72cf723a4a660438862282e8aecf3885fc8123e88bfcad534cf6b941a354b75';

/**
 Git-lfs Arm Linux archive sha256: hashed from the release asset named beside it.
 */
export const GIT_LFS_ARM64_TARBALL_SHA256 = '67895dd77b63329796bc5efdd47b57f218e1f7b98717ebaf936a8238dbcaec0f';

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
 Static podman archive address for the Arm Linux build.
 */
export const PODMAN_ARM64_TARBALL_URL: string =
  `https://github.com/mgoltzsche/podman-static/releases/download/v${PODMAN_RELEASE}/podman-linux-arm64.tar.gz`;

/**
 Static podman archive sha256, recorded from the same Rust constants file.
 */
export const PODMAN_TARBALL_SHA256 = 'e95435d3ad37be41ec00a6b10ea5063563c9f8b485da47fbb1cbc21eb102464f';

/**
 Static podman Arm Linux archive sha256: hashed from the release asset named beside it.
 */
export const PODMAN_ARM64_TARBALL_SHA256 = '8379c337701ec827bc86916478ba8953aca9992d0a08bc6b85a9de72e352f857';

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
 Rustup installer address for the Arm Linux build.
 */
export const RUSTUP_INIT_ARM64_URL: string =
  `https://static.rust-lang.org/rustup/archive/${RUSTUP_INIT_RELEASE}/aarch64-unknown-linux-gnu/rustup-init`;

/**
 rustup install program sha256, recorded from the same Rust constants file.
 */
export const RUSTUP_INIT_SHA256 = 'b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55';

/**
 Rustup installer Arm Linux sha256: hashed from the archive named beside it.
 */
export const RUSTUP_INIT_ARM64_SHA256 = '9f608c142e0e38a78957d0661ba1dfaf0b6fb37184cfaa4b9a0aa57af6184282';

/**
 Target triple of the Rust toolchain for each architecture.
 */
export const RUST_TARGET_OF: Readonly<Record<DevToolsArchitecture, string>> = {
  arm64: 'aarch64-unknown-linux-gnu',
  x64: 'x86_64-unknown-linux-gnu',
};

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
 One locked release whose row names no archive of its own.
 */
export type DevToolsReleaseVersion = {
  /**
   Version word the lock names.
   */
  readonly release: string;
};

/**
 Every pinned release and component one dev-tools image holds.
 */
export type DevToolsRecipePins = {
  readonly architecture: DevToolsArchitecture;
  readonly androidSdk: AndroidSdkPins;
  readonly java: JavaPins;
  readonly node: DownloadedRelease;
  readonly pnpm: DownloadedRelease;
  readonly pants: DownloadedRelease;
  readonly linter: DownloadedRelease;
  readonly gitPolicyCli: DevToolsRelease;
  readonly nextest: DevToolsRelease;
  readonly cargoShadow: CargoShadowRelease;
  readonly podman: DevToolsRelease;
  readonly rustupInit: DevToolsRelease;
  readonly git: DevToolsRelease;
  readonly gitManpages: DevToolsRelease;
  readonly gitLfs: DevToolsRelease;
  readonly openssh: DevToolsRelease;
  readonly pwsh: DevToolsRelease;
  readonly age: DevToolsRelease;
  readonly fileEnforcer: DevToolsRelease;
  readonly cargoBinstall: DevToolsRelease;
  readonly slintViewer: DevToolsReleaseVersion;
  readonly dylintLink: DevToolsReleaseVersion;
  readonly ripgrep: DevToolsRelease;
  readonly sops: DevToolsRelease;
  readonly rust: {
    readonly release: string;
    readonly components: readonly string[];
    readonly target: string;
  };
};

//endregion Shapes

//region Reading

/**
 Reads every release the recipe holds from the repository's lock file and the
 recorded constants above.

 @param root - folder holding `chromapm.lock.json`

 @param lockText - lock text to read instead of the folder's own file

 @param architecture - architecture the downloads must run on, x64 when omitted

 @returns releases, addresses and digests

 @throws Error when the lock cannot be read or lacks a field the recipe needs

 @example
 ```ts
 const pins = await devToolsPinsOf({ root: process.cwd() });
 ```
 */
export async function devToolsPinsOf({
  architecture = 'x64',
  root,
  lockText,
}: {
  readonly architecture?: DevToolsArchitecture;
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
   Artifact row the lock's own downloads must name.
   */
  const artifact = LOCK_ARTIFACT_OF[architecture];
  /**
   Parsed lock, read for the artifact rows of the chosen architecture.
   */
  const lock: unknown = JSON.parse(lockText ?? await readFile(
    join(
      root,
      TOOLCHAIN_LOCK_FILE_NAME,
    ),
    'utf8',
  ),);
  /**
   One lock download row for the chosen architecture.

   @param row - row name under `tools`

   @returns release, address and digest
   */
  function lockReleaseOf(row: string,): DownloadedRelease {
    return downloadInLock({
      artifact,
      lock,
      row,
    },);
  }
  /**
   The locked prebuilt `cargo-shadow` release.
   */
  const cargoShadow = await cargoShadowReleaseInLock({
    architecture,
    root,
    ...((lockText === undefined) ? {} : { lockText, }),
  },);
  /**
   Release of each lock row, x64 from the toolchain pins and other architectures
   from the lock itself.
   */
  /**
   Nextest archive of the chosen architecture, with its digest from the lock.
   */
  const nextest = lockReleaseOf('cargo:cargo-nextest',);
  /**
   Node release of the chosen architecture.
   */
  const node = (architecture === 'x64') ? pins.node : lockReleaseOf('node',);
  /**
   pnpm release of the chosen architecture.
   */
  const pnpm = (architecture === 'x64') ? pins.pnpm : lockReleaseOf('pnpm',);
  /**
   Pants release of the chosen architecture.
   */
  const pants = (architecture === 'x64') ? pins.pants : lockReleaseOf('pants',);
  /**
   Linter release of the chosen architecture.
   */
  const linter = (architecture === 'x64') ? pins.linter : lockReleaseOf('cargo:monochromatic-lint',);
  /**
   Git policy CLI release of the chosen architecture.
   */
  const gitPolicyCli = lockReleaseOf('cargo:monochromatic-git-policy-cli',);
  /**
   PowerShell 7 release and archive of the chosen architecture, from the lock's
   `pwsh` row, so the daily lock renewal moves it like Node and pnpm.
   */
  const pwsh = lockReleaseOf('pwsh',);
  /**
   Age release and archive of the chosen architecture, from the lock's `age`
   row, which carries `age` and `age-keygen`.
   */
  const age = lockReleaseOf('age',);
  /**
   file-enforcer release and archive of the chosen architecture, from the
   lock's `cargo:monochromatic-file-enforcer-cli` row.
   */
  const fileEnforcer = lockReleaseOf('cargo:monochromatic-file-enforcer-cli',);
  /**
   cargo-binstall release and archive of the chosen architecture, from the
   lock's `cargo-binstall` row, used to install the locked slint-viewer release.
   */
  const cargoBinstall = lockReleaseOf('cargo-binstall',);
  /**
   slint-viewer release word from the lock's `cargo:slint-viewer` row, whose
   cargo-binstall route names no archive of its own.
   */
  const slintViewer: DevToolsReleaseVersion = {
    release: textInLock({
      lock,
      names: [
        'tools',
        'cargo:slint-viewer',
        'version',
      ],
      what: 'the cargo:slint-viewer version',
    },),
  };
  /**
   dylint-link release word from the lock's `cargo:dylint-link` row, whose
   cargo-binstall route names no archive of its own.
   */
  const dylintLink: DevToolsReleaseVersion = {
    release: textInLock({
      lock,
      names: [
        'tools',
        'cargo:dylint-link',
        'version',
      ],
      what: 'the cargo:dylint-link version',
    },),
  };
  /**
   ripgrep release and archive of the chosen architecture, from the lock's
   `ripgrep` row, whose archive holds the `rg` program.
   */
  const ripgrep = lockReleaseOf('ripgrep',);
  /**
   sops release and single program of the chosen architecture, from the lock's
   `sops` row, which names an executable program rather than an archive.
   */
  const sops = lockReleaseOf('sops',);
  return {
    age,
    androidSdk: pins.androidSdk,
    architecture,
    cargoBinstall,
    cargoShadow,
    dylintLink,
    fileEnforcer,
    gitPolicyCli,
    git: {
      release: GIT_RELEASE,
      sha256: GIT_TARBALL_SHA256,
      url: GIT_TARBALL_URL,
    },
    gitLfs: {
      release: GIT_LFS_RELEASE,
      sha256: (architecture === 'arm64') ? GIT_LFS_ARM64_TARBALL_SHA256 : GIT_LFS_TARBALL_SHA256,
      url: (architecture === 'arm64') ? GIT_LFS_ARM64_TARBALL_URL : GIT_LFS_TARBALL_URL,
    },
    gitManpages: {
      release: GIT_RELEASE,
      sha256: GIT_MANPAGES_TARBALL_SHA256,
      url: GIT_MANPAGES_TARBALL_URL,
    },
    java: pins.java,
    linter,
    nextest,
    node,
    openssh: {
      release: OPENSSH_RELEASE,
      sha256: OPENSSH_TARBALL_SHA256,
      url: OPENSSH_TARBALL_URL,
    },
    pants,
    podman: {
      release: PODMAN_RELEASE,
      sha256: (architecture === 'arm64') ? PODMAN_ARM64_TARBALL_SHA256 : PODMAN_TARBALL_SHA256,
      url: (architecture === 'arm64') ? PODMAN_ARM64_TARBALL_URL : PODMAN_TARBALL_URL,
    },
    pnpm,
    pwsh,
    ripgrep,
    rust: {
      components: pins.rust
        .components,
      release: pins.rust
        .release,
      target: RUST_TARGET_OF[architecture],
    },
    rustupInit: {
      release: RUSTUP_INIT_RELEASE,
      sha256: (architecture === 'arm64') ? RUSTUP_INIT_ARM64_SHA256 : RUSTUP_INIT_SHA256,
      url: (architecture === 'arm64') ? RUSTUP_INIT_ARM64_URL : RUSTUP_INIT_URL,
    },
    slintViewer,
    sops,
  };
}

//endregion Reading
