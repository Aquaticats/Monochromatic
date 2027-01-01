#!/usr/bin/env node

/**
 The lint check of `.github/workflows/push-checks.yml`: the repository linter over the static files of the check's range,
 or over the whole tree when the range changes what the linter reports on unchanged files, then zizmor over `.github/` when
 the range changed something there.

 The selection, the Git read and the linter call are `ci-push-checks-lint-files.ts` beside this file; this entry reads the
 plan's `SINCE` value, which the workflow gives the step as an environment variable, and turns the selection's status into
 the step's. Imports only `node:` modules and sibling files that do, because the job runs it with the runner's Node.

 @example
 ```bash
 SINCE=whole-tree node package/monorepo-task/core-exec/src/ci-push-checks-lint-changed.ts
 ```
 */

import { lintChangedFiles, } from './ci-push-checks-lint-files.ts';
import {
  LINT_CHANGED_FILES_ONLY,
  WHOLE_TREE_START,
} from './ci-push-checks-types.ts';
import { checkWorkflowSecurity, } from './ci-push-checks-workflow-security.ts';
import {
  runStep,
  StepExitError
} from './github-actions-step-support.ts';

/**
 Runs the lint check for this step.

 @throws {@link StepExitError} With the linter's own status when it found something, and with 1 when Git could not list
   the files

 @example
 ```ts
 await runLintCheck();
 ```
 */
async function runLintCheck(): Promise<void> {
  /**
   The check chooser's own range value for the lint check, which it always writes.
   */
  const since = process.env
    .SINCE
    ?? WHOLE_TREE_START;
  /**
   The status the lint ended with.
   */
  const status = await lintChangedFiles({
    since,
    cwd: process.cwd(),
    changedFilesOnly: process.env[LINT_CHANGED_FILES_ONLY] !== undefined,
  },);
  /**
   The status the security check of the workflows ended with, asked whatever the lint found so that one red hides no other.
   */
  const securityStatus = await checkWorkflowSecurity({
    since,
    cwd: process.cwd(),
  },);
  if (status !== 0) throw new StepExitError(status,);
  if (securityStatus !== 0) throw new StepExitError(securityStatus,);
}

await runStep(runLintCheck,);
