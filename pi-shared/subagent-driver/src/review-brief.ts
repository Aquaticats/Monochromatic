/**
 Fills the brief a review of a change reads: the rules file first, the commit under review, the files to read, and where the
 review's own files go.

 Two briefs are filled from the text in `briefs/review-of-a-change-template.ts`: one for a change of code, and one for a change
 to tests alone, which adds the paragraph that asks for a break planted under each changed test. The text carries one placeholder
 for each part this module fills, so a placeholder nobody fills fails a test rather than reaching a reviewer as its task.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import {
  REVIEW_OF_A_CHANGE_TEMPLATE,
  REVIEW_OF_A_CHANGE_TO_TESTS_TEMPLATE,
} from './briefs/review-of-a-change-template.ts';
import {
  EARLIER_REVIEW_FOLDERS_IN_HOME,
  diffFileOfAReview,
  reproductionsFolderOfAReview,
  reviewFolderOf,
  reviewFileOfAReview,
  runNameOfAReview,
} from './reviewer-of-a-change.ts';
import type { SpanOfARange, } from './span-of-a-range.ts';
import {
  filledTemplate,
  placeholdersIn,
} from './template-with-placeholders.ts';

/**
 Every placeholder the review briefs carry, in the order the text reads them. Both briefs carry the same names: the one that asks
 for a break planted under each test reads its changed tests in `FILES`. The template's own placeholders are compared with this
 list, so a placeholder added to the text and not filled here fails a test.
 */
export const REVIEW_BRIEF_PLACEHOLDERS: readonly string[] = [
  'RULES',
  'COMMIT',
  'EARLIER_REVIEW_FOLDERS',
  'REVIEWS_FOLDER',
  'RUNS_FOLDER',
  'SCRATCH_FOLDER',
  'SUBJECT',
  'DIFF_FILE',
  'SPANS',
  'FILES',
  'REPRODUCTIONS_FOLDER',
  'FOCUS',
  'REVIEW_FILE',
];

/**
 What a reviewer of a change looks hardest at, when its caller names no focus: the defects a person meets while the code runs,
 which are the ones the project's requirements name.
 */
export const FOCUS_OF_A_CHANGE_REVIEW: string =
  'data lost or overwritten, a commit or a merge that fails or lands twice, a command that waits without bound or waits on '
    + 'another command, and a race with commands running at the same time or a process killed at any instruction';

/**
 Reads the sentence that says what the review reads.

 @param source - the folder whose changes are reviewed, from the top of the checkout

 @returns the sentence's object, without the full stop

 @example
 ```ts
 const subject = subjectOfAReview({ source: 'package/a/src', },);
 ```
 */
export function subjectOfAReview({ source, }: { readonly source: string },): string {
  return `a change under \`${source}\``;
}

/**
 Reads the sentence that says the review reads a change to tests alone.

 @param source - the folder whose changes are reviewed, from the top of the checkout

 @returns the sentence's object, without the full stop

 @example
 ```ts
 const subject = subjectOfAChangeToTests({ source: 'package/a/src', },);
 ```
 */
export function subjectOfAChangeToTests({ source, }: { readonly source: string },): string {
  return `a change to the tests under \`${source}\``;
}

/**
 Reads the words that name what the diff is of: each range, from where to where, and how much lies between.

 @param spans - what each range spans, in the order their diffs were joined

 @param source - the folder whose changes are reviewed

 @returns the words, without the full stop

 @example
 ```ts
 const words = spansInWords({ spans: [{ range: 'v1...fix/a', from: 'aaa', to: 'bbb', commits: 3, files: 4, },], source: 'package/a/src', },);
 ```
 */
function spansInWords({
  spans,
  source,
}: {
  readonly spans: readonly SpanOfARange[];
  readonly source: string;
}): string {
  return spans.map(function inWords({
    range,
    from,
    to,
    commits,
    files,
  },) {
    return `\`${range}\`, from commit ${from} to commit ${to} (commits: ${String(commits,)}; changed files under \`${source}\`: ${
      String(files,)
    })`;
  },)
    .join(' and of ',);
}

/**
 Builds the value of every placeholder the review brief carries.

 @param review - the change the review reads

 @param commit - the commit under review

 @param source - the folder whose changes are reviewed

 @param files - the files the reviewer reads, from the top of the checkout

 @param focus - what the reviewer looks hardest at

 @param reviewsFolder - folder that holds one folder per review

 @param runsFolder - folder the driver writes its runs into

 @param rulesFile - the rules file's path, which the brief names first

 @param spans - what each range of the change spans

 @param subject - the sentence that names the change, which a brief of a change to tests alone says another way

 @returns the value of each placeholder, by its name

 @example
 ```ts
 const values = reviewBriefValues({ review: 'a', commit: 'abc123', source: 'package/a/src', files: [], focus: 'x', reviewsFolder: '/reviews', runsFolder: '/runs', rulesFile: '/repo/package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md', spans: [{ range: 'main...fix/a', from: 'aaa', to: 'abc123', commits: 1, files: 1, },], },);
 ```
 */
