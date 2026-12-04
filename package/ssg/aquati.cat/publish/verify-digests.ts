/**
 The digest assertions `publish:verify` makes: every base holds the origin's
 per-file digests, and every sample route answers its own file's digest.

 A body is compared decoded, never as transferred bytes, because the three edges
 encode differently and the manifest's digest is of the file itself. Every route
 request therefore asks for no encoding.

 @module
 */

import { nonNullishOrThrow, } from '@monochromatic-dev/or-throw-core/ts';

import { sha256Buffer, } from '../src/build/fingerprint-naming.ts';
import type {
  SiteBuildFileEntry,
  SiteBuildManifest,
} from '../src/build/publish-manifest.ts';

import {
  getOutcome,
  IDENTITY_ENCODING,
  OK_STATUS,
  routeUrl,
} from './verify-read.ts';
import { sampleRoutes, } from './verify-routes.ts';
import {
  verifyLine,
  type VerifyLine,
} from './verify-lines.ts';

//region Comparing manifests

/**
 One entry as a sentence, for a line that says what differs.

 @internal

 @param manifest - the manifest to read the entry from

 @param key - file to describe

 @returns the file's digest, or that this manifest does not name it
 */
function describeEntry(
  {
    manifest,
    key,
  }: {
    readonly manifest: SiteBuildManifest;
    readonly key: string;
  },
): string {
  /**
   The entry this manifest holds for the file, when it holds one.
   */
  const entry = manifest.files[key];
  if (entry === undefined)
    return 'not listed';
  return `sha256 ${entry.sha256}, ${String(entry.bytes,)} bytes`;
}

/**
 The first file two manifests disagree about, as a sentence, or the empty string
 when they agree on every file.

 @internal

 @param origin - the manifest every base is compared with

 @param other - the manifest under comparison

 @returns what differs, naming the first file that does

 @example
 ```ts
 const difference = manifestDifference({ origin, other }); // '' when they agree
 ```
 */
export function manifestDifference(
  {
    origin,
    other,
  }: {
    readonly origin: SiteBuildManifest;
    readonly other: SiteBuildManifest;
  },
): string {
  /**
   Every key either manifest names, sorted so the answer does not depend on
   insertion order.
   */
  const keys = [...new Set([
    ...Object.keys(origin.files,),
    ...Object.keys(other.files,),
  ],),].toSorted(function byKey(
    left: string,
    right: string,
  ) {
    return (left < right) ? (-1) : 1;
  },);
  /**
   The first key whose entry differs, or undefined when none does.
   */
  const differing = keys.find(function differs(key: string,) {
    /**
     The entry the origin holds for this key, when it holds one.
     */
    const here = origin.files[key];
    /**
     The entry the other base holds for this key, when it holds one.
     */
    const there = other.files[key];
    return (here === undefined)
      || (there === undefined)
      || (here.sha256 !== there.sha256);
  },);
  if (differing === undefined)
    return '';
  return `${differing} is ${
    describeEntry({
      manifest: origin,
      key: differing,
    },)
  } on the origin and ${
    describeEntry({
      manifest: other,
      key: differing,
    },)
  } here`;
}

//endregion Comparing manifests

//region Routes

/**
 The manifest entry a key must have, for a caller that derived the key from the
 manifest itself.

 @internal

 @param manifest - the manifest the key came from

 @param key - key to read

 @returns that key's entry

 @throws Error when the manifest holds no entry for a key it was read for, which
   means the caller derived the key from a different manifest
 */
export function entryFor(
  {
    manifest,
    key,
  }: {
    readonly manifest: SiteBuildManifest;
    readonly key: string;
  },
): SiteBuildFileEntry {
  return nonNullishOrThrow(manifest.files[key],);
}

/**
 The assertion about every sample route on one base: each answers its own file's
 digest.

 @internal

 @param base - base address, without a trailing slash

 @param manifest - the origin's manifest, whose keys the routes came from

 @param timeoutMs - deadline for each exchange, the transport's own when absent

 @returns one line per route

 @example
 ```ts
 const lines = await routeLines({ base: 'https://aquati.cat', manifest });
 ```
 */
export function routeLines(
  {
    base,
    manifest,
    timeoutMs,
  }: {
    readonly base: string;
    readonly manifest: SiteBuildManifest;
    readonly timeoutMs?: number;
  },
): Promise<readonly VerifyLine[]> {
  return Promise.all(sampleRoutes({ manifest, },)
    .map(async function oneRoute(route,) {
      /**
       That route's answer on this base.
       */
      const outcome = await getOutcome({
        url: routeUrl({
          base,
          route: route.route,
        },),
        acceptEncoding: IDENTITY_ENCODING,
        ...(timeoutMs === undefined ? {} : { timeoutMs, }),
      },);
      /**
       The entry this route must answer with.
       */
      const entry = entryFor({
        manifest,
        key: route.key,
      },);
      if (outcome.kind === 'failure') {
        return verifyLine({
          ok: false,
          message: `${routeUrl({
            base,
            route: route.route,
          },)} could not be read: ${outcome.message}`,
        },);
      }
      /**
       Digest of the body as it arrived, which is the file itself for a request
       that asked for no encoding.
       */
      const digest = sha256Buffer(outcome.response
        .body,);
      return verifyLine({
        ok: (outcome.response
          .status
          === OK_STATUS) && (digest === entry.sha256),
        message: `${routeUrl({
          base,
          route: route.route,
        },)} answers ${route.key}: status ${String(outcome.response
          .status,)} and sha256 ${digest}, expected sha256 ${entry.sha256}`,
      },);
    },),);
}

//endregion Routes
