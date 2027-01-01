/**
 Names a `run-commit` builds for each place, and the words taken from the
 worktree: branch kind and package scope and small words are left out, caller
 words stay whole, and each provider's own limit cuts the words.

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
  machineNameFor,
  namedTemplateNameFor,
  nameLimitsOfProvider,
  runCommitWordsOf,
  templateNameFor,
  worktreeDigestOf,
} from '../dist/final/node/index.mjs';

//region Helpers

/**
 Cleanup object removing one scratch folder when its scope ends.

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
 Makes one worktree folder with one commit on the named branch.

 @param parent - folder holding the worktree

 @param folderName - folder's own name

 @param branch - branch name

 @returns worktree path
 */
async function worktreeNamed({
  parent,
  folderName,
  branch,
}: {
  readonly parent: string;
  readonly folderName: string;
  readonly branch: string;
},): Promise<string> {
  const work = join(parent, folderName,);
  await mkdir(work, { recursive: true, },);
  gitIn(work, ['init', '--quiet', '-b', branch,],);
  gitIn(work, ['commit', '--allow-empty', '--quiet', '-m', 'one',],);
  await mkdir(join(work, 'package', 'mvm', 'cli',), { recursive: true, },);
  return work;
}

/**
 Whether a name ends in the marker and exactly the requested hexadecimal digits.

 @param name - candidate name

 @param digits - expected hexadecimal digit count after the marker

 @returns whether it has that random suffix
 */
function hasHexSuffixOf({
  digits,
  name,
}: {
  readonly digits: number;
  readonly name: string;
},): boolean {
  const head = `-e`;
  const at = name.lastIndexOf(head,);
  if ((at <= 0) || (name.length !== (at + head.length + digits)))
    return false;
  for (const character of name.slice(at + head.length,)) {
    if (!'0123456789abcdef'.includes(character,))
      return false;
  }
  return true;
}

//endregion Helpers

