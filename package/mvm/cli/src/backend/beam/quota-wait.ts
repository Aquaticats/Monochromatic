/**
 Waiting for room under Beam's account processor quota, the two lines a wait
 prints, the bounded pause between two tries, and the refusal handler a create
 calls each time the account quota refuses it.

 @module
 */

import { QUOTA_WAIT_WAY_OUT, } from '../quota-wait-way-out.ts';
import {
  accountQuotaRefusalText,
  discardFailedCreate,
} from './create-failure.ts';
import { BeamCreateFailureError, } from './failure.ts';
import type { BeamLog, } from './machine-presence.ts';
import type { BeamAnswer, } from './runner.ts';

//region Constants

/**
 Concurrent vCPUs the account's Beam plan allows at once.

 The owner's answer of 2026-12-18 records Beam's Developer plan at 30 concurrent
 vCPUs, and the real quota try of 2026-12-17 in
 `package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md` filled those
 30 running vCPUs before Beam refused another
 (`doc/decision/owner-answers-of-2026-12-15-the-backup-client-dead-issues-the-documentation-pass-the-watcher-fix-and-a-cpu-sign.md`,
 "The wrapper's Beam runs use smaller machines").
 */
export const BEAM_ACCOUNT_VCPU_QUOTA = 30;

/**
 Milliseconds in one second, the factor between a caller's seconds and a
 deadline in milliseconds.
 */
export const MILLISECONDS_PER_SECOND = 1_000;

/**
 Delay between two tries at a full account, in milliseconds.

 Each try starts the provider's command line program anew. On 2026-12-25 at
 03:05-05:00 there were 44 mvm programs on one computer with 8 processor
 threads, the waiting ones trying again a second after each refusal; one such
 question took 0.9 seconds of processor time and 16 seconds in all, because
 programs were read from a busy disk again and again. Twenty seconds keep that
 small, and cost a run that waits for minutes at most those twenty seconds:
 with several runs waiting, one of them asks sooner.
 */
export const QUOTA_RETRY_INTERVAL_MS = 20_000;

/**
 Environment variable overriding {@link QUOTA_RETRY_INTERVAL_MS}, in
 milliseconds, for a caller that needs retries sooner; invalid or non-positive
 values keep the default.
 */
export const QUOTA_RETRY_INTERVAL_ENV = 'MVM_BEAM_QUOTA_RETRY_MS';

/**
 Reads the delay between two quota retries.

 @returns milliseconds from {@link QUOTA_RETRY_INTERVAL_ENV}, or
 {@link QUOTA_RETRY_INTERVAL_MS} when unset or unusable

 @example
 ```ts
 beamQuotaRetryIntervalMs(); // QUOTA_RETRY_INTERVAL_MS without the variable
 ```
 */
export function beamQuotaRetryIntervalMs(): number {
  /**
   Whole number of milliseconds the variable holds, or NaN when it holds anything else.
   */
  const configured = Math.trunc(Number(
    process.env[QUOTA_RETRY_INTERVAL_ENV]
      ?? '',
  ),);
  return ((Number.isFinite(configured,)) && (configured > 0))
    ? configured
    : QUOTA_RETRY_INTERVAL_MS;
}

//endregion Constants

//region State

/**
 What one create's wait for room under the account processor quota has done so
 far: when it began, when its caller's deadline passes, and whether it printed
 its one waiting line.
 */
export type AccountQuotaWaitState = {
  startedAt?: number;
  deadlineAt?: number;
  told: boolean;
};

//endregion State

//region Lines

/**
 The one line a create prints when it starts waiting for room under the account
 processor quota.

 @param deadlineSeconds - caller's wait deadline in seconds, or omitted when none was given

 @param fullName - full machine name Beam knows the machine by

 @param requestVcpus - virtual CPUs the request needs

 @param tier - tier the create keeps retrying

 @returns the line naming the account's processors, the request's, how the wait ends and the backend that need not wait

 @example
 ```ts
 accountQuotaWaitStartLine({ fullName: 'mvm-dev', requestVcpus: 4, tier: 'spot', deadlineSeconds: 60 });
 ```
 */
