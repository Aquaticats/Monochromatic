/**
 Runs `cargo-binstall` for the workflow steps and asks a failed transfer again under the shared download retry policy.

 `cargo-binstall` 1.31.0 has no retry option: `crates/bin/src/args.rs` and `HELP.md` name none, and its downloader
 retries only reqwest timeout and connect errors and a set of HTTP statuses (`crates/binstalk-downloader/src/remote.rs:376`
 and `:422`), never the `error sending request` a broken HTTP/2 stream produced in GitHub run 52552162905, job
 162597758316. Its exit status alone does not name a failed transfer: a missing crate version or a registry checksum
 mismatch exits 76 (`Exit::Registry`, `crates/binstalk/src/errors.rs:129`), while a refused package signature warns
 `Failed to verify signature:` and, with cargo-install fallback disabled, exits 94 (`Exit::NoFallbackToCargoInstall`,
 `crates/binstalk/src/errors.rs:248`) as a failed transfer does. The words tell them apart: reqwest 0.13.5 prints
 `error sending request` (`reqwest/src/error.rs:261`, with `for url` at `:300`) and the body errors at `:262` and `:263`,
 while the other failures carry `no version matching requirement`, `Expected checksum` or `Failed to verify signature`.

 A failed transfer is asked again with `retryWithGrowingWaits` from `@monochromatic-dev/download-retry-core`, loaded by
 `load-download-retry.ts` as the neighboring step programs load it. The first pause is the shared delay in seconds, and
 the total pause bound is the geometric sum of the shared retry count with the helper's default doubling, so exactly
 `DOWNLOAD_RETRY_COUNT` retries fit. Tests hand in the wait so they do not sleep.

 The installer's streams are echoed as they arrive; before each pause a warning says that its transfer failed and that it
 is asked again, and the last failure ends the step with the installer's own words and status.

 Imports only `node:` modules and sibling files that do, because the steps run from source on the runner's Node.

 @module
 */

import { setTimeout as wait, } from 'node:timers/promises';

