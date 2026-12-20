/**
 Order one pool's members by when each one's unused allowance is lost.

 The owner answered "Spend what expires first (Recommended)" on 2026-12-19
 (`doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`,
 "What a run costs, and Neuralwatt's free daily energy first"): the router reads each plan's quota API
 and asks first the member whose unused allowance is lost soonest, then the rest in today's order; a
 failed quota read falls back to today's order and is logged. Members whose provider publishes no
 machine-readable expiry, as Qwen's console-only Token Plan does, have no loss time and keep today's
 relative order. When a read fails, the whole request uses the configured order.

 @module
 */

import type {
  Api,
  FetchFunction,
  Model,
  SimpleStreamOptions,
} from '@earendil-works/pi-ai';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import {
  probeOpenCodeGoAllowanceLoss,
  probeSyntheticAllowanceLoss,
} from './allowance-loss-quotas.ts';
import type { Member, } from './model-pools.ts';
import {
  dailyFreeEnergyLoss,
  probeDailyFreeEnergy,
} from './neuralwatt-daily-free-energy.ts';
import {
  type AllowanceLossProbe,
  type AllowanceLossReading,
  NO_ALLOWANCE_LOSS,
  QUOTA_UNAVAILABLE,
  type RoutingRegistry,
} from './quota-evidence-types.ts';
import {
  quotaSignal,
  readWithinDeadline,
  waitForSharedQuotaRead,
} from './quota-read-at-refusal.ts';

//region Cache and bounded refresh interval

/**
 How long an allowance reading is reused before the provider's quota API is asked again.

 NeuralWatt documents that the `daily_free_energy` section of `GET /v1/quota` "can be up to 30
 seconds old", while the endpoint is rate-limited to one request per second per customer
 (https://docs.neuralwatt.com/api/quota). Refreshing every 30 seconds follows that freshness bound
 and keeps a busy session to at most one pre-dispatch read per member per interval.
 */
export const ALLOWANCE_QUOTA_REFRESH_MS = 30_000;

/**
 Per-session cache of one member's last allowance-loss read.
 */
export type AllowanceCacheEntry = {
  /**
   When the last applied read completed, or zero before the first one.
   */
  readAt: number;
  /**
   Last applied reading, no loss while a read is due, pending or failed.
   */
  reading: AllowanceLossReading;
  /**
   Shared read so concurrent requests do not each poll the quota API.
   */
  pending?: Promise<void>;
};

/**
 Per-session allowance cache keyed by exact `provider/id` member label.
 */
export type AllowanceCache = Map<string, AllowanceCacheEntry>;

/**
 Fresh cache on a new session: nothing has been read yet.

 @returns empty allowance cache

 @example
 ```ts
const cache = emptyAllowanceCache();
 ```
 */
export function emptyAllowanceCache(): AllowanceCache {
  return new Map();
}

/**
 Whether a provider publishes an account quota endpoint this router reads for allowance loss.

 @param provider - member provider id

 @returns whether this provider has a loss-time read

 @example
 ```ts
hasAllowanceQuota('synthetic'); // true
 ```
 */
function hasAllowanceQuota(provider: string,): boolean {
  return (provider === 'neuralwatt')
    || (provider === 'synthetic')
    || (provider === 'opencode-go');
}

//endregion Cache and bounded refresh interval

//region Ordering one request's members

/**
 One member whose unused allowance is lost at a future instant.
 */
type AllowanceLossCandidate = {
  readonly member: Member;
  readonly lossAt: number;
  readonly index: number;
};

/**
 One registered member and the physical model that reads its provider quota.
 */
type AllowanceTarget = {
  readonly member: Member;
  readonly model: Model<Api>;
};

/**
 Order members by loss time, placing no-loss members after them in the configured order.

 When any member's cached reading is unavailable, the configured order is returned unchanged, so a
 failed quota read falls back to today's order.

 @param members - the pool's configured member order

 @param cache - session allowance cache keyed by member label

 @param now - observation time used to ignore a loss time already past

 @returns members in the order this request asks them

 @example
 ```ts
orderMembersByAllowanceLoss({ members, cache, now: Date.now() });
 ```
 */
