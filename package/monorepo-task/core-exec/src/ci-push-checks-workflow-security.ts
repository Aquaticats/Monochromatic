/**
 The security check of the workflows, run by the lint step of `.github/workflows/push-checks.yml`: zizmor over
 `.github/`, when a push changed something there or the whole tree is checked.

 It reads the whole folder and not only the changed file, because one file decides what another may do: a composite action
 runs with the rights of every job that starts it. It fails from medium severity on: a token left in a checkout, an
 action named by a tag, an expression inside a script, write access for a whole workflow. A line that must stay carries
 zizmor's own `# zizmor: ignore[<audit>]` with the reason beside it, so the excuse stands where the finding would.

 zizmor is the program `chromapm.lock.json` names. It runs offline: its online audits ask GitHub about every action,
 which is slower and fails when GitHub does.

 @module
 */

import {
  type GitRunner,
  staticFilesOf,
} from './ci-push-checks-lint-selection.ts';
import { WHOLE_TREE_START, } from './ci-push-checks-types.ts';
import {
  runProgram,
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';

/**
 The program that reads the workflows.
 */
export const WORKFLOW_SECURITY_PROGRAM = 'zizmor';

/**
 The folder the check reads, which holds the workflows and the composite actions.
 */
export const WORKFLOW_SECURITY_FOLDER = '.github/';

/**
 The words the program is started with.
 */
export const WORKFLOW_SECURITY_ARGUMENTS: readonly string[] = [
  '--offline',
  '--no-progress',
  '--min-severity',
  'medium',
  '--format',
  'github',
  WORKFLOW_SECURITY_FOLDER,
];

/**
 Runs the program and answers its status.

 Injection is how a case drives the check without zizmor.
 */
export type WorkflowSecurityRunner = (request: {
  readonly file: string;
  readonly args: readonly string[];
  readonly cwd: string;
}) => Promise<{ readonly status: number; }>;

/**
 Checks the workflows when this range changed one of them.

 @param since - the commit the range starts at, or {@link WHOLE_TREE_START}

 @param cwd - the checkout

 @param runGit - what runs the `git` that lists the range

 @param runSecurity - what runs zizmor

 @returns 0 when nothing was to check or nothing was found, otherwise the program's own status

 @throws {@link LintSelectionError} When Git cannot list the range

 @example
 ```ts
 const status = await checkWorkflowSecurity({ since: 'whole-tree', cwd: process.cwd() });
 ```
 */
export async function checkWorkflowSecurity({
  since,
  cwd,
  runGit = capturedProgram,
  runSecurity = runProgram,
}: {
  readonly since: string;
  readonly cwd: string;
  readonly runGit?: GitRunner;
  readonly runSecurity?: WorkflowSecurityRunner;
},): Promise<number> {
  if (since !== WHOLE_TREE_START) {
    /**
     The files of the range a static check reads.
     */
    const files = await staticFilesOf({
      since,
      cwd,
      run: runGit,
    },);
    /**
     The ones among them this check is about.
     */
    const own = files.filter(function isUnderGithub(path: string,): boolean {
      return path.startsWith(WORKFLOW_SECURITY_FOLDER,);
    },);
    if (own.length === 0) {
      say(`No changed workflow or action, so ${WORKFLOW_SECURITY_PROGRAM} was not started`,);
      return 0;
    }
  }
  /**
   What the program left.
   */
  const { status, } = await runSecurity({
    file: WORKFLOW_SECURITY_PROGRAM,
    args: WORKFLOW_SECURITY_ARGUMENTS,
    cwd,
  },);
  if (status === 0) {
    say(`${WORKFLOW_SECURITY_PROGRAM} found nothing of medium severity or above in ${WORKFLOW_SECURITY_FOLDER}`,);
    return status;
  }
  sayOnStandardError(
    `::error::${WORKFLOW_SECURITY_PROGRAM} ended with status ${String(status,)}. See it here with: ${WORKFLOW_SECURITY_PROGRAM} --offline --min-severity medium ${WORKFLOW_SECURITY_FOLDER}`,
  );
  return status;
}

/**
 Runs one program with its standard output kept, which is how the `git` read answers.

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
},): Promise<{
  readonly status: number;
  readonly stdout: string;
}> {
  return await runProgram({
    ...request,
    captureStdout: true,
  },);
}
