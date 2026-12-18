/**
 Runs `monochromatic-lint --fix` over the Markdown files and the Rust source files whose doc comments the linter reads that a
 run's branch changed, checks that each changed Markdown file holds the same words and that each changed Rust file keeps every
 line outside comments and the words of its comments, puts back any file where that fails, and commits the files the fixer changed
 in one commit that says the driver wrote it.

 Kept apart from the step that reads the branch and the files so each file stays within the line budget a file is allowed.

 @module
 */

import { access, } from 'node:fs/promises';
import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  failureOf,
  oneLineOf,
} from './one-line-of-a-programs-output.ts';
import {
  type OriginalMarkdownFile,
  putBackFilesIn,
  readAfterFixIn,
} from './reading-and-putting-back-a-markdown-file.ts';
import type {
  MarkdownLineBreaksAnswer,
  MarkdownLineBreaksRequest,
} from './fixing-the-line-breaks-of-a-runs-markdown.ts';
import type { GitRunner, } from './worktree-of-a-run.ts';
import { holdsSameWords, } from './the-words-of-a-markdown-file.ts';
import {
  holdsSameRustCodeOutsideComments,
  holdsSameRustWords,
} from './the-comments-and-words-of-a-rust-source-file.ts';
import { errorCodeOf, } from './error-code-of.ts';

//region Constants

/**
 The seconds one run of the fixer may take.

 A bound rather than a measurement: the trial of the option on 2026-12-16 ran the fixer over fifty documents in 1.3 s on this
 machine (`doc/planning/whether-a-commit-inserts-missing-line-breaks.md`), and a run that has not answered in two minutes is not
 answering.
 */
const LINTER_TIMEOUT_SECONDS = 120;

/**
 Milliseconds in one second, which turns the fixer's bound into the runner's unit.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Milliseconds the fixer may take.
 */
const LINTER_TIMEOUT_MILLISECONDS = LINTER_TIMEOUT_SECONDS * MILLISECONDS_PER_SECOND;

/**
 Where the checkout installs the linter's executable, which is the path every brief of this repository names for it.
 */
const LINTER_PATH_PARTS: readonly string[] = [
  '.cache',
  'chromapm-bin',
  'monochromatic-lint',
];

/**
 The older exposure folder of the checkout, from which an installed linter still runs while the checkout has not yet
 been changed by the new chromapm release.
 */
const LEGACY_LINTER_PATH_PARTS: readonly string[] = [
  '.cache',
  'toolchain-bin',
  'monochromatic-lint',
];

/**
 The subject the driver writes the commit with, so a reader of the branch sees that the driver wrote it.
 */
const COMMIT_SUBJECT = 'style(*): insert the missing Markdown line breaks of a run';

/**
 What the commit body says about who wrote it.
 */
const COMMIT_BODY = 'pi-shared-subagent-driver wrote this commit when the run ended: it ran monochromatic-lint --fix over the'
  + ' Markdown and Rust files the branch changed and committed what the fixer changed.';

/**
 The suffix of a Rust source file, whose doc comments the linter reads as virtual Markdown.
 */
const RUST_SOURCE_SUFFIX = '.rs';

/**
 The statuses of `monochromatic-lint --fix` that mean the fixer ran to its end: 0 with no error finding left, and 1 with findings
 it did not fix left to report.
 */
const LINTER_STATUSES_THAT_RAN: ReadonlySet<number> = new Set<number>([
  0,
  1,
]);

//endregion Constants

/**
 Builds the one line the summary carries from the notes the step gathered.

 @param notes - what the step learned, in order
 

 @returns the answer, whose line is absent when there is nothing to say
 

 @example
 ```ts
 const answer = answerOf({ notes: ['left out doc/a.md with uncommitted changes'], });
 ```
 */
export function answerOf({ notes, }: { readonly notes: readonly string[] },): MarkdownLineBreaksAnswer {
  return (notes.length === 0)
    ? {}
    : { line: `markdown line breaks: ${oneLineOf({ text: notes.join('; ',), },)}`, };
}

/**
 Says whether a path is a Rust source file, whose doc comments the linter reads through `markdown/semantic-line-breaks`.

 @param path - the file's path relative to the worktree


 @returns whether its name ends in `.rs`


 @example
 ```ts
 const source = isRustSourcePath('src/lib.rs'); // true
 ```
 */
