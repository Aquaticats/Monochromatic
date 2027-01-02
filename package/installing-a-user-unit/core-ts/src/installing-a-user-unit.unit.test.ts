/**
 The unit helpers both installers share: template rendering, the account's unit folder, the interpreter a unit names, the main
 checkout check, and the write that leaves an unchanged file alone.

 @module
 */

import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  stat,
  utimes,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  pathNamedOnPath,
  renderUnit,
  requireMainCheckout,
  unitFolderOf,
  writeFileOnlyWhenItDiffers,
} from '../dist/final/node/index.mjs';

/**
 Runs one action that must refuse, and answers the error it threw so a case can read its message.

 @param action - the action that must throw

 @returns the thrown error, or an error saying the action did not throw

 @example
 ```ts
 const caught = await caughtErrorOf(async () => await requireMainCheckout({ repository: '/x', run, },));
 ```
 */
async function caughtErrorOf(action: () => Promise<unknown>,): Promise<Error> {
  try {
    await action();
    return new Error('the action returned without an error',);
  }
  catch (error) {
    return Error.isError(error,) ? error : new Error(String(error,),);
  }
}

await describe({
  name: 'installing a user unit',
  children: [
    describe({
      name: renderUnit.name,
      children: [
        it({
          name: 'replaces every placeholder and refuses an unpaired at sign or a missing value',
          fn: async () => {
            expect(renderUnit({ template: 'a @ONE@ b @TWO@', values: { ONE: 'x', TWO: 'y', }, },),).toBe('a x b y',);
            expect(function unpaired() {
              return renderUnit({ template: 'a @ONE b', values: { ONE: 'x', }, },);
            },).toThrow('does not pair',);
            expect(function missing() {
              return renderUnit({ template: 'a @MISSING@ b', values: {}, },);
            },).toThrow('no value',);
          },
        },),
      ],
    },),
    describe({
      name: unitFolderOf.name,
      children: [
        it({
          name: 'derives the folder from the home and takes a named folder over it',
          fn: async () => {
            expect(unitFolderOf({ home: '/fixture/home', },),).toBe('/fixture/home/.config/systemd/user',);
            expect(unitFolderOf({ home: '/fixture/home', unitDirectory: '/fixture/units', },),).toBe('/fixture/units',);
          },
        },),
      ],
    },),
    describe({
      name: pathNamedOnPath.name,
      children: [
        it({
          name: 'takes the first line holding a path and refuses an empty answer with the program named',
          fn: async () => {
            expect(pathNamedOnPath({ found: '\n/usr/bin/node\n/opt/other\n', },),).toBe('/usr/bin/node',);
            expect(function empty() {
              return pathNamedOnPath({ found: '\n', program: 'node', },);
            },).toThrow('node is not on PATH',);
          },
        },),
      ],
    },),
    describe({
      name: requireMainCheckout.name,
      children: [
        it({
          name: 'accepts the main checkout and refuses a linked worktree',
          fn: async () => {
            await requireMainCheckout({
              repository: '/repo',
              run: async function main(request: { readonly words: readonly string[] },) {
                return {
                  status: 0,
                  stdout: request.words.includes('--absolute-git-dir',) ? '/repo/.git\n' : '.git\n',
                  stderr: '',
                };
              },
            },);
            const caught = await caughtErrorOf(async function linkedWorktree() {
              await requireMainCheckout({
                repository: '/repo/.claude/worktrees/one',
                run: async function worktree(request: { readonly words: readonly string[] },) {
                  return {
                    status: 0,
                    stdout: request.words.includes('--absolute-git-dir',) ? '/repo/.git/worktrees/one\n' : '.git\n',
                    stderr: '',
                  };
                },
              },);
            },);
            expect(caught.message,).toContain('linked worktree',);
          },
        },),
      ],
    },),
    describe({
      name: writeFileOnlyWhenItDiffers.name,
      children: [
        it({
          name: 'writes a missing file, leaves an equal file and its time alone, and writes a changed one',
          fn: async () => {
            await mkdir(scratchRoot(), { recursive: true, },);
            /**
             The case's own folder.
             */
            const folder = await mkdtemp(join(scratchRoot(), 'unit-file-write-',),);
            /**
             Removes the case's folder when it ends.
             */
            await using _folder = {
              async [Symbol.asyncDispose](): Promise<void> {
                await rm(folder, { recursive: true, force: true, },);
              },
            };
            /**
             The file one case writes.
             */
            const path = join(folder, 'x.service',);
            expect(await writeFileOnlyWhenItDiffers({ path, text: 'one', },),).toEqual({ path, written: true, },);
            expect(await readFile(path, 'utf8',),).toBe('one',);
            const old = new Date(1_700_000_000_000,);
            await utimes(path, old, old,);
            expect(await writeFileOnlyWhenItDiffers({ path, text: 'one', },),).toEqual({ path, written: false, },);
            expect((await stat(path,)).mtimeMs,).toBe(old.getTime(),);
            expect(await writeFileOnlyWhenItDiffers({ path, text: 'two', },),).toEqual({ path, written: true, },);
            expect(await readFile(path, 'utf8',),).toBe('two',);
          },
        },),
      ],
    },),
  ],
},);