export function reviewBriefValues({
  review,
  commit,
  source,
  files,
  focus,
  reviewsFolder,
  runsFolder,
  rulesFile,
  spans,
  subject = subjectOfAReview({ source, },),
}: {
  readonly review: string;
  readonly commit: string;
  readonly source: string;
  readonly files: readonly string[];
  readonly focus: string;
  readonly reviewsFolder: string;
  readonly runsFolder: string;
  readonly rulesFile: string;
  readonly spans: readonly SpanOfARange[];
  readonly subject?: string;
}): Readonly<Record<string, string>> {
  return {
    RULES: rulesFile,
    COMMIT: commit,
    // Read through the home folder of whoever runs the command, as the default reviews and runs folders are.
    EARLIER_REVIEW_FOLDERS: EARLIER_REVIEW_FOLDERS_IN_HOME.map(function asACodeSpanBelowHome(parts,) {
      return `\`${
        join(
          homedir(),
          ...parts,
        )
      }\``;
    },)
      .join(', ',),
    REVIEWS_FOLDER: reviewsFolder,
    RUNS_FOLDER: runsFolder,
    SCRATCH_FOLDER: reviewFolderOf({
      reviewsFolder,
      review,
    },),
    SUBJECT: subject,
    DIFF_FILE: diffFileOfAReview({
      reviewsFolder,
      review,
    },),
    SPANS: spansInWords({
      spans,
      source,
    },),
    FILES: files.map(function asAListItem(path,) {
      return `- \`${path}\``;
    },)
      .join('\n',),
    REPRODUCTIONS_FOLDER: reproductionsFolderOfAReview({
      reviewsFolder,
      review,
    },),
    FOCUS: focus,
    REVIEW_FILE: reviewFileOfAReview({
      reviewsFolder,
      review,
    },),
  };
}

/**
 Fills the brief of one review.

 @param review - the change the review reads

 @param commit - the commit under review

 @param source - the folder whose changes are reviewed

 @param files - the files the reviewer reads

 @param focus - what the reviewer looks hardest at

 @param reviewsFolder - folder that holds one folder per review

 @param runsFolder - folder the driver writes its runs into

 @param rulesFile - the rules file's path, which the brief names first

 @param spans - what each range of the change spans

 @returns the brief's text

 @throws TemplatePlaceholderError when the text carries a placeholder no value fills

 @example
 ```ts
 const brief = briefOfAReview({ review: 'a', commit: 'abc123', source: 'package/a/src', files: ['package/a/src/x.ts'], focus: 'data loss', reviewsFolder: '/reviews', runsFolder: '/runs', rulesFile: '/repo/package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md', spans: [{ range: 'main...fix/a', from: 'aaa', to: 'abc123', commits: 1, files: 1, },], },);
 ```
 */
export function briefOfAReview({
  review,
  commit,
  source,
  files,
  focus,
  reviewsFolder,
  runsFolder,
  rulesFile,
  spans,
}: {
  readonly review: string;
  readonly commit: string;
  readonly source: string;
  readonly files: readonly string[];
  readonly focus: string;
  readonly reviewsFolder: string;
  readonly runsFolder: string;
  readonly rulesFile: string;
  readonly spans: readonly SpanOfARange[];
}): string {
  return filledTemplate({
    template: REVIEW_OF_A_CHANGE_TEMPLATE,
    values: reviewBriefValues({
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
    name: `the brief of ${runNameOfAReview({ review, },)}`,
  },);
}

/**
 Reads the placeholders the review brief's text carries.

 @returns every placeholder the text carries, in the order it reads them

 @example
 ```ts
 const placeholders = placeholdersInTheReviewBrief();
 ```
 */
export function placeholdersInTheReviewBrief(): readonly string[] {
  return placeholdersIn({ template: REVIEW_OF_A_CHANGE_TEMPLATE, },);
}

/**
 Fills the brief of one review of a change to tests alone: the changed tests, and the demand for a break planted under each of
 them.

 @param review - the change the review reads

 @param commit - the commit under review

 @param source - the folder whose changes are reviewed

 @param files - the tests the reviewer judges

 @param focus - what the reviewer looks hardest at

 @param reviewsFolder - folder that holds one folder per review

 @param runsFolder - folder the driver writes its runs into

 @param rulesFile - the rules file's path, which the brief names first

 @param spans - what each range of the change spans

 @returns the brief's text

 @throws TemplatePlaceholderError when the text carries a placeholder no value fills

 @example
 ```ts
 const brief = briefOfAChangeToTests({ review: 'a', commit: 'abc123', source: 'package/a/src', files: ['package/a/src/x.unit.test.ts'], focus: 'a test that catches nothing', reviewsFolder: '/reviews', runsFolder: '/runs', rulesFile: '/repo/package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md', spans: [{ range: 'main...fix/a', from: 'aaa', to: 'abc123', commits: 1, files: 1, },], },);
 ```
 */
export function briefOfAChangeToTests({
  review,
  commit,
  source,
  files,
  focus,
  reviewsFolder,
  runsFolder,
  rulesFile,
  spans,
}: {
  readonly review: string;
  readonly commit: string;
  readonly source: string;
  readonly files: readonly string[];
  readonly focus: string;
  readonly reviewsFolder: string;
  readonly runsFolder: string;
  readonly rulesFile: string;
  readonly spans: readonly SpanOfARange[];
}): string {
  return filledTemplate({
    template: REVIEW_OF_A_CHANGE_TO_TESTS_TEMPLATE,
    values: reviewBriefValues({
      review,
      commit,
      source,
      files,
      focus,
      reviewsFolder,
      runsFolder,
      rulesFile,
      spans,
      subject: subjectOfAChangeToTests({ source, },),
    },),
    name: `the brief of ${runNameOfAReview({ review, },)}`,
  },);
}

/**
 Reads the placeholders the brief of a change to tests alone carries.

 @returns every placeholder the text carries, in the order it reads them

 @example
 ```ts
 const placeholders = placeholdersInTheBriefOfAChangeToTests();
 ```
 */
export function placeholdersInTheBriefOfAChangeToTests(): readonly string[] {
  return placeholdersIn({ template: REVIEW_OF_A_CHANGE_TO_TESTS_TEMPLATE, },);
}
