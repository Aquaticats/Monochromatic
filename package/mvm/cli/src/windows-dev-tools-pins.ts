/**
 The Windows releases, addresses and digests the Windows dev-tools layer installs.

 The versions of Node, pnpm, `cargo-nextest` and Rust come from the repository's
 `chromapm.lock.json`, which owns those pins. The archives for Windows are not in
 that generated lock: `chromapm.lock.json` is written from `chromapm.plan.jsonc`
 by the repository's tool manager and holds no Windows archive rows for those
 tools, and three releases here (Git for Windows, PowerShell 7 and WinLibs
 MinGW-w64) are not tools that manager installs at all. This module is therefore
 the one owner of the Windows addresses and digests: every digest was read from
 the bytes downloaded on 2026-12-23 or from the publisher's own checksum beside
 the release, except `node`, whose Windows archive is checked against the
 `SHASUMS256.txt` file the locked release publishes, `cargo-nextest`, whose
 Windows archive is checked against the `.sha256` file of the release the lock
 names, and `pnpm`, whose locked release's archive digest is recorded in
 `windows-pnpm-win32-x64.sha256.json` by the daily update because pnpm publishes
 no checksum file. A checksum fetched from the publisher at the same time as the
 archive proves an unbroken download and no more. The guest paths shared with
 test stand-ins live in `windows-guest-paths.ts`.

 @module
 */

import pnpmWindowsArchiveChecksum from './windows-pnpm-win32-x64.sha256.json' with { type: 'json', };
import { readToolchainPins, } from './backend/run-commit/toolchain-pins.ts';

//region Paths

export {
  WINDOWS_DEV_TOOLS_INSTALL_SCRIPT_PATH,
  WINDOWS_DEV_TOOLS_MANIFEST_PATH,
} from './windows-guest-paths.ts';

/**
 Folder every account of the guest can read the Windows dev tools from.
 */
export const WINDOWS_DEV_TOOLS_ROOT: string = String.raw`C:\mvm-dev-tools`;

/**
 Folder the guest downloads archives into and removes once the install succeeded.
 */
export const WINDOWS_DEV_TOOLS_WORK_DIR: string = String.raw`C:\mvm-bake`;

//endregion Paths

//region Recorded releases

/**
 Git for Windows release word.
 */
export const GIT_WINDOWS_RELEASE: string = '2.56.1.windows.2';

/**
 Git for Windows PortableGit self-extracting archive name.
 */
const GIT_WINDOWS_FILE_NAME = 'PortableGit-2.56.1.2-64-bit.7z.exe';

/**
 Git for Windows PortableGit archive address.
 */
export const GIT_WINDOWS_URL: string =
  `https://github.com/git-for-windows/git/releases/download/v${GIT_WINDOWS_RELEASE}/${GIT_WINDOWS_FILE_NAME}`;

/**
 SHA-256 of that archive, read from the downloaded bytes on 2026-12-23 and equal
 to GitHub's asset digest.
 */
export const GIT_WINDOWS_SHA256: string = '61c3b2828a05e801c8b0f70abfd6df3d8af8c25dfd117d96aadb28f6f326f391';

/**
 PowerShell 7 release word.
 */
export const POWERSHELL_WINDOWS_RELEASE: string = '7.7.1';

/**
 PowerShell 7 Windows x64 archive name.
 */
const POWERSHELL_WINDOWS_FILE_NAME = `PowerShell-${POWERSHELL_WINDOWS_RELEASE}-win-x64.zip`;

/**
 PowerShell 7 Windows x64 archive address.
 */
export const POWERSHELL_WINDOWS_URL: string =
  `https://github.com/PowerShell/PowerShell/releases/download/v${POWERSHELL_WINDOWS_RELEASE}/${POWERSHELL_WINDOWS_FILE_NAME}`;

/**
 SHA-256 of that archive, matching the release's published hash and the bytes
 downloaded on 2026-12-23.
 */
