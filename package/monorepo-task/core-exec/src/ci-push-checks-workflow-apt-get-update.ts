/**
 The apt-get update check of the push-checks lint step: it prints the `::error::` lines for a plain `apt-get update` in
 a workflow's or composite action's run step, and names what to write instead.

 The judging of one workflow or action text is in `ci-push-checks-workflow-apt-get-update-parse.ts`. The Ubuntu runner
 images carry package-list files of other vendors in `/etc/apt/sources.list.d`. `packages.microsoft.com` answered 403
 at `apt-get update` from 2026-12-12 to 2026-12-16 and failed jobs that installed nothing from it
 (`doc/audit/tests-red-now-and-then-on-github-2026-12-25.md`). A run step therefore writes
 `node package/monorepo-task/core-exec/src/apt-get-update-for-ubuntu-package-lists.ts` in place of a plain
 `sudo apt-get update`, or passes both `--option Dir::Etc::sourcelist=/etc/apt/sources.list.d/ubuntu.sources` and
 `--option Dir::Etc::sourceparts=-`. The program and those options live in
 `apt-get-update-arguments-for-ubuntu-package-lists.ts`, so the words have one source.

 @module
 */

import {
  APT_GET_UPDATE_FOR_UBUNTU_PACKAGE_LISTS_COMMAND,
  UBUNTU_PACKAGE_LISTS_FILE,
} from './apt-get-update-arguments-for-ubuntu-package-lists.ts';
import {
  type WorkflowAptUpdateViolation,
  workflowAptUpdateViolationsOf,
} from './ci-push-checks-workflow-apt-get-update-parse.ts';
import type {
  WorkflowTextReader,
} from './ci-push-checks-workflow-permissions.ts';

export type {
  WorkflowAptUpdateViolation,
} from './ci-push-checks-workflow-apt-get-update-parse.ts';

export {
  isWorkflowAptUpdatePath,
  workflowAptUpdateViolationsOf,
} from './ci-push-checks-workflow-apt-get-update-parse.ts';

//region The names the check uses

/**
 The decision record every failure names.
 */
export const WORKFLOW_APT_GET_UPDATE_RECORD = 'doc/audit/tests-red-now-and-then-on-github-2026-12-25.md';

/**
 The option that points APT at Ubuntu's own package-list file.
 */
const UBUNTU_SOURCELIST_OPTION = `Dir::Etc::sourcelist=${UBUNTU_PACKAGE_LISTS_FILE}`;

/**
 The option that stops APT reading `/etc/apt/sources.list.d` as a folder of sources.
 */
const SOURCEPARTS_OFF_OPTION = 'Dir::Etc::sourceparts=-';

//endregion The names the check uses

//region Printing the lines

/**
 The fix every failure names.

 @returns the sentence naming the program or the options to write instead
 */
function fixAdvice(): string {
  return `write ${APT_GET_UPDATE_FOR_UBUNTU_PACKAGE_LISTS_COMMAND} instead, or pass --option ${UBUNTU_SOURCELIST_OPTION} and --option ${SOURCEPARTS_OFF_OPTION} to apt-get update`;
}

/**
 The `::error::` line one violation prints, naming the file, the offending line and what to write instead.

 @param violation - the violation to name

 @returns the line

 @example
 ```ts
 workflowAptUpdateViolationLineOf({ violation });
 ```
 */
export function workflowAptUpdateViolationLineOf({
  violation,
}: {
  readonly violation: WorkflowAptUpdateViolation;
},): string {
  if ('unreadable' in violation) {
    return `::error::${violation.path}: could not be read to check that apt-get update asks only Ubuntu's own package lists: ${violation.unreadable}; ${fixAdvice()}; ${WORKFLOW_APT_GET_UPDATE_RECORD} records packages.microsoft.com answering 403 at apt-get update on the runner`;
  }
  return `::error::${violation.path}: a run step calls apt-get update without asking only Ubuntu's own package lists (${violation.line}); ${fixAdvice()}; ${WORKFLOW_APT_GET_UPDATE_RECORD} records packages.microsoft.com answering 403 at apt-get update on the runner`;
}

/**
 The lines every violation of one workflow or action prints.

 @param violations - the violations to print

 @returns one line per violation

 @example
 ```ts
 workflowAptUpdateViolationLinesOf({ violations });
 ```
 */
export function workflowAptUpdateViolationLinesOf({
  violations,
}: {
  readonly violations: readonly WorkflowAptUpdateViolation[];
},): readonly string[] {
  return violations.map(function lineOf(violation: WorkflowAptUpdateViolation,): string {
    return workflowAptUpdateViolationLineOf({ violation, },);
  },);
}

//endregion Printing the lines

//region Running the check

/**
 The `::error::` lines the apt-get update check prints for the given workflow and action files.

 @param paths - the workflow and action files to read and check

 @param cwd - the checkout root

 @param readWorkflow - what reads one file's text

 @returns one line per violation or unreadable file

 @example
 ```ts
 const lines = await workflowAptUpdateLinesOf({ paths, cwd, readWorkflow: readWorkflowTextOf });
 ```
 */
export async function workflowAptUpdateLinesOf({
  paths,
  cwd,
  readWorkflow,
}: {
  readonly paths: readonly string[];
  readonly cwd: string;
  readonly readWorkflow: WorkflowTextReader;
},): Promise<readonly string[]> {
  /**
   The lines each file printed, one array per file.
   */
  const perFile = await Promise.all(paths.map(async function linesOfPath(path: string,): Promise<readonly string[]> {
    try {
      /**
       The workflow or action file's text.
       */
      const text = await readWorkflow({
        cwd,
        path,
      },);
      /**
       The violations this file holds.
       */
      const violations = workflowAptUpdateViolationsOf({
        path,
        text,
      },);
      return workflowAptUpdateViolationLinesOf({ violations, },);
    }
    catch (error) {
      return [`::error::${path}: could not be read to check that apt-get update asks only Ubuntu's own package lists: ${String(error,)}; ${fixAdvice()}; ${WORKFLOW_APT_GET_UPDATE_RECORD} records packages.microsoft.com answering 403 at apt-get update on the runner`,];
    }
  },),);
  return perFile.flat();
}

//endregion Running the check
