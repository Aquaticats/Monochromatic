/**
 Names the machines, templates and disks of `run-commit`: words from the
 worktree folder or branch, or from the caller's `--prefix`, cut at a word
 boundary, with a short part keeping runs apart, and within each provider's
 name rules.

 @module
 */

import { execFileSync, } from 'node:child_process';
import { mkdir, mkdtemp, rm, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  ephemeralRunCommitMachineNameOf,
  legacyWorktreeMachineNameOf,
  MACHINE_NAME_MAX_CHARS,
  normaliseRunCommitPrefix,
  TEMPLATE_NAME_MAX_CHARS,
  worktreeMachineNameOf,
} from '../dist/final/node/index.mjs';

//region Helpers

/**
 Runs Git in one folder with a disposable identity.

 @param folder - folder to run in

 @param args - Git arguments
 */
function gitIn(folder: string, args: readonly string[],): void {
  execFileSync(
    standingGitProgram,
    ['-C', folder, ...args,],
    {
      env: {
        ...fixtureGitEnvironment(),
        GIT_AUTHOR_EMAIL: 'test@example.invalid',
        GIT_AUTHOR_NAME: 'Test',
        GIT_COMMITTER_EMAIL: 'test@example.invalid',
        GIT_COMMITTER_NAME: 'Test',
      },
      stdio: 'ignore',
    },
  );
}

/**
 Cleanup object that removes one scratch folder when its scope ends.

 @param path - folder to remove

 @returns async disposable
 */
function cleanupOf(path: string,): AsyncDisposable {
  return {
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(path, { force: true, recursive: true, },);
    },
  };
}

/**
 Whether a name ends in a hyphen, an eight-character lowercase hexadecimal
 digest, and starts with the given head.

 @param name - candidate template name

 @param head - expected words before the hyphen

 @returns whether the name has that shape
 */
function isTemplateNameOf({
  head,
  name,
}: {
  readonly head: string;
  readonly name: string;
},): boolean {
  const prefix = `${head}-`;
  if ((!name.startsWith(prefix,)) || (name.length !== (prefix.length + 8)))
    return false;
  for (const character of name.slice(prefix.length,)) {
    if (!'0123456789abcdef'.includes(character,))
      return false;
  }
  return true;
}

/**
 Whether a name is a legacy named template: prefix and twelve lowercase
 hexadecimal digits.

 @param name - candidate legacy name

 @param head - expected prefix

 @returns whether the name has that shape
 */
function isLegacyNameOf({
  head,
  name,
}: {
  readonly head: string;
  readonly name: string;
},): boolean {
  if ((!name.startsWith(head,)) || (name.length !== (head.length + 12)))
    return false;
  for (const character of name.slice(head.length,)) {
    if (!'0123456789abcdef'.includes(character,))
      return false;
  }
  return true;
}

/**
 Makes one worktree folder with one commit on the named branch.

 @param parent - folder holding the worktree

 @param folderName - folder's own name

 @param branch - branch name, defaulting to `main`

 @returns worktree path
 */
async function worktreeNamed({
  parent,
  folderName,
  branch = 'main',
}: {
  readonly parent: string;
  readonly folderName: string;
  readonly branch?: string;
},): Promise<string> {
  const work = join(parent, folderName,);
  await mkdir(work, { recursive: true, },);
  gitIn(work, ['init', '--quiet', '-b', branch,],);
  gitIn(work, ['commit', '--allow-empty', '--quiet', '-m', 'one',],);
  return work;
}

//endregion Helpers

