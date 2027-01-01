/**
 Waiting until a fresh Google Cloud `run-commit` machine answers a trivial
 `gcloud compute ssh` command through IAP before the run streams its guest
 script.

 A fresh Compute Engine machine takes a while to boot and for IAP to register
 it: the probe measured the first successful `gcloud compute ssh --command true`
 31.335 s after the create returned
 (`package/mvm/cli/doc/what-the-google-cloud-probe-measured.md`, section `2.
 Startup`, 2026-12-19). Until then IAP answers `4047: 'Failed to lookup
 instance'` or `4003: 'failed to connect to backend'`.
*/

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { gcloudGuestAccountOf, } from './cachyos-guest.ts';
import { maskGcloudText, } from './masking.ts';
import {
  type GcloudAnswer,
  runGcloud,
} from './runner.ts';
import {
  resolveGcloudTarget,
  targetSshArgs,
  type GcloudTarget,
} from './target.ts';

//region Constants

/**
 Longest this wait polls for the machine's first SSH answer.

 The probe measured its first successful SSH 31.335 s after the create returned
 (`package/mvm/cli/doc/what-the-google-cloud-probe-measured.md`, section `2.
 Startup`), and a real default `mvm run` on 2026-12-20 answered through IAP
 31.729 s after its first attempt, 35.998 s after the machine reported ready.
 Two minutes is 3.8 times the slower measured wait, rounded from four times the
 probe's figure.
 */
export const GCLOUD_SSH_READY_TIMEOUT_MS = 120_000;

/**
 Delay between readiness polls.
 */
export const GCLOUD_SSH_READY_POLL_MS = 2_000;

/**
 Environment variable overriding {@link GCLOUD_SSH_READY_POLL_MS}, in
 milliseconds, for a caller that needs readiness probes sooner; invalid or
 non-positive values keep the default.
 */
export const GCLOUD_SSH_READY_POLL_ENV = 'MVM_GCLOUD_SSH_READY_POLL_MS';

/**
 Reads the delay between SSH readiness polls.

 @returns milliseconds from {@link GCLOUD_SSH_READY_POLL_ENV}, or
 {@link GCLOUD_SSH_READY_POLL_MS} when unset or unusable

 @example
 ```ts
 gcloudSshReadyPollMs(); // 2_000 without the variable
 ```
 */
export function gcloudSshReadyPollMs(): number {
  /**
   Whole number of milliseconds the variable holds, or NaN when it holds anything else.
   */
  const configured = Math.trunc(Number(
    process.env[GCLOUD_SSH_READY_POLL_ENV]
      ?? '',
  ),);
  return ((Number.isFinite(configured,)) && (configured > 0))
    ? configured
    : GCLOUD_SSH_READY_POLL_MS;
}

/**
 Longest one readiness `gcloud compute ssh` call may run.
 */
export const READY_PROBE_TIMEOUT_MS = 60_000;

/**
 Lower-cased substrings that mean IAP or the guest is not ready yet and the
 probe may be retried.
 */
const TRANSIENT_SSH_ERRORS: readonly string[] = [
  'failed to lookup instance',
  'failed to connect to backend',
  'connection refused',
  'connection timed out',
  'connection reset',
  'connection closed by unknown',
  'ssh: connect to host',
];

//endregion Constants

//region Waiting

/**
 Whether one abort signal has fired.

 @param signal - signal to inspect, or absent

 @returns whether it is aborted
 */
function wasAborted(signal?: AbortSignal,): boolean {
  return signal?.aborted === true;
}

/**
 Whether one failed readiness probe is a transient boot or IAP error worth
 retrying.

 @param said - lower-cased masked command words

 @returns whether the failure is transient

 @example
 ```ts
 isTransientSshFailure("error while connecting [4047: 'failed to lookup instance']"); // true
 ```
 */
export function isTransientSshFailure(said: string,): boolean {
  return TRANSIENT_SSH_ERRORS.some(function mentions(marker,) {
    return said.includes(marker,);
  },);
}

/**
 Words after the destination that make the readiness probe run `true` on the machine.

 @param destination - destination word of the SSH call

 @returns destination, separator and `true`
 */
function probeOperands(destination: string,): readonly string[] {
  return [
    destination,
    '--',
    'true',
  ];
}

/**
 Answers one readiness probe through the kept connection when one can stand, else through `gcloud compute ssh`.

 @param deadlineMs - longest the probe may run

 @param name - machine name without mvm's prefix

 @param signal - abort signal ending the probe, when any

 @param target - resolved machine and its connection facts

 @returns the probe's answer
 */
async function readinessProbeAnswer({
  deadlineMs,
  name,
  signal,
  target,
}: {
  readonly deadlineMs: number;
  readonly name: string;
  readonly signal?: AbortSignal;
  readonly target: GcloudTarget;
},): Promise<GcloudAnswer> {
  /**
   Direct kept-connection SSH call, loaded here so this module stays a leaf of the kept-connection imports.
   */
  const { runOnGcloudMachine, } = await import('./kept-ssh-connection.ts',);
  /**
   What the kept-connection SSH call answered, or that only gcloud can make the connection.
   */
  const direct = await runOnGcloudMachine({
    deadlineMs,
    forwardStdin: false,
    name,
    operands: probeOperands,
    program: 'ssh',
  },);
  if (direct.kind === 'answer')
    return direct.answer;
  return await runGcloud({
    args: [
      'compute',
      'ssh',
      `${gcloudGuestAccountOf(target.machine
        .labels,)}@${VM_PREFIX}${name}`,
      ...targetSshArgs(target,),
      '--command=true',
    ],
    deadlineMs,
    formatJson: false,
    ...(signal === undefined ? {} : { signal, }),
  },);
}

