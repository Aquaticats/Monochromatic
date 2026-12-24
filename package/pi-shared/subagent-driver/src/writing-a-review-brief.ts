/**
 Writes what a review of one change reads: the diff of its ranges under the reviewed source folder, the brief that names what
 those ranges span and its files, and the folder its reproductions go in.

 A change that leaves nothing to read under the source folder writes nothing and answers one line, because a reviewer given no
 file reports nothing, which reads as a clean review although nothing was reviewed. What a change leaves to read is the code
 under that folder and the files that decide how that code is built, checked or run.

 A change to tests alone leaves no such file, and a reviewer can still show something about it: whether each changed test fails
 under a break planted beneath it. Its brief is written as a review of tests, which names every changed test and asks for that
 break, so a change of tests is reviewed rather than answered as nothing to review.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { dirname, } from 'node:path';
import type { BriefOfOneReview } from './reviews-of-finished-branches.ts';
import {
  type GitQuestion,
  type ReviewReading,
  materialOfAReview,
} from './material-of-a-review.ts';
import {
  briefOfAChangeToTests,
  briefOfAReview,
} from './review-brief.ts';
import {
  briefFileOfAReview,
  diffFileOfAReview,
  readingFileOfAReview,
  reproductionsFolderOfAReview,
  reviewFolderOf,
  runNameOfAReview,
} from './reviewer-of-a-change.ts';
import { spanOfARange, } from './span-of-a-range.ts';

/**
 Writes the diff, the brief and the reproductions folder of one review.

 @param git - how one git question is run

 @param checkoutFolder - the checkout the diff is read from

 @param review - the change the review reads

 @param commit - the commit under review

 @param ranges - what changed, each as `git diff` takes one

 @param source - the folder whose changes are reviewed

 @param focus - what the reviewer looks hardest at

 @param reviewsFolder - folder that holds one folder per review

 @param runsFolder - folder the driver writes its runs into

 @param rulesFile - the rules file's path, which the brief names first

 @returns whether the brief was written, and the line to print

 @throws ReviewGitError when git did not answer with a success, or a range names no two ends

 @example
 ```ts
 const briefed = await writeReviewBrief({ git, checkoutFolder: '/repo', review: 'a', commit: 'abc123', ranges: ['main...fix/a'], source: 'package/a/src', focus: 'data loss', reviewsFolder: '/reviews', runsFolder: '/runs', rulesFile: '/repo/package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md', },);
 ```
 */
export async function writeReviewBrief({
  git,
  checkoutFolder,
  review,
  commit,
  ranges,
  source,
  focus,
  reviewsFolder,
  runsFolder,
  rulesFile,
}: {
  readonly git: GitQuestion;
  readonly checkoutFolder: string;
  readonly review: string;
  readonly commit: string;
  readonly ranges: readonly string[];
  readonly source: string;
  readonly focus: string;
  readonly reviewsFolder: string;
  readonly runsFolder: string;
  readonly rulesFile: string;
}): Promise<BriefOfOneReview> {
  /**
   The diff and the files a reviewer is given.
   */
  const material = await materialOfAReview({
    git,
    checkoutFolder,
    ranges,
    source,
    commit,
  },);
  /**
   The files this review judges: the code and build decisions a change touched, or, when it touched none, the tests its ranges
   changed.
   */
  const files = (material.files
    .length
    === 0)
    ? material.tests
    : material.files;
  if (files.length === 0) {
    return {
      written: false,
      line: `nothing to review under ${source} in ${ranges.join(' and ',)}`,
    };
  }
  /**
   Whether a code file or a build decision is among those files, which a reviewer judges as the change itself.
   */
  const readsAFile = material.files
    .length
    > 0;
  /**
   The filler of this review's brief, which is the code brief for a change of code and the brief of a change to tests alone
   otherwise.
   */
  const fillBrief = readsAFile ? briefOfAReview : briefOfAChangeToTests;
  /**
   What each range spans, which the brief says so that the change is not taken to be its last commit.
   */
  const spans = await Promise.all(ranges.map(async function spanOf(range,) {
    return await spanOfARange({
      git,
      checkoutFolder,
      range,
      source,
    },);
  },),);
  /**
   The review's own folder.
   */
  const reviewFolder = reviewFolderOf({
    reviewsFolder,
    review,
  },);
  /**
   The file the diff is written to.
   */
  const diffFile = diffFileOfAReview({
    reviewsFolder,
    review,
  },);
  /**
   The file the brief is written to.
   */
  const briefFile = briefFileOfAReview({
    reviewsFolder,
    review,
  },);
  await mkdir(
    reproductionsFolderOfAReview({
      reviewsFolder,
      review,
    },),
    { recursive: true, },
  );
  await mkdir(
    dirname(diffFile,),
    { recursive: true, },
  );
  await writeFile(
    diffFile,
    material.diff,
    'utf8',
  );
  await writeFile(
    briefFile,
    fillBrief({
      review,
      commit,
      source,
      files,
      focus,
      reviewsFolder,
      runsFolder,
      rulesFile,
      spans,
    },),
    'utf8',
  );
  // What the review read is kept beside its files: a branch moves on as soon as anyone commits to it, and a fix that answers
  // this review has to start at the commit the review actually read.
  await writeFile(
    readingFileOfAReview({
      reviewsFolder,
      review,
    },),
    `${JSON.stringify(
      {
        review,
        commit,
        ranges,
        source,
      } satisfies ReviewReading,
      undefined,
      2
    )}\n`,
    'utf8',
  );
  return {
    written: true,
    line: `${runNameOfAReview({ review, },)}: ${String(files.length,)} files to read, brief at ${briefFile}; `
      + `its worktree starts at ${commit}. Its folder is ${reviewFolder}`,
  };
}
