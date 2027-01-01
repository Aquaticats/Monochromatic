/**
 The review brief writer, judged by the files it leaves: a change to tests alone gets a brief that names its tests and asks for a
 break under each of them, a change of code beside its tests still gets the brief of a change of code, and a change that leaves
 nothing to read is answered as nothing to review.

 Every git answer here is handed in by the test, and the reviews folder is one the test made and throws away, so no checkout, no
 worktree and no process is involved.

 @module
 */

import {
  mkdtemp,
  readFile,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  type CommandOutput,
  FOCUS_OF_A_CHANGE_REVIEW,
  briefFileOfAReview,
  reviewFolderOf,
  runNameOfAReview,
  writeReviewBrief,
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
  return 'abc1234';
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
  return 'package/a/src';
}

/**
 The folder that holds one folder per review, which a test made.

 @param folder - the test's own folder

 @returns the folder's path

 @example
 ```ts
 const reviews = aReviewsFolder(folder.path);
 ```
 */
function aReviewsFolder(folder: string,): string {
  return join(folder, 'reviews',);
}

/**
 The folder the driver writes its runs into, which a test made.

 @param folder - the test's own folder

 @returns the folder's path

 @example
 ```ts
 const runs = aRunsFolder(folder.path);
 ```
 */
function aRunsFolder(folder: string,): string {
  return join(folder, 'runs',);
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
 The code file a change of code touches.

 @returns the file's path

 @example
 ```ts
 const file = aCodeFile();
 ```
 */
function aCodeFile(): string {
  return `${aSourceFolder()}/gate.ts`;
}

/**
 The test the Rust side of this repository writes beside the code it checks.

 @returns the file's path

 @example
 ```ts
 const file = aRustTest();
 ```
 */
function aRustTest(): string {
  return `${aSourceFolder()}/gate_tests.rs`;
}

/**
 The test the TypeScript side of this repository writes beside the code it checks.

 @returns the file's path

 @example
 ```ts
 const file = aTypeScriptTest();
 ```
 */
function aTypeScriptTest(): string {
  return `${aSourceFolder()}/gate.unit.test.ts`;
}

/**
 A note beside the code, which no build reads.

 @returns the file's path

 @example
 ```ts
 const note = aNote();
 ```
 */
function aNote(): string {
  return `${aSourceFolder()}/notes.md`;
}

/**
 A stand-in program the tests use, which is not a test.

 @returns the file's path

 @example
 ```ts
 const standIn = aStandIn();
 ```
 */
function aStandIn(): string {
  return `${aSourceFolder()}/stand-in-pi.ts`;
}

/**
 A folder a test throws away.

 @returns the folder, and how to remove it

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-review-briefs-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 A stand-in git whose change touches exactly the paths given, which the reviewed commit still holds.

 @param paths - the paths the change touched, each from the top of the checkout

 @returns a git that answers the questions one brief asks

 @example
 ```ts
 const git = aStandInGit({ paths: [aTypeScriptTest()], },);
 ```
 */
function aStandInGit({ paths, }: { readonly paths: readonly string[] },): (
  request: { readonly words: readonly string[] },
) => Promise<CommandOutput> {
  return async function git({ words, }: { readonly words: readonly string[] },): Promise<CommandOutput> {
    /**
     The paths as git answers a name-only question with `-z`: each name ended by a zero byte, which is the shape the reading splits
     on, as `keep/logs/git-quoting-capture-2026-12-02.txt` records it from git 2.56.1.
     */
    const listed = `${paths.join('\0',)}\0`;
    /**
     A stand-in for git's answers about what the range spans: one commit id for every end, and one commit between them.
     */
    const aboutTheRange: Readonly<Record<string, string>> = { 'rev-parse': aCommit(), 'merge-base': aCommit(), 'rev-list': '1', };
    return {
      status: 0,
      stdout: aboutTheRange[words[0] ?? ''] ?? (((words[0] === 'ls-tree') || (words[1] === '--name-only')) ? listed : 'a diff of them'),
      stderr: '',
    };
  };
}

/**
 Reads the brief this review's writer left, or says none was written.

 @param reviewsFolder - the folder that holds one folder per review

 @returns the brief's text, or the words that say no brief was written

 @example
 ```ts
 const brief = await briefOrTheWordsThatSayNone(folder.path);
 ```
 */
async function briefOrTheWordsThatSayNone(reviewsFolder: string,): Promise<string> {
  try {
    return await readFile(
      briefFileOfAReview({
        reviewsFolder,
        review: aReview(),
      },),
      'utf8',
    );
  }
  catch (error) {
    // A change that leaves nothing to review is one of the answers this file judges, and it writes no brief.
    if ((error as NodeJS.ErrnoException).code === 'ENOENT') {
      return 'not written';
    }
    throw error;
  }
}

/**
 Runs the writer for one change of a test's own folder.

 @param folder - the test's own folder

 @param paths - the paths the change touched, which the reviewed commit holds

 @returns whether the brief was written, the line it printed, and the brief's text, or the words that say none was written

 @example
 ```ts
 const briefed = await writeBriefFor({ folder: folder.path, paths: [aTypeScriptTest()] });
 ```
 */
async function writeBriefFor({
  folder,
  paths,
}: {
  readonly folder: string;
  readonly paths: readonly string[];
}): Promise<{
  readonly written: boolean;
  readonly line: string;
  readonly brief: string;
}> {
  /**
   The reviews folder this change's brief is written into.
   */
  const reviewsFolder = aReviewsFolder(folder,);
  /**
   What the writer answered.
   */
  const briefed = await writeReviewBrief({
    git: aStandInGit({ paths, },),
    checkoutFolder: '/repo',
    review: aReview(),
    commit: aCommit(),
    ranges: ['main...fix/rewrite-the-gate',],
    source: aSourceFolder(),
    focus: FOCUS_OF_A_CHANGE_REVIEW,
    reviewsFolder,
    runsFolder: aRunsFolder(folder,),
    rulesFile: aRulesFile(),
  },);
  return {
    written: briefed.written,
    line: briefed.line,
    brief: await briefOrTheWordsThatSayNone(reviewsFolder,),
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: writeReviewBrief.name,
      children: [
        it({
          name: 'writes a brief that names every changed test and asks for a break under each of them, when a change touches tests alone',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             What the writer left for a change of two tests.
             */
            const briefed = await writeBriefFor({
              folder: folder.path,
              paths: [aRustTest(), aTypeScriptTest(),],
            },);
            expect(briefed.written,).toBe(true,);
            expect(briefed.brief.startsWith(`Read \`${aRulesFile()}\` first and follow it.`,),).toBe(true,);
            expect(briefed.brief,).toContain(`\`${aRustTest()}\``,);
            expect(briefed.brief,).toContain(`\`${aTypeScriptTest()}\``,);
            expect(briefed.brief,).toContain('plant one break under it there',);
            expect(briefed.brief,).toContain('say whether it fails',);
            expect(briefed.brief,).toContain(aCommit(),);
            expect(briefed.brief,).toContain(FOCUS_OF_A_CHANGE_REVIEW,);
          },
        },),
        it({
          name: 'prints the line it prints for any review, counting the changed tests as the files to read',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             What the writer left for a change of two tests.
             */
            const briefed = await writeBriefFor({
              folder: folder.path,
              paths: [aRustTest(), aTypeScriptTest(),],
            },);
            expect(briefed.line,).toBe(
              `${runNameOfAReview({ review: aReview(), },)}: 2 files to read, `
                + `brief at ${briefFileOfAReview({ reviewsFolder: aReviewsFolder(folder.path,), review: aReview(), },)}; `
                + `its worktree starts at ${aCommit()}. `
                + `Its folder is ${reviewFolderOf({ reviewsFolder: aReviewsFolder(folder.path,), review: aReview(), },)}`,
            );
          },
        },),
        it({
          name: 'writes the brief of a change of code when code changed beside its tests, naming the code and never the tests',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             What the writer left for a change of one code file and one test.
             */
            const briefed = await writeBriefFor({
              folder: folder.path,
              paths: [aCodeFile(), aTypeScriptTest(),],
            },);
            expect(briefed.written,).toBe(true,);
            expect(briefed.brief,).toContain(`\`${aCodeFile()}\``,);
            expect(briefed.brief,).not.toContain(`\`${aTypeScriptTest()}\``,);
            expect(briefed.brief,).not.toContain('plant one break under it there',);
            expect(briefed.brief,).toContain('It must meet these requirements:',);
            expect(briefed.line,).toContain(': 1 files to read, ',);
          },
        },),
        it({
          name: 'writes no brief and answers nothing to review when a change touches neither code nor tests',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             What the writer left for a change of one note.
             */
            const briefed = await writeBriefFor({
              folder: folder.path,
              paths: [aNote(),],
            },);
            expect(briefed.written,).toBe(false,);
            expect(briefed.line,).toBe(`nothing to review under ${aSourceFolder()} in main...fix/rewrite-the-gate`,);
            expect(briefed.brief,).toBe('not written',);
          },
        },),
        it({
          name: 'writes no brief for a change of the stand-in programs the tests use, because no run of one says whether a test catches anything',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             What the writer left for a change of one stand-in program.
             */
            const briefed = await writeBriefFor({
              folder: folder.path,
              paths: [aStandIn(),],
            },);
            expect(briefed.written,).toBe(false,);
            expect(briefed.brief,).toBe('not written',);
          },
        },),
      ],
    },),
  ],
},);
