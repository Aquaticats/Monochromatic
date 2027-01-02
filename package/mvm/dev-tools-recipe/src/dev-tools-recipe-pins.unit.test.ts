/**
 Unit tests for the dev-tools recipe pins: every release the recipe shares
 with the rented-machine recipe in `package/git-policy/cli.container-tests`
 must name the same version, address and digest in both languages, and its
 Ubuntu package list must be the union the planning page names.

 @module
 */

import {
  mkdtemp,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  DEV_TOOLS_CACHYOS_PACKAGES,
  DEV_TOOLS_PACKAGES,
  devToolsPinsOf,
} from '../dist/final/node/index.mjs';

/**
 Workspace root holding the lock and the Rust recipes.
 */
const REPO_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);

/**
 Folder holding the rented-machine Rust constants.
 */
const GIT_POLICY_SRC = join(
  REPO_ROOT,
  'package/git-policy/cli.container-tests/src',
);

/**
 Release word the stand-in lock records for `cargo-nextest`.
 */
const NEXTEST_LOCK_RELEASE = '0.9.100';

/**
 Sha256 the stand-in lock records for the x64 `cargo-nextest` archive.
 */
const NEXTEST_X64_SHA256 = '91'.repeat(32,);

/**
 Address the stand-in lock records for the x64 `cargo-nextest` archive.
 */
const NEXTEST_X64_URL = 'https://example.invalid/cargo-nextest-x64.tar.gz';

/**
 Sha256 the stand-in lock records for the Arm `cargo-nextest` archive.
 */
const NEXTEST_ARM64_SHA256 = '92'.repeat(32,);

/**
 Address the stand-in lock records for the Arm `cargo-nextest` archive.
 */
const NEXTEST_ARM64_URL = 'https://example.invalid/cargo-nextest-arm64.tar.gz';

/**
 Release word the stand-in lock records for `pwsh`.
 */
const PWSH_LOCK_RELEASE = '7.7.100';

/**
 Sha256 the stand-in lock records for the x64 PowerShell archive.
 */
const PWSH_X64_SHA256 = '93'.repeat(32,);

/**
 Address the stand-in lock records for the x64 PowerShell archive.
 */
const PWSH_X64_URL = 'https://example.invalid/powershell-x64.tar.gz';

/**
 Sha256 the stand-in lock records for the Arm PowerShell archive.
 */
const PWSH_ARM64_SHA256 = '94'.repeat(32,);

/**
 Address the stand-in lock records for the Arm PowerShell archive.
 */
const PWSH_ARM64_URL = 'https://example.invalid/powershell-arm64.tar.gz';

/**
 Release word the stand-in lock records for `age`.
 */
const AGE_LOCK_RELEASE = '1.4.100';

/**
 Sha256 the stand-in lock records for the x64 age archive.
 */
const AGE_X64_SHA256 = '95'.repeat(32,);

/**
 Address the stand-in lock records for the x64 age archive.
 */
const AGE_X64_URL = 'https://example.invalid/age-x64.tar.gz';

/**
 Sha256 the stand-in lock records for the Arm age archive.
 */
const AGE_ARM64_SHA256 = '96'.repeat(32,);

/**
 Address the stand-in lock records for the Arm age archive.
 */
const AGE_ARM64_URL = 'https://example.invalid/age-arm64.tar.gz';

/**
 Release word the stand-in lock records for `file-enforcer`.
 */
const FILE_ENFORCER_LOCK_RELEASE = '0.1.4-alpha.100';

/**
 Sha256 the stand-in lock records for the x64 file-enforcer archive.
 */
const FILE_ENFORCER_X64_SHA256 = '97'.repeat(32,);

/**
 Address the stand-in lock records for the x64 file-enforcer archive.
 */
const FILE_ENFORCER_X64_URL = 'https://example.invalid/file-enforcer-x64.tar.gz';

/**
 Sha256 the stand-in lock records for the Arm file-enforcer archive.
 */
const FILE_ENFORCER_ARM64_SHA256 = '98'.repeat(32,);

/**
 Address the stand-in lock records for the Arm file-enforcer archive.
 */
