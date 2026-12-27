#!/usr/bin/env node

/**
 The forbidden-strings CI scan: the five steps of `.github/workflows/forbidden-strings.yml` that composed the deny-list, picked
 the scan scope, scan the changed files, list the links and gitlinks a content scan cannot inspect, and scan them under
 their own names. `.github/workflows/push-checks.yml` runs the program as one step since 2026-12-06, the day it replaced
 that workflow.

 The program keeps what those steps did, in their order and with their log lines. The runner skips a step after one fails
 unless the step declares a status check, and keeps the status of the step that failed first, so this program runs the same
 list of steps under the same rule: the two link steps carry `if: ${{ !cancelled() }}` in the workflow and therefore still
 run after a failing file scan, which is how one run reports both a regular file's finding and a link's.

 The deny-list holds the repository secret's bytes, so it is deleted before the step ends, whatever the scan found.
 Otherwise the program asks Git and the scanner and nothing else: the event, the commit, the branch and the repository come
 from the variables GitHub gives every step.

 Imports only `node:` modules and the sibling step-program support, because the workflow runs it right after checkout,
 before any dependency is installed, with the runner's own Node. Node runs this TypeScript file directly, so the checked-in
 file is the deployed artifact.

 Environment it reads: `RUNNER_TEMP`, `GITHUB_EVENT_NAME`, `GITHUB_SHA`, `GITHUB_REF_NAME`, `GITHUB_REPOSITORY`, and
 `FORBIDDEN_STRINGS_LIST` (the optional repository secret the composed deny-list carries).

 @example
 ```bash
 node package/monorepo-task/core-exec/src/forbidden-strings-cli-scan.ts
 ```
 @module
 */

import {
  requiredEnvironment,
  runStep,
  say,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  ghRunListCandidateSource,
  RECORDED_BASELINE_VARIABLE,
  recordedBaselineCandidateSource,
  type BaselineCandidateSource,
} from './forbidden-strings-scan-baseline.ts';
import { scanChangedFiles, } from './forbidden-strings-scan-changed-files.ts';
import {
  composeRulesFile,
  removeRulesFile,
  SHARED_APPENDIX_PATH,
} from './forbidden-strings-scan-rules-file.ts';
import {
  scanLinkAndGitlinkEntries,
  writeLinkAndGitlinkList,
} from './forbidden-strings-scan-links.ts';
import { selectScanScope, } from './forbidden-strings-scan-scope.ts';
import {
  scanStateFiles,
  type ScanStateFiles,
} from './forbidden-strings-scan-state-files.ts';

/**
 Status a step ends with when it fails without a program's own status to report.
 */
const STEP_FAILED_STATUS = 1;

/**
 One step of the scan: its work, and whether it runs after an earlier step of the same run failed.

 The workflow declares the check on the step itself, `if: ${{ !cancelled() }}` for the two link steps, and the runner
 then runs them after a failure but not after a cancellation; the list below carries the same answer per step.
 */
type ScanStep = {
  /**
   The heading the workflow gives this step, which a failure names in its message.
   */
  readonly name: string;
  /**
   Whether this step runs after an earlier step of the run failed.
   */
  readonly runsAfterFailure: boolean;
  /**
   The step's work.
   */
  readonly run: () => Promise<number>;
};

/**
 One run's environment and state files, which every step reads.
 */
type ScanRun = {
  /**
   The files this run reads and writes under the runner's temporary folder.
   */
  readonly files: ScanStateFiles;
  /**
   The checkout, which is where the program was started.
   */
  readonly cwd: string;
  /**
   The event GitHub reported.
   */
  readonly eventName: string;
  /**
   This run's own commit.
   */
  readonly head: string;
  /**
   The branch this run is for.
   */
  readonly branch: string;
  /**
   The repository, as `owner/name`.
   */
  readonly repository: string;
  /**
   The `FORBIDDEN_STRINGS_LIST` secret, empty when the repository configures none.
   */
  readonly secret: string;
};

/**
 The plan's answer the workflow hands this scan, or an empty string when it was started without one.

 @returns The commit the scan's own record last passed at, or `whole-tree`, or nothing when the step set neither

 @example
 ```ts
 const answer = baselineVariable();
 ```
 */