await describe({
  name: '',
  children: [
    describe({
      name: 'run-commit words',
      children: [
        it({
          name: 'leaves out the branch kind, package scope and small words',
          fn: async () => {
            const parent = await mkdtemp(join(scratchRoot(), 'mvm-names-',),);
            await using _cleanup = cleanupOf(parent,);
            const work = await worktreeNamed({
              branch: 'feat/mvm-cli-the-memory-of-a-rented-machine-follows-its-processors',
              folderName: 'feat-mvm-cli-the-memory-of-a-rented-machine-follows-its-processors',
              parent,
            },);
            expect(await runCommitWordsOf({ root: work, },),).toBe('memory-rented-machine-follows-processors',);
          },
        },),
        it({
          name: 'keeps caller words first and does not thin them',
          fn: async () => {
            const parent = await mkdtemp(join(scratchRoot(), 'mvm-names-',),);
            await using _cleanup = cleanupOf(parent,);
            const work = await worktreeNamed({
              branch: 'fix/mvm-cli-something',
              folderName: 'fix-mvm-cli-something',
              parent,
            },);
            expect(await runCommitWordsOf({ prefix: 'the-check-lint', root: work, },),).toBe('the-check-lint',);
          },
        },),
      ],
    },),
    describe({
      name: 'names by place',
      children: [
        it({
          name: 'builds Google and Beam names from their own limits with words before digits',
          fn: async () => {
            const parent = await mkdtemp(join(scratchRoot(), 'mvm-names-',),);
            await using _cleanup = cleanupOf(parent,);
            const work = await worktreeNamed({
              branch: 'feat/mvm-cli-the-memory-of-a-rented-machine-follows-its-processors',
              folderName: 'feat-mvm-cli-the-memory-of-a-rented-machine-follows-its-processors',
              parent,
            },);
            const words = await runCommitWordsOf({ root: work, },);
            const digest = await worktreeDigestOf({ root: work, },);
            const google = nameLimitsOfProvider('gcloud',);
            const beam = nameLimitsOfProvider('beam',);
            const googleMachine = machineNameFor({
              limits: google,
              words,
            },);
            const beamMachine = machineNameFor({
              limits: beam,
              words,
            },);
            expect(googleMachine.startsWith('memory-rented-machine-follows-processors-e',),).toBe(true,);
            expect(hasHexSuffixOf({ digits: google.machineRandomHexDigits, name: googleMachine, },),).toBe(true,);
            expect(`mvm-${googleMachine}`.length,).toBeLessThanOrEqual(63,);
            expect(beamMachine.startsWith('memory-rented-',),).toBe(true,);
            expect(hasHexSuffixOf({ digits: beam.machineRandomHexDigits, name: beamMachine, },),).toBe(true,);
            expect(`mvm-${beamMachine}`.length,).toBeLessThanOrEqual(24,);
            const googleTemplate = templateNameFor({
              digest,
              limits: google,
              words,
            },);
            const beamTemplate = templateNameFor({
              digest,
              limits: beam,
              words,
            },);
            expect(googleTemplate,).not.toBe(beamTemplate,);
            expect(`mvm-${googleTemplate}`.length,).toBeLessThanOrEqual(63,);
            expect(beamTemplate.length,).toBeLessThanOrEqual(24,);
          },
        },),
        it({
          name: 'shortens a long --name from whole words and keeps its digest for the same name',
          fn: async () => {
            const beam = nameLimitsOfProvider('beam',);
            const google = nameLimitsOfProvider('gcloud',);
            const shortName = 'qk-dev';
            expect(namedTemplateNameFor({ limits: beam, name: shortName, },),).toBe(shortName,);
            const longOne = 'git-wrapper-container-cleanup-suite';
            const longTwo = 'git-wrapper-container-cleanup-other';
            const shortenedOne = namedTemplateNameFor({ limits: beam, name: longOne, },);
            const shortenedTwo = namedTemplateNameFor({ limits: beam, name: longTwo, },);
            expect(shortenedOne.length,).toBeLessThanOrEqual(24,);
            expect(shortenedOne.startsWith('git-wrapper-',),).toBe(true,);
            expect(shortenedOne,).toBe(namedTemplateNameFor({ limits: beam, name: longOne, },),);
            expect(shortenedOne,).not.toBe(shortenedTwo,);
            expect(namedTemplateNameFor({ limits: google, name: longOne, },),).toBe(longOne,);
          },
        },),
        it({
          name: 'keeps two long equal-beginning worktrees apart at every place',
          fn: async () => {
            const parent = await mkdtemp(join(scratchRoot(), 'mvm-names-',),);
            await using _cleanup = cleanupOf(parent,);
            const first = await worktreeNamed({
              branch: 'fix/mvm-cli-the-memory-of-a-rented-machine-follows-its-processors-one',
              folderName: 'fix-mvm-cli-the-memory-of-a-rented-machine-follows-its-processors-one',
              parent,
            },);
            const second = await worktreeNamed({
              branch: 'fix/mvm-cli-the-memory-of-a-rented-machine-follows-its-processors-two',
              folderName: 'fix-mvm-cli-the-memory-of-a-rented-machine-follows-its-processors-two',
              parent,
            },);
            const wordsOne = await runCommitWordsOf({ root: first, },);
            const wordsTwo = await runCommitWordsOf({ root: second, },);
            const digestOne = await worktreeDigestOf({ root: first, },);
            const digestTwo = await worktreeDigestOf({ root: second, },);
            for (const provider of ['beam', 'gcloud', 'aws', 'libvirt',]) {
              const limits = nameLimitsOfProvider(provider,);
              expect(templateNameFor({ digest: digestOne, limits, words: wordsOne, },),)
                .not.toBe(templateNameFor({ digest: digestTwo, limits, words: wordsTwo, },),);
            }
          },
        },),
      ],
    },),
  ],
},);
