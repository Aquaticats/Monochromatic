/**
 The brief a review of a change reads, and the brief of a change to tests alone: every placeholder filled, none left, and the
 sentences the project requires in each, which are the rules file first, the requirements as the project's own, and the review
 file written at the end. Nothing here starts a run or reads a machine.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  EARLIER_REVIEW_FOLDERS_IN_HOME,
  FOCUS_OF_A_CHANGE_REVIEW,
  NO_SYNTHETIC_HOST_LOAD,
  REVIEW_BRIEF_PLACEHOLDERS,
  TemplatePlaceholderError,
  briefOfAChangeToTests,
  briefOfAReview,
  placeholdersIn,
  placeholdersInTheBriefOfAChangeToTests,
  placeholdersInTheReviewBrief,
  reviewBriefValues,
} from '../dist/final/node/index.mjs';

/**
 The change a review reads.

 @returns the change's name

 @example
 ```ts
 const review = aReview();
 ```
 */
function aReview(): string {
  return 'rewrite-the-gate';
}

/**
 The commit under review.

 @returns the commit's id

 @example
 ```ts
 const commit = aCommit();
 ```
 */
function aCommit(): string {
  return 'abc123';
}

/**
 The folder whose changes are reviewed.

 @returns the folder's path

 @example
 ```ts
 const source = aSourceFolder();
 ```
 */
function aSourceFolder(): string {
  return 'package/git-policy/cli/src/native';
}

/**
 A file the reviewer reads.

 @returns the file's path

 @example
 ```ts
 const file = aReviewedFile();
 ```
 */
function aReviewedFile(): string {
  return `${aSourceFolder()}/gate.rs`;
}

/**
 A folder that holds one folder per review.

 @returns the folder's path

 @example
 ```ts
 const folder = aReviewsFolder();
 ```
 */
function aReviewsFolder(): string {
  return '/reviews';
}

/**
 A folder the driver writes its runs into.

 @returns the folder's path

 @example
 ```ts
 const folder = aRunsFolder();
 ```
 */
function aRunsFolder(): string {
  return '/runs';
}

/**
 The rules file the brief names first.

 @returns the file's path

 @example
 ```ts
 const rules = aRulesFile();
 ```
 */
function aRulesFile(): string {
  return '/repo/package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md';
}

/**
 The values every expectation in this file fills its briefs with.

 @returns the request every brief here is filled from

 @example
 ```ts
 const request = aBriefRequest();
 ```
 */
function aBriefRequest(): {
  readonly review: string;
  readonly commit: string;
  readonly source: string;
  readonly files: readonly string[];
  readonly focus: string;
  readonly reviewsFolder: string;
  readonly runsFolder: string;
  readonly rulesFile: string;
  readonly spans: readonly {
    readonly range: string;
    readonly from: string;
    readonly to: string;
    readonly commits: number;
    readonly files: number;
  }[];
} {
  return {
    review: aReview(),
    commit: aCommit(),
    source: aSourceFolder(),
    files: [aReviewedFile(),],
    focus: FOCUS_OF_A_CHANGE_REVIEW,
    reviewsFolder: aReviewsFolder(),
    runsFolder: aRunsFolder(),
    rulesFile: aRulesFile(),
    spans: [
      {
        range: 'v1...fix/a',
        from: 'aaa111',
        to: 'abc123',
        commits: 3,
        files: 93,
      },
    ],
  };
}

/**
 The words that name the range of {@link aBriefRequest}.

 @returns the words

 @example
 ```ts
 const words = theRangeInWords();
 ```
 */
function theRangeInWords(): string {
  return `\`v1...fix/a\`, from commit aaa111 to commit abc123 (commits: 3; changed files under \`${aSourceFolder()}\`: 93)`;
}

/**
 The sentences that say which file holds the whole change, and what range it is the diff of.

 @returns the sentences

 @example
 ```ts
 const words = theWholeChange();
 ```
 */
function theWholeChange(): string {
  return `The whole change is the file \`${join(aReviewsFolder(), aReview(), 'change.diff',)}\`, the diff of ${theRangeInWords()}. `
    + 'All of that file is the change, also when the last commit is a merge';
}

/**
 The brief this file's expectations are about.

 @returns the brief's text

 @example
 ```ts
 const brief = aBrief();
 ```
 */
function aBrief(): string {
  return briefOfAReview(aBriefRequest(),);
}

