/**
 What a `run-commit` says about what its machine will carry for a command, and
 what a caller names when the words of the command leave something out.

 @module
 */

import {
  resolve,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  linesOfMachineCarries,
  readToolchainPins,
  runCommitNeedsOf,
  runCommitPreparationScriptOf,
} from '../dist/final/node/index.mjs';
import { it, } from './fixture.test-limits.ts';

/**
 This package's source folder, inside a repository that pins its tools.
 */
const INSIDE_THE_REPOSITORY = fileURLToPath(new URL('.', import.meta.url,),);

/**
 This repository's root, holding the toolchain lock.
 */
const REPOSITORY_ROOT = resolve(INSIDE_THE_REPOSITORY, '../../../..',);

/**
 Command that hides its programs in an encoded script.
 */
const HIDDEN_SCRIPT = 'printf %s Y2FyZ28gdGVzdA== | base64 --decode | bash';

/**
 Package folder of this repository that builds an Android application.
 */
const ANDROID_PACKAGE = 'package/music-player/android-app';

await describe({
  name: 'what a run-commit machine carries',
  children: [
    it({
      name: 'names each need with the word of the command that asked for it',
      fn: async () => {
        /**
         What the command asks the preparation for.
         */
        const needs = await runCommitNeedsOf({
          root: INSIDE_THE_REPOSITORY,
          words: ['cargo', '--version', '&&', 'node', '--version',],
        },);
        /**
         Lines the run says.
         */
        const lines = linesOfMachineCarries(needs,);
        expect(lines,).toHaveLength(1,);
        expect(lines[0],).toContain('Rust and a C compiler',);
        expect(lines[0],).toContain('cargo',);
        expect(lines[0],).toContain('the repository\'s npm packages',);
        expect(lines[0],).toContain('node',);
        expect(lines[0],).toContain('--needs',);
      },
    },),
    it({
      name: 'names what a package named in the command needs',
      fn: async () => {
        /**
         What the command asks the preparation for.
         */
        const needs = await runCommitNeedsOf({
          root: INSIDE_THE_REPOSITORY,
          words: ['pants', '--no-pantsd', 'export-codegen', `//${ANDROID_PACKAGE}:test.unit`,],
        },);
        /**
         Lines the run says.
         */
        const lines = linesOfMachineCarries(needs,);
        expect(lines,).toHaveLength(1,);
        expect(lines[0],).toContain('the Android SDK and Java',);
        expect(lines[0],).toContain(ANDROID_PACKAGE,);
      },
    },),
    it({
      name: 'says first that nothing was recognized when the command hides its programs in an encoded script',
      fn: async () => {
        /**
         What the command asks the preparation for.
         */
        const needs = await runCommitNeedsOf({
          root: INSIDE_THE_REPOSITORY,
          words: [HIDDEN_SCRIPT,],
        },);
        /**
         Lines the run says.
         */
        const lines = linesOfMachineCarries(needs,);
        expect(lines,).toHaveLength(1,);
        expect(lines[0],).toContain('no tool name in the command was recognized',);
        expect(lines[0],).toContain('--needs',);
        expect(lines[0],).toContain('rust',);
        expect(lines[0],).toContain('npm',);
        expect(lines[0],).toContain('android',);
        expect(lines[0],).toContain('pinned-tools',);
      },
    },),
    it({
      name: 'installs a named need the same way as one the command\'s words ask for',
      fn: async () => {
        /**
         What the command with the Android word asks for.
         */
        const recognized = await runCommitNeedsOf({
          root: INSIDE_THE_REPOSITORY,
          words: ['gradlew', '--version',],
        },);
        /**
         What the hidden command asks for with the Android need named.
         */
        const added = await runCommitNeedsOf({
          root: INSIDE_THE_REPOSITORY,
          words: [HIDDEN_SCRIPT,],
          addedNeeds: ['android',],
        },);
        expect(recognized.lockRoot,).toBe(REPOSITORY_ROOT,);
        expect(added.lockRoot,).toBe(recognized.lockRoot,);
        expect(added.needsAndroidSdk,).toBe(recognized.needsAndroidSdk,);
        expect(added.needsCCompiler,).toBe(recognized.needsCCompiler,);
        expect(added.needsToolchain,).toBe(recognized.needsToolchain,);
        expect(added.needsWorkspace,).toBe(recognized.needsWorkspace,);
        /**
         Pins and digest of the repository lock.
         */
        const { androidDigest, pins, } = await readToolchainPins({
          root: REPOSITORY_ROOT,
        },);
        expect(
          await runCommitPreparationScriptOf({
            androidDigest,
            needsAndroidSdk: added.needsAndroidSdk,
            needsWorkspace: added.needsWorkspace,
            pins,
            root: REPOSITORY_ROOT,
          },),
        ).toEqual(
          await runCommitPreparationScriptOf({
            androidDigest,
            needsAndroidSdk: recognized.needsAndroidSdk,
            needsWorkspace: recognized.needsWorkspace,
            pins,
            root: REPOSITORY_ROOT,
          },),
        );
      },
    },),
    it({
      name: 'takes a package folder as a named need and adds what the package needs',
      fn: async () => {
        /**
         What the hidden command asks for with the package folder named.
         */
        const added = await runCommitNeedsOf({
          root: INSIDE_THE_REPOSITORY,
          words: [HIDDEN_SCRIPT,],
          addedNeeds: [ANDROID_PACKAGE,],
        },);
        expect(added.needsAndroidSdk,).toBe(true,);
        /**
         Lines the run says.
         */
        const lines = linesOfMachineCarries(added,);
        expect(lines,).toHaveLength(1,);
        expect(lines[0],).toContain('the Android SDK and Java',);
        expect(lines[0],).toContain(ANDROID_PACKAGE,);
      },
    },),
    it({
      name: 'refuses an unknown need name with the list of names it knows',
      fn: async () => {
        /**
         What the call threw, if it threw.
         */
        let caught: unknown;
        try {
          await runCommitNeedsOf({
            root: INSIDE_THE_REPOSITORY,
            words: [HIDDEN_SCRIPT,],
            addedNeeds: ['not-a-need',],
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('not-a-need',);
        expect((caught as Error).message,).toContain('rust',);
        expect((caught as Error).message,).toContain('npm',);
        expect((caught as Error).message,).toContain('android',);
        expect((caught as Error).message,).toContain('pinned-tools',);
        expect((caught as Error).message,).toContain('package/',);
      },
    },),
  ],
},);
