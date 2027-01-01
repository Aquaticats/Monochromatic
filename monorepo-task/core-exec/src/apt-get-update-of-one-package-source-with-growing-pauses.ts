/**
 Asks the package lists of one APT source again with growing pauses, for the servers beside Ubuntu's own that a workflow
 step installs from: the archive Git's site names and Mozilla's repository.

 Only the named source file is read, so another vendor's server cannot fail the step. `--error-on=any` makes APT end with
 a failure where it otherwise prints a warning, keeps the old lists and ends with success, as it did for a 503 answer.

 Imports only `node:` modules and sibling files that do, because the prepare-runner step runs with the runner's Node.

 @module
 */

import {
  failWith,
  type ProgramResult,
  runProgram,
} from './github-actions-step-support.ts';
import { loadDownloadRetry, } from './load-download-retry.ts';

//region How long is asked again

/**
 How long the retry pauses last and how large their total may grow.

 @example
 ```ts
 const retry = { firstWaitMilliseconds: 10, maximumTotalWaitMilliseconds: 100 };
 ```
 */
export type AptSourceUpdateRetryOptions = {
  /**
   Milliseconds the first pause lasts.
   */
  readonly firstWaitMilliseconds: number;
  /**
   Longest total of all pauses together, in milliseconds.
   */
  readonly maximumTotalWaitMilliseconds: number;
  /**
   Factor each pause grows by, 2 by default.
   */
  readonly growthFactor?: number;
};

/**
 The pauses a step takes when it names none: 2, 4, 8, 16 and 32 seconds, inside a bound of two minutes.

 Git's archive answered 503 for the seconds of APT's three quick tries in run 52330877565 (2026-12-28), and how long the
 outage lasted is unknown. Mozilla's server gave a list that did not fit its own index while it took a release in ("File
 has unexpected size", "Mirror sync in progress?", run 52993568056 of 2026-12-31). The Rust tests job has a 90-minute time
 limit and its longest measured leg took about 31 minutes, so two minutes leave well over half the limit for the leg's
 tests while covering an outage far longer than the observed seconds.
 */
export const APT_SOURCE_UPDATE_RETRY: AptSourceUpdateRetryOptions = {
  firstWaitMilliseconds: 2_000,
  maximumTotalWaitMilliseconds: 120_000,
};

/**
 Milliseconds in one second, for the bound written as seconds in the error message.
 */
const MILLISECONDS_PER_SECOND = 1_000;

//endregion How long is asked again

//region What APT answered

/**
 One failed `apt-get update` run, carrying what APT printed.
 */
class AptUpdateFailureError extends Error {
  /**
   What APT left behind.
   */
  readonly result: ProgramResult;

  /**
   Creates the failure.

   @param result - What the `apt-get update` run left
   */
  constructor(result: ProgramResult,) {
    super(`apt-get update ended with status ${String(result.status,)}`,);
    this.name = 'AptUpdateFailureError';
    this.result = result;
  }
}

/**
 What APT printed on one failed `apt-get update`, on one line for the step's error annotation.

 @param result - What the run left

 @returns The combined standard output and error, trimmed and joined with ` | `

 @example
 ```ts
 const answer = aptAnswerOf(result);
 ```
 */
export function aptAnswerOf(result: ProgramResult,): string {
  /**
   Both streams joined, split into lines.
   */
  const lines = [
    result.stdout,
    result.stderr,
  ]
    .join('\n',)
    .split('\n',);
  return lines
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .filter(function nonEmpty(line: string,): boolean {
      return line !== '';
    },)
    .join(' | ',);
}

//endregion What APT answered

//region Asking

/**
 Updates the package lists of one APT source, asks again with growing pauses when that fails, and ends red naming the
 server and its answer when every attempt inside the pause bound fails.

 @param work - Folder to run APT in

 @param sourceFile - The file below `/etc/apt/sources.list.d` that names the source

 @param repositoryUrl - Address of the server, for the message

 @param whatItDoesNotProve - What a reader could wrongly conclude from the failure, for the end of the message

 @param retry - Pause schedule

 @throws {@link StepExitError} When the lists still could not be fetched after the retry bound

 @example
 ```ts
 await updatePackageListsOfOneSource({ work, sourceFile, repositoryUrl, whatItDoesNotProve, retry });
 ```
 */
export async function updatePackageListsOfOneSource({
  work,
  sourceFile,
  repositoryUrl,
  whatItDoesNotProve,
  retry,
}: {
  readonly work: string;
  readonly sourceFile: string;
  readonly repositoryUrl: string;
  readonly whatItDoesNotProve: string;
  readonly retry: AptSourceUpdateRetryOptions;
},): Promise<void> {
  /**
   The retry helper from the shared download policy.
   */
  const { retryWithGrowingWaits, } = await loadDownloadRetry();
  /**
   How many `apt-get update` attempts were started.
   */
  const progress = { attempts: 0, };
  try {
    await retryWithGrowingWaits({
      ...retry,
      operation: async function ask(attempt: number,) {
        progress.attempts = attempt + 1;
        /**
         What this `apt-get update` run left.
         */
        const result = await runProgram({
          file: 'sudo',
          args: [
            'apt-get',
            '--option',
            `Dir::Etc::sourcelist=${sourceFile}`,
            '--option',
            'Dir::Etc::sourceparts=-',
            '--option',
            'APT::Get::List-Cleanup=0',
            '--option',
            'Acquire::Retries=3',
            '--error-on=any',
            'update',
          ],
          captureStdout: true,
          captureStderr: true,
          echoCaptured: true,
          cwd: work,
        },);
        if (result.status !== 0) throw new AptUpdateFailureError(result,);
      },
    },);
  }
  catch (error) {
    if (!(error instanceof AptUpdateFailureError)) throw error;
    /**
     The pause bound as seconds for the message.
     */
    const seconds = String(retry.maximumTotalWaitMilliseconds / MILLISECONDS_PER_SECOND,);
    /**
     What the last failed attempt left.
     */
    const failed = error.result;
    /**
     What APT printed on the last failed attempt.
     */
    const answer = aptAnswerOf(failed,);
    /**
     The exit status of the last failed attempt.
     */
    const status = String(failed.status,);
    failWith({
      message: `::error::The package index at ${repositoryUrl} could not be fetched after ${String(progress.attempts,)} apt-get update attempts within ${seconds} seconds of retry pauses; apt-get ended with status ${status} and said: ${answer}. This was a failed index fetch, not proof ${whatItDoesNotProve}.`,
      status: 1,
    },);
  }
}

//endregion Asking