export const POWERSHELL_WINDOWS_SHA256: string = '8f4c3878c8da9a5a599c23294fd585ab3c4269a4ec140cf18b7904cdca132a48';

/**
 WinLibs MinGW-w64 release word, the label its marker lists.
 */
export const MINGW_WINDOWS_RELEASE: string = 'gcc-16.2.0-llvm-23.1.3-mingw-w64ucrt-14.0.0-r3';

/**
 WinLibs GitHub release tag.
 */
const MINGW_WINDOWS_TAG = '16.2.0posix-23.1.3-14.0.0-ucrt-r3';

/**
 WinLibs MinGW-w64 archive name.
 */
const MINGW_WINDOWS_FILE_NAME = `winlibs-x86_64-posix-seh-${MINGW_WINDOWS_RELEASE}.zip`;

/**
 WinLibs MinGW-w64 archive address.
 */
export const MINGW_WINDOWS_URL: string =
  `https://github.com/brechtsanders/winlibs_mingw/releases/download/${MINGW_WINDOWS_TAG}/${MINGW_WINDOWS_FILE_NAME}`;

/**
 SHA-256 of that archive, matching its published `.sha256` and the bytes
 downloaded on 2026-12-23.
 */
export const MINGW_WINDOWS_SHA256: string = '1f04e482797dc5f71fe2875cf2b743bfb9f5fd1de0955fdd3118438c0432ba5f';

/**
 rustup install program release.
 */
export const RUSTUP_WINDOWS_RELEASE: string = '1.29.3';

/**
 rustup install program for a 64-bit GNU-host Windows guest.
 */
export const RUSTUP_WINDOWS_URL: string =
  `https://static.rust-lang.org/rustup/archive/${RUSTUP_WINDOWS_RELEASE}/x86_64-pc-windows-gnu/rustup-init.exe`;

/**
 SHA-256 of that install program, matching the publisher's `.sha256` beside the
 archive and the bytes downloaded on 2026-12-23.
 */
export const RUSTUP_WINDOWS_SHA256: string = 'f6289656ce42e1099f3cbc6f10ef6321dfde54773faf599dd36fd3b1f07d9103';

/**
 Microsoft Visual C++ 2015-2022 Redistributable x64 release, which
 `cargo-nextest.exe` needs for `VCRUNTIME140.dll`.
 */
export const VC_REDIST_WINDOWS_RELEASE: string = '14.44.35211';

/**
 Direct address of that redistributable installer, whose path carries its sha256.
 */
export const VC_REDIST_WINDOWS_URL: string =
  'https://download.visualstudio.microsoft.com/download/pr/ced55bd0-7b56-4221-832d-ba87f2f40e8c/CC0FF0EB1DC3F5188AE6300FAEF32BF5BEEBA4BDD6E8E445A9184072096B713B/VC_redist.x64.exe';

/**
 SHA-256 of that installer, matching the bytes downloaded on 2026-12-23.
 */
export const VC_REDIST_WINDOWS_SHA256: string = 'cc0ff0eb1dc3f5188ae6300faef32bf5beeba4bdd6e8e445a9184072096b713b';

//endregion Recorded releases

//region Shapes

/**
 One release and the Windows archive its address names.
 */
