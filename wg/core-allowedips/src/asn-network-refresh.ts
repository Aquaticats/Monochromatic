import { mkdir, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  tagged,
  type Logger,
} from '@monochromatic-dev/logger-core/ts';

import {
  CACHE_ABSENT,
  type CacheAbsent,
  readAsnCache,
  writeAsnCache,
} from './asn-cache.ts';
import { fetchAsnNetworksForAsns, } from './asn-fetch.ts';
import { AsnDatabaseError, } from './asn-network.ts';

/**
 Per-ASN networks and failures from one shared generation batch.
 */
export type AsnLookupBatchResult = {
  readonly results: ReadonlyMap<string, readonly string[]>;
  readonly errors: ReadonlyMap<string, AsnDatabaseError>;
};

/* oxlint-disable eslint/no-magic-numbers -- Cache lifetime is clearest as one named policy duration with explicit unit conversion. */
/**
 Cache lifetime matching existing OpenTofu ASN refresh policy.
 */
const CACHE_LIFETIME_MS = 30 * 24
  * 60
  * 60
  * 1_000;
/* oxlint-enable eslint/no-magic-numbers */

/**
 Module logger for ASN cache refresh and generation batches.
 */
const l = tagged({ tag: 'asn-network-refresh', },);

/**
 Reads one ASN cache snapshot while treating invalid cache contents as absent.
 
 A corrupt snapshot is ignored with a warning naming its path so refresh can replace it,
 while filesystem errors other than cache validation still propagate.
 
 @param cachePath - Per-ASN cache path.
 
 @param targetAsn - ASN named during validation.
 
 @param earliestMtimeMs - Oldest accepted modification time, or absent to accept stale cache.
 
 @param logger - Function logger recording the ignored corrupt cache.
 
 @returns Validated cache entries or explicit absence.
 
 @example
 ```ts
 await readUsableAsnCache({
   cachePath: '/tmp/cache_AS64500.txt',
   targetAsn: 'AS64500',
   logger,
 });
 ```
 */
async function readUsableAsnCache(
  {
    cachePath,
    targetAsn,
    earliestMtimeMs,
    logger,
  }: {
    readonly cachePath: string;
    readonly targetAsn: string;
    readonly earliestMtimeMs?: number;
    readonly logger: Logger;
  },
): Promise<readonly string[] | CacheAbsent> {
  try {
    if (earliestMtimeMs === undefined) {
      return await readAsnCache({
        cachePath,
        targetAsn,
      },);
    }
    return await readAsnCache({
      cachePath,
      targetAsn,
      earliestMtimeMs,
    },);
  }
  catch (error) {
    if (!(error instanceof AsnDatabaseError))
      throw error;
    logger.warn(
      `ignoring corrupt ASN cache at ${cachePath} for ${targetAsn}; refreshing from IPinfo Lite: ${String(error,)}`,
    );
    return CACHE_ABSENT;
  }
}

/**
 Falls back to a usable stale cache after a live fetch failure.
 
 @param cachePath - Per-ASN cache path used for the stale fallback.
 
 @param targetAsn - ASN requested and named in diagnostics.
 
 @param logger - Function logger recording fallback lifecycle.
 
 @param cause - Live fetch failure preserved when no usable stale cache exists.
 
 @returns Validated stale cache entries.
 
 @throws {@link AsnDatabaseError} when no usable stale cache exists.
 
 @example
 ```ts
 await fallbackToStaleCache({
   cachePath: '/tmp/cache_AS64500.txt',
   targetAsn: 'AS64500',
   logger,
   cause,
 });
 ```
 */
async function fallbackToStaleCache(
  {
    cachePath,
    targetAsn,
    logger,
    cause,
  }: {
    readonly cachePath: string;
    readonly targetAsn: string;
    readonly logger: Logger;
    readonly cause: unknown;
  },
): Promise<readonly string[]> {
  logger.error(`live fetch failed for ${targetAsn}; attempting stale cache: ${String(cause,)}`,);
  /**
   Valid stale cache used only after live refresh failure.
   */
  const stale = await readUsableAsnCache({
    cachePath,
    targetAsn,
    logger,
  },);
  if (stale === CACHE_ABSENT) {
    throw new AsnDatabaseError(
      `IPinfo Lite lookup failed for ${targetAsn} and no cached fallback is available.`,
      { cause, },
    );
  }
  return stale;
}

/**
 Runs one shared database pass and reports its outcome without throwing.
 
 @param asns - Normalized ASNs to retain.
 
 @param token - IPinfo Lite token used for the live fetch.
 
 @returns Shared pass networks or the failure it ended with.
 */
