/**
 The range a review's brief names, read from a throwaway repository whose branch ends in a merge: the shape that let a reviewer
 take the merge's difference from one parent for the change.

 @module
 */

import {
  mkdir,
  mkdtemp,
  readFile,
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
  ReviewGitError,
  briefFileOfAReview,
  diffFileOfAReview,
  writeReviewBrief,
} from '../dist/final/node/index.mjs';
import { fixtureGit, } from './git-of-a-throwaway-repository-fixture.ts';

/**
 A repository with a release tag, then a branch of two commits which last merges a commit of `main`.

 @returns the checkout, the folder for reviews, how to ask git, and how to remove it all

 @example
 ```ts
 await using made = await makeRepository();
 ```
 */
async function makeRepository(): Promise<{
  readonly checkout: string;
  readonly reviews: string;
  readonly git: (words: readonly string[],) => Promise<string>;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   The folder that holds the checkout and the reviews.
   */
  const folder = await mkdtemp(join(scratchRoot(), 'pi-review-range-',),);
  /**
   The repository.
   */
  const checkout = join(folder, 'checkout',);
  await mkdir(join(checkout, 'src',), { recursive: true, },);

  /**
   Asks git in the repository, failing the test when git fails.

   @param words - git's words

   @returns what git printed, trimmed
   */
  async function git(words: readonly string[],): Promise<string> {
    /**
     What git answered.
     */
    const answered = await fixtureGit({
      words,
      folder: checkout,
      environment: {
        GIT_AUTHOR_NAME: 'fixture',
        GIT_AUTHOR_EMAIL: 'fixture@example.invalid',
        GIT_COMMITTER_NAME: 'fixture',
        GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
      },
    },);
    if (answered.status !== 0) {
      throw new Error(`git ${words.join(' ',)}: ${answered.stderr}`,);
    }
    return answered.stdout.trim();
  }

  /**
   Writes one file and commits it.

   @param file - the file, from the top of the checkout
   */
  async function commit(file: string,): Promise<void> {
    await writeFile(join(checkout, file,), `export const line = '${file}';\n`, 'utf8',);
    await git(['add', '--', file,],);
    await git(['commit', '--quiet', `--message=${file}`, '--', file,],);
  }

  await git(['init', '--quiet', '--initial-branch=main',],);
  await commit('src/base.ts',);
  await git(['tag', 'v1',],);
  await git(['switch', '--quiet', '--create', 'fix/a',],);
  await commit('src/first.ts',);
  await commit('src/second.ts',);
  await git(['switch', '--quiet', 'main',],);
  await commit('src/from-main.ts',);
  await git(['switch', '--quiet', 'fix/a',],);
  await git(['merge', '--quiet', '--no-ff', '--message=merge main', 'main',],);

  return {
    checkout,
    reviews: join(folder, 'reviews',),
    git,
    async [Symbol.asyncDispose]() {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

/**
 Writes the brief of the repository's branch over one range.

 @param checkout - the repository

 @param reviews - the folder for reviews

 @param range - what changed

 @returns what the writer answered

 @example
 ```ts
 await writeBriefOfRange({ checkout: '/repo', reviews: '/reviews', range: 'v1...fix/a', },);
 ```
 */
async function writeBriefOfRange({
  checkout,
  reviews,
  range,
}: {
  readonly checkout: string;
  readonly reviews: string;
  readonly range: string;
}): ReturnType<typeof writeReviewBrief> {
  return await writeReviewBrief({
    git: fixtureGit,
    checkoutFolder: checkout,
    review: 'a',
    commit: 'fix/a',
    ranges: [range,],
    source: 'src',
    focus: 'data loss',
    reviewsFolder: reviews,
    runsFolder: join(reviews, 'runs',),
    rulesFile: '/repo/rules.md',
  },);
}

await describe({
  name: '',
  children: [
    describe({
      name: writeReviewBrief.name,
      children: [
        ...['v1...fix/a', 'v1..fix/a',].map(function namesTheRange(range,) {
          return it({
            name: `names both ends, the commits and the files of ${range} when the last commit is a merge`,
            fn: async () => {
              await using made = await makeRepository();
              await writeBriefOfRange({ ...made, range, },);
              /**
               The brief the reviewer reads.
               */
              const brief = await readFile(briefFileOfAReview({ reviewsFolder: made.reviews, review: 'a', },), 'utf8',);
              /**
               The diff the brief points at.
               */
              const diffFile = diffFileOfAReview({ reviewsFolder: made.reviews, review: 'a', },);
              expect(brief,).toContain(
                `The whole change is the file \`${diffFile}\`, the diff of \`${range}\`, from commit `
                  + `${await made.git(['rev-parse', 'v1',],)} to commit ${await made.git(['rev-parse', 'fix/a',],)} `
                  + '(commits: 4; changed files under `src`: 3).',
              );
              /**
               The diff itself, which holds the branch's own files beside the one the merge brought.
               */
              const diff = await readFile(diffFile, 'utf8',);
              for (const file of ['src/first.ts', 'src/second.ts', 'src/from-main.ts',]) {
                expect(diff,).toContain(`diff --git a/${file} b/${file}`,);
              }
            },
          },);
        },),
        it({
          name: 'refuses a range with no second end, which git would compare with the working tree',
          fn: async () => {
            await using made = await makeRepository();
            /**
             What the writer threw.
             */
            let caught: unknown;
            try {
              await writeBriefOfRange({ ...made, range: 'v1', },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(ReviewGitError,);
            expect((caught as Error).message,).toContain('names no two ends',);
          },
        },),
      ],
    },),
  ],
},);
