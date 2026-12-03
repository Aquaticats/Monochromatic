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
 - `no-store` is asserted on the origin alone, because the mirrors set headers per
   object and what each sends for an error is measured on the throwaway copies
   rather than assumed.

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
 it shares with the origin.

 @internal

 @param base - base address, without a trailing slash

 @param build - build id the check expects

 @param read - that base's manifest, or why it could not be read

 @param origin - the origin's manifest, absent when it could not be read

 @returns one line per assertion

 @example
 ```ts
 const lines = manifestLines({ base, build, read, origin: manifest });
 ```
 */
export function manifestLines(
  {
    base,
    build,
    read,
    origin,
  }: {
    readonly base: string;
    readonly build: string;
    readonly read: BaseManifest;
    readonly origin?: SiteBuildManifest;
  },
): readonly VerifyLine[] {
  if (read.kind === 'failure') {
    return [verifyLine({
      ok: false,
      message: read.message,
    },),];
  }
  /**
   What this base's files differ in from the origin's, empty when nothing does.
   */
  const difference = (origin === undefined)
    ? ''
    : manifestDifference({
      origin,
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
      message: `${base} holds the origin's per-file digests${difference === '' ? '' : `; ${difference}`}`,
    },),
  ];
}

//endregion The manifest a base answers with

//region The asset a page names

/**
 The file name of the fingerprinted asset the root page names, read from the
 origin.

 @internal

 @param origin - the origin, without a trailing slash

 @param timeoutMs - deadline for the exchange, the transport's own when absent

 @returns the name, or why the page could not be read or named none

 @example
 ```ts
 const asset = await namedAsset({ origin: 'https://aquati.cat' });
 ```
 */
export async function namedAsset(
  {
    origin,
    timeoutMs,
  }: {
    readonly origin: string;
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
   The root page's own address on the origin.
   */
  const url = routeUrl({
    base: origin,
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

 @param manifest - the origin's manifest

 @param asset - the fingerprinted asset the root page named, or why it named none

 @param assertsNoStore - whether this base is the origin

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

 @param origin - the base an error response's `no-store` is asserted on

 @param timeoutMs - deadline for each request, the transport's own when absent

 @returns one line per assertion, in a stable order

 @throws UsageError when the origin is not one of the bases, or no base was named

 @example
 ```ts
 const lines = await remoteLines({
   build: '2026.12.03.041500-4f3a1b2c9d0e',
   bases: ['https://aquati.cat'],
   origin: 'https://aquati.cat',
 });
 ```
 */
export async function remoteLines(
  {
    build,
    bases,
    origin,
    timeoutMs,
  }: {
    readonly build: string;
    readonly bases: readonly string[];
    readonly origin: string;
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
  /**
   The origin, spelled the same way as the bases it is compared with.
   */
  const normalizedOrigin = withoutTrailingSlash(origin,);
  if (!normalizedBases.includes(normalizedOrigin,)) {
    throw new UsageError(
      `--origin ${normalizedOrigin} is not one of the bases: ${normalizedBases.join(', ',)}`,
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
   The origin's own read, the one the routes and the classes are taken from.
   */
  const [originRead,] = readManifests
    .filter(function isOrigin([base,]: readonly [
      string,
      BaseManifest
    ],) {
      return base === normalizedOrigin;
    },)
    .map(function toRead([, read,]: readonly [
      string,
      BaseManifest
    ],) {
      return read;
    },);
  /**
   The origin's manifest, when it could be read at all.
   */
  const manifest = (originRead?.kind === 'manifest') ? originRead.manifest : undefined;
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
        ...(manifest === undefined ? {} : { origin: manifest, }),
      },);
    },
  );
  if (manifest === undefined) {
    return [
      ...manifestLinesByBase,
      verifyLine({
        ok: false,
        message: `the origin ${normalizedOrigin} answered no build manifest, so no route, asset, class or encoding was compared`,
      },),
    ];
  }
  //region The route, asset and class assertions, every base at once
  /**
   The fingerprinted asset name the root page carries, read before the classes
   are compared.
   */
  const asset = await namedAsset({
    origin: normalizedOrigin,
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
        assertsNoStore: base === normalizedOrigin,
        ...(timeoutMs === undefined ? {} : { timeoutMs, }),
      },);
    },
  ),);
  //endregion The route, asset and class assertions, every base at once
  return [
    ...manifestLinesByBase,
    ...remainderByBase.flat(),
    await compressedLine({
      origin: normalizedOrigin,
      entry: entryFor({
        manifest,
        key: ROOT_INDEX_KEY,
      },),
      ...(timeoutMs === undefined ? {} : { timeoutMs, }),
    },),
  ];
}

//endregion The check