function isRustSourcePath(path: string,): boolean {
  return path.endsWith(RUST_SOURCE_SUFFIX,);
}

/**
 Builds the commit message the driver writes, which says who wrote it.

 @param runName - the run's name
 

 @returns the commit message
 

 @example
 ```ts
 const message = commitMessageOf({ runName: 'copy-route', });
 ```
 */
function commitMessageOf({ runName, }: { readonly runName: string },): string {
  /**
   The run's name on one line, so it cannot open a line of the message of its own.
   */
  const named = oneLineOf({ text: runName, },);
  return `${COMMIT_SUBJECT}${(named === '') ? '' : ` (${named})`}\n\n${COMMIT_BODY}`;
}

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 Whether a file is at `path`.

 Why: only a missing file makes the fixer fall back to the older folder, so every other refusal of the check is thrown.

 @param path - linter path the fixer would run, checked before it is chosen

 @returns whether that path names a file, so a missing one chooses the older folder

 @throws any refusal other than a missing path, which says nothing about where the linter is
 */
async function aFileIsAt(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return false;
    }
    throw error;
  }
}

/**
 Runs the fixer over the files, checks that each changed file holds the same words, and commits the ones it changed.
 Expects the files' bytes from before the fixer ran and puts them back whenever the step cannot finish.

 @param request - the run, its worktree and checkout, and how one command runs

 @param git - the git runner that never throws

 @param originals - the files as they were before the fixer ran

 @param notes - what the step already learned, which this adds to
 

 @returns the one line the summary carries
 

 @example
 ```ts
 const answer = await fixAndCommitOf({ request, git, originals, notes, });
 ```
 */