const FILE_ENFORCER_ARM64_URL = 'https://example.invalid/file-enforcer-arm64.tar.gz';

/**
 Release word the stand-in lock records for `cargo-binstall`.
 */
const CARGO_BINSTALL_LOCK_RELEASE = '1.31.100';

/**
 Sha256 the stand-in lock records for the x64 cargo-binstall archive.
 */
const CARGO_BINSTALL_X64_SHA256 = '9a'.repeat(32,);

/**
 Address the stand-in lock records for the x64 cargo-binstall archive.
 */
const CARGO_BINSTALL_X64_URL = 'https://example.invalid/cargo-binstall-x64.tgz';

/**
 Sha256 the stand-in lock records for the Arm cargo-binstall archive.
 */
const CARGO_BINSTALL_ARM64_SHA256 = '9b'.repeat(32,);

/**
 Address the stand-in lock records for the Arm cargo-binstall archive.
 */
const CARGO_BINSTALL_ARM64_URL = 'https://example.invalid/cargo-binstall-arm64.tgz';

/**
 Release word the stand-in lock records for `cargo:slint-viewer`.
 */
const SLINT_VIEWER_LOCK_RELEASE = '1.19.100';

/**
 Release word the stand-in lock records for `cargo:dylint-link`.
 */
const DYLINT_LINK_LOCK_RELEASE = '6.8.100';

/**
 Release word the stand-in lock records for `cargo:cargo-ndk`.
 */
const CARGO_NDK_LOCK_RELEASE = '4.1.100';

/**
 Release word the stand-in lock records for `ripgrep`.
 */
const RIPGREP_LOCK_RELEASE = '16.100.0';

/**
 Sha256 the stand-in lock records for the x64 ripgrep archive.
 */
const RIPGREP_X64_SHA256 = 'a2'.repeat(32,);

/**
 Address the stand-in lock records for the x64 ripgrep archive.
 */
const RIPGREP_X64_URL = 'https://example.invalid/ripgrep-x64.tar.gz';

/**
 Sha256 the stand-in lock records for the Arm ripgrep archive.
 */
const RIPGREP_ARM64_SHA256 = 'a3'.repeat(32,);

/**
 Address the stand-in lock records for the Arm ripgrep archive.
 */
const RIPGREP_ARM64_URL = 'https://example.invalid/ripgrep-arm64.tar.gz';

/**
 Release word the stand-in lock records for `sops`.
 */
const SOPS_LOCK_RELEASE = '3.100.0';

/**
 Sha256 the stand-in lock records for the x64 sops program.
 */
const SOPS_X64_SHA256 = 'a4'.repeat(32,);

/**
 Address the stand-in lock records for the x64 sops program.
 */
const SOPS_X64_URL = 'https://example.invalid/sops-x64';

/**
 Sha256 the stand-in lock records for the Arm sops program.
 */
const SOPS_ARM64_SHA256 = 'a5'.repeat(32,);

/**
 Address the stand-in lock records for the Arm sops program.
 */
const SOPS_ARM64_URL = 'https://example.invalid/sops-arm64';

/**
 Release word the stand-in lock records for `cargo:monochromatic-git-policy-cli`.
 */
const GIT_POLICY_CLI_LOCK_RELEASE = '0.6.1-alpha.100';

/**
 Sha256 the stand-in lock records for the x64 git policy CLI archive.
 */
const GIT_POLICY_CLI_X64_SHA256 = 'a6'.repeat(32,);

/**
 Address the stand-in lock records for the x64 git policy CLI archive.
 */
const GIT_POLICY_CLI_X64_URL = 'https://example.invalid/git-policy-cli-x64.tar.gz';

/**
 Sha256 the stand-in lock records for the Arm git policy CLI archive.
 */
const GIT_POLICY_CLI_ARM64_SHA256 = 'a7'.repeat(32,);

/**
 Address the stand-in lock records for the Arm git policy CLI archive.
 */
const GIT_POLICY_CLI_ARM64_URL = 'https://example.invalid/git-policy-cli-arm64.tar.gz';

/**
 Writes a temporary lock root whose `cargo-nextest` row records distinct
 digests and addresses for x64 and Arm.

 @returns folder holding the fixture `chromapm.lock.json`

 @example
 ```ts
 const root = await rootWithNextestArtifacts();
 ```
 */