/**
 A test file the commit holds, which a review of a change to tests alone breaks.

 @returns the file's path

 @example
 ```ts
 const file = aChangedTest();
 ```
 */
function aChangedTest(): string {
  return `${aSourceFolder()}/gate.unit.test.ts`;
}

/**
 The sentence that asks for a break under each changed test, which is the demand only a review of tests carries.

 @returns the words the demand carries

 @example
 ```ts
 const demand = theBreakDemand();
 ```
 */
function theBreakDemand(): string {
  return 'plant one break under it there';
}

/**
 The brief of a change to tests alone, filled from the tests this file's expectations are about.

 @returns the brief's text

 @example
 ```ts
 const brief = aBriefOfTests();
 ```
 */
function aBriefOfTests(): string {
  return briefOfAChangeToTests({
    ...aBriefRequest(),
    files: [aChangedTest(),],
  },);
}

await describe({
  name: '',
  children: [
    describe({
      name: 'the review brief\'s placeholders',
      children: [
        it({
          name: 'are the ones every brief fills, so a placeholder added to the text is a failing test rather than a word a reviewer reads as its task',
          fn: async () => {
            expect([...placeholdersInTheReviewBrief(),],)
              .toEqual([...REVIEW_BRIEF_PLACEHOLDERS,],);
            /**
             The names the brief's values fill.
             */
            const filledNames = Object.keys(
              reviewBriefValues(aBriefRequest(),),
            );
            expect(filledNames,).toEqual([...REVIEW_BRIEF_PLACEHOLDERS,],);
          },
        },),
      ],
    },),
    describe({
      name: briefOfAReview.name,
      children: [
        it({
          name: 'fills every placeholder, so no reviewer reads one as its task',
          fn: async () => {
            expect(placeholdersIn({ template: aBrief(), },),).toEqual([],);
          },
        },),
        it({
          name: 'names the rules file first, and quotes the ban on synthetic host load',
          fn: async () => {
            expect(aBrief().startsWith(`Read \`${aRulesFile()}\` first and follow it.`,),).toBe(true,);
            expect(aBrief(),).toContain(NO_SYNTHETIC_HOST_LOAD,);
          },
        },),
        it({
          name: 'states the requirements as the project\'s own, names this machine\'s session bus, and never names an owner',
          fn: async () => {
            expect(aBrief(),).toContain('It must meet these requirements:',);
            expect(aBrief(),).toContain('this machine\'s session bus',);
            expect(aBrief().toLowerCase(),).not.toContain('owner',);
          },
        },),
        it({
          name: 'asks for the review file as soon as the reading is done, marked not final, because a review that ends with no file is lost',
          fn: async () => {
            expect(aBrief(),).toContain('marked at its top as not final',);
            expect(aBrief(),).toContain('A review that ends with no file is lost',);
            expect(aBrief(),).toContain('every command\'s working folder stays inside',);
          },
        },),
        it({
          name: 'names the commit, each file to read, the focus and the review file, and asks for the review file before the end',
          fn: async () => {
            expect(aBrief(),).toContain(aCommit(),);
            expect(aBrief(),).toContain(aReviewedFile(),);
            expect(aBrief(),).toContain(FOCUS_OF_A_CHANGE_REVIEW,);
            expect(aBrief(),).toContain(join(aReviewsFolder(), aReview(), 'review.md',),);
            expect(aBrief(),).toContain('write your review file before anything else you do at the end',);
          },
        },),
        it({
          name: 'names the range and the file that holds its whole diff, so nobody takes the last commit for the change',
          fn: async () => {
            expect(aBrief(),).toContain(theWholeChange(),);
          },
        },),
        it({
          name: 'names every range when the change was taken in by more than one merge',
          fn: async () => {
            expect(briefOfAReview({
              ...aBriefRequest(),
              spans: [
                ...aBriefRequest().spans,
                { range: 'm^1...fix/a', from: 'ccc333', to: 'ddd444', commits: 1, files: 2, },
              ],
            },),).toContain(
              `${theRangeInWords()} and of \`m^1...fix/a\`, from commit ccc333 to commit ddd444 (commits: 1; changed files under `
                + `\`${aSourceFolder()}\`: 2). `,
            );
          },
        },),
        it({
          name: 'asks the review to list the files of the diff it read, one path a line, so a program can compare the lists',
          fn: async () => {
            expect(aBrief(),).toContain('`## Files of the diff read`',);
            expect(aBrief(),).toContain('one line `- <path>`',);
          },
        },),
        it({
          name: 'lists the folders of earlier reviews, and the reviews folder outside the review\'s own, among the answers it must not read',
          fn: async () => {
            for (const parts of EARLIER_REVIEW_FOLDERS_IN_HOME) {
              expect(aBrief(),).toContain(`\`${join(homedir(), ...parts,)}\``,);
            }
            expect(aBrief(),).toContain(`\`${aReviewsFolder()}\` outside your own review folder`,);
          },
        },),
        it({
          name: 'refuses a request whose values leave a placeholder unfilled',
          fn: async () => {
            expect(() => briefOfAReview({
              ...aBriefRequest(),
              reviewsFolder: `${aReviewsFolder()}/@FOCUS@`,
            },),).toThrow(TemplatePlaceholderError,);
          },
        },),
      ],
    },),
    describe({
      name: briefOfAChangeToTests.name,
      children: [
        it({
          name: 'carries the same placeholders as the brief of a change of code, so a placeholder added to either text is a failing test',
          fn: async () => {
            expect([...placeholdersInTheBriefOfAChangeToTests(),],)
              .toEqual([...REVIEW_BRIEF_PLACEHOLDERS,],);
          },
        },),
        it({
          name: 'fills every placeholder, so no reviewer reads one as its task',
          fn: async () => {
            expect(placeholdersIn({ template: aBriefOfTests(), },),).toEqual([],);
          },
        },),
        it({
          name: 'names the rules file first, and quotes the ban on synthetic host load',
          fn: async () => {
            expect(aBriefOfTests().startsWith(`Read \`${aRulesFile()}\` first and follow it.`,),).toBe(true,);
            expect(aBriefOfTests(),).toContain(NO_SYNTHETIC_HOST_LOAD,);
          },
        },),
        it({
          name: 'names the commit, every changed test, the focus and the review file',
          fn: async () => {
            expect(aBriefOfTests(),).toContain(aCommit(),);
            expect(aBriefOfTests(),).toContain(`\`${aChangedTest()}\``,);
            expect(aBriefOfTests(),).toContain(FOCUS_OF_A_CHANGE_REVIEW,);
            expect(aBriefOfTests(),).toContain(join(aReviewsFolder(), aReview(), 'review.md',),);
          },
        },),
        it({
          name: 'asks for a break under each changed test and for the run\'s own answer, which is what a review of tests can show',
          fn: async () => {
            expect(aBriefOfTests(),).toContain(theBreakDemand(),);
            expect(aBriefOfTests(),).toContain('say whether it fails',);
            expect(aBriefOfTests(),).toContain('a test that still passes with a break under it is a finding',);
          },
        },),
        it({
          name: 'keeps the worktree it starts in unchanged, so the break is planted in the copy under the review\'s own scratch folder',
          fn: async () => {
            expect(aBriefOfTests(),).toContain('Change no file in this worktree, and do not commit or push.',);
            expect(aBriefOfTests(),).toContain('copy the checkout under',);
          },
        },),
        it({
          name: 'names no owner, and states the change is to tests rather than to code',
          fn: async () => {
            expect(aBriefOfTests().toLowerCase(),).not.toContain('owner',);
            expect(aBriefOfTests(),).toContain(`Review a change to the tests under \`${aSourceFolder()}\`.`,);
          },
        },),
        it({
          name: 'refuses a request whose values leave a placeholder unfilled',
          fn: async () => {
            expect(() => briefOfAChangeToTests({
              ...aBriefRequest(),
              files: [aChangedTest(),],
              runsFolder: `${aRunsFolder()}/@FOCUS@`,
            },),).toThrow(TemplatePlaceholderError,);
          },
        },),
        it({
          name: 'says the same about the whole change and the files read as the brief of a change of code',
          fn: async () => {
            expect(aBriefOfTests(),).toContain(theWholeChange(),);
            expect(aBriefOfTests(),).toContain('`## Files of the diff read`',);
          },
        },),
        it({
          name: 'leaves the brief of a change of code without the demand for a break, so a change of code is still read as code',
          fn: async () => {
            expect(aBrief(),).not.toContain(theBreakDemand(),);
            expect(aBrief(),).toContain('It must meet these requirements:',);
          },
        },),
      ],
    },),
  ],
},);