export function orderMembersByAllowanceLoss({
  members,
  cache,
  now,
}: {
  readonly members: readonly Member[];
  readonly cache: AllowanceCache;
  readonly now: number;
},): readonly Member[] {
  /**
   Members whose unused allowance is lost at a future instant, with their configured place.
   */
  const losing: AllowanceLossCandidate[] = [];
  /**
   Members without a future loss time, kept in the configured order.
   */
  const resting: Member[] = [];
  for (const [index, member,] of members.entries()) {
    /**
     Cached reading for this exact member, absent when its provider has no loss-time endpoint.
     */
    const entry = cache.get(`${member.provider}/${member.id}`,);
    /**
     Reading at this member's cache key, no-loss when no read applies.
     */
    const reading = entry?.reading ?? NO_ALLOWANCE_LOSS;
    if (((typeof reading) === 'object') && (reading.lossAt > now)) {
      losing.push({
        member,
        lossAt: reading.lossAt,
        index,
      },);
      continue;
    }
    resting.push(member,);
  }
  if (losing.length === 0)
    return members;
  losing.sort(function byLossTime(
    first,
    second,
  ) {
    return (first.lossAt - second.lossAt) || (first.index - second.index);
  },);
  return [
    ...losing.map(function memberOf(entry,) { return entry.member; },),
    ...resting,
  ];
}

//endregion Ordering one request's members

//region Reading the loss time at a bounded interval

/**
 Logger for allowance reads. It names members and failures; it never logs credentials, quota bodies
 or any other raw provider message.
 */
const l = tagged({ tag: 'rate-limit-fallback', },);

/**
 Probe one member's provider quota endpoint for its allowance loss time.

 @param member - pool member being read

 @param model - physical model found in Pi, supplying origin and credential

 @param registry - sole credential resolver

 @param fetchQuota - request transport

 @param signal - quota deadline and parent request cancellation

 @returns loss time, no-loss, or unavailable evidence

 @example
 ```ts
await probeAllowanceLoss({ member, model, registry, fetchQuota, signal });
 ```
 */
async function probeAllowanceLoss({
  member,
  model,
  registry,
  fetchQuota,
  signal,
}: {
  readonly member: Member;
  readonly model: Model<Api>;
  readonly registry: RoutingRegistry;
  readonly fetchQuota: FetchFunction;
  readonly signal: AbortSignal;
},): Promise<AllowanceLossProbe> {
  if (member.provider === 'neuralwatt') {
    /**
     Daily free energy reading for the account.
     */
    const reading = await probeDailyFreeEnergy({
      registry,
      model,
      fetchQuota,
      signal,
    },);
    return dailyFreeEnergyLoss({
      reading,
      memberId: member.id,
    },);
  }
  if (member.provider === 'synthetic') {
    return await probeSyntheticAllowanceLoss({
      registry,
      model,
      fetchQuota,
      signal,
    },);
  }
  if (member.provider === 'opencode-go') {
    return await probeOpenCodeGoAllowanceLoss({
      registry,
      model,
      fetchQuota,
      signal,
    },);
  }
  return NO_ALLOWANCE_LOSS;
}

/**
 Apply one fresh quota read to a member's cache entry.

 @param entry - this member's cache entry

 @param label - exact provider and model, named in a failure record

 @param poolId - selected pool, named in a failure record

 @param member - pool member being read

 @param model - physical model found in Pi

 @param registry - credential resolver

 @param options - caller cancellation, timeout and transport
 */
async function readMemberAllowance({
  entry,
  label,
  poolId,
  member,
  model,
  registry,
  options,
}: {
  readonly entry: AllowanceCacheEntry;
  readonly label: string;
  readonly poolId: string;
  readonly member: Member;
  readonly model: Model<Api>;
  readonly registry: RoutingRegistry;
  readonly options?: SimpleStreamOptions;
},): Promise<void> {
  /**
   Tagged logger for this read's decisions.
   */
  const rl = tagged({
    tag: readMemberAllowance.name,
    l,
  },);
  /**
   Clears the pending lookup only when its own read has settled.
   */
  using owner = {
    [Symbol.dispose](): void {
      delete entry.pending;
    },
  };
  /**
   This reading's independent deadline combined with the first caller's cancellation.
   */
  const signal = quotaSignal(options,);
  /**
   Loss time, no-loss, or unavailable evidence for a failed or malformed read.
   */
  const reading = await readWithinDeadline({
    signal,
    read: function readAllowance() {
      return probeAllowanceLoss({
        member,
        model,
        registry,
        fetchQuota: options?.fetch ?? globalThis.fetch,
        signal,
      },);
    },
  },);
  if (options?.signal
    ?.aborted
    === true)
    return;
  entry.readAt = Date.now();
  if (reading === QUOTA_UNAVAILABLE) {
    entry.reading = NO_ALLOWANCE_LOSS;
    rl.warn(`${poolId}: ${label} quota read failed; keeping its place in the model-pool order`,);
    return;
  }
  entry.reading = reading;
  if (reading === NO_ALLOWANCE_LOSS)
    rl.debug(`${poolId}: ${label} has no unused allowance lost on a known schedule`,);
  else
    rl.debug(`${poolId}: ${label} unused allowance is lost at ${new Date(reading.lossAt,).toISOString()}`,);
}

