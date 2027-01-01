/**
 The lint check of `.github/workflows/push-checks.yml`: the repository linter over the files of the check's range that the
 linter reads as static text, which are the Markdown, Rust and workflow files.

 The replaced `advisory-core.yml` selected those files in a step of shell whose pathspec words could be read back out of
 the workflow. This program holds the same selection, in one place a case can drive, because a new workflow file's step
 budget is two code lines and no shell construct.

 The range comes from the plan, which gives it as a commit or as `whole-tree`: a commit diffs from itself to the head, and
 `whole-tree` lints the whole checkout, which is what a manual dispatch and the daily run ask for.

 A range that changed what the linter reports on files it did not change (a configuration, a file a configuration names,
 the check's own programs or the linter's release) is linted as the whole tree, so the push that changes a rule reports
 what it now finds (`ci-push-checks-lint-rule-changes.ts`).

 Two things keep a long range from ending the step, and both come before the linter's own findings:

 - The whole tree is linted with no path argument, so the linter walks the checkout and applies its own configuration's
   ignore sources, and no list of paths is built at all. The games are named as left out, because the quick checks before
   `main` run this in a person's checkout, which holds them, and GitHub's does not.
 - The linter is started by name, as the drift checks start `file-enforcer`, with each path in its own argument.
   The old task runners joined the paths into one string. The kernel refuses one argument
   longer than its own limit, and a whole-tree range of this checkout on 2026-12-06 was 11,914 paths and 814,151 bytes,
   which ended run 47677572586 on `Error: spawn E2BIG`
   (`doc/troubleshooting/`, the forwarded-path page the package README names). Started directly, each path is an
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
  isWorkflowAptUpdatePath,
  workflowAptUpdateLinesOf,
} from './ci-push-checks-workflow-apt-get-update.ts';
import {
  isWorkflowPermissionsPath,
  readWorkflowTextOf,
  workflowPermissionLinesOf,
  type WorkflowTextReader,
} from './ci-push-checks-workflow-permissions.ts';
import { findingsOf, } from './ci-push-checks-lint-findings.ts';
import {
  judgementOf,
  type LintJudgement,
} from './ci-push-checks-lint-judgement.ts';
import {
  listedPathsOf as listedPathsOfSelection,
  LintSelectionError as LintSelectionErrorShape,
  staticCoverageOf as staticCoverageOfSelection,
  staticFilesOf as staticFilesOfSelection,
  staticListingOf as staticListingOfSelection,
  STATIC_PATHSPECS as STATIC_PATHSPECS_SELLECTION,
  type GitAnswer as GitAnswerShape,
  type GitRunner as GitRunnerShape,
  type StaticCoverage as StaticCoverageShape,
} from './ci-push-checks-lint-selection.ts';
import { ruleChangesOf, } from './ci-push-checks-lint-rule-changes.ts';
import { GAME_FILES_GLOB, } from './ci-repository-paths.ts';

export {
  staticCoverageOf,
  staticFilesOf,
  STATIC_PATHSPECS,
  listedPathsOf,
} from './ci-push-checks-lint-selection.ts';

/**
 The exit status one program the selection runs answered.
 */
export type GitAnswer = GitAnswerShape;

/**
 What runs one program for the selection.
 */
export type GitRunner = GitRunnerShape;

/**
 What the whole-tree lint covers beside what the check's pathspecs name.
 */
export type StaticCoverage = StaticCoverageShape;

/**
 The error a selection raises when Git cannot answer.
 */
export const LintSelectionError: typeof LintSelectionErrorShape = LintSelectionErrorShape;

//region The step

/**
 The line that says why an ordinary range is linted as the whole tree.

 @param changes - what the range changed about the linter, in words

 @returns the line

 @example
 ```ts
 const line = ruleChangesLineOf({ changes: ['monochromatic-lint.config.jsonc'] });
 ```
 */
function ruleChangesLineOf({ changes, }: { readonly changes: readonly string[]; },): string {
  return `The range changes what the linter reports on files it does not change (${changes.join('; ',)}), so this step lints the whole tree`;
}

/**
 The line that says what a lint of the changed files alone leaves to GitHub.

 @param changes - what the range changed about the linter, in words

 @returns the line

 @example
 ```ts
 const line = changedFilesOnlyLineOf({ changes: ['monochromatic-lint.config.jsonc'] });
 ```
 */