function baselineVariable(): string {
  return process.env[RECORDED_BASELINE_VARIABLE] ?? '';
}

/**
 Reads one run's environment, ending the step with a message naming any variable it cannot work without.

 @returns The environment, and the state files it names

 @throws {@link StepExitError} When a required variable is not set

 @example
 ```ts
 const run = readScanRun();
 ```
 */
function readScanRun(): ScanRun {
  /**
   The runner's temporary folder, which holds every file the steps pass to each other.
   */
  const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
  return {
    files: scanStateFiles({ runnerTemp, },),
    cwd: process.cwd(),
    eventName: requiredEnvironment('GITHUB_EVENT_NAME',),
    head: requiredEnvironment('GITHUB_SHA',),
    branch: requiredEnvironment('GITHUB_REF_NAME',),
    repository: requiredEnvironment('GITHUB_REPOSITORY',),
    secret: process.env
      .FORBIDDEN_STRINGS_LIST
      ?? '',
  };
}

/**
 Runs one step and reports what it threw, keeping the step's own status when it named one.

 @param step - The step to run

 @returns 0, or the status the step ended with

 @example
 ```ts
 const status = await runOneStep({ step });
 ```
 */
async function runOneStep({ step, }: { readonly step: ScanStep; },): Promise<number> {
  try {
    return await step.run();
  }
  catch (error) {
    // A step that throws already said what it asked for and what answered when it named its status, so only an
    // unexpected failure is printed here; either way the step ends with that status, as `set -e` ended a shell step.
    if (error instanceof StepExitError)
      return error.status;
    sayOnStandardError(`::error::The step "${step.name}" failed: ${String(error,)}`,);
    return STEP_FAILED_STATUS;
  }
}

/**
 The scan's steps, in the order the workflow runs them.

 @param run - The run's environment and state files

 @param baselineSource - Where a push run's baseline candidates come from

 @returns The steps, each with its work

 @example
 ```ts
 const steps = scanSteps({ run, baselineSource });
 ```
 */
function scanSteps(
  {
    run,
    baselineSource,
  }: {
    readonly run: ScanRun;
    readonly baselineSource: BaselineCandidateSource;
  },
): readonly ScanStep[] {
  /**
   The arguments that open every scanner call: the baseline inside the binary, and the deny-list composed before the first
   scan read it.
   */
  const rulesArguments: readonly string[] = [
    '--builtin-rules',
    '--rules',
    run.files
      .rules,
  ];
  return [
    {
      name: 'Materialize deny-list',
      runsAfterFailure: false,
      run: async function materializeDenyList(): Promise<number> {
        /**
         What the composition says about the layers it read, which names a missing secret instead of appending nothing.
         */
        const composed = await composeRulesFile({
          appendix: SHARED_APPENDIX_PATH,
          rulesFile: run.files
            .rules,
          secret: run.secret,
        },);
        if (composed.notice !== undefined)
          say(composed.notice,);
        return 0;
      },
    },
    {
      name: 'List changed files',
      runsAfterFailure: false,
      run: async function listChangedFiles(): Promise<number> {
        return await selectScanScope({
          eventName: run.eventName,
          head: run.head,
          branch: run.branch,
          baselineSource,
          files: run.files,
          cwd: run.cwd,
        },);
      },
    },
    {
      name: 'Scan changed files',
      runsAfterFailure: false,
      run: async function scanFiles(): Promise<number> {
        return await scanChangedFiles({
          files: run.files,
          cwd: run.cwd,
          rulesArguments,
        },);
      },
    },
    {
      name: "Write each link's stored target text to a file",
      runsAfterFailure: true,
      run: async function writeLinkList(): Promise<number> {
        return await writeLinkAndGitlinkList({
          files: run.files,
          cwd: run.cwd,
        },);
      },
    },
    {
      name: "Scan each link's stored target text and each gitlink's name",
      runsAfterFailure: true,
      run: async function scanLinkList(): Promise<number> {
        return await scanLinkAndGitlinkEntries({
          files: run.files,
          cwd: run.cwd,
          rulesArguments,
        },);
      },
    },
  ];
}

