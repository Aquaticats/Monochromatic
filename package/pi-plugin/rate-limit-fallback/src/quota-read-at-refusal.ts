/**
 Session-local quota reads at refusal and the local concurrency seat: the bounded optional quota
 read, its shared lookup, and the timing that keeps it to the endpoint's published rate. @module
 */

import { once, } from 'node:events';
import type {
  Api,
  Model,
  SimpleStreamOptions,
} from '@earendil-works/pi-ai';
import {
  probeQuota,
  QUOTA_UNAVAILABLE,
  type QuotaEvidence,
  type RoutingRegistry,
} from './quota-endpoints.ts';
import type { MemberCapacity, } from './member-capacity-state.ts';

//region Live quota reads and local ceiling

/**
 Minimum wait between two reads of one member, from the endpoint's own published rate.

 Neuralwatt's rate-limit guide ends its description of `/v1/rate_limits` in the section
 "Checking your current limit" with, read 2026-11-30:
 "This endpoint is rate-limited to 2 requests per second per customer — poll at most once per second."
 https://docs.neuralwatt.com/guides/rate-limits#:~:text=poll%20at%20most%20once%20per%20second
 */
export const QUOTA_READ_INTERVAL_MS = 1_000;

/**
 Whether this member was read too recently to read again.

 @param capacity - member state holding the last read time

 @returns whether the documented minimum interval has not passed
 */
function isReadTooSoon(capacity: Readonly<{ lastReadAt: number }>,): boolean {
  return (capacity.lastReadAt !== 0)
    && ((Date.now() - capacity.lastReadAt) < QUOTA_READ_INTERVAL_MS);
}

/**
 Deadline for optional quota reads on the inference path, from the live endpoint measurement of
 2026-11-19 (`doc/quota-read-latency.md`): twenty alternating rounds against Synthetic's `/v2/quotas`,
 NeuralWatt's `/v1/rate_limits` and `/v1/quota`, and six for NeuralWatt's flex lane, every quota read
 bounded by this same two seconds. The highest read took 464.4 ms and the nearest-rank 95th percentile
 402.7 ms, and no read failed or timed out. Two seconds covers that highest reading 4.3 times over, and
 still covers it once NeuralWatt's control spread after the warm-up round (325.4 ms) is added
 (789.8 ms), while staying at or below half of any caller timeout above four seconds. At the deadline
 `readQuotaWithinDeadline` stops waiting on `probeQuota` and resolves `QUOTA_UNAVAILABLE`, so the read
 publishes no evidence and routing continues: a slow endpoint costs that reading, never the request.
 Paired with a same-host listing each round, the read's median ratio was 1.32 on Synthetic (range 1.01
 to 1.80) and 1.45 on NeuralWatt (range 0.35 to 5.12); the ratio is not what the value rests on, because
 the listings return bodies tens of times larger and NeuralWatt's host noise spans that whole range.
 Exported for the live deadline verifier (`src/verify-live-quota-deadline.ts`), which must run the shipped
 bound rather than a copy of its number.

 @internal
 */
export const QUOTA_READ_TIMEOUT_MS = 2_000;

/**
 Bound the optional quota read independently of inference and below any valid model timeout.

 @param options - caller cancellation and transport timing policy

 @returns quota request cancellation

 @internal
 */
export function quotaSignal(options?: SimpleStreamOptions,): AbortSignal {
  /**
   Caller cancellation and timeout settings used by the quota lookup.
   */
  const {
    signal,
    timeoutMs,
  } = options ?? {};
  /**
   Provisional allocation below the model timeout so an optional read cannot spend a full model timeout.
   */
  const budget = ((timeoutMs === undefined) || (!Number.isFinite(timeoutMs,))
    || (timeoutMs <= 0))
    ? QUOTA_READ_TIMEOUT_MS
    : Math.min(
      QUOTA_READ_TIMEOUT_MS,
      Math.floor(timeoutMs / 2,),
    );
  /**
   Independent, abortable quota deadline.
   */
  const timeout = AbortSignal.timeout(budget,);
  return signal === undefined ? timeout : AbortSignal.any([
    signal,
    timeout,
  ],);
}

/**
 Stop waiting even if credential resolution or an injected transport does not observe the quota signal.
 The signal still reaches the quota operations so cooperative transports can cancel their work.

 @param signal - independent deadline and owning request cancellation

 @param read - operation awaited under that deadline

 @returns reading only when it completes before cancellation

 @internal
 */
export async function readWithinDeadline<T>({
  signal,
  read,
}: {
  readonly signal: AbortSignal;
  readonly read: () => Promise<T>;
},): Promise<T | typeof QUOTA_UNAVAILABLE> {
  if (signal.aborted)
    return QUOTA_UNAVAILABLE;
  /**
   Listener cleanup for a read that completes before its deadline.
   */
  const stopWaiting = new AbortController();
  /**
   Release the temporary abort listener when either side of the race settles.
   */
  using watch = {
    [Symbol.dispose](): void {
      stopWaiting.abort();
    },
  };
  /**
   Stop the wait once the deadline or the owning request aborts.

   @returns unavailable reading
   */
  async function stopOnAbort(): Promise<typeof QUOTA_UNAVAILABLE> {
    await once(
      signal,
      'abort',
      { signal: stopWaiting.signal, },
    );
    return QUOTA_UNAVAILABLE;
  }
  return await Promise.race([
    stopOnAbort(),
    read(),
  ],);
}

