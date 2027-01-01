/**
 The step a launcher takes once a run's unit has ended: the Markdown files and Rust source files the run's branch changed against
 the place it began are run through `monochromatic-lint --fix`, and what the fixer changed in the files that pass the step's
 checks is committed as one commit of its own on that branch, with a message that says the driver wrote it (issue 6267,
 `doc/decision/owner-answers-of-2026-12-15-the-backup-client-dead-issues-the-documentation-pass-the-watcher-fix-and-a-cpu-sign.md`,
 "The program that runs the agents inserts missing line breaks").

 The owner chose that the program that runs the agents repairs the Markdown an agent changed and adds one more commit to its branch,
 rather than the commit inserting the line breaks itself.

 Every guard is a reading of the worktree and of the files, never a promise the fixer makes:

 - only a run with a worktree of its own is touched: a run that works in the checkout itself has no branch of its own to commit to;
 - a run that ended by an error is left alone, and one line says so;
 - the Markdown files and the Rust files whose doc comments the linter reads are the branch's own commits against the merge base of
   its base and its HEAD, so a base branch that moved while the run worked adds nothing to them;
 - a file holding uncommitted changes is left out and named, and no other uncommitted path is ever staged or committed;
 - a Markdown file whose words differ, and a Rust file whose code lines outside comments differ or whose comment words differ, is put
   back from the bytes it had before and named;
 - a missing linter, a refusal of the fixer, an unreadable file and a failed commit each leave the run ending as it would have and
   report one line more in its summary.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { addLineToARunsSummary, } from './adding-a-line-to-a-runs-summary.ts';
import {
  answerOf,
  fixAndCommitOf,
} from './fixing-and-committing-the-markdown-of-a-run.ts';
import {
  type OriginalMarkdownFile,
  readMarkdownFileIn,
} from './reading-and-putting-back-a-markdown-file.ts';
import type { RunCommand, } from './run-command.ts';
import {
  markdownFilesTheBranchChangedIn,
  uncommittedPathsIn,
} from './the-markdown-files-a-run-changed.ts';
import type { GitRunner, } from './worktree-of-a-run.ts';

//region Constants

/**
 The end reasons a run finished its work on, which are the ones whose ending lets this step run.
 */
const FINISHED_END_REASONS: ReadonlySet<string> = new Set<string>([
  'idle',
  'stop-file',
]);

//endregion Constants

//region Types

/**
 What running the step needs: the run, the branch's start, the worktree, the checkout whose linter cleans it, and how git and
 programs are run.
 */
export type MarkdownLineBreaksRequest = {
  /**
   The run's name, which the commit message and the summary line name.
   */
  readonly runName: string;

  /**
   The run's folder, whose summary holds the line this step reports.
   */
  readonly runFolder: string;

  /**
   The commit or branch the run's branch began at.
   */
  readonly base: string;

  /**
   The worktree the run worked in.
   */
  readonly worktree: string;

  /**
   The checkout whose installed linter runs over the worktree.
   */
  readonly checkoutFolder: string;

  /**
   Whether the run works in the checkout itself, which has no branch of its own to commit to.
   */
  readonly readOnlyInMain: boolean;

  /**
   The status the run's unit ended with.
   */
  readonly unitStatus: number;

  /**
   Why the run ended, as its summary says, or nothing when it wrote no summary.
   */
  readonly endReason?: string;

  /**
   How one git question is asked.
   */
  readonly git: GitRunner;

  /**
   How one command is run, which a test replaces.
   */
  readonly run: RunCommand;
};

/**
 What the step answered: the line the run's summary carries, or nothing when the run changed no Markdown or has no worktree.
 */
export type MarkdownLineBreaksAnswer = {
  /**
   The line the run's summary carries, which holds one line and names every file put back or left out, or is absent when the step
   touched nothing.
   */
  readonly line?: string;
};

//endregion Types

//region The git runner and the summary line

/**
 Wraps the git runner so a question that throws is answered as a command that never ran, which lets every caller report it in the
 one line the summary carries instead of ending the launcher.

 @param git - how one git question is asked
 

 @returns a git runner that never throws
 

 @example
 ```ts
 const askingGit = gitThatNeverThrows({ git, });
 ```
 */
function gitThatNeverThrows({ git, }: { readonly git: GitRunner },): GitRunner {
  return async function ask(request,) {
    try {
      return await git(request,);
    }
    catch (error) {
      return {
        status: -1,
        stdout: '',
        stderr: '',
        problem: caughtValueText(error,),
      };
    }
  };
}

//endregion The git runner and the summary line

//region The step

/**
 Works out which Markdown files the branch changed, leaves out those with uncommitted changes, reads the rest, and runs the fixer
 over them.

 @param request - the run, its branch's start, its worktree and the seams a test replaces
 

 @returns the one line the summary carries, or nothing when the run changed no Markdown
 

 @example
 ```ts
 const answer = await runTheStepOf({ request, });
 ```
 */