/**
 Runs the scan's steps in the workflow's order and answers the status of the one that failed first.

 @param run - The run's environment and state files

 @returns The status of the first step that failed, and 0 when every step passed

 @example
 ```ts
 const status = await runScan({ run });
 ```
 */
async function runScan({ run, }: { readonly run: ScanRun; },): Promise<number> {
  /**
   Where a push run's baseline candidates come from.

   The push-checks workflow has read this scan's own record before the step runs, so its answer is the baseline and the
   step sets it: one commit, or the whole tree. A scan started outside that workflow, by hand on `main`, has no such
   answer and reads the same record itself, through the run list of the workflow that writes it.
   */
  const baselineSource: BaselineCandidateSource = baselineVariable() === ''
    ? ghRunListCandidateSource({
      repository: run.repository,
      branch: run.branch,
    },)
    : recordedBaselineCandidateSource({},);
  return await runSteps({ steps: scanSteps({
    run,
    baselineSource,
  },), },);
}

/**
 Runs the steps in the workflow's order and answers the status of the one that failed first.

 A step whose predecessor failed runs only when it declares a status check, which is the runner's own rule and the
 workflow's `if: ${{ !cancelled() }}`.

 @param steps - The steps, in the order the workflow declares them

 @returns The status of the first step that failed, and 0 when every step passed

 @example
 ```ts
 const status = await runSteps({ steps });
 ```
 */
async function runSteps({ steps, }: { readonly steps: readonly ScanStep[]; },): Promise<number> {
  return await steps.reduce(
    async function runStepAfter(
      carried: Promise<number>,
      step: ScanStep,
    ): Promise<number> {
      /**
       The status of the first step that failed, before this one runs.
       */
      const failedStatus = await carried;
      if ((failedStatus !== 0) && (!step.runsAfterFailure))
        return failedStatus;
      /**
       What this step gave the run.
       */
      const status = await runOneStep({ step, },);
      return ((status !== 0) && (failedStatus === 0)) ? status : failedStatus;
    },
    Promise.resolve(0,),
  );
}

/**
 Deletes the composed deny-list, and reports a deletion that failed.

 The file holds the repository secret's bytes, so a deletion that fails is a finding of its own: the runner's temporary
 folder would keep the secret for the rest of the job, where a later step could read it.

 @param files - The run's state files

 @returns 0 when the file is gone, 1 when it could not be removed

 @example
 ```ts
 const status = await deleteRulesFile({ files });
 ```
 */
async function deleteRulesFile({ files, }: { readonly files: ScanStateFiles; },): Promise<number> {
  try {
    await removeRulesFile({ rulesFile: files.rules, },);
    return 0;
  }
  catch (error) {
    sayOnStandardError(`::error::The composed deny-list ${files.rules} could not be deleted (${String(error,)}). It holds the repository secret's bytes, which the runner's temporary folder would keep for the rest of the job; end the job and rerun the workflow once the step can delete files again.`,);
    return STEP_FAILED_STATUS;
  }
}

/**
 Runs the whole scan: every step in the workflow's order, then the deletion of the deny-list.

 @throws {@link StepExitError} With the status of the first step that failed, or with 1 when the deny-list stayed

 @example
 ```ts
 await runForbiddenStringsScan();
 ```
 */
export async function runForbiddenStringsScan(): Promise<void> {
  /**
   The run's environment and state files.
   */
  const run = readScanRun();
  /**
   The status of the first step that failed.
   */
  const scanStatus = await runScan({ run, },);
  /**
   The status of deleting the deny-list, which the run reports even when a scan step failed.
   */
  const deletionStatus = await deleteRulesFile({ files: run.files, },);
  /**
   The status this step ends with: the first scan failure, or the deletion's.
   */
  const status = (scanStatus !== 0) ? scanStatus : deletionStatus;
  if (status !== 0)
    throw new StepExitError(status,);
}

if (import.meta.main)
  await runStep(runForbiddenStringsScan,);