async function rootWithNextestArtifacts(): Promise<string> {
  /**
   Folder holding the fixture lock.
   */
  const root = await mkdtemp(join(scratchRoot(), 'mvm-nextest-pins-lock-',),);
  /**
   Artifact rows the toolchain lock reader requires for both architectures.
   */
  const both = {
    'linux-arm64': {
      sha256: '7'.repeat(64,),
      url: 'https://example.invalid/arm64',
    },
    'linux-x64': {
      sha256: '8'.repeat(64,),
      url: 'https://example.invalid/x64',
    },
  };
  /**
   Lock holding one release row of each kind the recipe reads.
   */
  const lock = {
    tools: {
      'android-sdk': {
        artifacts: { 'linux-x64': { sha256: '66'.repeat(32,), url: 'https://example.invalid/android.zip', }, },
        version: '35.0.0',
      },
      'cargo:cargo-nextest': {
        artifacts: {
          'linux-arm64': {
            sha256: NEXTEST_ARM64_SHA256,
            url: NEXTEST_ARM64_URL,
          },
          'linux-x64': {
            sha256: NEXTEST_X64_SHA256,
            url: NEXTEST_X64_URL,
          },
        },
        version: NEXTEST_LOCK_RELEASE,
      },
      'age': {
        artifacts: {
          'linux-arm64': {
            sha256: AGE_ARM64_SHA256,
            url: AGE_ARM64_URL,
          },
          'linux-x64': {
            sha256: AGE_X64_SHA256,
            url: AGE_X64_URL,
          },
        },
        version: AGE_LOCK_RELEASE,
      },
      'cargo-binstall': {
        artifacts: {
          'linux-arm64': {
            sha256: CARGO_BINSTALL_ARM64_SHA256,
            url: CARGO_BINSTALL_ARM64_URL,
          },
          'linux-x64': {
            sha256: CARGO_BINSTALL_X64_SHA256,
            url: CARGO_BINSTALL_X64_URL,
          },
        },
        version: CARGO_BINSTALL_LOCK_RELEASE,
      },
      'cargo:monochromatic-cargo-shadow': {
        artifacts: both,
        version: '0.1.5-alpha.66',
      },
      'cargo:monochromatic-file-enforcer-cli': {
        artifacts: {
          'linux-arm64': {
            sha256: FILE_ENFORCER_ARM64_SHA256,
            url: FILE_ENFORCER_ARM64_URL,
          },
          'linux-x64': {
            sha256: FILE_ENFORCER_X64_SHA256,
            url: FILE_ENFORCER_X64_URL,
          },
        },
        version: FILE_ENFORCER_LOCK_RELEASE,
      },
      'cargo:monochromatic-git-policy-cli': {
        artifacts: {
          'linux-arm64': {
            sha256: GIT_POLICY_CLI_ARM64_SHA256,
            url: GIT_POLICY_CLI_ARM64_URL,
          },
          'linux-x64': {
            sha256: GIT_POLICY_CLI_X64_SHA256,
            url: GIT_POLICY_CLI_X64_URL,
          },
        },
        version: GIT_POLICY_CLI_LOCK_RELEASE,
      },
      'cargo:monochromatic-lint': {
        artifacts: both,
        version: '1.4.5',
      },
      'cargo:slint-viewer': {
        artifacts: {},
        version: SLINT_VIEWER_LOCK_RELEASE,
      },
      'cargo:dylint-link': {
        artifacts: {},
        version: DYLINT_LINK_LOCK_RELEASE,
      },
      'cargo:cargo-ndk': {
        artifacts: {},
        version: CARGO_NDK_LOCK_RELEASE,
      },
      'ripgrep': {
        artifacts: {
          'linux-arm64': {
            sha256: RIPGREP_ARM64_SHA256,
            url: RIPGREP_ARM64_URL,
          },
          'linux-x64': {
            sha256: RIPGREP_X64_SHA256,
            url: RIPGREP_X64_URL,
          },
        },
        version: RIPGREP_LOCK_RELEASE,
      },
      'sops': {
        artifacts: {
          'linux-arm64': {
            sha256: SOPS_ARM64_SHA256,
            url: SOPS_ARM64_URL,
          },
          'linux-x64': {
            sha256: SOPS_X64_SHA256,
            url: SOPS_X64_URL,
          },
        },
        version: SOPS_LOCK_RELEASE,
      },
      java: {
        artifacts: { 'linux-x64': { sha256: '55'.repeat(32,), url: 'https://example.invalid/java.tar.gz', }, },
        version: '21.0.1',
      },
      node: {
        artifacts: both,
        version: '22.1.0',
      },
      pants: {
        artifacts: both,
        version: '2.30.0',
      },
      pnpm: {
        artifacts: both,
        version: '10.2.3',
      },
      pwsh: {
        artifacts: {
          'linux-arm64': {
            sha256: PWSH_ARM64_SHA256,
            url: PWSH_ARM64_URL,
          },
          'linux-x64': {
            sha256: PWSH_X64_SHA256,
            url: PWSH_X64_URL,
          },
        },
        version: PWSH_LOCK_RELEASE,
      },
      rust: {
        options: { rustComponents: ['clippy', 'rustfmt',], },
        version: 'nightly-2026-12-22',
      },
    },
  };
  await writeFile(
    join(root, 'chromapm.lock.json',),
    JSON.stringify(lock,),
  );
  return root;
}

