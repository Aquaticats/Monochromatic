/**
 The manifest and fingerprinted asset a base answers with, as publish check assertions.
 
 @module
 */

import type { SiteBuildManifest, } from '../src/build/publish-manifest.ts';

import {
  manifestDifference,
} from './verify-digests.ts';
import {
  getOutcome,
  IDENTITY_ENCODING,
  ROOT_ROUTE,
  routeUrl,
  type BaseManifest,
} from './verify-read.ts';
import { fingerprintedAssetInHtml, } from './verify-routes.ts';
import {
  verifyLine,
  type VerifyLine,
} from './verify-lines.ts';

//region The manifest a base answers with

/**
 The assertions about one base's manifest: its build id, and the per-file digests
 it shares with the base every other base is compared with.

 @internal

 @param base - base address, without a trailing slash

 @param build - build id the check expects

 @param read - that base's manifest, or why it could not be read

 @param reference - the base every other base is compared with, and its manifest
   when it could be read

 @returns one line per assertion

 @example
 ```ts
 const lines = manifestLines({
   base,
   build,
   read,
   reference: { base: origin, manifest },
 });
 ```
 */
export function manifestLines(
  {
    base,
    build,
    read,
    reference,
  }: {
    readonly base: string;
    readonly build: string;
    readonly read: BaseManifest;
    readonly reference: {
      readonly base: string;
      readonly manifest?: SiteBuildManifest;
    };
  },
): readonly VerifyLine[] {
  if (read.kind === 'failure') {
    return [verifyLine({
      ok: false,
      message: read.message,
    },),];
  }
  /**
   What this base's files differ in from the reference's, empty when nothing does.
   */
  const difference = (reference.manifest === undefined)
    ? ''
    : manifestDifference({
      origin: reference.manifest,
      other: read.manifest,
    },);
  return [
    verifyLine({
      ok: read.manifest
        .build
        === build,
      message: `${base} answers build ${read.manifest
        .build}, expected ${build}`,
    },),
    verifyLine({
      ok: difference === '',
      message: `${base} holds the same per-file digests as ${reference.base}${difference === '' ? '' : `; ${difference}`}`,
    },),
  ];
}

//endregion The manifest a base answers with

//region The asset a page names

/**
 The file name of the fingerprinted asset the root page names, read from the base
 every other base is compared with.

 @internal

 @param base - the base to read the root page from, without a trailing slash

 @param timeoutMs - deadline for the exchange, the transport's own when absent

 @returns the name, or why the page could not be read or named none

 @example
 ```ts
 const asset = await namedAsset({ base: 'https://aquati.cat' });
 ```
 */
export async function namedAsset(
  {
    base,
    timeoutMs,
  }: {
    readonly base: string;
    readonly timeoutMs?: number;
  },
): Promise<
  | {
    readonly kind: 'asset';
    readonly assetName: string
  }
    | {
      readonly kind: 'failure';
      readonly message: string
    }
  > {
  /**
   The root page's own address on that base.
   */
  const url = routeUrl({
    base,
    route: ROOT_ROUTE,
  },);
  /**
   What that address answered.
   */
  const outcome = await getOutcome({
    url,
    acceptEncoding: IDENTITY_ENCODING,
    ...(timeoutMs === undefined ? {} : { timeoutMs, }),
  },);
  if (outcome.kind === 'failure') {
    return {
      kind: 'failure',
      message: `${url} could not be read: ${outcome.message}`,
    };
  }
  /**
   The asset name the page's markup carries.
   */
  const assetName = fingerprintedAssetInHtml(outcome.response
    .body
    .toString('utf8',),);
  if (assetName === '') {
    return {
      kind: 'failure',
      message: `${url} names no fingerprinted asset, so the immutable class has nothing to be read from`,
    };
  }
  return {
    kind: 'asset',
    assetName,
  };
}

//endregion The asset a page names