export async function fixAndCommitOf({
  request,
  git,
  originals,
  notes,
}: {
  readonly request: MarkdownLineBreaksRequest;
  readonly git: GitRunner;
  readonly originals: readonly OriginalMarkdownFile[];
  readonly notes: readonly string[];
},): Promise<MarkdownLineBreaksAnswer> {
  /**
   The line the fixer was asked to run: the new exposure folder, or the older one while the checkout has not yet been
   changed by the new chromapm release.
   */
  const newLinter = join(
    request.checkoutFolder,
    ...LINTER_PATH_PARTS,
  );
  /**
   The linter the fixer runs: the new exposure folder's when it holds one, the older folder's otherwise.
   */
  const linter = (await aFileIsAt(newLinter,))
    ? newLinter
    : join(
      request.checkoutFolder,
      ...LEGACY_LINTER_PATH_PARTS,
    );
  try {
    /**
     What the fixer answered.
     */
    const fixed = await request.run({
      command: linter,
      words: [
        '--fix',
        '--',
        ...originals.map(function pathOf(file,) {
          return file.path;
        },),
      ],
      folder: request.worktree,
      timeoutMilliseconds: LINTER_TIMEOUT_MILLISECONDS,
    },);
    if (!LINTER_STATUSES_THAT_RAN.has(fixed.status,)) {
      /**
       What putting every file back found.
       */
      const back = await putBackFilesIn({
        worktree: request.worktree,
        files: originals,
      },);
      /**
       How the fixer failed, in words a reader acts on.
       */
      const reason = (fixed.problem === undefined)
        ? `error status ${String(fixed.status,)}: ${failureOf({ answered: fixed, },)}`
        : `it could not be started: ${failureOf({ answered: fixed, },)}`;
      return answerOf({
        notes: [
          ...notes,
          `not fixed, monochromatic-lint --fix in ${linter} ${reason}${((back.length === 0) ? '' : `; putting the files back failed for ${back.join('; ',)}`)}`,
        ],
      },);
    }
    /**
     What reading each file after the fixer ran gave, in the files' own order.
     */
    const afterFiles = await Promise.all(originals.map(async function readOne(file,) {
      return await readAfterFixIn({
        worktree: request.worktree,
        path: file.path,
      },);
    },),);
    /**
     The lines this part of the step adds to the ones it was given.
     */
    const added: string[] = [];
    /**
     The files the fixer changed while keeping their words, which this commits.
     */
    const fixedPaths: string[] = [];
    /**
     The files to put back after the fixer ran, which are the ones whose text after it cannot be read or whose words changed.
     */
    const toPutBack: OriginalMarkdownFile[] = [];
    /**
     The reason each file is put back, in the files' own order.
     */
    const putBackReasons: string[] = [];
    for (let index = 0; index < originals.length; index += 1) {
      /**
       One file as it was before the fixer ran.
       */
      const original = originals[index];
      /**
       The same file after the fixer ran.
       */
      const after = afterFiles[index];
      if ((original === undefined) || (after === undefined)) {
        continue;
      }
      if (!after.readable) {
        toPutBack.push(original,);
        putBackReasons.push(`put back ${original.path} because its text after monochromatic-lint --fix could not be read (${after.problem})`,);
        continue;
      }
      if (isRustSourcePath(original.path,)) {
        if (!holdsSameRustCodeOutsideComments({
          before: original.text,
          after: after.text,
        },)) {
          toPutBack.push(original,);
          putBackReasons.push(`put back ${original.path} because monochromatic-lint --fix changed its code outside comments`,);
          continue;
        }
        if (!holdsSameRustWords({
          before: original.text,
          after: after.text,
        },)) {
          toPutBack.push(original,);
          putBackReasons.push(`put back ${original.path} because monochromatic-lint --fix changed its words`,);
          continue;
        }
      } else if (!holdsSameWords({
        before: original.text,
        after: after.text,
      },)) {
        toPutBack.push(original,);
        putBackReasons.push(`put back ${original.path} because monochromatic-lint --fix changed its words`,);
        continue;
      }
      if (
        !original
          .bytes
          .equals(after.bytes,)
      ) {
        fixedPaths.push(original.path,);
      }
    }
    if (toPutBack.length > 0) {
      /**
       What putting the files back found.
       */
      const back = await putBackFilesIn({
        worktree: request.worktree,
        files: toPutBack,
      },);
      added.push(...putBackReasons,);
      if (back.length > 0) {
        added.push(`putting the files back failed for ${back.join('; ',)}`,);
      }
    }
    if (fixedPaths.length === 0) {
      return answerOf({ notes: [
        ...notes,
        ...added,
      ], },);
    }
    /**
     What the commit answered.
     */
    const committed = await git({
      folder: request.worktree,
      words: [
        'commit',
        `--message=${commitMessageOf({ runName: request.runName, },)}`,
        '--',
        ...fixedPaths,
      ],
    },);
    if (committed.status !== 0) {
      /**
       What putting the changed files back found.
       */
      const back = await putBackFilesIn({
        worktree: request.worktree,
        files: originals.filter(function isOneOfTheFixed(file,) {
          return fixedPaths.includes(file.path,);
        },),
      },);
      /**
       Why the commit failed, naming an index lock when that is what stopped it.
       */
      const reason = committed
        .stderr
        .includes('index.lock',)
        ? 'a lock on the index stopped the commit'
        : failureOf({ answered: committed, },);
      return answerOf({
        notes: [
          ...notes,
          ...added,
          `not committed, git commit answered status ${String(committed.status,)}: ${reason}${((back.length === 0) ? '' : `; putting the files back failed for ${back.join('; ',)}`)}`,
        ],
      },);
    }
    /**
     What git answered about the commit's id.
     */
    const head = await git({
      folder: request.worktree,
      words: [
        'rev-parse',
        'HEAD',
      ],
    },);
    /**
     The commit's id, when git named one.
     */
    const commit = (head.status === 0) ? oneLineOf({ text: head.stdout, },) : '';
    return answerOf({
      notes: [
        ...notes,
        ...added,
        `committed ${(commit === '') ? 'the fixer\'s changes' : commit} in one commit with the line breaks monochromatic-lint --fix inserted in ${String(fixedPaths.length,)} ${fixedPaths.length === 1 ? 'file' : 'files'}: ${fixedPaths.join(', ')}`,
      ],
    },);
  }
  catch (error) {
    /**
     What putting every file back found.
     */
    const back = await putBackFilesIn({
      worktree: request.worktree,
      files: originals,
    },);
    return answerOf({
      notes: [
        ...notes,
        `the step failed: ${caughtValueText(error,)}${((back.length === 0) ? '' : `; putting the files back failed for ${back.join('; ',)}`)}`,
      ],
    },);
  }
}
