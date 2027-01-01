import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  type AsnLookupBatchResult,
  lookupAsnNetworksBatch,
} from './asn-network-refresh.ts';
import {
  AsnDatabaseError,
  normalizeAsn,
} from './asn-network.ts';
import type { LookupAsnNetworks, } from './networks.ts';

export { AsnDatabaseError, } from './asn-network.ts';

/**
 Inputs for low-level ASN database lookup.
 */
export type LookupAsnNetworksOptions = {
  readonly asn: string;
  readonly cacheDirectory: string;
  readonly token: string;
};

/**
 Inputs for invocation-scoped ASN adapter.
 */
export type CreateAsnLookupOptions = {
  readonly cacheDirectory: string;
  readonly token: string;
  /**
   Every ASN the generation's inputs name, so one database pass serves them all.
   */
  readonly asns?: readonly string[];
};

/**
 Environment variable overriding default ASN cache directory.
 */
const CACHE_DIRECTORY_ENVIRONMENT = 'WG_ALLOWEDIPS_CACHE_DIRECTORY';

/**
 Cache subdirectory beneath XDG or home cache root.
 */
const CACHE_SUBDIRECTORY = join(
  'wg-allowedips',
  'asn',
);

/**
 Sentinel marking that no shared generation batch has started.
 */
const NO_ASN_BATCH: unique symbol = Symbol('no ASN batch started',);

/**
 Resolves default process-owned ASN cache directory.
 
 Caller override wins,
 then XDG cache root,
 then user home cache.
 
 @returns Cache directory independent of workspace source layout.
 
 @example
 ```ts
 defaultAsnCacheDirectory();
 ```
 */
export function defaultAsnCacheDirectory(): string {
  /**
   Explicit application cache path when caller configured one.
   */
  const configured = process.env[CACHE_DIRECTORY_ENVIRONMENT];
  if ((configured !== undefined) && (configured !== ''))
    return configured;
  /**
   Standard user cache root when present.
   */
  const { XDG_CACHE_HOME: xdgCacheHome, } = process.env;
  if ((xdgCacheHome !== undefined) && (xdgCacheHome !== '')) {
    return join(
      xdgCacheHome,
      CACHE_SUBDIRECTORY,
    );
  }
  return join(
    homedir(),
    '.cache',
    CACHE_SUBDIRECTORY,
  );
}

/**
 Resolves every IPinfo Lite network assigned to one ASN with per-ASN caching.
 
 Fresh cache avoids network access.
 Refresh failure falls back to stale validated cache.
 Cache directory is explicit and created by this boundary.
 
 @param asn - ASN in case-insensitive `AS<number>` syntax.
 
 @param cacheDirectory - Directory containing per-ASN snapshots.
 
 @param token - IPinfo Lite token used only when refresh is required.
 
 @returns Network or single-address strings assigned to ASN.
 
 @throws {@link AsnDatabaseError} when ASN is invalid or refresh fails without stale cache.
 
 @example
 ```ts
 await lookupAsnNetworks({
   asn: 'AS64500',
   cacheDirectory: '/tmp/asn-cache',
   token: process.env.IPINFO_TOKEN ?? '',
 });
 ```
 */
export async function lookupAsnNetworks(
  {
    asn,
    cacheDirectory,
    token,
  }: LookupAsnNetworksOptions,
): Promise<readonly string[]> {
  /**
   Normalized ASN used for filtering and cache naming.
   */
  const targetAsn = normalizeAsn(asn,);
  /**
   Shared batch outcome covering the one requested ASN.
   */
  const outcome = await lookupAsnNetworksBatch({
    asns: [targetAsn,],
    cacheDirectory,
    token,
  },);
  /**
   Failure recorded for the requested ASN, when any.
   */
  const failure = outcome.errors
    .get(targetAsn,);
  if (failure !== undefined)
    throw failure;
  /**
   Networks recorded for the requested ASN.
   */
  const networks = outcome.results
    .get(targetAsn,);
  if (networks === undefined)
    throw new AsnDatabaseError(`IPinfo Lite lookup produced no result for ${targetAsn}.`,);
  return networks;
}

