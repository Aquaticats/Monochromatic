/**
 The lint check of `.github/workflows/push-checks.yml`: the repository linter over the files of the check's range that the
 linter reads as static text, which are the Markdown, Rust and workflow files.

 The replaced `advisory-core.yml` selected those files in a step of shell whose pathspec words could be read back out of
 the workflow. This program holds the same selection, in one place a case can drive, because a new workflow file's step
 budget is two code lines and no shell construct.

 The range comes from the plan, which gives it as a commit or as `whole-tree`: a commit diffs from itself to the head, and
 `whole-tree` lints the whole checkout, which is what a manual dispatch and the daily run ask for.

 Two things keep a long range from ending the step, and both come before the linter's own findings:

 - The whole tree is linted with no path argument, so the linter walks the checkout and applies its own configuration's
   ignore sources, and no list of paths is built at all.
 - The linter is started by name, as the drift checks start `file-enforcer`, never through a task runner. A task runner
   joins the paths it is given into one string before the child starts: mise appends them past the end of the task's
   inline script, and this repository's task CLI hands them in one `usage_args` variable. The kernel refuses one argument
   longer than its own limit, and a whole-tree range of this checkout on 2026-12-06 was 11,914 paths and 814,151 bytes,
   which ended run 47677572586 on `Error: spawn E2BIG`
   (`doc/troubleshooting/a-task-runner-joins-forwarded-paths-into-one-argument.md`). Started directly, each path is an
   argument of its own, so a range is refused only when the whole list outgrows one call, and that refusal is answered by
   linting the whole tree, which covers every file the range names.

 The entry beside this module, `ci-push-checks-lint-changed.ts`, reads the plan's `SINCE` value and turns the selection's
 status into the step's. Nothing here reads the environment, so a case drives the selection and the linter call itself.

 @module
 */

