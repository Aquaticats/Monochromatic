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
 the release, and each URL is built from the release word in the lock or the
 constant here, so a moved pin changes the address and asks for its digest.

 @module
 */

import { readToolchainPins, } from './backend/run-commit/toolchain-pins.ts';

//region Paths

/**
 Folder every account of the guest can read the Windows dev tools from.
 */
export const WINDOWS_DEV_TOOLS_ROOT: string = String.raw`C:\mvm-dev-tools`;

/**
 Marker file naming the image's digest and every release it holds.
 */
export const WINDOWS_DEV_TOOLS_MANIFEST_PATH: string = String.raw`C:\mvm-dev-tools\manifest`;

/**
 Folder the guest downloads archives into and removes once the install succeeded.
 */
export const WINDOWS_DEV_TOOLS_WORK_DIR: string = String.raw`C:\mvm-bake`;

/**
 Guest path the bake pushes its install script to.
 */
export const WINDOWS_DEV_TOOLS_INSTALL_SCRIPT_PATH: string = String.raw`C:\mvm-dev-tools-install.ps1`;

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
 SHA-256 of the Node 26.15.1 Windows x64 archive, read from
 `https://nodejs.org/dist/v26.15.1/SHASUMS256.txt` on 2026-12-23 and from the
 downloaded bytes.
 */
export const NODE_WINDOWS_SHA256: string = 'd2547f11d5f9b9d227c73ae32ce7c47ea9acfdf1fe77421268909c5e0c37de1e';

/**
 SHA-256 of the pnpm 12.31.0 Windows x64 archive, GitHub's asset digest read on
 2026-12-27; the lock moved pnpm past 12.30.1 whose digest was recorded on
 2026-12-23.
 */
export const PNPM_WINDOWS_SHA256: string = '2ea653d3624705a915eb0e3b142909c54fd0fd49ab0398e3e5fff78f464bff31';

/**
 SHA-256 of the `cargo-nextest` 0.9.154 Windows x64 archive, GitHub's asset
 digest and the downloaded bytes on 2026-12-23.
 */
export const NEXTEST_WINDOWS_SHA256: string = '5e12f72b603894c6e0a2b2b8c4421e1a3009633ff6ef49be8c85be61f43a9e83';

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
 Every release the Windows dev-tools layer holds.
 */
export type WindowsDevToolsPins = {
  readonly node: WindowsDevToolsRelease;
  readonly pnpm: WindowsDevToolsRelease;
  readonly nextest: WindowsDevToolsRelease;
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
      release: pins.nextest
        .release,
      sha256: NEXTEST_WINDOWS_SHA256,
      url: `https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-${pins.nextest
        .release}/cargo-nextest-${pins.nextest
          .release}-x86_64-pc-windows-msvc.zip`,
    },
    node: {
      release: pins.node
        .release,
      sha256: NODE_WINDOWS_SHA256,
      url: `https://nodejs.org/dist/v${pins.node
        .release}/node-v${pins.node
          .release}-win-x64.zip`,
    },
    pnpm: {
      release: pins.pnpm
        .release,
      sha256: PNPM_WINDOWS_SHA256,
      url: `https://github.com/pnpm/pnpm/releases/download/v${pins.pnpm
        .release}/pnpm-win32-x64.zip`,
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
