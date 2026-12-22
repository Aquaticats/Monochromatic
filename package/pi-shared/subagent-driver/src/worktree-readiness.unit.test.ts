/**
 Readiness of a worktree a launch finds already there: the worktree is accepted only when the intended checkout has it registered on
 the branch the run asked for and its checkout is present, while edited worktrees are left exactly as they are.

 Every fixture here is a real disposable Git checkout made with the standing Git under the harness's scratch root, so the controls
 exercise the same Git answers and files an installed worktree has.

 @module
 */

import {
  cp,
  mkdir,
  mkdtemp,
  readFile,
  readdir,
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
  type GitRunner,
  WorktreeFolderOccupiedError,
  makeWorktree,
} from '../dist/final/node/index.mjs';
import { fixtureGit, } from './git-of-a-throwaway-repository-fixture.ts';

/**
 The branch the fixture worktree is on.
 */
const WORKTREE_BRANCH = 'feat/readiness';

/**
 The other branch a wrong-branch case asks for.
 */
const OTHER_BRANCH = 'feat/other';

/**
 The text the fixture checkout tracks.
 */
const TRACKED_TEXT = 'the tracked file\n';

/**
 The text an edited worktree holds, which readiness must leave in place.
 */
const EDITED_TEXT = 'an edit a person made\n';

/**
 The name of a file nobody committed, which an edited worktree may hold.
 */
const UNTRACKED_NAME = 'notes.md';

/**
 The folder a fixture worktree is made at, below the repository's worktrees folder.
 */
const WORKTREE_FOLDER = '.claude/worktrees/pi-readiness';

/**
 One disposable repository and its linked worktree.
 */