/**
 Creates invocation-scoped ASN adapter coalescing duplicate lookups.
 
 When the generation's ASNs are named,
 every ASN needing a refresh is served by one shared IPinfo Lite database pass.
 A lookup for an ASN the generation did not name falls back to a one-ASN lookup.
 
 @param cacheDirectory - Explicit cache directory owned by caller.
 
 @param token - IPinfo token used for refreshes.
 
 @param asns - Every ASN the generation names, served by one shared pass.
 
 @returns ASN resolver seam sharing pending and fulfilled work by ASN.
 
 @example
 ```ts
 const lookup = createAsnLookup({
   cacheDirectory: '/tmp/asn',
   token: '',
   asns: ['AS64500'],
 });
 await lookup({ asn: 'AS64500' });
 ```
 */
export function createAsnLookup(
  {
    cacheDirectory,
    token,
    asns,
  }: CreateAsnLookupOptions,
): LookupAsnNetworks {
  /**
   Pending and fulfilled lookups keyed by normalized caller input;
   a rejected lookup is evicted so a later call retries it.
   */
  const lookupPromises = new Map<string, Promise<readonly string[]>>();
  /**
   Normalized ASNs the generation names, served together by one shared pass.
   */
  const generationAsns = new Set(
    (asns ?? []).map(function normalizeGenerationAsn(asn: string,): string {
      return normalizeAsn(asn,);
    },),
  );
  /**
   Shared batch lookup started on the first generation ASN request.
   */
  const batchState: {
    promise: Promise<AsnLookupBatchResult> | typeof NO_ASN_BATCH;
  } = { promise: NO_ASN_BATCH, };
  /**
   Resolves one normalized ASN from the shared generation batch or a one-ASN lookup.
   
   @param normalizedAsn - Normalized ASN requested by a generation entry.
   
   @returns Networks assigned to the ASN.
   */
  async function resolveGenerationAsn(
    { normalizedAsn, }: { readonly normalizedAsn: string; },
  ): Promise<readonly string[]> {
    if (generationAsns.has(normalizedAsn,)) {
      /**
       The shared batch promise this call awaits.
       */
      const pendingBatch = batchState.promise === NO_ASN_BATCH
        ? (batchState.promise = lookupAsnNetworksBatch({
          asns: [...generationAsns,],
          cacheDirectory,
          token,
        },))
        : batchState.promise;
      /**
       Shared batch outcome for the generation.
       */
      const outcome = await pendingBatch;
      if ((outcome.errors
        .size
        > 0) && (batchState.promise === pendingBatch)) {
        batchState.promise = NO_ASN_BATCH;
      }
      /**
       Failure recorded for this ASN by the shared batch, when any.
       */
      const failure = outcome.errors
        .get(normalizedAsn,);
      if (failure !== undefined)
        throw failure;
      /**
       Networks recorded for this ASN by the shared batch, when present.
       */
      const networks = outcome.results
        .get(normalizedAsn,);
      if (networks !== undefined)
        return networks;
    }
    return await lookupAsnNetworks({
      asn: normalizedAsn,
      cacheDirectory,
      token,
    },);
  }
  return async function lookupAsnNetworksForGeneration(
    { asn, }: { readonly asn: string; },
  ): Promise<readonly string[]> {
    /**
     Normalized ASN that every case and whitespace variant shares.
     */
    const normalizedAsn = normalizeAsn(asn,);
    /**
     Existing coalesced lookup when ASN already appeared in this generation.
     */
    const existing = lookupPromises.get(normalizedAsn,);
    if (existing !== undefined)
      return await existing;
    /**
     New lookup registered before awaiting so concurrent duplicates share it.
     */
    const pending = resolveGenerationAsn({ normalizedAsn, },);
    lookupPromises.set(
      normalizedAsn,
      pending,
    );
    try {
      return await pending;
    }
    catch (error) {
      if (lookupPromises.get(normalizedAsn,) === pending)
        lookupPromises.delete(normalizedAsn,);
      throw error;
    }
  };
}