async function sharedDatabaseFetch(
  {
    asns,
    token,
  }: {
    readonly asns: readonly string[];
    readonly token: string;
  },
): Promise<
  | {
    readonly ok: true;
    readonly networks: ReadonlyMap<string, readonly string[]>
  }
    | {
      readonly ok: false;
      readonly error: unknown
    }
  > {
  try {
    return {
      ok: true,
      networks: await fetchAsnNetworksForAsns({
        targetAsns: asns,
        token,
      },),
    };
  }
  catch (error: unknown) {
    return {
      ok: false,
      error,
    };
  }
}

/**
 Resolves every ASN of one generation with one shared IPinfo Lite stream pass.
 
 Fresh caches answer without network access. Every ASN needing a refresh is
 served by one streamed database request. A failed refresh falls back to each
 ASN's own usable stale cache.
 
 @param asns - Normalized ASNs the generation will ask for.
 
 @param cacheDirectory - Directory containing per-ASN snapshots.
 
 @param token - IPinfo Lite token used only when refresh is required.
 
 @returns Per-ASN networks and failures keyed by normalized ASN.
 
 @example
 ```ts
 await lookupAsnNetworksBatch({
   asns: ['AS64500', 'AS64501'],
   cacheDirectory: '/tmp/asn',
   token: 'token-value',
 });
 ```
 */
export async function lookupAsnNetworksBatch(
  {
    asns,
    cacheDirectory,
    token,
  }: {
    readonly asns: readonly string[];
    readonly cacheDirectory: string;
    readonly token: string;
  },
): Promise<AsnLookupBatchResult> {
  /**
   Function-scoped logger for one generation batch.
   */
  const fl = tagged({
    tag: lookupAsnNetworksBatch.name,
    l,
  },);
  await mkdir(
    cacheDirectory,
    { recursive: true, },
  );
  /**
   Cache paths and fresh cache reads for every requested ASN.
   */
  const freshOutcomes = await Promise.all(
    asns.map(async function readFreshAsnCache(asn: string,): Promise<{
      readonly asn: string;
      readonly cachePath: string;
      readonly fresh: readonly string[] | CacheAbsent;
    }> {
      /**
       Per-ASN cache path under explicit owner directory.
       */
      const cachePath = join(
        cacheDirectory,
        `cache_${asn}.txt`,
      );
      return {
        asn,
        cachePath,
        fresh: await readUsableAsnCache({
          cachePath,
          targetAsn: asn,
          earliestMtimeMs: Date.now() - CACHE_LIFETIME_MS,
          logger: fl,
        },),
      };
    },),
  );
  /**
   Per-ASN networks resolved so far, including fresh cache hits.
   */
  const results = new Map<string, readonly string[]>();
  /**
   ASNs needing a live refresh, with their cache paths.
   */
  const pending: {
    readonly asn: string;
    readonly cachePath: string
  }[] = [];
  for (const {
    asn,
    cachePath,
    fresh,
  } of freshOutcomes) {
    if (fresh !== CACHE_ABSENT) {
      fl.debug(`using fresh cache for ${asn}`,);
      results.set(
        asn,
        fresh,
      );
      continue;
    }
    pending.push({
      asn,
      cachePath,
    },);
  }
  /**
   ASN failures recorded in place of networks.
   */
  const errors = new Map<string, AsnDatabaseError>();
  if (pending.length === 0)
    return {
      results,
      errors,
    };
  /**
   One shared database pass outcome for every pending ASN.
   */
  const fetchOutcome = await sharedDatabaseFetch({
    asns: pending.map(function pendingAsn({ asn, },): string {
      return asn;
    },),
    token,
  },);
  /**
   Networks from the shared pass when it succeeded.
   */
  const fetched = fetchOutcome.ok ? fetchOutcome.networks : undefined;
  /**
   Failure from the shared pass when it failed.
   */
  const fetchFailure = fetchOutcome.ok ? undefined : fetchOutcome.error;
  await Promise.all(
    pending.map(async function settlePendingAsn({
      asn,
      cachePath,
    },): Promise<void> {
      try {
        /**
         Networks from the shared pass or this ASN's usable stale cache.
         */
        const networks = fetched === undefined
          ? await fallbackToStaleCache({
            cachePath,
            targetAsn: asn,
            logger: fl,
            cause: fetchFailure,
          },)
          : (fetched.get(asn,) ?? []);
        if (fetched !== undefined) {
          try {
            await writeAsnCache({
              cacheDirectory,
              cachePath,
              targetAsn: asn,
              text: networks.join(',',),
            },);
          }
          catch (cacheError) {
            fl.warn(
              `failed to write cache at ${cachePath} for ${asn}; returning fetched networks: ${String(cacheError,)}`,
            );
          }
        }
        results.set(
          asn,
          networks,
        );
      }
      catch (error) {
        if (error instanceof AsnDatabaseError)
          errors.set(
            asn,
            error,
          );
        else
          throw error;
      }
    },),
  );
  return {
    results,
    errors,
  };
}