type WorktreeFixture = {
  /**
   The repository's main checkout.
   */
  readonly checkout: string;

  /**
   The linked worktree on {@link WORKTREE_BRANCH}.
   */
  readonly worktree: string;

  /**
   The folder holding every folder this fixture made.
   */
  readonly root: string;

  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Runs one Git command of a fixture and returns its answer.

 @param request - the folder and the words of the command

 @returns what Git answered

 @example
 ```ts
 const status = await gitOrFail({ folder: '/fixture/checkout', words: ['status', '--porcelain'], });
 ```
 */
async function gitOrFail({
  folder,
  words,
}: {
  readonly folder: string;
  readonly words: readonly string[];
}): Promise<{ readonly stdout: string }> {
  /**
   What Git answered.
   */
  const answered = await fixtureGit({
    folder,
    words,
  },);
  if (answered.status !== 0) {
    throw new Error(`fixture git ${words.join(' ',)} answered ${String(answered.status,)}: ${answered.stderr}`,);
  }
  return { stdout: answered.stdout, };
}

/**
 Makes a real checkout on `main` and one linked worktree on {@link WORKTREE_BRANCH}.

 @param name - the fixture folder's own name

 @returns the fixture, and its disposer

 @example
 ```ts
 await using fixture = await makeWorktreeFixture({ name: 'positive', });
 ```
 */
async function makeWorktreeFixture({ name, }: { readonly name: string },): Promise<WorktreeFixture> {
  /**
   The folder holding the repository and its worktree.
   */
  const root = await mkdtemp(join(
    scratchRoot(),
    `pi-worktree-readiness-${name}-`,
  ),);
  /**
   The repository's main checkout.
   */
  const checkout = join(
    root,
    'repository',
  );
  /**
   The linked worktree.
   */
  const worktree = join(
    checkout,
    ...WORKTREE_FOLDER.split('/',),
  );
  await mkdir(checkout, { recursive: true, },);
  await gitOrFail({ folder: checkout, words: ['init', '-q', '-b', 'main',], },);
  await gitOrFail({ folder: checkout, words: ['config', 'user.name', 'a worktree readiness test',], },);
  await gitOrFail({ folder: checkout, words: ['config', 'user.email', 'worktree-readiness@example.invalid',], },);
  await writeFile(join(checkout, 'tracked.txt',), TRACKED_TEXT,);
  await gitOrFail({ folder: checkout, words: ['add', '--', 'tracked.txt',], },);
  await gitOrFail({
    folder: checkout,
    words: ['commit', '-q', '-m', 'initial', '--', 'tracked.txt',],
  },);
  await mkdir(join(
    checkout,
    '.claude',
    'worktrees',
  ), { recursive: true, },);
  await gitOrFail({
    folder: checkout,
    words: ['worktree', 'add', '-b', WORKTREE_BRANCH, worktree, 'main',],
  },);
  return {
    root,
    checkout,
    worktree,
    async [Symbol.asyncDispose]() {
      await rm(join(root,), { recursive: true, force: true, },);
    },
  };
}

/**
 A Git runner over the real fixture Git that records every question.

 @returns the runner and the recorded questions

 @example
 ```ts
 const { git, asked } = recordingGit();
 ```
 */
function recordingGit(): {
  readonly git: GitRunner;
  readonly asked: { readonly folder: string; readonly words: readonly string[] }[];
} {
  /**
   Every question asked, in order.
   */
  const asked: { readonly folder: string; readonly words: readonly string[] }[] = [];
  return {
    asked,
    git: async function record(request,) {
      asked.push({
        folder: request.folder,
        words: request.words,
      },);
      return await fixtureGit({
        folder: request.folder,
        words: request.words,
      },);
    },
  };
}

/**
 Whether one recorded Git question ran inside the path named.

 @param request - the recorded question

 @param folder - the folder a question must not run inside

 @returns whether its own folder lies at or below that folder
 */
function runsInside({
  request,
  folder,
}: {
  readonly request: { readonly folder: string; readonly words: readonly string[] };
  readonly folder: string;
}): boolean {
  return (request.folder === folder) || request.folder.startsWith(`${folder}/`,);
}

/**
 Calls makeWorktree and returns the error it threw, or nothing when it returned.

 @param call - the call to make

 @returns the thrown value, or nothing
 */
async function caughtOf(call: () => Promise<string>,): Promise<unknown> {
  try {
    await call();
    return undefined;
  }
  catch (error) {
    return error;
  }
}

await describe({
  name: '',
  children: [
    describe({
      name: makeWorktree.name,
      children: [
        it({
          name: 'accepts the requested branch when a tag has the identical short name',
          fn: async () => {
            await using fixture = await makeWorktreeFixture({ name: 'branch-and-tag', },);
            await gitOrFail({
              folder: fixture.checkout,
              words: ['tag', WORKTREE_BRANCH, 'HEAD',],
            },);
            expect(await makeWorktree({
              git: recordingGit().git,
              checkoutFolder: fixture.checkout,
              worktree: fixture.worktree,
              branch: WORKTREE_BRANCH,
              base: 'main',
            },),).toBe('worktree: already there',);
          },
        },),
        it({
          name: 'keeps an edited registered linked worktree on the requested branch ready while it has no node_modules',
          fn: async () => {
            await using fixture = await makeWorktreeFixture({ name: 'positive', },);
            await writeFile(join(fixture.worktree, 'tracked.txt',), EDITED_TEXT,);
            await writeFile(join(fixture.worktree, UNTRACKED_NAME,), 'notes a person wrote\n',);
            /**
             What the worktree's own status says, which must not be clean for this control to prove dirty worktrees are accepted.
             */
            const status = await gitOrFail({
              folder: fixture.worktree,
              words: ['status', '--porcelain',],
            },);
            expect(status.stdout.trim(),).not.toBe('',);
            /**
             Every Git question this call asks.
             */
            const { git, asked, } = recordingGit();
            expect(await makeWorktree({
              git,
              checkoutFolder: fixture.checkout,
              worktree: fixture.worktree,
              branch: WORKTREE_BRANCH,
              base: 'main',
            },),).toBe('worktree: already there',);
            expect(await readFile(join(fixture.worktree, 'tracked.txt',), 'utf8',),).toBe(EDITED_TEXT,);
            expect(await readFile(join(fixture.worktree, UNTRACKED_NAME,), 'utf8',),).toBe('notes a person wrote\n',);
            expect(asked.some(function isAnAddOrRemoval(request,) {
              return request.words.some(function isChanging(word,) {
                return ((word === 'add') || (word === 'remove') || (word === '--delete'));
              },);
            },),).toBe(false,);
          },
        },),
        it({
          name: 'refuses a linked worktree on another branch without removing or changing it',
          fn: async () => {
            await using fixture = await makeWorktreeFixture({ name: 'wrong-branch', },);
            await writeFile(join(fixture.worktree, 'tracked.txt',), EDITED_TEXT,);
            /**
             The error the wrong-branch call threw.
             */
            const caught = await caughtOf(function call() {
              return makeWorktree({
                git: recordingGit().git,
                checkoutFolder: fixture.checkout,
                worktree: fixture.worktree,
                branch: OTHER_BRANCH,
                base: 'main',
              },);
            },);
            expect(caught,).toBeInstanceOf(WorktreeFolderOccupiedError,);
            expect(String(caught,),).toContain(WORKTREE_BRANCH,);
            expect(String(caught,),).toContain(OTHER_BRANCH,);
            expect(await readFile(join(fixture.worktree, 'tracked.txt',), 'utf8',),).toBe(EDITED_TEXT,);
          },
        },),
        it({
          name: 'refuses a linked worktree registered with another checkout, leaving that worktree as it was',
          fn: async () => {
            await using accepted = await makeWorktreeFixture({ name: 'wrong-repo-accepted', },);
            await using other = await makeWorktreeFixture({ name: 'wrong-repo-other', },);
            await writeFile(join(other.worktree, 'tracked.txt',), EDITED_TEXT,);
            /**
             The error when one checkout is asked about the other checkout's worktree.
             */
            const caught = await caughtOf(function call() {
              return makeWorktree({
                git: recordingGit().git,
                checkoutFolder: accepted.checkout,
                worktree: other.worktree,
                branch: WORKTREE_BRANCH,
                base: 'main',
              },);
            },);
            expect(caught,).toBeInstanceOf(WorktreeFolderOccupiedError,);
            expect(String(caught,),).toContain('registered',);
            expect(await readFile(join(other.worktree, 'tracked.txt',), 'utf8',),).toBe(EDITED_TEXT,);
          },
        },),
        it({
          name: 'refuses a slot whose .git is a copied directory and asks Git nothing inside it',
          fn: async () => {
            await using fixture = await makeWorktreeFixture({ name: 'copied-git-directory', },);
            await rm(join(fixture.worktree, '.git',), { force: true, },);
            await cp(
              join(fixture.checkout, '.git',),
              join(fixture.worktree, '.git',),
              { recursive: true, },
            );
            /**
             Every Git question this call asks.
             */
            const { git, asked, } = recordingGit();
            /**
             The error the copied-directory call threw.
             */
            const caught = await caughtOf(function call() {
              return makeWorktree({
                git,
                checkoutFolder: fixture.checkout,
                worktree: fixture.worktree,
                branch: WORKTREE_BRANCH,
                base: 'main',
              },);
            },);
            expect(caught,).toBeInstanceOf(WorktreeFolderOccupiedError,);
            expect(asked.some(function isInsideTheCopiedSlot(request,) {
              return runsInside({
                request,
                folder: fixture.worktree,
              },);
            },),).toBe(false,);
            expect(await readFile(join(fixture.worktree, 'tracked.txt',), 'utf8',),).toBe(TRACKED_TEXT,);
            expect(await readFile(join(fixture.worktree, '.git', 'HEAD',), 'utf8',),).toContain('ref:',);
          },
        },),
        it({
          name: 'refuses a registered slot that holds only its admin pointer and no checkout',
          fn: async () => {
            await using fixture = await makeWorktreeFixture({ name: 'admin-pointer-only', },);
            /**
             Every entry of the worktree folder except the pointer.
             */
            const entries = await readdir(join(fixture.worktree,),);
            await Promise.all(entries
              .filter(function isNotThePointer(entry,) {
                return entry !== '.git';
              },)
              .map(function removeEntry(entry,) {
                return rm(join(fixture.worktree, entry,), { recursive: true, force: true, },);
              },));
            await rm(join(
              fixture.checkout,
              '.git',
              'worktrees',
              'pi-readiness',
              'index',
            ), { force: true, },);
            /**
             The error the pointer-only slot threw.
             */
            const caught = await caughtOf(function call() {
              return makeWorktree({
                git: recordingGit().git,
                checkoutFolder: fixture.checkout,
                worktree: fixture.worktree,
                branch: WORKTREE_BRANCH,
                base: 'main',
              },);
            },);
            expect(caught,).toBeInstanceOf(WorktreeFolderOccupiedError,);
            expect(String(caught,),).toContain('checkout',);
            expect(await readFile(join(fixture.worktree, '.git',), 'utf8',),).toContain('gitdir:',);
          },
        },),
        it({
          name: 'fails one launch on an unready slot and still accepts a healthy worktree on the next call',
          fn: async () => {
            await using fixture = await makeWorktreeFixture({ name: 'continue-healthy', },);
            /**
             Another healthy worktree of the same checkout.
             */
            const healthy = join(
              fixture.checkout,
              '.claude',
              'worktrees',
              'pi-healthy',
            );
            await gitOrFail({
              folder: fixture.checkout,
              words: ['worktree', 'add', '-b', OTHER_BRANCH, healthy, 'main',],
            },);
            await rm(join(fixture.worktree, 'tracked.txt',), { force: true, },);
            /**
             The error the unready launch threw.
             */
            const caught = await caughtOf(function call() {
              return makeWorktree({
                git: recordingGit().git,
                checkoutFolder: fixture.checkout,
                worktree: fixture.worktree,
                branch: WORKTREE_BRANCH,
                base: 'main',
              },);
            },);
            expect(caught,).toBeInstanceOf(WorktreeFolderOccupiedError,);
            expect(await makeWorktree({
              git: recordingGit().git,
              checkoutFolder: fixture.checkout,
              worktree: healthy,
              branch: OTHER_BRANCH,
              base: 'main',
            },),).toBe('worktree: already there',);
          },
        },),
      ],
    },),
  ],
},);
