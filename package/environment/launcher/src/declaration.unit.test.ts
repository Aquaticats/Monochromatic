/**
 Tests the declaration readers, ownership checks and root discovery.

 @module
 */

import {
  chmod,
  mkdir,
  mkdtempDisposable,
  stat,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  findRepositoryRoot,
  readPackageBinDirs,
  readRepositoryDeclaration,
  readToolEnvironment,
} from '../dist/final/node/index.mjs';
import {
  writeGitMarker,
  writeJsonFile,
  writeRepositoryDeclaration,
} from './fixture.ts';

//region Helpers

/**
 Creates a disposable checkout fixture.

 @param prefix - scratch folder prefix

 @returns disposable directory holding a Git marker

 @example
 ```ts
 await using dir = await createCheckout('declaration-');
 ```
 */
async function createCheckout(prefix: string,) {
  const dir = await mkdtempDisposable(join(scratchRoot(), prefix,),);
  await writeGitMarker({ dir: dir.path, },);
  return dir;
}

//endregion Helpers

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: findRepositoryRoot.name,
      children: [
        it({
          name: 'finds the nearest Git root above a nested folder',
          fn: async () => {
            await using dir = await createCheckout('launcher-root-',);
            const nested = join(dir.path, 'a', 'b',);
            await mkdir(nested, { recursive: true, },);
            expect(await findRepositoryRoot({ cwd: nested, },),).toBe(dir.path,);
          },
        },),
        it({
          name: 'raises a declaration error when no Git root is above the folder',
          fn: async () => {
            await using dir = await mkdtempDisposable(join(scratchRoot(), 'launcher-no-root-',),);
            let caught: unknown;
            try {
              await findRepositoryRoot({ cwd: dir.path, },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).name,).toBe('EnvironmentDeclarationError',);
            expect((caught as Error).message,).toContain('cannot find the Git repository root',);
          },
        },),
      ],
    },),
    describe({
      name: readRepositoryDeclaration.name,
      children: [
        it({
          name: 'reads path entries and variables',
          fn: async () => {
            await using dir = await createCheckout('launcher-repo-decl-',);
            await writeRepositoryDeclaration({
              root: dir.path,
              pathEntries: ['.cache/chromapm-bin', 'node_modules/.bin',],
              variables: { A: 'one', B: '{{root}}/x', },
            },);
            expect(
              await readRepositoryDeclaration({ root: dir.path, },),
            ).toEqual({
              pathEntries: ['.cache/chromapm-bin', 'node_modules/.bin',],
              variables: { A: 'one', B: '{{root}}/x', },
            },);
          },
        },),
        it({
          name: 'refuses a missing declaration',
          fn: async () => {
            await using dir = await createCheckout('launcher-missing-decl-',);
            let caught: unknown;
            try {
              await readRepositoryDeclaration({ root: dir.path, },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).name,).toBe('EnvironmentDeclarationError',);
            expect((caught as Error).message,).toContain('is missing',);
          },
        },),
        it({
          name: 'refuses malformed JSON',
          fn: async () => {
            await using dir = await createCheckout('launcher-bad-json-',);
            const path = join(
              dir.path,
              'package/environment/launcher/repository-declaration.json',
            );
            await mkdir(join(path, '..',), { recursive: true, },);
            await writeFile(path, '{ not json', 'utf8',);
            let caught: unknown;
            try {
              await readRepositoryDeclaration({ root: dir.path, },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('is not valid JSON',);
          },
        },),
        it({
          name: 'refuses a non-object root value',
          fn: async () => {
            await using dir = await createCheckout('launcher-array-decl-',);
            await writeJsonFile({
              root: dir.path,
              relativePath: 'package/environment/launcher/repository-declaration.json',
              value: [],
            },);
            let caught: unknown;
            try {
              await readRepositoryDeclaration({ root: dir.path, },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('must be a JSON object',);
          },
        },),
        it({
          name: 'refuses an unsafe path entry',
          fn: async () => {
            await using dir = await createCheckout('launcher-bad-path-',);
            await writeRepositoryDeclaration({
              root: dir.path,
              pathEntries: ['../outside',],
              variables: {},
            },);
            let caught: unknown;
            try {
              await readRepositoryDeclaration({ root: dir.path, },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('not a checkout-relative path',);
          },
        },),
        it({
          name: 'refuses a non-string path entry',
          fn: async () => {
            await using dir = await createCheckout('launcher-number-path-',);
            await writeJsonFile({
              root: dir.path,
              relativePath: 'package/environment/launcher/repository-declaration.json',
              value: { pathEntries: [1,], variables: {}, },
            },);
            let caught: unknown;
            try {
              await readRepositoryDeclaration({ root: dir.path, },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('must hold only strings',);
          },
        },),
        it({
          name: 'refuses non-string variables and non-plain names',
          fn: async () => {
            await using dir = await createCheckout('launcher-bad-vars-',);
            await writeJsonFile({
              root: dir.path,
              relativePath: 'package/environment/launcher/repository-declaration.json',
              value: { pathEntries: [], variables: { A: 1, }, },
            },);
            let numberError: unknown;
            try {
              await readRepositoryDeclaration({ root: dir.path, },);
            }
            catch (error) {
              numberError = error;
            }
            expect((numberError as Error).message,).toContain('must be a string',);
            await writeJsonFile({
              root: dir.path,
              relativePath: 'package/environment/launcher/repository-declaration.json',
              value: { pathEntries: [], variables: { 'BAD NAME': 'x', }, },
            },);
            let nameError: unknown;
            try {
              await readRepositoryDeclaration({ root: dir.path, },);
            }
            catch (error) {
              nameError = error;
            }
            expect((nameError as Error).message,).toContain('not a plain environment variable name',);
          },
        },),
        it({
          name: 'refuses a non-object variables field',
          fn: async () => {
            await using dir = await createCheckout('launcher-vars-array-',);
            await writeJsonFile({
              root: dir.path,
              relativePath: 'package/environment/launcher/repository-declaration.json',
              value: { pathEntries: [], variables: [], },
            },);
            let caught: unknown;
            try {
              await readRepositoryDeclaration({ root: dir.path, },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('must be an object of string values',);
          },
        },),
      ],
    },),
    describe({
      name: 'optional declarations',
      children: [
        it({
          name: 'treats absent tool and package declarations as empty',
          fn: async () => {
            await using dir = await createCheckout('launcher-optional-',);
            expect(await readToolEnvironment({ root: dir.path, },),).toEqual({},);
            expect(await readPackageBinDirs({ root: dir.path, },),).toEqual([],);
          },
        },),
        it({
          name: 'reads a tool declaration and a package bin list',
          fn: async () => {
            await using dir = await createCheckout('launcher-present-',);
            await writeJsonFile({
              root: dir.path,
              relativePath: '.cache/chromapm.env.json',
              value: { RUSTUP_TOOLCHAIN: 'nightly-2026-12-19', },
            },);
            await writeJsonFile({
              root: dir.path,
              relativePath: '.cache/package-bin-dirs.json',
              value: ['package/a/b/node_modules/.bin',],
            },);
            expect(
              await readToolEnvironment({ root: dir.path, },),
            ).toEqual({ RUSTUP_TOOLCHAIN: 'nightly-2026-12-19', },);
            expect(
              await readPackageBinDirs({ root: dir.path, },),
            ).toEqual(['package/a/b/node_modules/.bin',],);
          },
        },),
        it({
          name: 'refuses a malformed tool declaration',
          fn: async () => {
            await using dir = await createCheckout('launcher-tool-bad-',);
            await writeJsonFile({
              root: dir.path,
              relativePath: '.cache/chromapm.env.json',
              value: ['not', 'an', 'object',],
            },);
            let caught: unknown;
            try {
              await readToolEnvironment({ root: dir.path, },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('must be an object of string values',);
          },
        },),
        it({
          name: 'refuses a malformed package bin list',
          fn: async () => {
            await using dir = await createCheckout('launcher-bins-bad-',);
            await writeJsonFile({
              root: dir.path,
              relativePath: '.cache/package-bin-dirs.json',
              value: { directories: [], },
            },);
            let caught: unknown;
            try {
              await readPackageBinDirs({ root: dir.path, },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('must be an array of relative directory paths',);
          },
        },),
      ],
    },),
    describe({
      name: 'ownership and file checks',
      children: [
        it({
          name: 'refuses a declaration writable by group or others',
          fn: async () => {
            await using dir = await createCheckout('launcher-writable-',);
            await writeRepositoryDeclaration({
              root: dir.path,
              pathEntries: [],
              variables: {},
            },);
            const path = join(
              dir.path,
              'package/environment/launcher/repository-declaration.json',
            );
            await chmod(path, 0o666,);
            let caught: unknown;
            try {
              await readRepositoryDeclaration({ root: dir.path, },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('writable by group or others',);
          },
        },),
        it({
          name: 'refuses a declaration that is not a regular file',
          fn: async () => {
            await using dir = await createCheckout('launcher-dir-decl-',);
            await mkdir(
              join(
                dir.path,
                'package/environment/launcher/repository-declaration.json',
              ),
              { recursive: true, },
            );
            let caught: unknown;
            try {
              await readRepositoryDeclaration({ root: dir.path, },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('is not a regular file',);
          },
        },),
        it({
          name: 'refuses a declaration owned by another user',
          fn: async ctx => {
            await using dir = await createCheckout('launcher-owner-',);
            await writeRepositoryDeclaration({
              root: dir.path,
              pathEntries: [],
              variables: {},
            },);
            /**
             The declaration file's path.
             */
            const path = join(
              dir.path,
              'package/environment/launcher/repository-declaration.json',
            );
            ctx.sinon.stub(process, 'geteuid',).returns((await stat(path,)).uid + 1,);
            let caught: unknown;
            try {
              await readRepositoryDeclaration({ root: dir.path, },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('is owned by user',);
          },
        },),
      ],
    },),
  ],
},);