import {
  type ProgramResult,
  runProgram,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';
import { loadDownloadRetry, } from './load-download-retry.ts';

//region Constants

/**
 Milliseconds in one second, turning the shared policy's delay in seconds into the milliseconds the retry helper takes.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Factor each growing-wait pause grows by, the default of `retryWithGrowingWaits`.
 */
const RETRY_GROWTH_FACTOR = 2;

/**
 Exit status of `cargo-binstall` 1.31.0 for a registry lookup or crate manifest download failure (`Exit::Registry`).
 */
const BINSTALL_REGISTRY_STATUS = 76;

/**
 Exit status of `cargo-binstall` 1.31.0 when its cargo-install fallback is disabled
 (`Exit::NoFallbackToCargoInstall`).
 */
const BINSTALL_NO_FALLBACK_STATUS = 94;

/**
 Words reqwest 0.13.5 prints for a failed request (`src/error.rs:261` and `:300`), a failed response body read (`:262`) or
 a body that did not decode (`:263`).
 */
const TRANSFER_FAILURE_WORDS = [
  'error sending request for url',
  'request or response body error',
  'error decoding response body',
] as const;

//endregion Constants

//region Running cargo-binstall

/**
 What one `cargo-binstall` run takes.
 */
export type CargoBinstallRequest = {
  /**
   Installer program, found on `PATH` or a path.
   */
  readonly file: string;
  /**
   Arguments passed to the installer as they are.
   */
  readonly args: readonly string[];
  /**
   Folder the installer runs in.
   */
  readonly cwd: string;
  /**
   Environment variables added to this process's own for the installer.
   */
  readonly env?: Readonly<Record<string, string>>;
  /**
   Wait between two attempts, `node:timers/promises`'s `setTimeout` by default; tests hand in one that records and
   returns without sleeping.
   */
  readonly wait?: (milliseconds: number) => Promise<void>;
};

/**
 One attempt that failed with a transfer error and may be asked again.
 */
class RetryableCargoBinstallFailureError extends Error {
  /**
   The installer's exit status.
   */
  readonly #status: number;

  /**
   Creates the failure.

   @param status - Exit status the installer ended with
   */
  constructor(status: number,) {
    super(`cargo-binstall ended with status ${String(status,)} after a failed transfer`,);
    this.name = 'RetryableCargoBinstallFailureError';
    this.#status = status;
  }

  /**
   The installer's exit status.

   @returns The status the attempt ended with
   */
  get status(): number {
    return this.#status;
  }
}

/**
 Whether an installer run failed because its transfer broke off, rather than because of a missing version, a wrong
 checksum or a refused signature.

 @param result - What one installer attempt left

 @returns True when the status and words identify a failed transfer

 @example
 ```ts
 const retry = isRetryableTransferFailure({ result, });
 ```
 */
function isRetryableTransferFailure(
  {
    result,
  }: {
    readonly result: ProgramResult;
  },
): boolean {
  if ((result.status !== BINSTALL_REGISTRY_STATUS) && (result.status !== BINSTALL_NO_FALLBACK_STATUS))
    return false;
  /**
   Both streams the installer wrote.
   */
  const output = `${result.stdout}\n${result.stderr}`;
  return TRANSFER_FAILURE_WORDS.some(function present(words: string,): boolean {
    return output.includes(words,);
  },);
}

/**
 Runs `cargo-binstall` and asks again after a failed transfer, under the shared download retry policy.

 @param file - Installer program, found on `PATH` or a path

 @param args - Arguments passed to the installer

 @param cwd - Folder the installer runs in

 @param env - Environment variables added to this process's own

 @param wait - Wait between attempts, defaulting to the Node timer

 @throws {@link StepExitError} With the installer's own status when it fails for a reason that is not a failed transfer,
   or when the last attempt in the pause bound still fails

 @example
 ```ts
 await runCargoBinstall({ file: 'cargo', args: ['binstall', 'cargo-about',], cwd: process.cwd(), },);
 ```
 */
export async function runCargoBinstall(
  {
    file,
    args,
    cwd,
    env,
    wait: waitOption,
  }: CargoBinstallRequest,
): Promise<void> {
  /**
   The shared download retry policy and its growing-wait helper.
   */
  const {
    DOWNLOAD_RETRY_COUNT,
    DOWNLOAD_RETRY_DELAY_SECONDS,
    retryWithGrowingWaits,
  } = await loadDownloadRetry();
  /**
   First pause in milliseconds, from the shared policy's delay in seconds.
   */
  const firstWaitMilliseconds = DOWNLOAD_RETRY_DELAY_SECONDS * MILLISECONDS_PER_SECOND;
  /**
   Longest total pause that holds exactly the shared number of retries when each pause doubles the previous one.
   */
  const maximumTotalWaitMilliseconds = firstWaitMilliseconds
    * ((RETRY_GROWTH_FACTOR ** DOWNLOAD_RETRY_COUNT) - 1);
  /**
   Wait the attempts use, the injected one or the Node timer.
   */
  const waitBetweenAttempts = waitOption ?? wait;
  /**
   What the last failed attempt printed status wise, for the warning before the next attempt.
   */
  const progress = { lastStatus: 0, };
  try {
    /**
     What the attempt that stopped the retry loop left; status 0 is the installer's success.
     */
    const result = await retryWithGrowingWaits({
      operation: async function runAttempt(_attempt: number,): Promise<ProgramResult> {
        progress.lastStatus = 0;
        /**
         What this installer run left.
         */
        const attempt = await runProgram({
          file,
          args,
          cwd,
          ...(env === undefined ? {} : { env, }),
          captureStdout: true,
          captureStderr: true,
          // The installer's output stays visible as it arrives, as it did when the step let its streams pass through.
          echoCaptured: true,
        },);
        if (attempt.status === 0) return attempt;
        if (!isRetryableTransferFailure({ result: attempt, },)) return attempt;
        progress.lastStatus = attempt.status;
        throw new RetryableCargoBinstallFailureError(attempt.status,);
      },
      firstWaitMilliseconds,
      maximumTotalWaitMilliseconds,
      growthFactor: RETRY_GROWTH_FACTOR,
      waitImpl: async function sayWhyAndWait(milliseconds: number,): Promise<void> {
        sayOnStandardError(
          `::warning::cargo-binstall ended with status ${String(progress.lastStatus,)} after a failed transfer; asking again.`,
        );
        await waitBetweenAttempts(milliseconds,);
      },
    },);
    if (result.status !== 0)
      throw new StepExitError(result.status,);
  }
  catch (error) {
    if (error instanceof RetryableCargoBinstallFailureError)
      throw new StepExitError(error.status,);
    throw error;
  }
}

//endregion Running cargo-binstall