export type WindowsDevToolsRelease = {
  /**
   Version word the marker lists for the release.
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
 One release whose Windows archive is checked against the checksum file the
 release publishes beside it, because the lock records no Windows artifact row.
 */
export type WindowsDevToolsChecksumFileRelease = {
  /**
   Version word the marker lists for the release.
   */
  readonly release: string;
  /**
   Address the archive is downloaded from.
   */
  readonly url: string;
  /**
   Address of the release's published checksum file.
   */
  readonly checksumUrl: string;
};

/**
 Every release the Windows dev-tools layer holds.
 */
export type WindowsDevToolsPins = {
  readonly node: WindowsDevToolsChecksumFileRelease;
  readonly pnpm: WindowsDevToolsRelease;
  readonly nextest: WindowsDevToolsChecksumFileRelease;
  readonly git: WindowsDevToolsRelease;
  readonly powershell: WindowsDevToolsRelease;
  readonly mingw: WindowsDevToolsRelease;
  readonly rustup: WindowsDevToolsRelease;
  readonly rust: {
    readonly release: string;
    readonly components: readonly string[];
  };
  readonly vcRedist: WindowsDevToolsRelease;
};

//endregion Shapes

//region Reading

/**
 Reads the Windows dev-tools releases from the repository's lock file and the
 Windows archives recorded here.

 @param root - folder holding `chromapm.lock.json`

 @returns releases, addresses and digests

 @throws Error when the lock cannot be read or lacks a pin a tool needs

 @example
 ```ts
 const pins = await windowsDevToolsPinsOf({ root: process.cwd() });
 ```
 */
export async function windowsDevToolsPinsOf({ root, }: { readonly root: string; },): Promise<WindowsDevToolsPins> {
  /**
   Pins the repository's lock file owns.
   */
  const { pins, } = await readToolchainPins({ root, },);
  /**
   Version the lock records for `cargo-nextest`.
   */
  const nextestRelease = pins.nextest
    .release;
  /**
   Release asset name the Windows x64 `cargo-nextest` archive and its checksum file share.
   */
  const nextestReleaseName = `cargo-nextest-${nextestRelease}-x86_64-pc-windows-msvc`;
  /**
   Version the lock records for `node`.
   */
  const nodeRelease = pins.node
    .release;
  /**
   Version the lock records for `pnpm`.
   */
  const pnpmRelease = pins.pnpm
    .release;
  if (pnpmWindowsArchiveChecksum.release !== pnpmRelease) {
    throw new Error(
      `windows-pnpm-win32-x64.sha256.json records the pnpm Windows archive checksum of release `
        + `${pnpmWindowsArchiveChecksum.release}, but chromapm.lock.json names ${pnpmRelease}; run `
        + '`node package/monorepo-task/core-exec/src/write-windows-pnpm-checksum.ts` to record the locked '
        + 'release\'s GitHub asset digest',
    );
  }
  return {
    git: {
      release: GIT_WINDOWS_RELEASE,
      sha256: GIT_WINDOWS_SHA256,
      url: GIT_WINDOWS_URL,
    },
    mingw: {
      release: MINGW_WINDOWS_RELEASE,
      sha256: MINGW_WINDOWS_SHA256,
      url: MINGW_WINDOWS_URL,
    },
    nextest: {
      checksumUrl: `https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-${nextestRelease}/${nextestReleaseName}.sha256`,
      release: nextestRelease,
      url: `https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-${nextestRelease}/${nextestReleaseName}.zip`,
    },
    node: {
      checksumUrl: `https://nodejs.org/dist/v${nodeRelease}/SHASUMS256.txt`,
      release: nodeRelease,
      url: `https://nodejs.org/dist/v${nodeRelease}/node-v${nodeRelease}-win-x64.zip`,
    },
    pnpm: {
      release: pnpmRelease,
      sha256: pnpmWindowsArchiveChecksum.sha256,
      url: `https://github.com/pnpm/pnpm/releases/download/v${pnpmRelease}/pnpm-win32-x64.zip`,
    },
    powershell: {
      release: POWERSHELL_WINDOWS_RELEASE,
      sha256: POWERSHELL_WINDOWS_SHA256,
      url: POWERSHELL_WINDOWS_URL,
    },
    rust: {
      components: pins.rust
        .components,
      release: pins.rust
        .release,
    },
    rustup: {
      release: RUSTUP_WINDOWS_RELEASE,
      sha256: RUSTUP_WINDOWS_SHA256,
      url: RUSTUP_WINDOWS_URL,
    },
    vcRedist: {
      release: VC_REDIST_WINDOWS_RELEASE,
      sha256: VC_REDIST_WINDOWS_SHA256,
      url: VC_REDIST_WINDOWS_URL,
    },
  };
}

//endregion Reading