/**
 Refresh one member's allowance cache entry when it is stale, then await the shared read.

 A stale read records unavailable evidence first, so a request that meets a slow or failing quota API
 keeps the configured member order instead of trusting an older reading.

 @param poolId - selected pool, named in a failure record

 @param member - pool member being read

 @param model - physical model found in Pi

 @param registry - credential resolver

 @param cache - session cache written here

 @param options - caller cancellation, timeout and transport
 */
async function refreshMemberAllowance({
  poolId,
  member,
  model,
  registry,
  cache,
  options,
}: {
  readonly poolId: string;
  readonly member: Member;
  readonly model: Model<Api>;
  readonly registry: RoutingRegistry;
  readonly cache: AllowanceCache;
  readonly options?: SimpleStreamOptions;
},): Promise<void> {
  /**
   Exact provider and model key of this member's cache entry.
   */
  const label = `${member.provider}/${member.id}`;
  /**
   Existing cache entry, if any.
   */
  const existing = cache.get(label,);
  /**
   Writable entry for this member, created on first read.
   */
  const entry: AllowanceCacheEntry = existing
    ?? {
      readAt: 0,
      reading: NO_ALLOWANCE_LOSS,
    };
  if (existing === undefined)
    cache.set(
      label,
      entry,
    );
  /**
   Observation time for freshness.
   */
  const now = Date.now();
  if ((entry.readAt !== 0) && ((now - entry.readAt) < ALLOWANCE_QUOTA_REFRESH_MS))
    return;
  if (entry.pending === undefined) {
    entry.reading = NO_ALLOWANCE_LOSS;
    entry.pending = readMemberAllowance({
      entry,
      label,
      poolId,
      member,
      model,
      registry,
      ...(options === undefined ? {} : { options, }),
    },);
  }
  await waitForSharedQuotaRead({
    pending: entry.pending,
    ...(options?.signal === undefined ? {} : { signal: options.signal, }),
  },);
}

/**
 Refresh the allowance cache for every member whose provider publishes a quota endpoint.

 @param poolId - selected pool, named in a failure record

 @param members - the pool's configured members

 @param registry - source of the physical models and their credentials

 @param cache - session cache written here

 @param options - caller cancellation, timeout and transport

 @example
 ```ts
await refreshAllowanceCaches({ poolId: 'writer-pool', members, registry, cache });
 ```
 */
export async function refreshAllowanceCaches({
  poolId,
  members,
  registry,
  cache,
  options,
}: {
  readonly poolId: string;
  readonly members: readonly Member[];
  readonly registry: RoutingRegistry;
  readonly cache: AllowanceCache;
  readonly options?: SimpleStreamOptions;
},): Promise<void> {
  /**
   Registry lookup bound to its own object, so the reader can be called freely.
   */
  const resolveModel = registry.find
    .bind(registry,);
  /**
   Observation time for cache freshness before resolving any member's model.
   */
  const now = Date.now();
  /**
   Registered members whose provider publishes an allowance-loss endpoint and whose cache is stale.
   */
  const targets: AllowanceTarget[] = [];
  for (const member of members) {
    if (!hasAllowanceQuota(member.provider,))
      continue;
    /**
     Cached reading for this exact member, absent before the first read.
     */
    const entry = cache.get(`${member.provider}/${member.id}`,);
    if ((entry !== undefined)
      && (entry.readAt !== 0)
      && ((now - entry.readAt) < ALLOWANCE_QUOTA_REFRESH_MS))
      continue;
    /**
     Physical model Pi resolves for this member, or undefined when unregistered.
     */
    const model = resolveModel(
      member.provider,
      member.id,
    );
    if (model === undefined)
      continue;
    targets.push({
      member,
      model,
    },);
  }
  await Promise.all(targets.map(function refreshOne(target,) {
    return refreshMemberAllowance({
      poolId,
      member: target.member,
      model: target.model,
      registry,
      cache,
      ...(options === undefined ? {} : { options, }),
    },);
  },),);
}

//endregion Reading the loss time at a bounded interval
