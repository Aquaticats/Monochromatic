/**
 Checks the Dylint library's generated toolchain file against `chromapm.lock.json`: the two agree, and the check fails
 when they stop agreeing.

 Why a check and not only a generator: the lock moves every night (`chromapm:update:daily`), and a file that fell behind
 leaves `cargo dylint` building the library with a compiler that has no `rustc-dev`, which reads as a run that checks
 nothing. The cases below are the ways that can happen: an older channel, an absent file, and a lock row that stops
 installing a component the file names.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  componentThePlanDoesNotInstall,
  RUST_TOOLCHAIN_FILE_PATH,
  rustComponentsFromLock,
  rustToolchainChannelFromLock,
  rustToolchainFileDrift,
  rustToolchainFileText,
} from '../dist/final/node/testing-build.mjs';

//region What the check reads

/**
 The repository root, which the task runner does not leave as the working directory: a test file runs from its package
 folder, so a bare relative path would name no file at all.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The lock every tool version comes from.
 */
const lockText = await readFile(join(repositoryRoot, 'chromapm.lock.json',), 'utf8',);

/**
 The committed toolchain file, or `null` when it is not there.
 */
const fileText = await readFile(join(repositoryRoot, RUST_TOOLCHAIN_FILE_PATH,), 'utf8',)
  .catch(function absent() {
    return null;
  },);

/**
 The library's own manifest, which says the file sits in the Dylint library's directory and no parent.
 */
const libraryManifest = await readFile(
  join(repositoryRoot, 'package/linter/monochromatic-lint-closure/Cargo.toml',),
  'utf8',
);

/**
 The dated nightly the lock installs, which the file names.
 */
const lockedChannel = rustToolchainChannelFromLock(lockText,);

//endregion

await describe({
  name: 'the Dylint library\'s toolchain file',
  children: [
    it({
      name: 'is there, so a run of the closure rule names a compiler rather than rustup\'s default',
      fn: async function isThere() {
        expect(fileText,).not.toBe(null,);
      },
    },),
    it({
      name: 'names the dated nightly `chromapm.lock.json` installs, so the driver\'s name and the linter\'s compiler '
        + 'probe agree without anyone exporting a toolchain',
      fn: async function namesTheLockedChannel() {
        expect(lockedChannel,).toMatch(/^nightly-\d{4}-\d{2}-\d{2}$/u,);
        expect(rustToolchainFileDrift({ lockText, fileText, },),).toBe(null,);
      },
    },),
    it({
      name: 'holds exactly what the generator renders for that channel, so a lock move and a file move are one commit',
      fn: async function isWhatTheGeneratorWrites() {
        expect(fileText,).toBe(rustToolchainFileText({ channel: lockedChannel, },),);
      },
    },),
    it({
      name: 'names the components `cargo dylint` writes into the crate it builds its driver from, and the lock installs '
        + 'both of them',
      fn: async function namesTheComponents() {
        expect(fileText,).toContain('components = ["llvm-tools-preview", "rustc-dev"]',);
        expect(componentThePlanDoesNotInstall(lockText,),).toBe(null,);
        expect(rustComponentsFromLock(lockText,),).toContain('rustc-dev',);
      },
    },),
    it({
      name: 'sits in the Dylint library\'s directory, which is where `cargo dylint` and the linter\'s probe both read it',
      fn: async function sitsInTheLibrary() {
        expect(RUST_TOOLCHAIN_FILE_PATH,)
          .toBe('package/linter/monochromatic-lint-closure/rust-toolchain.toml',);
        expect(libraryManifest,).toContain('name = "monochromatic-lint-closure"',);
      },
    },),
  ],
},);

await describe({
  name: 'the check on the Dylint library\'s toolchain file',
  children: [
    it({
      name: 'fails when the file names an older nightly than the lock, which is the state a forgotten generator leaves',
      fn: async function refusesAnOlderChannel() {
        const stale = rustToolchainFileText({ channel: 'nightly-2026-11-16', },);
        const drift = rustToolchainFileDrift({ lockText, fileText: stale, },);
        expect(drift,).not.toBe(null,);
        expect(drift,).toContain(lockedChannel,);
        expect(drift,).toContain('mise run chromapm:rust-toolchain-file',);
      },
    },),
    it({
      name: 'fails when the file is absent, so a deleted file cannot read as agreement',
      fn: async function refusesAnAbsentFile() {
        const drift = rustToolchainFileDrift({ lockText, fileText: null, },);
        expect(drift,).not.toBe(null,);
        expect(drift,).toContain('is missing',);
        expect(drift,).toContain(lockedChannel,);
      },
    },),
    it({
      name: 'fails when the lock\'s rust row stops installing rustc-dev, which the file and Dylint both need',
      fn: async function refusesAMissingComponent() {
        const withoutRustcDev = lockText.replace('"rustc-dev",', '',);
        expect(withoutRustcDev,).not.toBe(lockText,);
        expect(componentThePlanDoesNotInstall(withoutRustcDev,),).toBe('rustc-dev',);
        const drift = rustToolchainFileDrift({
          lockText: withoutRustcDev,
          fileText,
        },);
        expect(drift,).not.toBe(null,);
        expect(drift,).toContain('rustc-dev',);
      },
    },),
    it({
      name: 'reads the row\'s version and not the spelling of a component, which rustup knows under two names',
      fn: async function mapsThePlanSpelling() {
        expect(rustComponentsFromLock(lockText,),).toContain('llvm-tools',);
        expect(componentThePlanDoesNotInstall(lockText,),).toBe(null,);
      },
    },),
  ],
},);