/**
 Stop waiting even if credential resolution or an injected transport does not observe the quota signal.
 The signal still reaches the quota operations so cooperative transports can cancel their work.

 Exported for the live deadline verifier, which runs this shipped bound against live endpoints.

 @internal

 @param request - quota lookup and its independent deadline

 @returns evidence only when lookup completes before cancellation
 */
export async function readQuotaWithinDeadline(request: Parameters<typeof probeQuota>[0] & { readonly signal: AbortSignal; },): Promise<QuotaEvidence | typeof QUOTA_UNAVAILABLE> {
  return await readWithinDeadline({
    signal: request.signal,
    read: function readQuota() { return probeQuota(request,); },
  },);
}

/**
 Wait for a lookup without propagating this waiter's deadline to the shared read.

 @param pending - shared member quota read

 @param signal - cancellation or wait deadline for this caller alone

 @internal
 */
export async function waitForSharedQuotaRead({
  pending,
  signal,
}: {
  readonly pending: Promise<void>;
  readonly signal?: AbortSignal;
},): Promise<void> {
  if (signal === undefined) {
    await pending;
    return;
  }
  if (signal.aborted)
    return;
  /**
   Cancellation for the temporary waiter, not for the shared lookup.
   */
  const stopWaiting = new AbortController();
  /**
   Releases the abort listener when the waiter completes for any reason.
   */
  using watch = {
    [Symbol.dispose](): void {
      stopWaiting.abort();
    },
  };
  await Promise.race([
    pending,
    once(
      signal,
      'abort',
      { signal: stopWaiting.signal, },
    ),
  ],);
}

/**
 Read one member's quota endpoint at the moment it refuses a request.

 The owner's decision of 2026-11-19 reads the endpoint at refusal, not on the first eligible attempt
 or before returning to the member: quota endpoints carry their own, far higher rate limits than
 inference, so a read costs a refused request nothing it was not already paying, and the reading
 describes the plan as it stands when the member said no. No read happens on admission.

 A read that fails leaves the evidence already held in place, and the next refusal asks again; the
 docs/README state the deadline.

 @param capacity - state shared by the member's requests

 @param registry - registry used for the quota credential

 @param model - exact physical member that refused

 @param options - probe transport and cancellation

 @example
 ```ts
 await readAtRefusal({ capacity, registry, model, options });
 ```
 */
export async function readAtRefusal({
  capacity,
  registry,
  model,
  options,
}: {
  capacity: MemberCapacity;
  registry: RoutingRegistry;
  model: Model<Api>;
  options?: SimpleStreamOptions;
},): Promise<void> {
  /**
   Read and publish fresh evidence, releasing the shared lookup when settled.
   */
  async function read(): Promise<void> {
    /**
     Clears the pending lookup only when its own read has settled.
     */
    using owner = {
      [Symbol.dispose](): void {
        delete capacity.pending;
      },
    };
    capacity.lastReadAt = Date.now();
    /**
     Fresh quota facts that may supersede previous capacity or retry hints.
     */
    const reading = await readQuotaWithinDeadline({
      registry,
      model,
      fetchQuota: options?.fetch ?? globalThis.fetch,
      signal: quotaSignal(options,),
    },);
    if (options?.signal
      ?.aborted
      === true)
      return;
    /**
     Leave existing evidence in place after an unavailable read, but still expire past deadlines.
     */
    const evidence = reading === QUOTA_UNAVAILABLE ? {} : reading;
    /**
     Observation time used to compare provider deadlines.
     */
    const now = Date.now();
    // A reading's own time names when it published the ceiling now on record, which a later failed
    // read leaves in place while moving `lastReadAt` alone.
    if (evidence.concurrency !== undefined)
      capacity.concurrencyReadAt = now;
    capacity.evidence = {
      ...capacity.evidence,
      ...(evidence.concurrency === undefined ? {} : { concurrency: evidence.concurrency, }),
      ...(evidence.overage === undefined ? {} : { overage: evidence.overage, }),
      ...((evidence.periodEnd === undefined) || (evidence.periodEnd === 0) ? {} : { periodEnd: evidence.periodEnd, }),
    };
    capacity.retryAt = Math.max(
      capacity.retryAt,
      evidence.retryAt ?? 0,
    );
    if (capacity.overage !== undefined) {
      if ((evidence.overage === false)
        || ((capacity.overage
          .periodEnd
          > 0) && (capacity.overage
            .periodEnd
            <= now)))
        delete capacity.overage;
      else if ((capacity.overage
        .periodEnd
        === 0) && ((evidence.periodEnd ?? 0) > now))
        capacity.overage = {
          ...capacity.overage,
          periodEnd: evidence.periodEnd ?? 0,
        };
    }
  }

  /**
   This refusal's own cancellation, independent of the shared lookup.
   */
  const { signal, } = options ?? {};
  /**
   Pass the caller's abort signal only when supplied.
   */
  const cancellation = signal === undefined ? {} : { signal, };
  if (capacity.pending !== undefined) {
    await waitForSharedQuotaRead({
      pending: capacity.pending,
      signal: quotaSignal(options,),
    },);
    return;
  }
  if (isReadTooSoon(capacity,)) {
    // The endpoint's own rate limit bounds how often this member may be asked; the next refusal asks
    // again instead of polling it now.
    return;
  }
  capacity.pending = read();
  await waitForSharedQuotaRead({
    pending: capacity.pending,
    ...cancellation,
  },);
}

//endregion Live quota reads and local ceiling