async function runTheStepOf({ request, }: { readonly request: MarkdownLineBreaksRequest },): Promise<MarkdownLineBreaksAnswer> {
  if (request.readOnlyInMain) {
    return {};
  }
  /**
   Whether the run finished its work on its own terms, which is the only ending whose Markdown this step changes.
   */
  const finishedItsWork = (request.unitStatus === 0) && (request.endReason !== undefined)
    && FINISHED_END_REASONS.has(request.endReason,);
  if (!finishedItsWork) {
    /**
     How the run ended, in words a reader of the line acts on.
     */
    const ended = (request.endReason === undefined)
      ? `the unit ended with status ${String(request.unitStatus,)} and wrote no summary`
      : `the run ended ${request.endReason}`;
    return answerOf({ notes: [`left alone, ${ended}`,], },);
  }
  /**
   The git runner that never throws, which answers every question in the step as a command that answered.
   */
  const git = gitThatNeverThrows({ git: request.git, },);
  /**
   The Markdown files the branch changed among its own commits.
   */
  const changed = await markdownFilesTheBranchChangedIn({
    git,
    worktree: request.worktree,
    base: request.base,
  },);
  if (!changed.listed) {
    return answerOf({ notes: [`not fixed, ${changed.problem}`,], },);
  }
  if (
    changed
      .paths
      .length
      === 0
  ) {
    return {};
  }
  /**
   The paths the worktree holds uncommitted changes to.
   */
  const uncommitted = await uncommittedPathsIn({
    git,
    worktree: request.worktree,
  },);
  if (!uncommitted.listed) {
    return answerOf({ notes: [`not fixed, ${uncommitted.problem}`,], },);
  }
  /**
   The lines the step has to report before the fixer runs.
   */
  const notes: string[] = [];
  /**
   The files this step may fix: the branch's changed Markdown files that hold no uncommitted changes.
   */
  const pathsToFix: string[] = [];
  for (const path of changed.paths) {
    if (
      uncommitted
        .paths
        .has(path,)
    ) {
      notes.push(`left out ${path} with uncommitted changes`,);
      continue;
    }
    pathsToFix.push(path,);
  }
  if (pathsToFix.length === 0) {
    return answerOf({ notes, },);
  }
  /**
   What reading each file before the fixer runs gave.
   */
  const readFiles = await Promise.all(pathsToFix.map(async function readOne(path,) {
    return await readMarkdownFileIn({
      worktree: request.worktree,
      path,
    },);
  },),);
  /**
   The files that could not be read before the fixer ran, each named with why.
   */
  const unreadable: string[] = [];
  /**
   The files as they were before the fixer ran, every one of them readable.
   */
  const originals: OriginalMarkdownFile[] = [];
  for (const answer of readFiles) {
    if (answer.read) {
      originals.push(answer.file,);
      continue;
    }
    unreadable.push(`${answer.path} (${answer.problem})`,);
  }
  if (unreadable.length > 0) {
    return answerOf({ notes: [
      ...notes,
      `not fixed, ${unreadable.join('; ',)} could not be read`,
    ], },);
  }
  return await fixAndCommitOf({
    request,
    git,
    originals,
    notes,
  },);
}

/**
 Fixes the missing line breaks of the Markdown files and of the doc comments of the Rust files a run's branch changed, commits what
 the fixer changed, and answers with the one line the run's summary carries.

 A run without a worktree of its own is left alone, and so is one whose unit did not end on the run's own terms: each answers with
 no line or with a line saying why it was left alone. No failure of this step throws, so the run ends as it would have and its
 summary carries one line more.

 @param request - the run, its branch's start, its worktree and the seams a test replaces
 

 @returns the one line the summary carries, or nothing when there is nothing to say
 

 @example
 ```ts
 const answer = await fixTheLineBreaksOfARunsMarkdown({ runName: 'copy-route', runFolder: '/runs/copy-route-1', base: 'main', worktree: '/repo/.claude/worktrees/pi-copy-route', checkoutFolder: '/repo', readOnlyInMain: false, unitStatus: 0, endReason: 'idle', git, run, });
 ```
 */
export async function fixTheLineBreaksOfARunsMarkdown(request: MarkdownLineBreaksRequest,): Promise<MarkdownLineBreaksAnswer> {
  try {
    return await runTheStepOf({ request, },);
  }
  catch (error) {
    return answerOf({ notes: [`the step failed: ${caughtValueText(error,)}`,], },);
  }
}

/**
 Fixes the missing line breaks of a run's Markdown and source doc comments, reports the one line it owes, and adds that line to the
 run's summary.

 A failure of the step never throws, so the run continues to end as it would have.

 @param request - the run, its branch's start, its worktree, the seams a test replaces, and where the line is reported
 

 @returns the line the step answered with, or nothing when it touched nothing
 

 @example
 ```ts
 await writeTheMarkdownLineBreaksOfAFinishedRun({ ...request, report: console.log, });
 ```
 */
export async function writeTheMarkdownLineBreaksOfAFinishedRun(
  request: MarkdownLineBreaksRequest & { readonly report: (line: string) => void },
): Promise<MarkdownLineBreaksAnswer> {
  /**
   What fixing the Markdown answered.
   */
  const answer = await fixTheLineBreaksOfARunsMarkdown(request,);
  if (answer.line !== undefined) {
    request.report(`${request.runName}: ${answer.line}`,);
    /**
     What writing the line into the run's summary answered.
     */
    const written = await addLineToARunsSummary({
      runFolder: request.runFolder,
      line: answer.line,
    },);
    if (written.problem !== undefined) {
      request.report(`${request.runName}: the line for the summary could not be written: ${written.problem}`,);
    }
  }
  return answer;
}

//endregion The step