/**
 Collects the non-empty runs enclosed by one quote character.

 @param quote - quote character enclosing each run

 @param text - source text to scan

 @returns each run's text in order

 @example
 ```ts
 quotedRunsOf({ quote: '"', text: '"a", "b"' }); // ['a', 'b']
 ```
 */
function quotedRunsOf({
  quote,
  text,
}: {
  readonly quote: string;
  readonly text: string;
},): readonly string[] {
  /**
   Runs found inside pairs of quote characters.
   */
  const runs: string[] = [];
  let index = text.indexOf(quote,);
  while (index >= 0) {
    /**
     Offset of the closing quote for this run.
     */
    const closeAt = text.indexOf(quote, index + 1,);
    if (closeAt === (-1))
      break;
    if (closeAt > (index + 1))
      runs.push(text.slice(index + 1, closeAt,),);
    index = text.indexOf(quote, closeAt + 1,);
  }
  return runs;
}

/**
 Whether every character of a string is a decimal digit.

 @param text - text to check

 @returns whether text holds only digits

 @example
 ```ts
 isDigitsOf('123'); // true
 ```
 */
function isDigitsOf(text: string,): boolean {
  for (const digit of text) {
    if ((digit < '0') || (digit > '9'))
      return false;
  }
  return text.length > 0;
}

/**
 Reads one `pub const NAME: &str = "value";` from a Rust source file.

 @param file - absolute path of the Rust source

 @param name - constant name

 @returns the string value

 @example
 ```ts
 await rustStringOf('/repo/constants.rs', 'RENTED_GIT_RELEASE');
 ```
 */
async function rustStringOf(file: string, name: string,): Promise<string> {
  /**
   Rust source text.
   */
  const text = await readFile(file, 'utf8',);
  /**
   Declaration prefix before the value's opening quote.
   */
  const declaration = `pub const ${name}: &str =`;
  /**
   Offset of the declaration in the source.
   */
  const at = text.indexOf(declaration,);
  if (at === (-1))
    throw new Error(`no constant ${name} in ${file}`,);
  /**
   Text after the declaration's equals sign, leading whitespace removed.
   */
  const afterEquals = text.slice(at + declaration.length,).trimStart();
  /**
   Offset of the closing quote after the opening one.
   */
  const closeAt = afterEquals.startsWith('"',) ? afterEquals.indexOf('"', 1,) : -1;
  if ((closeAt <= 1) || (afterEquals[closeAt + 1] !== ';'))
    throw new Error(`no constant ${name} in ${file}`,);
  return afterEquals.slice(1, closeAt,);
}

/**
 Reads one Rust constant that holds a list of strings into those strings.

 @param file - absolute path of the Rust source

 @param name - constant name

 @returns the array's strings

 @example
 ```ts
 await rustStringsOf('/repo/constants.rs', 'RENTED_MACHINE_PACKAGES');
 ```
 */