await describe({
  name: '',
  children: [
    describe({
      name: normaliseRunCommitPrefix.name,
      children: [
        it({
          name: 'keeps two lowercase letters valid and folds words from the caller',
          fn: async () => {
            expect(normaliseRunCommitPrefix('qd',),).toBe('qd-',);
            expect(normaliseRunCommitPrefix('Fix: MVM CLI!',),).toBe('fix-mvm-cli-',);
            expect(normaliseRunCommitPrefix('  build-box  ',),).toBe('build-box-',);
          },
        },),
        it({
          name: 'refuses a prefix with no usable word and says what is allowed',
          fn: async () => {
            let caught: unknown;
            try {
              normaliseRunCommitPrefix('!!',);
            }
            catch (error: unknown) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('needs words of lowercase letters and digits',);
          },
        },),
      ],
    },),
    describe({
      name: worktreeMachineNameOf.name,
      children: [
        it({
          name: 'takes words from an ordinary folder name and lets another worktree differ',
          fn: async () => {
            const parent = await mkdtemp(join(scratchRoot(), 'mvm-name-',),);
            await using _cleanup = cleanupOf(parent,);
            {
              const first = await worktreeMachineNameOf({ root: await worktreeNamed({ folderName: 'feature-fix-lint', parent, },), },);
              const second = await worktreeMachineNameOf({ root: await worktreeNamed({ folderName: 'feature-fix-tests', parent, },), },);
              expect(first.startsWith('feature-fix-',),).toBe(true,);
              expect(second.startsWith('feature-fix-',),).toBe(true,);
              expect(isTemplateNameOf({ head: 'feature-fix', name: first, },),).toBe(true,);
              expect(first,).not.toBe(second,);
              expect(first.length,).toBeLessThanOrEqual(TEMPLATE_NAME_MAX_CHARS,);
              expect(first,).not.toContain(parent,);
            }
          },
        },),
        it({
          name: 'cuts a very long worktree name at a word boundary and does not collide with an equal beginning',
          fn: async () => {
            const parent = await mkdtemp(join(scratchRoot(), 'mvm-name-',),);
            await using _cleanup = cleanupOf(parent,);
            {
              const longOne = 'the-memory-of-a-rented-machine-follows-its-processors-one';
              const longTwo = 'the-memory-of-a-rented-machine-follows-its-processors-two';
              const first = await worktreeMachineNameOf({ root: await worktreeNamed({ folderName: longOne, parent, },), },);
              const second = await worktreeMachineNameOf({ root: await worktreeNamed({ folderName: longTwo, parent, },), },);
              expect(first.length,).toBeLessThanOrEqual(TEMPLATE_NAME_MAX_CHARS,);
              expect(first.endsWith('-',),).toBe(false,);
              const head = first.slice(0, first.lastIndexOf('-',),);
              expect(longOne.startsWith(head,),).toBe(true,);
              expect(first,).not.toBe(second,);
            }
          },
        },),
        it({
          name: 'folds a non-ASCII folder name, falling back to the branch when nothing is left',
          fn: async () => {
            const parent = await mkdtemp(join(scratchRoot(), 'mvm-name-',),);
            await using _cleanup = cleanupOf(parent,);
            {
              const folded = await worktreeMachineNameOf({ root: await worktreeNamed({ folderName: 'héllo-wörld', parent, },), },);
              expect(folded.startsWith('hello-world-',),).toBe(true,);
              expect(isTemplateNameOf({ head: 'hello-world', name: folded, },),).toBe(true,);
              const branchOnly = await worktreeMachineNameOf({
                root: await worktreeNamed({ branch: 'fix-tree', folderName: '日本語', parent, },),
              },);
              expect(branchOnly.startsWith('fix-tree-',),).toBe(true,);
            }
          },
        },),
        it({
          name: 'keeps yesterday\'s template name beside the new one so an old template is still found',
          fn: async () => {
            const parent = await mkdtemp(join(scratchRoot(), 'mvm-name-',),);
            await using _cleanup = cleanupOf(parent,);
            {
              const work = await worktreeNamed({ folderName: 'some-worktree', parent, },);
              const legacy = await legacyWorktreeMachineNameOf({ root: work, },);
              expect(legacy.startsWith('wt-',),).toBe(true,);
              expect(legacy.length,).toBe('wt-'.length + 12,);
              expect(await worktreeMachineNameOf({ root: work, },),).not.toBe(legacy,);
              expect(isLegacyNameOf({ head: 'qd-', name: await legacyWorktreeMachineNameOf({ prefix: 'qd', root: work, },), },),).toBe(true,);
            }
          },
        },),
      ],
    },),
    describe({
      name: ephemeralRunCommitMachineNameOf.name,
      children: [
        it({
          name: 'gives two runs in one worktree one template prefix and two random names within the provider limit',
          fn: async () => {
            const parent = await mkdtemp(join(scratchRoot(), 'mvm-name-',),);
            await using _cleanup = cleanupOf(parent,);
            {
              const work = await worktreeNamed({ folderName: 'a-very-long-worktree-name-for-machines', parent, },);
              const first = await worktreeMachineNameOf({ root: work, },);
              const second = await worktreeMachineNameOf({ root: work, },);
              expect(first,).toBe(second,);
              const words = first.slice(0, first.lastIndexOf('-',),);
              const runOne = ephemeralRunCommitMachineNameOf({ worktreeWords: words, },);
              const runTwo = ephemeralRunCommitMachineNameOf({ worktreeWords: words, },);
              expect(runOne,).not.toBe(runTwo,);
              for (const name of [runOne, runTwo,]) {
                expect(name.length,).toBeLessThanOrEqual(MACHINE_NAME_MAX_CHARS,);
                expect(`mvm-${name}`.length,).toBeLessThanOrEqual(24,);
                expect(isLegacyNameOf({ head: 'mvm-', name: `${name}-x`, },),).toBe(false,);
              }
            }
          },
        },),
        it({
          name: 'carries the caller\'s words in the machine name and cuts them at a word boundary',
          fn: async () => {
            const name = ephemeralRunCommitMachineNameOf({ prefix: 'check the wrapper build', worktreeWords: 'ignored', },);
            expect(name.startsWith('check-the-',),).toBe(true,);
            expect(name.length,).toBeLessThanOrEqual(MACHINE_NAME_MAX_CHARS,);
          },
        },),
      ],
    },),
  ],
},);