export function accountQuotaWaitStartLine({
  deadlineSeconds,
  fullName,
  requestVcpus,
  tier,
}: {
  readonly deadlineSeconds?: number;
  readonly fullName: string;
  readonly requestVcpus: number;
  readonly tier: string;
},): string {
  /**
   How the wait ends, in words.
   */
  const until = (deadlineSeconds === undefined)
    ? 'the process receives SIGINT or SIGTERM'
    : `${String(deadlineSeconds,)} seconds pass`;
  return `waiting for room on Beam for ${fullName} on the ${tier} tier: the account holds ${
    String(BEAM_ACCOUNT_VCPU_QUOTA,)
  } vCPUs and this request needs ${String(requestVcpus,)} vCPUs; retrying until Beam accepts it or ${until}; ${QUOTA_WAIT_WAY_OUT}`;
}

/**
 The one line a create prints when it gets a machine after waiting for room.

 @param fullName - full machine name Beam knows the machine by

 @param tier - tier that accepted the request

 @returns the line naming the machine and the tier it is made on

 @example
 ```ts
 accountQuotaAcceptedLine({ fullName: 'mvm-dev', tier: 'spot' });
 ```
 */
export function accountQuotaAcceptedLine({
  fullName,
  tier,
}: {
  readonly fullName: string;
  readonly tier: string;
},): string {
  return `Beam accepted ${fullName} after waiting for room; it is made on the ${tier} tier now`;
}

//endregion Lines

//region Waiting

/**
 Resolves after a delay or as soon as the abort signal fires, whichever comes
 first, clearing the timer so a signalled wait holds no handle.

 @param delayMs - longest the wait may last in milliseconds

 @param signal - abort signal that ends the wait at once

 @example
 ```ts
 await waitForQuotaRetry({ delayMs: 1_000, signal: abort.signal });
 ```
 */
export function waitForQuotaRetry({
  delayMs,
  signal,
}: {
  readonly delayMs: number;
  readonly signal: AbortSignal;
},): Promise<void> {
  if (signal.aborted)
    return Promise.resolve();
  /**
   Promise and resolver that end this wait once.
   */
  const {
    promise,
    resolve,
  } = Promise.withResolvers<void>();
  /**
   The timer that ends the delay, kept so abort can clear it.
   */
  const timer: {
    handle?: ReturnType<typeof setTimeout>;
  } = {};
  /**
   Ends this wait once, clearing the timer, removing the abort listener and
   resolving.
   */
  function finish(): void {
    if (timer.handle !== undefined)
      clearTimeout(timer.handle,);
    signal.removeEventListener(
      'abort',
      finish,
    );
    resolve();
  }
  timer.handle = setTimeout(
    finish,
    delayMs,
  );
  signal.addEventListener(
    'abort',
    finish,
    { once: true, },
  );
  return promise;
}

/**
 Handles one account processor quota refusal of a create: removes anything the
 refusal left, prints the waiting line the first time, waits out its retry delay
 or its deadline, and throws the deadline refusal when the deadline has passed.

 @param answer - what the refused create answered

 @param fullName - full machine name the create asked for

 @param name - requested machine name without mvm's prefix

 @param quotaRetryDelayMs - milliseconds between two tries at a full account

 @param quotaWait - what this create's wait has done so far

 @param quotaWaitSeconds - longest this create waits in seconds, or omitted for no deadline

 @param requestVcpus - virtual CPUs the request needs

 @param rl - logger the wait reports through

 @param signal - abort signal that ends the wait when the create is interrupted

 @param tier - tier the create keeps retrying

 @returns `retry` to try the same request again, or `interrupted` when a signal ended the wait

 @example
 ```ts
 const next = await handleAccountQuotaRefusal({ answer, fullName: 'mvm-dev', name: 'dev', quotaRetryDelayMs: 1_000, quotaWait, requestVcpus: 4, rl, signal, tier: 'spot' });
 ```
 */
