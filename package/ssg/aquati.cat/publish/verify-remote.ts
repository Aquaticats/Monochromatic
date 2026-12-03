/**
 The assertions `publish:verify` makes against a name that serves a build, one
 line each, every one reported before any failure ends the check.

 Every base answers the build manifest with the same build id and the same
 per-file digests; every sample route answers that file's own digest; a
 fingerprinted asset answers the immutable class and HTML the revalidating one;
 a missing path answers the not-found page with status 404; the origin's error
 response answers `no-store`; and one request that accepts `zstd` comes back
 compressed and shorter than the file it holds.

 Two rules shape the code:

 - a body is compared *decoded*, never as transferred bytes, because the three
   edges encode differently and the manifest's digest is of the file itself.
 - `no-store` and the compressed answer are asserted on the origin alone, because
   the mirrors set headers per object and compress on their own, and what each
   sends for an error is measured on the throwaway copies rather than assumed. A
   run with no origin among its bases, `--mirrors-only`, leaves both of those
   lines out and makes every other assertion.

 This module composes the assertion group each set of requests needs; the reading
 and the per-class assertions live in the modules beside it.

 @module
 */

import type { SiteBuildManifest, } from '../src/build/publish-manifest.ts';

import { UsageError, } from './options.ts';
import {
  assetLine,
  compressedLine,
  notFoundLines,
  revalidatingLine,
} from './verify-classes.ts';
import {
  entryFor,
  manifestDifference,
  routeLines,
} from './verify-digests.ts';
import {
  getOutcome,
  IDENTITY_ENCODING,
  NOT_FOUND_KEY,
  readBaseManifest,
  ROOT_INDEX_KEY,
  ROOT_ROUTE,
  routeUrl,
  withoutTrailingSlash,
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
async function baseLines(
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

/**
 Every assertion one publish check makes against the named bases.

 @internal

 @param build - build id every base must answer with

 @param bases - the names to check

 @param origin - the base an error response's `no-store` and the compressed
   answer are asserted on; absent when no base is the origin

 @param mirrorsOnly - whether every base is a mirror, which leaves the two
   assertions only the origin can pass out of the check

 @param timeoutMs - deadline for each request, the transport's own when absent

 @returns one line per assertion, in a stable order

 @throws UsageError when no base was named, when `origin` and `mirrorsOnly` are
   both given or neither is, or when the origin is not one of the bases

 @example
 ```ts
 const lines = await remoteLines({
   build: '2026.12.03.041500-4f3a1b2c9d0e',
   bases: ['https://aquati.cat'],
   origin: 'https://aquati.cat',
 });
 const mirrorLines = await remoteLines({
   build: '2026.12.03.041500-4f3a1b2c9d0e',
   bases: ['https://fastly.aquati.cat'],
   mirrorsOnly: true,
 });
 ```
 */
export async function remoteLines(
  {
    build,
    bases,
    origin,
    mirrorsOnly,
    timeoutMs,
  }: {
    readonly build: string;
    readonly bases: readonly string[];
    readonly origin?: string;
    readonly mirrorsOnly?: boolean;
    readonly timeoutMs?: number;
  },
): Promise<readonly VerifyLine[]> {
  if (bases.length === 0) {
    throw new UsageError(
      'no --base was given, so there is no name to ask about this build',
    );
  }
  /**
   The bases with their trailing slashes removed, so every appended path is
   exact.
   */
  const normalizedBases = bases.map(function normalized(base: string,) {
    return withoutTrailingSlash(base,);
  },);
  if ((mirrorsOnly === true) && (origin !== undefined)) {
    throw new UsageError(
      '--mirrors-only and --origin cannot be given together: --mirrors-only asserts every mirror assertion and no origin-only one, and --origin names the base those origin-only assertions are made on',
    );
  }
  if ((mirrorsOnly !== true) && (origin === undefined)) {
    throw new UsageError(
      'no --origin names the base whose error response and compressed answer are asserted, and no --mirrors-only says every base is a mirror, so no base is known to be the origin',
    );
  }
  /**
   Whether this run makes the two assertions only the origin can pass.
   */
  const assertsOriginClasses = mirrorsOnly !== true;
  /**
   The base the others are compared with: the origin, or the first base when no
   base is the origin.
   */
  const reference = assertsOriginClasses
    ? withoutTrailingSlash(origin ?? '',)
    : (normalizedBases[0] ?? '');
  if (assertsOriginClasses && (!normalizedBases.includes(reference,))) {
    throw new UsageError(
      `--origin ${reference} is not one of the bases: ${normalizedBases.join(', ',)}`,
    );
  }
  /**
   Each base's manifest, read once, all together.
   */
  const readManifests = await Promise.all(normalizedBases.map(
    async function readOne(base: string,) {
      return [
        base,
        await readBaseManifest({
          base,
          ...(timeoutMs === undefined ? {} : { timeoutMs, }),
        },),
      ] as const;
    },
  ),);
  /**
   The reference base's own read, the one the routes and the classes are taken
   from.
   */
  const [referenceRead,] = readManifests
    .filter(function isReference([base,]: readonly [
      string,
      BaseManifest
    ],) {
      return base === reference;
    },)
    .map(function toRead([, read,]: readonly [
      string,
      BaseManifest
    ],) {
      return read;
    },);
  /**
   The manifest every base is compared with, when it could be read at all.
   */
  const manifest = (referenceRead?.kind === 'manifest') ? referenceRead.manifest : undefined;
  /**
   The build id and digest assertions, one or two lines per base.
   */
  const manifestLinesByBase = readManifests.flatMap(
    function oneBase([base, read,]: readonly [
      string,
      BaseManifest
    ],) {
      return manifestLines({
        base,
        build,
        read,
        reference: {
          base: reference,
          ...(manifest === undefined ? {} : { manifest, }),
        },
      },);
    },
  );
  if (manifest === undefined) {
    return [
      ...manifestLinesByBase,
      verifyLine({
        ok: false,
        message: `${reference} answered no build manifest, so no route, asset, class or encoding was compared against it`,
      },),
    ];
  }
  //region The route, asset and class assertions, every base at once
  /**
   The fingerprinted asset name the root page carries, read before the classes
   are compared.
   */
  const asset = await namedAsset({
    base: reference,
    ...(timeoutMs === undefined ? {} : { timeoutMs, }),
  },);
  /**
   Each base's own assertions beyond the manifest, taken together so one base
   cannot hide another's failure.
   */
  const remainderByBase = await Promise.all(normalizedBases.map(
    function oneBase(base: string,) {
      return baseLines({
        base,
        manifest,
        asset,
        assertsNoStore: assertsOriginClasses && (base === reference),
        ...(timeoutMs === undefined ? {} : { timeoutMs, }),
      },);
    },
  ),);
  //endregion The route, asset and class assertions, every base at once
  /**
   Every assertion a mirror can pass.
   */
  const mirrorLines = [
    ...manifestLinesByBase,
    ...remainderByBase.flat(),
  ];
  if (!assertsOriginClasses) {
    return mirrorLines;
  }
  return [
    ...mirrorLines,
    await compressedLine({
      origin: reference,
      entry: entryFor({
        manifest,
        key: ROOT_INDEX_KEY,
      },),
      ...(timeoutMs === undefined ? {} : { timeoutMs, }),
    },),
  ];
}

//endregion The check