async function rustStringsOf(file: string, name: string,): Promise<readonly string[]> {
  /**
   Rust source text.
   */
  const text = await readFile(file, 'utf8',);
  /**
   The declaration up to its type.
   */
  const declaration = `pub const ${name}: `;
  /**
   Offset of the declaration in the source.
   */
  const at = text.indexOf(declaration,);
  /**
   Offset of the `=` between the type and the value.
   */
  const equalsAt = text.indexOf(' = ', at,);
  if ((at === (-1)) || (equalsAt === (-1)))
    throw new Error(`no string list ${name} in ${file}`,);
  /**
   The declared type: `[&str; 26]` counts its strings, `&[&str]` borrows a list of any length.
   */
  const type = text.slice(at + declaration.length, equalsAt,);
  /**
   What stands before the count in a counted type.
   */
  const counted = '[&str; ';
  const isList = (type === '&[&str]')
    || (type.startsWith(counted,)
      && type.endsWith(']',)
      && isDigitsOf(type.slice(counted.length, -1,),));
  /**
   Offset where the list's strings start.
   */
  const bodyStart = text.indexOf('[', equalsAt,);
  /**
   Offset of the next `];` ending the list.
   */
  const bodyEnd = text.indexOf('];', bodyStart,);
  if ((!isList) || (bodyStart === (-1)) || (bodyEnd === (-1)))
    throw new Error(`no string list ${name} in ${file}`,);
  return quotedRunsOf({ quote: '"', text: text.slice(bodyStart, bodyEnd,), },);
}

/**
 Reads one single-quoted string array from the ZFS guest preparation source.

 @param file - absolute path of the TypeScript source

 @param name - exported constant name

 @returns the array's strings

 @example
 ```ts
 await typescriptStringsOf('/repo/prepare.ts', 'UBUNTU_GUEST_PACKAGES');
 ```
 */
async function typescriptStringsOf(file: string, name: string,): Promise<readonly string[]> {
  /**
   TypeScript source text.
   */
  const text = await readFile(file, 'utf8',);
  /**
   Declaration prefix before the array body.
   */
  const prefix = `export const ${name}: readonly string[] = [`;
  /**
   Offset of the declaration in the source.
   */
  const at = text.indexOf(prefix,);
  if (at === (-1))
    throw new Error(`no string array ${name} in ${file}`,);
  /**
   Offset where the array body starts.
   */
  const bodyStart = at + prefix.length;
  /**
   Offset of the next `];` ending the array body.
   */
  const bodyEnd = text.indexOf('];', bodyStart,);
  if (bodyEnd === (-1))
    throw new Error(`no string array ${name} in ${file}`,);
  return quotedRunsOf({ quote: "'", text: text.slice(bodyStart, bodyEnd,), },);
}