function changedFilesOnlyLineOf({ changes, }: { readonly changes: readonly string[]; },): string {
  return `The range changes what the linter reports on files it does not change (${changes.join('; ',)}); this step lints the changed files alone, and the run GitHub starts for the push to main lints the whole tree`;
}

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
  const listing = await staticListingOfSelection({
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
   The workflow and action files the whole-tree apt-get update check reads.
   */
  const aptUpdatePaths = [...new Set([
    ...listing.tracked,
    ...listing.untracked,
  ],),]
    .filter(function isWorkflowOrAction(path: string,): boolean {
      return isWorkflowAptUpdatePath({ path, },) && (!ignored.has(path,));
    },);
  /**
   The apt-get update lines this whole-tree run prints.
   */
  const aptUpdateLines = await workflowAptUpdateLinesOf({
    paths: aptUpdatePaths,
    cwd,
    readWorkflow,
  },);
  for (const line of aptUpdateLines) sayOnStandardError(line,);
  /**
   What the linter left.
   */
  const outcome = await runLinter({
    file: LINTER_PROGRAM,
    args: [
      '--ignore-pattern',
      GAME_FILES_GLOB,
    ],
    cwd,
  },);
  if (outcome.startErrorCode !== undefined) {
    sayOnStandardError(startFailureLineOf({ code: outcome.startErrorCode, },),);
    return outcome.status;
  }
  /**
   The status the linter's findings decide.
   */
  const status = judgedStatusOf({ outcome, },);
  return ((permissionLines.length > 0) || (aptUpdateLines.length > 0)) && (status === 0) ? 1 : status;
}

/**
 Runs the linter over the files of this check's range, or over the whole tree when the range is the whole tree, when it
 changes what the linter reports on unchanged files, or when its paths cannot be carried in one call.

 @param since - the check chooser's own range value for this check

 @param cwd - the checkout

 @param changedFilesOnly - whether a range that changes the linter is still linted as its changed files alone, which the
   quick checks before `main` ask for because GitHub lints the whole tree after the push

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
  changedFilesOnly = false,
  runGit = capturedProgram,
  runLinter = lintedProgram,
  readWorkflow = readWorkflowTextOf,
}: {
  readonly since: string;
  readonly cwd: string;
  readonly changedFilesOnly?: boolean;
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
   What the range changed about the linter itself.
   */
  const changes = await ruleChangesOf({
    since,
    cwd,
    run: runGit,
  },);
  if (changedFilesOnly && (changes.length > 0))
    say(changedFilesOnlyLineOf({ changes, },),);
  else if (changes.length > 0) {
    say(ruleChangesLineOf({ changes, },),);
    return await lintWholeTree({
      cwd,
      runGit,
      runLinter,
      readWorkflow,
    },);
  }
  /**
   The files of the range the linter reads.
   */
  const files = await staticFilesOfSelection({
    since,
    cwd,
    run: runGit,
  },);
  if (files.length === 0) {
    say('No changed static files',);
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
    /**
     The workflow and action files this range changes, which the apt-get update check reads.
     */
    const aptUpdatePaths = files.filter(function isWorkflowOrAction(path: string,): boolean {
      return isWorkflowAptUpdatePath({ path, },);
    },);
    /**
     The apt-get update lines this range prints.
     */
    const aptUpdateLines = await workflowAptUpdateLinesOf({
      paths: aptUpdatePaths,
      cwd,
      readWorkflow,
    },);
    for (const line of aptUpdateLines) sayOnStandardError(line,);
    return ((permissionLines.length > 0) || (aptUpdateLines.length > 0)) && (status === 0) ? 1 : status;
  }
  if (outcome.startErrorCode !== ARGUMENT_LIST_REFUSED) {
    sayOnStandardError(startFailureLineOf({ code: outcome.startErrorCode, },),);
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
 Decides what the linter's run means from the findings it printed and the status it ended with.

 @param outcome - what the linter left

 @returns what the check decided

 @throws LintOutputError When the linter's output cannot be read as findings

 @example
 ```ts
 const judgement = judgementFor({ outcome });
 ```
 */
function judgementFor({ outcome, }: { readonly outcome: LintAnswer; },): LintJudgement {
  return judgementOf({
    linterStatus: outcome.status,
    findings: findingsOf({ text: outcome.stdout, },),
  },);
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
 Decides the step's status from the findings the linter printed and the status it ended with, and says what that means.

 The judgement decides the status: a run with any error finding fails even when the linter gave no error status, and a run
 whose findings cannot be read throws `LintOutputError` to the step's own handler and ends it with status 1. A start that
 never happened is answered by the arms above.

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
