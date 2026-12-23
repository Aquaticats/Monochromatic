/**
 Unit tests for the dev-tools recipe pins: every release the recipe shares
 with the rented-machine recipe in `package/git-policy/cli.container-tests`
 must name the same version, address and digest in both languages, and its
 Ubuntu package list must be the union the planning page names.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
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
 Reads one Rust string array constant into its string entries.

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
   Declaration prefix before the array's length digits.
   */
  const prefix = `pub const ${name}: [&str; `;
  /**
   Offset of the declaration in the source.
   */
  const at = text.indexOf(prefix,);
  if (at === (-1))
    throw new Error(`no string array ${name} in ${file}`,);
  /**
   Text after the array's length prefix.
   */
  const afterPrefix = text.slice(at + prefix.length,);
  /**
   Offset of the closing bracket after the array length.
   */
  const bracketAt = afterPrefix.indexOf(']',);
  /**
   Length digits between the type prefix and its closing bracket.
   */
  const digits = (bracketAt === (-1)) ? '' : afterPrefix.slice(0, bracketAt,);
  const lengthIsMissing = (bracketAt <= 0) || (!isDigitsOf(digits,));
  if (lengthIsMissing)
    throw new Error(`no string array ${name} in ${file}`,);
  /**
   Text right after the length's closing bracket.
   */
  const afterLength = afterPrefix.slice(bracketAt,);
  if (!afterLength.startsWith('] = [',))
    throw new Error(`no string array ${name} in ${file}`,);
  /**
   Offset where the array body starts.
   */
  const bodyStart = bracketAt + '] = ['.length;
  /**
   Offset of the next `];` ending the array body.
   */
  const bodyEnd = afterPrefix.indexOf('];', bodyStart,);
  if (bodyEnd === (-1))
    throw new Error(`no string array ${name} in ${file}`,);
  return quotedRunsOf({ quote: '"', text: afterPrefix.slice(bodyStart, bodyEnd,), },);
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
      name: 'names the same Git, git-lfs, OpenSSH, podman and rustup releases, addresses and digests as the rented recipe',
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
        expect(pins.openssh.release,).toBe(await rustStringOf(releases, 'RENTED_OPENSSH_RELEASE',),);
        expect(pins.openssh.url,).toBe(await rustStringOf(releases, 'RENTED_OPENSSH_TARBALL_URL',),);
        expect(pins.openssh.sha256,).toBe(await rustStringOf(releases, 'RENTED_OPENSSH_TARBALL_SHA256',),);
        expect(pins.podman.release,).toBe(await rustStringOf(machine, 'RENTED_PODMAN_RELEASE',),);
        expect(pins.podman.url,).toBe(await rustStringOf(machine, 'RENTED_PODMAN_TARBALL_URL',),);
        expect(pins.podman.sha256,).toBe(await rustStringOf(machine, 'RENTED_PODMAN_TARBALL_SHA256',),);
        expect(pins.rustupInit.release,).toBe(await rustStringOf(machine, 'RUSTUP_INIT_RELEASE',),);
        expect(pins.rustupInit.url,).toBe(await rustStringOf(machine, 'RUSTUP_INIT_URL',),);
        expect(pins.rustupInit.sha256,).toBe(await rustStringOf(machine, 'RUSTUP_INIT_SHA256',),);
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
          'g++',
          'gcc',
          'libc6-dev',
          'make',
          'python3',
          'ca-certificates',
          'uidmap',
        ]);
        expected.delete('git-lfs',);
        expect([...DEV_TOOLS_PACKAGES,].toSorted(),).toEqual([...expected,].toSorted(),);
      },
    },),
  ],
},);