import {
  COMMAND_NOT_FOUND_STATUS,
  runProgram,
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';
import { WHOLE_TREE_START } from './ci-push-checks-types.ts';
import {
  isWorkflowPermissionsPath,
  readWorkflowTextOf,
  workflowPermissionLinesOf,
  type WorkflowTextReader,
} from './ci-push-checks-workflow-permissions.ts';
import {
  exemptionLinesOf,
  findingsOf,
  judgementOf,
  LINT_EXEMPTIONS,
  LintOutputError,
  type LintJudgement,
} from './ci-push-checks-lint-exemptions.ts';

//region The files the linter reads as static text

/**
 The path patterns the linter's own configuration covers, as Git pathspecs.

 A workflow or composite action that changes is linted here, so a step that breaks a `shell/` rule fails the pull request
 that writes it instead of `main` (issue 6706: the wrapper's release smoke step held a third pipe for three days that way).

 Git matches a pathspec holding a wildcard against the whole path, with `*` crossing folder separators, so each of these
 reads its files at any depth; the bare wildcards are what the replaced step itself spelled.
 */
export const STATIC_PATHSPECS: readonly string[] = [
  '*.md',
  '*.mdx',
  '*.rs',
  '.github/workflows/*.yml',
  '.github/workflows/*.yaml',
  '.github/actions/**/action.yml',
  '.github/actions/**/action.yaml',
];

//endregion The files the linter reads as static text

//region Selecting the files

/**
 What one program the selection runs answered.
 */
export type GitAnswer = {
  /**
   The exit status the program ended with.
   */
  readonly status: number;
  /**
   Its standard output, which the file list is read out of.
   */
  readonly stdout: string;
};

/**
 Runs one program for the selection.

 Injection is how the tests reach the selection without a checkout: a stand-in answers instead of `git`.
 */
export type GitRunner = (request: {
  readonly file: string;
  readonly args: readonly string[];
  readonly cwd: string;
}) => Promise<GitAnswer>;

/**
 The files one commit range changed, of those the linter reads.

 A whole-tree range has no arm here on purpose: it builds no list at all, and what it covers is
 {@link staticCoverageOf}.

 @param since - the commit the range starts at

 @param cwd - the checkout

 @param run - what runs the `git` the selection reads

 @returns each repository-relative path, in the order Git listed them, without repeats

 @throws {@link LintSelectionError} When Git cannot list the files, because a lint that read nothing is not a lint

 @example
 ```ts
 await staticFilesOf({ since: '0123456789abcdef', cwd, run });
 ```
 */
export async function staticFilesOf({
  since,
  cwd,
  run,
}: {
  readonly since: string;
  readonly cwd: string;
  readonly run: GitRunner;
},): Promise<readonly string[]> {
  return await listedFilesOf({
    args: [
      'diff',
      '--name-only',
      '--no-renames',
      '--diff-filter=ACMRT',
      '-z',
      since,
      'HEAD',
      '--',
      ...STATIC_PATHSPECS,
    ],
    cwd,
    run,
  },);
}

/**
 What the check's pathspecs name, and the two ways the linter's own walk over the checkout differs from that list.

 The walk reads what Git does not track, and skips what an ignore source matches, so the step says both counts instead of
 claiming the two selections are the same.
 */
export type StaticCoverage = {
  /**
   How many tracked files the pathspecs name.
   */
  readonly tracked: number;
  /**
   How many of those Git reports as matching an ignore source, which the linter's walk skips.
   */
  readonly ignoredTracked: number;
  /**
   How many files the pathspecs name that are untracked and not ignored, which the linter's walk reads too.
   */
  readonly untracked: number;
};

/**
 The static paths Git reports for the whole tree, split by how the linter's walk treats each group.
 */
type StaticListing = {
  /**
   The tracked static files the pathspecs name.
   */
  readonly tracked: readonly string[];
  /**
   The tracked static files an ignore source matches, which a whole-checkout walk leaves out.
   */
  readonly ignoredTracked: readonly string[];
  /**
   The static files that are untracked and not ignored, which a whole-checkout walk reads and the pathspecs do not name.
   */
  readonly untracked: readonly string[];
};

/**
 Lists the static paths Git reports for the whole tree, split by how the linter's walk treats each group.

 @param cwd - the checkout

 @param run - what runs the `git` the listing reads

 @returns the tracked, ignored and untracked static paths

 @throws {@link LintSelectionError} When Git cannot answer, because a listing that read nothing is not a listing

 @example
 ```ts
 const listing = await staticListingOf({ cwd, run });
 ```
 */
async function staticListingOf({
  cwd,
  run,
}: {
  readonly cwd: string;
  readonly run: GitRunner;
},): Promise<StaticListing> {
  /**
   The tracked static files the pathspecs name.
   */
  const tracked = await listedFilesOf({
    args: [
      'ls-files',
      '-z',
      '--',
      ...STATIC_PATHSPECS,
    ],
    cwd,
    run,
  },);
  /**
   The tracked static files an ignore source matches, which a whole-checkout walk leaves out.
   */
  const ignoredTracked = await listedFilesOf({
    args: [
      'ls-files',
      '-z',
      '-i',
      '-c',
      '--exclude-standard',
      '--',
      ...STATIC_PATHSPECS,
    ],
    cwd,
    run,
  },);
  /**
   The static files that are untracked and not ignored, which a whole-checkout walk reads and the pathspecs do not name.
   */
  const untracked = await listedFilesOf({
    args: [
      'ls-files',
      '-z',
      '--others',
      '--exclude-standard',
      '--',
      ...STATIC_PATHSPECS,
    ],
    cwd,
    run,
  },);
  return {
    tracked,
    ignoredTracked,
    untracked,
  };
}

/**
 Measures what the whole-tree lint covers beside what the check's pathspecs name.

 @param cwd - the checkout

 @param run - what runs the `git` the measurement reads

 @returns the pathspecs' own count and the two differences from a whole-checkout walk

 @throws {@link LintSelectionError} When Git cannot answer, because a coverage line that read nothing would claim one

 @example
 ```ts
 const coverage = await staticCoverageOf({ cwd, run });
 ```
 */
export async function staticCoverageOf({
  cwd,
  run,
}: {
  readonly cwd: string;
  readonly run: GitRunner;
},): Promise<StaticCoverage> {
  /**
   The listing Git returned for the whole tree.
   */
  const listing = await staticListingOf({
    cwd,
    run,
  },);
  return {
    tracked: listing.tracked
      .length,
    ignoredTracked: listing.ignoredTracked
      .length,
    untracked: listing.untracked
      .length,
  };
}

/**
 The paths one Git listing answers.

 @param args - the query, whose first word names the Git verb the failure line reports

 @param cwd - the checkout

 @param run - what runs the `git` the selection reads

 @returns each repository-relative path, in the order Git listed them, without repeats

 @throws {@link LintSelectionError} When Git cannot list the files, because a lint that read nothing is not a lint

 @example
 ```ts
 await listedFilesOf({ args: ['ls-files', '-z'], cwd, run });
 ```
 */
async function listedFilesOf({
  args,
  cwd,
  run,
}: {
  readonly args: readonly string[];
  readonly cwd: string;
  readonly run: GitRunner;
},): Promise<readonly string[]> {
  /**
   What Git answered.
   */
  const answer = await run({
    file: 'git',
    args,
    cwd,
  },);
  if (answer.status !== 0) {
    throw new LintSelectionError(
      `git ${args[0] ?? ''} ended with status ${String(answer.status,)}, so the lint would have read no file`,
    );
  }
  return listedPathsOf({ text: answer.stdout, },);
}

/**
 The paths one NUL-terminated Git listing holds.

 @param text - Git's standard output

 @returns each path, without repeats and without empty entries

 @example
 ```ts
 listedPathsOf({ text: 'a.md\0b.rs\0' }); // ['a.md', 'b.rs']
 ```
 */
export function listedPathsOf({ text, }: { readonly text: string; },): readonly string[] {
  /**
   The paths seen so far, in the order Git listed them.
   */
  const seen = new Set<string>();
  for (const path of text.split('\0',)) {
    if (path !== '') seen.add(path,);
  }
  return [...seen,];
}

/**
 Git could not list the files of the range, so there is nothing to lint and nothing to claim.

 The check fails rather than reporting a clean lint of no files: a selection that read nothing proves nothing.
 */
export class LintSelectionError extends Error {
  /**
   Creates the failure.

   @param message - What was asked and what answered
   */
  public constructor(message: string,) {
    super(message,);
    this.name = 'LintSelectionError';
  }
}

//endregion Selecting the files

//region The step

/**
 The linter, found on `PATH`: the quick job installs it with the repository tools before this step runs.
 */
const LINTER_PROGRAM = 'monochromatic-lint';

/**
 The kernel's own name for refusing to start a program whose argument list does not fit one call.

 The check learns this refusal from the failed start instead of holding an argument limit of its own, because that limit
 belongs to the kernel and to the runner the step happens to run on.
 */
export const ARGUMENT_LIST_REFUSED = 'E2BIG';

/**
 What one program this check starts answered, with the error code of a start that never happened.

 Its standard output is the JSONL findings the linter wrote, which is what the step reads to decide its own status.
 */
export type LintAnswer = GitAnswer & {
  /**
   The error code of the error that kept the program from starting at all, such as {@link ARGUMENT_LIST_REFUSED}, or
   nothing when it started.
   */
  readonly startErrorCode?: string;
};

/**
 What runs the linter for this check.

 Injection is how the tests reach the linter call without a checkout: a stand-in answers instead of the linter.
 */
export type LintRunner = (request: {
  readonly file: string;
  readonly args: readonly string[];
  readonly cwd: string;
}) => Promise<LintAnswer>;

/**
 The line the whole-tree arm says first, which names the one thing its reader must know: no path list is involved.
 */
export const WHOLE_TREE_LINE
  = 'Linting the whole tree: no path argument is passed, so the linter walks the checkout and applies its own ignore sources';

/**
 The lines the whole-tree arm says: what it lints, and how that walk differs from the files the check's pathspecs name.

 @param coverage - what the pathspecs name and the two differences measured from Git

 @returns the lines, in the order the step prints them

 @example
 ```ts
 const lines = wholeTreeLinesOf({ coverage: { tracked: 11914, ignoredTracked: 0, untracked: 0 } });
 ```
 */
export function wholeTreeLinesOf({ coverage, }: { readonly coverage: StaticCoverage; },): readonly string[] {
  /**
   The lines every whole-tree run says.
   */
  const lines = [
    WHOLE_TREE_LINE,
    `The check's pathspecs name ${String(coverage.tracked,)} tracked static file(s)`,
  ];
  if (coverage.ignoredTracked > 0) {
    lines.push(`${String(coverage.ignoredTracked,)} of them match an ignore source, so the linter's walk skips them`,);
  }
  if (coverage.untracked > 0) {
    lines.push(`${String(coverage.untracked,)} static file(s) are untracked and not ignored, so the linter's walk reads them too`,);
  }
  return lines;
}

/**
 The line that says why a range became a whole-tree lint.

 @param count - how many files the refused range named

 @returns the line

 @example
 ```ts
 const line = refusedArgumentListLineOf({ count: 11914 });
 ```
 */
export function refusedArgumentListLineOf({ count, }: { readonly count: number; },): string {
  return `The kernel refused one argument holding ${String(count,)} changed file(s) (${ARGUMENT_LIST_REFUSED}), so this step lints the whole tree instead, which covers every file the range names`;
}

/**
 The line that names a linter that never started.

 @param code - the error code its start ended with

 @returns the line, which the step writes to standard error

 @example
 ```ts
 const line = startFailureLineOf({ code: 'ENOENT' });
 ```
 */
function startFailureLineOf({ code, }: { readonly code: string; },): string {
  return `::error::The linter ${LINTER_PROGRAM} could not be started (${code}). Install it on the runner or put it on PATH before this step; the step ends with status ${String(COMMAND_NOT_FOUND_STATUS,)}, as a shell does for a missing command.`;
}

/**
 Lints the whole checkout, which the linter does by walking it when it is given no path.

 @param cwd - the checkout

 @param runGit - what runs the `git` the coverage lines read

 @param runLinter - what runs the linter

 @returns the linter's own status

 @example
 ```ts
 const status = await lintWholeTree({ cwd, runGit, runLinter });
 ```
 */
async function lintWholeTree({
  cwd,
  runGit,
  runLinter,
  readWorkflow,
}: {
  readonly cwd: string;
  readonly runGit: GitRunner;
  readonly runLinter: LintRunner;
  readonly readWorkflow: WorkflowTextReader;
},): Promise<number> {
  /**
   What the whole-tree lint covers beside what the check's pathspecs name.
   */
  const listing = await staticListingOf({
    cwd,
    run: runGit,
  },);
  /**
   What the whole-tree lint covers, as the coverage lines read it.
   */
  const coverage: StaticCoverage = {
    tracked: listing.tracked
      .length,
    ignoredTracked: listing.ignoredTracked
      .length,
    untracked: listing.untracked
      .length,
  };
  for (const line of wholeTreeLinesOf({ coverage, },)) say(line,);
  /**
   The ignored tracked paths, which the linter's walk leaves out.
   */
  const ignored = new Set(listing.ignoredTracked,);
  /**
   The workflow files the whole-tree check reads for pull-request write access.
   */
  const workflowPaths = [...new Set([
    ...listing.tracked,
    ...listing.untracked,
  ],),]
    .filter(function isWorkflow(path: string,): boolean {
      return isWorkflowPermissionsPath({ path, },) && (!ignored.has(path,));
    },);
  /**
   The permission lines this whole-tree run prints.
   */
  const permissionLines = await workflowPermissionLinesOf({
    paths: workflowPaths,
    cwd,
    readWorkflow,
  },);
  for (const line of permissionLines) sayOnStandardError(line,);
  /**
   What the linter left.
   */
  const outcome = await runLinter({
    file: LINTER_PROGRAM,
    args: [],
    cwd,
  },);
  if (outcome.startErrorCode !== undefined) {
    sayOnStandardError(startFailureLineOf({ code: outcome.startErrorCode, },),);
    saidNothingAbsorbed();
    return outcome.status;
  }
  /**
   The status the linter's findings decide.
   */
  const status = judgedStatusOf({ outcome, },);
  return (permissionLines.length > 0) && (status === 0) ? 1 : status;
}

/**
 Runs the linter over the files of this check's range, or over the whole tree when the range is the whole tree or its
 paths cannot be carried in one call.

 @param since - the plan's own range value for this check

 @param cwd - the checkout

 @param runGit - what runs the `git` the selection reads; a caller may give its own

 @param runLinter - what runs the linter; a caller may give its own

 @returns 0 when every selected file passed, or the linter's own status

 @example
 ```ts
 const status = await lintChangedFiles({ since: 'whole-tree', cwd: process.cwd(), runGit, runLinter });
 ```
 */
export async function lintChangedFiles({
  since,
  cwd,
  runGit = capturedProgram,
  runLinter = lintedProgram,
  readWorkflow = readWorkflowTextOf,
}: {
  readonly since: string;
  readonly cwd: string;
  readonly runGit?: GitRunner;
  readonly runLinter?: LintRunner;
  readonly readWorkflow?: WorkflowTextReader;
},): Promise<number> {
  if (since === WHOLE_TREE_START)
    return await lintWholeTree({
      cwd,
      runGit,
      runLinter,
      readWorkflow,
    },);
  /**
   The files of the range the linter reads.
   */
  const files = await staticFilesOf({
    since,
    cwd,
    run: runGit,
  },);
  if (files.length === 0) {
    say('No changed static files',);
    // Every run names the exemptions and what each absorbed, and a range that starts no linter absorbed nothing.
    return saidStatusOf({
      judgement: judgementOf({
        linterStatus: 0,
        findings: [],
      },),
    },);
  }
  say(`Linting ${String(files.length,)} changed file(s)`,);
  /**
   What the linter left.
   */
  const outcome = await runLinter({
    file: LINTER_PROGRAM,
    args: [...files,],
    cwd,
  },);
  if (outcome.startErrorCode === undefined) {
    /**
     The status the linter's findings decide.
     */
    const status = judgedStatusOf({ outcome, },);
    /**
     The workflow files this range changes, which the permission check reads.
     */
    const workflowPaths = files.filter(function isWorkflow(path: string,): boolean {
      return isWorkflowPermissionsPath({ path, },);
    },);
    /**
     The permission lines this range prints.
     */
    const permissionLines = await workflowPermissionLinesOf({
      paths: workflowPaths,
      cwd,
      readWorkflow,
    },);
    for (const line of permissionLines) sayOnStandardError(line,);
    return (permissionLines.length > 0) && (status === 0) ? 1 : status;
  }
  if (outcome.startErrorCode !== ARGUMENT_LIST_REFUSED) {
    sayOnStandardError(startFailureLineOf({ code: outcome.startErrorCode, },),);
    saidNothingAbsorbed();
    return outcome.status;
  }
  say(refusedArgumentListLineOf({ count: files.length, },),);
  return await lintWholeTree({
    cwd,
    runGit,
    runLinter,
    readWorkflow,
  },);
}

/**
 Runs one program with its standard output kept, which is how the `Git` reads answer.

 @param request - the program, its arguments and the checkout

 @returns its status and its standard output

 @example
 ```ts
 await capturedProgram({ file: 'git', args: ['ls-files'], cwd });
 ```
 */
async function capturedProgram(request: {
  readonly file: string;
  readonly args: readonly string[];
  readonly cwd: string;
},): Promise<GitAnswer> {
  return await runProgram({
    ...request,
    captureStdout: true,
  },);
}

/**
 Runs the linter, prints the findings it wrote, and keeps the code of a start that never happened for the arm that decides
 what to do about it.

 Its standard output is kept rather than passed through, because the step reads every finding to decide its own status, and
 it is then written to the step's own output as the linter wrote it: the log holds the findings themselves, unchanged and
 in the linter's order, before the lines that count them.

 @param request - the program, its arguments and the checkout

 @returns its status, everything the linter wrote to standard output, and the error code of a start that ended before the
   linter ran

 @example
 ```ts
 await lintedProgram({ file: 'monochromatic-lint', args: [file], cwd });
 ```
 */
async function lintedProgram(request: {
  readonly file: string;
  readonly args: readonly string[];
  readonly cwd: string;
},): Promise<LintAnswer> {
  /**
   What the linter left.
   */
  const outcome = await runProgram({
    ...request,
    captureStdout: true,
    reportStartFailure: false,
  },);
  /**
   What the linter wrote to standard output, which is the JSONL the step reads and prints.
   */
  const { stdout } = outcome;
  if (stdout !== '') {
    /**
     Whether the linter's output already ends with a line break, so the step's own lines start on a line of their own.
     */
    const endsWithBreak = stdout.endsWith('\n',);
    process.stdout
      .write(endsWithBreak ? stdout : `${stdout}\n`,);
  }
  return {
    status: outcome.status,
    stdout,
    ...(outcome.startErrorCode === undefined ? {} : { startErrorCode: outcome.startErrorCode, }),
  };
}

/**
 Decides what the linter's run means, and names the exemptions even when its output cannot be read.

 @param outcome - what the linter left

 @returns what the check decided

 @throws {@link LintOutputError} When the linter's output cannot be read as findings, after the exemptions are named

 @example
 ```ts
 const judgement = judgementFor({ outcome });
 ```
 */
function judgementFor({ outcome, }: { readonly outcome: LintAnswer; },): LintJudgement {
  try {
    return judgementOf({
      linterStatus: outcome.status,
      findings: findingsOf({ text: outcome.stdout, },),
    },);
  }
  catch (error) {
    if (!(error instanceof LintOutputError)) throw error;
    // A run whose output cannot be read absorbed no finding this step can count, and the error says why it failed.
    saidNothingAbsorbed();
    throw error;
  }
}

/**
 Says what the check decided, line by line, and answers its status.

 @param judgement - what the check decided, from the linter's findings or from a range that started no linter

 @returns the status the step ends with

 @example
 ```ts
 const status = saidStatusOf({ judgement });
 ```
 */
function saidStatusOf({ judgement, }: { readonly judgement: LintJudgement; },): number {
  for (const line of judgement.lines) say(line,);
  for (const line of judgement.errorLines) sayOnStandardError(line,);
  return judgement.status;
}

/**
 Says what each family absorbed when no finding was read at all, which every failure before a judgement answers.

 @example
 ```ts
 saidNothingAbsorbed();
 ```
 */
function saidNothingAbsorbed(): void {
  /**
   The counts of a run that read no finding: none for each family.
   */
  const absorbedCounts = LINT_EXEMPTIONS.map(function none() {
    return 0;
  },);
  for (const line of exemptionLinesOf({ absorbedCounts, },)) say(line,);
}

/**
 Decides the step's status from the findings the linter printed and the status it ended with, and says what that means.

 The linter's own status never decides this step: a finding the project has decided to carry would then turn a commit red
 (`ci-push-checks-lint-exemptions.ts`). What still decides it is a run whose findings cannot be read, which throws
 `LintOutputError` from `ci-push-checks-lint-exemptions.ts` to the step's own handler and ends it with status 1, and a start that never happened, which the
 arms above answer themselves.

 @param outcome - what the linter left

 @returns the status the step ends with

 @example
 ```ts
 const status = judgedStatusOf({ outcome });
 ```
 */
function judgedStatusOf({ outcome, }: { readonly outcome: LintAnswer; },): number {
  return saidStatusOf({ judgement: judgementFor({ outcome, },), },);
}

//endregion The step
