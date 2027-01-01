/**
 What a start records when it refuses after the worktree and the run folder exist: the run's own folder keeps the reason, the
 worktree and the branch, so a person and a later start find them rather than a worktree and an empty folder no one can explain.

 @module
 */

import {
  mkdir,
  mkdtemp,
  readFile,
  realpath,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  GitFoldersUnreadableError,
  REFUSED_START_RECORD_NAME,
  workUntilTheUnitIsAsked,
} from '../dist/final/node/index.mjs';
import { fixtureGit, } from './git-of-a-throwaway-repository-fixture.ts';

/**
 A folder a test may write in, removed when the test ends.
 */
type AThrowawayFolder = {
  /**
   The folder's path.
   */
  readonly path: string;

  /**
   Removes the folder and everything under it.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a folder a test may write in, removed when the test ends.

 @returns the folder, whose path is its real path

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<AThrowawayFolder> {
  /**
   The folder's path, with symbolic links resolved so that Git's answers and this package's compare equal.
   */
  const path = await realpath(
    await mkdtemp(join(scratchRoot(), 'pi-refused-start-',),),
  );
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, maxRetries: 5, retryDelay: 200, },);
    },
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: workUntilTheUnitIsAsked.name,
      children: [
        it({
          name: 'records what refused the start in the run folder and throws it on, when Git cannot name the folders a unit may write',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             A folder that is no Git repository, so that Git cannot answer about the folders a run's unit may write.
             */
            const checkout = join(folder.path, 'checkout',);
            await mkdir(checkout, { recursive: true, },);
            const runFolder = join(folder.path, 'runs', 'a-1',);
            await mkdir(runFolder, { recursive: true, },);
            /**
             What the start refused with.
             */
            const refused = await (async function starting(): Promise<unknown> {
              try {
                return await workUntilTheUnitIsAsked({
                  runName: 'a',
                  checkoutFolder: checkout,
                  worktree: checkout,
                  runFolder,
                  branch: 'fix/run-a',
                  readOnlyInMain: false,
                  git: fixtureGit,
                },);
              }
              catch (error) {
                return error;
              }
            }());
            expect(refused,).toBeInstanceOf(GitFoldersUnreadableError,);
            /**
             What the run's own folder now says, which a person or a later start reads instead of guessing.
             */
            const record = JSON.parse(await readFile(join(runFolder, REFUSED_START_RECORD_NAME,), 'utf8',),) as {
              readonly reason: string;
              readonly worktree: string;
              readonly branch: string;
              readonly whatIsKept: string;
            };
            expect(record.worktree,).toBe(checkout,);
            expect(record.branch,).toBe('fix/run-a',);
            expect(record.reason,).toContain('git rev-parse --absolute-git-dir',);
            expect(record.whatIsKept,).toContain('the worktree and this run folder are kept',);
          },
        },),
        it({
          name: 'records nothing when everything the step does works, and answers the folders a unit may write',
          fn: async () => {
            await using folder = await makeFolder();
            const checkout = join(folder.path, 'checkout',);
            await mkdir(checkout, { recursive: true, },);
            /**
             What initialising the fixture repository answered, which must be zero.
             */
            const initialized = await fixtureGit({ folder: checkout, words: ['init', '-q', '-b', 'main',], },);
            expect(initialized.status,).toBe(0,);
            const worktree = join(checkout, 'run-a',);
            await mkdir(worktree, { recursive: true, },);
            await writeFile(join(worktree, '.git',), `gitdir: ${join(checkout, '.git',)}\n`,);
            const runFolder = join(folder.path, 'runs', 'a-1',);
            await mkdir(runFolder, { recursive: true, },);
            await mkdir(join(checkout, '.cache',), { recursive: true, },);
            /**
             What the step answered for the folders a unit may write.
             */
            const fileSystem = await workUntilTheUnitIsAsked({
              runName: 'a',
              checkoutFolder: checkout,
              worktree,
              runFolder,
              branch: 'fix/run-a',
              readOnlyInMain: false,
              git: fixtureGit,
            },);
            expect(fileSystem.foldersAUnitCannotWrite,).toContain(checkout,);
            expect(fileSystem.foldersAUnitMustWrite,).toContain(worktree,);
            expect(fileSystem.foldersAUnitMustWrite,).toContain(runFolder,);
            // The run's own folder holds no refusal record, which is what a start that reached the unit leaves.
            await expect(readFile(join(runFolder, REFUSED_START_RECORD_NAME,), 'utf8',),).rejects.toThrow(REFUSED_START_RECORD_NAME,);
          },
        },),
      ],
    },),
  ],
},);
