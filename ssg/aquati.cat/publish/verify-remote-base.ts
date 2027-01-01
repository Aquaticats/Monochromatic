/**
 The per-base route, asset, revalidating-class, and not-found assertions.
 
 @module
 */

import type { SiteBuildManifest, } from '../src/build/publish-manifest.ts';

import {
  assetLine,
  notFoundLines,
  revalidatingLine,
} from './verify-classes.ts';
import {
  entryFor,
  routeLines,
} from './verify-digests.ts';
import {
  NOT_FOUND_KEY,
  ROOT_ROUTE,
} from './verify-read.ts';
import {
  verifyLine,
  type VerifyLine,
} from './verify-lines.ts';

//region The check

/**
 Every assertion one base makes beyond its own manifest: the routes, the asset,
 the revalidating class, and the not-found response.

 @internal

 @param base - base address, without a trailing slash

 @param manifest - the manifest every base is compared with

 @param asset - the fingerprinted asset the root page named, or why it named none

 @param assertsNoStore - whether this base's error response is asserted
   `no-store`, which is the origin alone

 @param timeoutMs - deadline for each exchange, the transport's own when absent

 @returns this base's lines, in a stable order
 */
export async function baseLines(
  {
    base,
    manifest,
    asset,
    assertsNoStore,
    timeoutMs,
  }: {
    readonly base: string;
    readonly manifest: SiteBuildManifest;
    readonly asset:
      | {
        readonly kind: 'asset';
        readonly assetName: string
      }
        | {
          readonly kind: 'failure';
          readonly message: string
        };
    readonly assertsNoStore: boolean;
    readonly timeoutMs?: number;
  },
): Promise<readonly VerifyLine[]> {
  /**
   The manifest's own entry for the asset, when the page named one it holds.
   */
  const assetEntry = (asset.kind === 'asset') ? manifest.files[asset.assetName] : undefined;
  return [
    ...await routeLines({
      base,
      manifest,
      ...(timeoutMs === undefined ? {} : { timeoutMs, }),
    },),
    ((asset.kind === 'asset') && (assetEntry !== undefined))
      ? await assetLine({
        base,
        assetName: asset.assetName,
        entry: assetEntry,
        ...(timeoutMs === undefined ? {} : { timeoutMs, }),
      },)
      : verifyLine({
        ok: false,
        message: `${base} names no asset the manifest holds, so the immutable class was not read${asset.kind === 'failure' ? `: ${asset.message}` : `: ${asset.assetName} is not in the manifest`}`,
      },),
    await revalidatingLine({
      base,
      route: ROOT_ROUTE,
      ...(timeoutMs === undefined ? {} : { timeoutMs, }),
    },),
    ...await notFoundLines({
      base,
      entry: entryFor({
        manifest,
        key: NOT_FOUND_KEY,
      },),
      assertsNoStore,
      ...(timeoutMs === undefined ? {} : { timeoutMs, }),
    },),
  ];
}

//endregion The check