/**
 Waits until one fresh Google Cloud machine answers `true` through
 `gcloud compute ssh`, retrying transient boot and IAP errors until the
 deadline.

 @param name - machine name without mvm's prefix

 @param rl - logger the wait reports through

 @param timeoutMs - longest the wait may last

 @param pollMs - delay between probes

 @throws Error when the machine cannot be reached for a non-transient reason or the deadline passes

 @example
 ```ts
 await waitForGcloudRunCommitSsh({ name: 'wt-e1a2b3c4', rl });
 ```
 */
export async function waitForGcloudRunCommitSsh({
  name,
  pollMs = gcloudSshReadyPollMs(),
  rl,
  signal,
  timeoutMs = GCLOUD_SSH_READY_TIMEOUT_MS,
}: {
  readonly name: string;
  readonly pollMs?: number;
  readonly rl: { readonly info: (message: string,) => void; };
  readonly signal?: AbortSignal;
  readonly timeoutMs?: number;
},): Promise<void> {
  /**
   Machine and connection facts resolved once for every probe.
   */
  const target = await resolveGcloudTarget({ name, },);
  /**
   When this wait gives up.
   */
  const deadline = Date.now() + timeoutMs;
  /**
   Direct kept-connection SSH call, loaded here so this module stays a leaf of the kept-connection imports.
   */
  const { runOnGcloudMachine, } = await import('./kept-ssh-connection.ts',);
  /**
   Last transient failure's masked words.
   */
  const state: {
    last: string;
    attempts: number
  } = {
    attempts: 0,
    last: '',
  };
  /**
   The failure that ended the readiness wait without an answering probe.

   @returns the error naming the machine and what the last probe answered
   */
  function noAnswerError(): Error {
    return new Error(
      `Google Cloud machine ${VM_PREFIX}${name} did not answer SSH within ${String(timeoutMs,)}ms after ${String(state.attempts,)} probes; the last answer was: ${state.last}`,
    );
  }
  for (;;) {
    /**
     Milliseconds left of the readiness wait.
     */
    const remainingMs = deadline - Date.now();
    if ((state.attempts > 0) && (remainingMs <= 0)) {
      throw noAnswerError();
    }
    state.attempts += 1;
    /**
     What one `ssh -- true` probe answered, through the kept connection when one can stand, else through gcloud.
     */
    // oxlint-disable-next-line no-await-in-loop -- one bounded readiness probe at a time
    const answer = await readinessProbeAnswer({
      deadlineMs: Math.min(
        READY_PROBE_TIMEOUT_MS,
        Math.max(
          1,
          remainingMs,
        ),
      ),
      name,
      ...(signal === undefined ? {} : { signal, }),
      target,
    },);
    if (wasAborted(signal,)) {
      throw new Error(`the SSH readiness wait for ${VM_PREFIX}${name} was interrupted`,);
    }
    if ((!answer.timedOut) && (answer.status === 0))
      return;
    /**
     The probe's own words, masked before they reach a message.
     */
    const said = maskGcloudText({
      project: target.project
        .id,
      text: `${answer.stderr}${answer.stdout}`.trim(),
    },);
    /**
     Whether the probe ended without an exit status, by its deadline or a signal.
     */
    const endedWithoutStatus = answer.timedOut || (answer.status === undefined);
    // A probe the computer ended, by its deadline or a signal, is tried again as one answered with a transient refusal.
    // The words are matched in the streams themselves: `said` leaves the middle of a long one out.
    if (endedWithoutStatus || isTransientSshFailure(`${answer.stderr}${answer.stdout}`.toLowerCase(),)) {
      state.last = (said !== '')
        ? said
        : (answer.timedOut
          ? `the gcloud command for the SSH readiness probe did not finish before its deadline and was ended`
          : `the gcloud command for the SSH readiness probe was ended by ${answer.signalName ?? 'a signal'} without an exit status`);
      if (Date.now() >= deadline) {
        throw noAnswerError();
      }
      if (state.attempts === 1) {
        rl.info(
          `waiting for Google Cloud machine ${VM_PREFIX}${name} to register for IAP SSH before running the command`,
        );
      }
      // oxlint-disable-next-line no-await-in-loop -- deliberate poll interval between readiness probes
      await wait(pollMs,);
      if (wasAborted(signal,)) {
        throw new Error(`the SSH readiness wait for ${VM_PREFIX}${name} was interrupted`,);
      }
      continue;
    }
    throw new Error(
      `Google Cloud machine ${VM_PREFIX}${name} refused the SSH readiness probe: ${
        said === '' ? `exit status ${String(answer.status ?? 'none',)}` : said
      }`,
    );
  }
}

//endregion Waiting