await describe({
  name: 'dev-tools recipe pins',
  children: [
    it({
      name: 'names the same Git, git-lfs, podman and rustup releases, addresses and digests as the rented recipe',
      fn: async () => {
        /**
         Recipe pins read from the repository's lock and recorded constants.
         */
        const pins = await devToolsPinsOf({ root: REPO_ROOT, },);
        /**
         Constants owning the Git release, manual pages and digest.
         */
        const releases = join(GIT_POLICY_SRC, 'remote_prepare_downloaded_release_constants.rs',);
        /**
         Constants owning podman and rustup.
         */
        const machine = join(GIT_POLICY_SRC, 'remote_prepare_machine_constants.rs',);
        expect(pins.git.release,).toBe(await rustStringOf(releases, 'RENTED_GIT_RELEASE',),);
        expect(pins.git.url,).toBe(await rustStringOf(releases, 'RENTED_GIT_TARBALL_URL',),);
        expect(pins.git.sha256,).toBe(await rustStringOf(releases, 'RENTED_GIT_TARBALL_SHA256',),);
        expect(pins.gitManpages.url,).toBe(await rustStringOf(releases, 'RENTED_GIT_MANPAGES_TARBALL_URL',),);
        expect(pins.gitManpages.sha256,).toBe(await rustStringOf(releases, 'RENTED_GIT_MANPAGES_TARBALL_SHA256',),);
        expect(pins.gitLfs.release,).toBe(await rustStringOf(releases, 'RENTED_GIT_LFS_RELEASE',),);
        expect(pins.gitLfs.url,).toBe(await rustStringOf(releases, 'RENTED_GIT_LFS_TARBALL_URL',),);
        expect(pins.gitLfs.sha256,).toBe(await rustStringOf(releases, 'RENTED_GIT_LFS_TARBALL_SHA256',),);
        expect(pins.podman.release,).toBe(await rustStringOf(machine, 'RENTED_PODMAN_RELEASE',),);
        expect(pins.podman.url,).toBe(await rustStringOf(machine, 'RENTED_PODMAN_TARBALL_URL',),);
        expect(pins.podman.sha256,).toBe(await rustStringOf(machine, 'RENTED_PODMAN_TARBALL_SHA256',),);
        expect(pins.rustupInit.release,).toBe(await rustStringOf(machine, 'RUSTUP_INIT_RELEASE',),);
        expect(pins.rustupInit.url,).toBe(await rustStringOf(machine, 'RUSTUP_INIT_URL',),);
        expect(pins.rustupInit.sha256,).toBe(await rustStringOf(machine, 'RUSTUP_INIT_SHA256',),);
      },
    },),
    it({
      name: 'names CachyOS packages once each, with no Debian -dev name and no conflicting zlib',
      fn: async () => {
        expect(new Set(DEV_TOOLS_CACHYOS_PACKAGES,).size,).toBe(DEV_TOOLS_CACHYOS_PACKAGES.length,);
        for (const packageName of DEV_TOOLS_CACHYOS_PACKAGES) {
          expect(packageName.endsWith('-dev',),).toBe(false,);
        }
        expect(DEV_TOOLS_CACHYOS_PACKAGES,).not.toContain('zlib',);
        expect(DEV_TOOLS_CACHYOS_PACKAGES,).toContain('zlib-ng-compat',);
        expect(DEV_TOOLS_CACHYOS_PACKAGES,).toContain('unzip',);
        expect(DEV_TOOLS_CACHYOS_PACKAGES,).toContain('zip',);
      },
    },),
    it({
      name: 'holds the union of the rented, ZFS guest and compiler packages, without the duplicate apt git-lfs package',
      fn: async () => {
        /**
         Packages the rented machine recipe installs.
         */
        const rented = await rustStringsOf(
          join(GIT_POLICY_SRC, 'remote_prepare_machine_constants.rs',),
          'RENTED_MACHINE_PACKAGES',
        );
        /**
         Packages the ZFS guest recipe installs.
         */
        const zfsGuest = await typescriptStringsOf(
          join(REPO_ROOT, 'package/zfs/request-to-openzfs-kernel-device/e2e/prepare-the-ubuntu-guest-install.ts',),
          'UBUNTU_GUEST_PACKAGES',
        );
        /**
         Expected union, in the recipe's own order-insensitive comparison.
         */
        const expected = new Set([
          ...rented,
          ...zfsGuest,
          'desktop-file-utils',
          'fontconfig',
          'g++',
          'gcc',
          'libc6-dev',
          'libfontconfig1',
          'libfreetype6',
          'libgbm1',
          'libinput10',
          'libxkbcommon0',
          'make',
          'python3',
          'ca-certificates',
          'cmake',
          'libfontconfig-dev',
          'libglib2.0-dev',
          'libegl-dev',
          'libwayland-dev',
          'libxkbcommon-dev',
          'libgbm-dev',
          'libseat-dev',
          'libsqlite3-dev',
          // chromapm asks dpkg which package holds /usr/bin/node.
          'nodejs',
          // Small graphics libraries and font every window test needs.
          'fonts-dejavu-core',
          'libdrm-dev',
          'libegl-mesa0',
          'libegl1',
          'libgl1-mesa-dri',
          'libgles2',
          'libglib2.0-bin',
          'libvulkan1',
          'uidmap',
          'unzip',
          'zip',
          // zstd for the CachyOS image write script's decompression.
          'zstd',
          // Programs several crates' Rust tests start.
          'bubblewrap',
          'catatonit',
          'dbus',
          'sqlite3',
          // Packages that give the normal account a systemd user manager.
          'dbus-user-session',
          'libpam-systemd',
        ]);
        expected.delete('git-lfs',);
        expect([...DEV_TOOLS_PACKAGES,].toSorted(function ordered(left, right,) {
          return left.localeCompare(right,);
        },),).toEqual([...expected,].toSorted(function ordered(left, right,) {
          return left.localeCompare(right,);
        },),);
      },
    },),
    it({
      name: 'reads the PowerShell archive address and digest of each architecture from the lock row',
      fn: async () => {
        /**
         Folder holding the fixture lock.
         */
        const root = await rootWithNextestArtifacts();
        /**
         x64 pins read from the fixture lock.
         */
        const x64 = await devToolsPinsOf({ architecture: 'x64', root, },);
        /**
         Arm pins read from the same fixture lock.
         */
        const arm64 = await devToolsPinsOf({ architecture: 'arm64', root, },);
        expect(x64.pwsh.release,).toBe(PWSH_LOCK_RELEASE,);
        expect(x64.pwsh.sha256,).toBe(PWSH_X64_SHA256,);
        expect(x64.pwsh.url,).toBe(PWSH_X64_URL,);
        expect(arm64.pwsh.release,).toBe(PWSH_LOCK_RELEASE,);
        expect(arm64.pwsh.sha256,).toBe(PWSH_ARM64_SHA256,);
        expect(arm64.pwsh.url,).toBe(PWSH_ARM64_URL,);
      },
    },),
    it({
      name: 'reads the age, file-enforcer, cargo-binstall, slint-viewer, dylint-link and cargo-ndk lock rows of each architecture',
      fn: async () => {
        /**
         Folder holding the fixture lock.
         */
        const root = await rootWithNextestArtifacts();
        /**
         x64 pins read from the fixture lock.
         */
        const x64 = await devToolsPinsOf({ architecture: 'x64', root, },);
        /**
         Arm pins read from the same fixture lock.
         */
        const arm64 = await devToolsPinsOf({ architecture: 'arm64', root, },);
        expect(x64.age.release,).toBe(AGE_LOCK_RELEASE,);
        expect(x64.age.sha256,).toBe(AGE_X64_SHA256,);
        expect(x64.age.url,).toBe(AGE_X64_URL,);
        expect(arm64.age.sha256,).toBe(AGE_ARM64_SHA256,);
        expect(arm64.age.url,).toBe(AGE_ARM64_URL,);
        expect(x64.fileEnforcer.release,).toBe(FILE_ENFORCER_LOCK_RELEASE,);
        expect(x64.fileEnforcer.sha256,).toBe(FILE_ENFORCER_X64_SHA256,);
        expect(x64.fileEnforcer.url,).toBe(FILE_ENFORCER_X64_URL,);
        expect(arm64.fileEnforcer.sha256,).toBe(FILE_ENFORCER_ARM64_SHA256,);
        expect(arm64.fileEnforcer.url,).toBe(FILE_ENFORCER_ARM64_URL,);
        expect(x64.cargoBinstall.release,).toBe(CARGO_BINSTALL_LOCK_RELEASE,);
        expect(x64.cargoBinstall.sha256,).toBe(CARGO_BINSTALL_X64_SHA256,);
        expect(x64.cargoBinstall.url,).toBe(CARGO_BINSTALL_X64_URL,);
        expect(arm64.cargoBinstall.sha256,).toBe(CARGO_BINSTALL_ARM64_SHA256,);
        expect(arm64.cargoBinstall.url,).toBe(CARGO_BINSTALL_ARM64_URL,);
        expect(x64.slintViewer.release,).toBe(SLINT_VIEWER_LOCK_RELEASE,);
        expect(arm64.slintViewer.release,).toBe(SLINT_VIEWER_LOCK_RELEASE,);
        expect(x64.dylintLink.release,).toBe(DYLINT_LINK_LOCK_RELEASE,);
        expect(arm64.dylintLink.release,).toBe(DYLINT_LINK_LOCK_RELEASE,);
        expect(x64.cargoNdk.release,).toBe(CARGO_NDK_LOCK_RELEASE,);
        expect(arm64.cargoNdk.release,).toBe(CARGO_NDK_LOCK_RELEASE,);
      },
    },),
    it({
      name: 'refuses a lock without the cargo-ndk row instead of naming a fallback release',
      fn: async () => {
        /**
         Folder holding the fixture lock.
         */
        const root = await rootWithNextestArtifacts();
        /**
         Fixture lock whose cargo-ndk row is removed.
         */
        const lock = JSON.parse(await readFile(join(root, 'chromapm.lock.json',), 'utf8',),) as {
          tools: Record<string, unknown>;
        };
        delete lock.tools['cargo:cargo-ndk'];
        await writeFile(join(root, 'chromapm.lock.json',), JSON.stringify(lock,),);
        await expect(devToolsPinsOf({ root, },),).rejects.toThrow(
          'the cargo:cargo-ndk version names no field cargo:cargo-ndk in chromapm.lock.json',
        );
      },
    },),
    it({
      name: 'reads the ripgrep, sops and git policy CLI lock rows of each architecture',
      fn: async () => {
        /**
         Folder holding the fixture lock.
         */
        const root = await rootWithNextestArtifacts();
        /**
         x64 pins read from the fixture lock.
         */
        const x64 = await devToolsPinsOf({ architecture: 'x64', root, },);
        /**
         Arm pins read from the same fixture lock.
         */
        const arm64 = await devToolsPinsOf({ architecture: 'arm64', root, },);
        expect(x64.ripgrep.release,).toBe(RIPGREP_LOCK_RELEASE,);
        expect(x64.ripgrep.sha256,).toBe(RIPGREP_X64_SHA256,);
        expect(x64.ripgrep.url,).toBe(RIPGREP_X64_URL,);
        expect(arm64.ripgrep.sha256,).toBe(RIPGREP_ARM64_SHA256,);
        expect(arm64.ripgrep.url,).toBe(RIPGREP_ARM64_URL,);
        expect(x64.sops.release,).toBe(SOPS_LOCK_RELEASE,);
        expect(x64.sops.sha256,).toBe(SOPS_X64_SHA256,);
        expect(x64.sops.url,).toBe(SOPS_X64_URL,);
        expect(arm64.sops.sha256,).toBe(SOPS_ARM64_SHA256,);
        expect(arm64.sops.url,).toBe(SOPS_ARM64_URL,);
        expect(x64.gitPolicyCli.release,).toBe(GIT_POLICY_CLI_LOCK_RELEASE,);
        expect(x64.gitPolicyCli.sha256,).toBe(GIT_POLICY_CLI_X64_SHA256,);
        expect(x64.gitPolicyCli.url,).toBe(GIT_POLICY_CLI_X64_URL,);
        expect(arm64.gitPolicyCli.sha256,).toBe(GIT_POLICY_CLI_ARM64_SHA256,);
        expect(arm64.gitPolicyCli.url,).toBe(GIT_POLICY_CLI_ARM64_URL,);
      },
    },),
    it({
      name: 'reads the cargo-nextest archive address and digest of each architecture from the lock row',
      fn: async () => {
        /**
         Folder holding the fixture lock.
         */
        const root = await rootWithNextestArtifacts();
        /**
         x64 pins read from the fixture lock.
         */
        const x64 = await devToolsPinsOf({ architecture: 'x64', root, },);
        /**
         Arm pins read from the same fixture lock.
         */
        const arm64 = await devToolsPinsOf({ architecture: 'arm64', root, },);
        expect(x64.nextest.release,).toBe(NEXTEST_LOCK_RELEASE,);
        expect(x64.nextest.sha256,).toBe(NEXTEST_X64_SHA256,);
        expect(x64.nextest.url,).toBe(NEXTEST_X64_URL,);
        expect(arm64.nextest.release,).toBe(NEXTEST_LOCK_RELEASE,);
        expect(arm64.nextest.sha256,).toBe(NEXTEST_ARM64_SHA256,);
        expect(arm64.nextest.url,).toBe(NEXTEST_ARM64_URL,);
      },
    },),
  ],
},);