export async function handleAccountQuotaRefusal({
  answer,
  fullName,
  name,
  quotaRetryDelayMs,
  quotaWait,
  quotaWaitSeconds,
  requestVcpus,
  rl,
  signal,
  tier,
}: {
  readonly answer: BeamAnswer;
  readonly fullName: string;
  readonly name: string;
  readonly quotaRetryDelayMs: number;
  readonly quotaWait: AccountQuotaWaitState;
  readonly quotaWaitSeconds?: number;
  readonly requestVcpus: number;
  readonly rl: BeamLog;
  readonly signal: AbortSignal;
  readonly tier: string;
},): Promise<'interrupted' | 'retry'> {
  if (quotaWait.startedAt === undefined) {
    /**
     The moment this wait for room began.
     */
    const startedAt = Date.now();
    /**
     When this wait's caller deadline passes, absent when the caller gave none.
     */
    const deadlineAt = (quotaWaitSeconds === undefined)
      ? undefined
      : startedAt + (quotaWaitSeconds * MILLISECONDS_PER_SECOND);
    if ((deadlineAt !== undefined) && (startedAt >= deadlineAt)) {
      /**
       The refusal message naming the account's processors, both machine counts
       and what became of any machine this refusal left.
       */
      const message = await accountQuotaRefusalText({
        answer,
        fullName,
        name,
        rl,
      },);
      throw new BeamCreateFailureError({
        kind: 'account-quota',
        message,
      },);
    }
    /**
     What became of any machine this refusal left.
     */
    const removed = await discardFailedCreate({
      fullName,
      name,
      rl,
    },);
    if (removed.includes('also failed',)) {
      /**
       The refusal message naming the account's processors, both machine counts
       and what became of any machine this refusal left.
       */
      const message = await accountQuotaRefusalText({
        answer,
        fullName,
        name,
        rl,
      },);
      throw new BeamCreateFailureError({
        kind: 'account-quota',
        message,
      },);
    }
    quotaWait.startedAt = startedAt;
    if (deadlineAt !== undefined)
      quotaWait.deadlineAt = deadlineAt;
    quotaWait.told = true;
    rl.info(accountQuotaWaitStartLine({
      ...((quotaWaitSeconds === undefined) ? {} : { deadlineSeconds: quotaWaitSeconds, }),
      fullName,
      requestVcpus,
      tier,
    },),);
  }
  else {
    if ((quotaWait.deadlineAt !== undefined) && (Date.now() >= quotaWait.deadlineAt)) {
      /**
       The refusal message naming the account's processors, both machine counts
       and what became of any machine this refusal left.
       */
      const message = await accountQuotaRefusalText({
        answer,
        fullName,
        name,
        rl,
      },);
      throw new BeamCreateFailureError({
        kind: 'account-quota',
        message: `${message} It waited ${String(quotaWaitSeconds,)} seconds for room before the deadline passed.`,
      },);
    }
    /**
     What became of any machine this refusal left.
     */
    const removed = await discardFailedCreate({
      fullName,
      name,
      rl,
    },);
    if (removed.includes('also failed',)) {
      /**
       The refusal message naming the account's processors, both machine counts
       and what became of any machine this refusal left.
       */
      const message = await accountQuotaRefusalText({
        answer,
        fullName,
        name,
        rl,
      },);
      throw new BeamCreateFailureError({
        kind: 'account-quota',
        message,
      },);
    }
  }
  if (signal.aborted)
    return 'interrupted';
  /**
   Milliseconds left before this wait's deadline, or one retry interval when the
   caller gave no deadline.
   */
  const remaining = (quotaWait.deadlineAt === undefined)
    ? quotaRetryDelayMs
    : Math.max(
      0,
      quotaWait.deadlineAt - Date.now(),
    );
  /**
   How long this retry waits before trying the same request again.
   */
  const delayMs = Math.min(
    quotaRetryDelayMs,
    remaining,
  );
  if (delayMs > 0) {
    await waitForQuotaRetry({
      delayMs,
      signal,
    },);
  }
  if (signal.aborted)
    return 'interrupted';
  if ((quotaWait.deadlineAt !== undefined) && (Date.now() >= quotaWait.deadlineAt)) {
    /**
     The refusal message naming the account's processors, both machine counts
     and what became of any machine this refusal left.
     */
    const message = await accountQuotaRefusalText({
      answer,
      fullName,
      name,
      rl,
    },);
    throw new BeamCreateFailureError({
      kind: 'account-quota',
      message: `${message} It waited ${String(quotaWaitSeconds,)} seconds for room before the deadline passed.`,
    },);
  }
  return 'retry';
}

//endregion Waiting
