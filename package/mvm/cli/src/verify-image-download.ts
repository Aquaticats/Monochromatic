/**
 Match downloaded files to the evidence for their source before publication.
 Fixed releases have repository digests. Moving releases remember the publisher
 digest that matched the last successful download. ReactOS nightlies instead
 retain a first-observed digest for each immutable build address.

 @module
 */

import { createHash, } from 'node:crypto';
import { createReadStream, } from 'node:fs';
import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';
import { IMAGES_DIR, } from './config.ts';
import {
  checkedSha256,
  ImageVerificationError,
} from './published-image-digests.ts';
import type { ImageDigest, } from './registry.ts';
import { writeCacheFileIntoPlace, } from './write-cache-file-into-place.ts';

/**
 Image verification diagnostics.
 */
const l = tagged({ tag: 'mvm', },);

//region Fingerprints

/**
 Read a complete file with bounded memory, including multi-gigabyte installer ISOs.

 @param path - candidate cache file or completed temporary file

 @param algorithm - hash named by the release

 @returns lowercase digest of every byte

 @throws Error if reading the file fails

 @example
 ```ts
 const digest = await fileDigest({ path, algorithm: 'sha256' });
 ```
 */
export async function fileDigest({
  path,
  algorithm,
}: {
  readonly path: string;
  readonly algorithm: ImageDigest['algorithm'];
},): Promise<string> {
  /**
   Feed the digest one chunk at a time without an intermediate copy.
   */
  const hash = createHash(algorithm,);
  for await (const bytes of createReadStream(path,)) {
    if (!(bytes instanceof Uint8Array))
      throw new ImageVerificationError(`Expected file bytes when reading ${path}.`,);
    hash.update(bytes,);
  }
  return hash.digest('hex',);
}

/**
 Reject the candidate before a rename could replace a working cache entry.

 @param source - artifact whose bytes were checked

 @param expected - independent checksum or first-seen nightly digest

 @param actual - result computed on the downloaded bytes

 @throws ImageVerificationError if those bytes differ

 @example
 ```ts
 requireDigest({ source, expected, actual });
 ```
 */
export function requireDigest({
  source,
  expected,
  actual,
}: {
  readonly source: string;
  readonly expected: ImageDigest;
  readonly actual: string;
},): void {
  if (expected.hex !== actual)
    throw new ImageVerificationError(
      `${expected.algorithm} digest mismatch for ${source}. Expected ${expected.hex}, received ${actual}. Check the source and retry. The previous download has been left alone.`,
    );
}

//endregion Fingerprints

//region Cache evidence for moving releases and nightly builds

/**
 Each source has its own record even when the destination filename is reused.
 */
export type MovingSource = 'cachyos-sha256sums' | 'ubuntu-sha256sums' | 'winfsp-release' | 'reactos-nightly';

/**
 A nightly build has no publisher digest. Never reuse its record as publisher evidence.
 */
export const NIGHTLY = 'reactos-nightly' as const;

/**
 Only a matching receipt in this namespace can verify a previously fetched file.
 */
type Receipt = {
  /**
   Address of the image or release metadata that selected this file.
   */
  readonly url: string;
  /**
   Separates publisher evidence from first-observed nightly fingerprints.
   */
  readonly integrity: MovingSource;
  /**
   Content key for a moving publisher, derived from the local bytes.
   */
  readonly cached?: string;
};

/**
 Nightly archives live in disposable bake folders. The comparison survives the bake.

 @param url - immutable build or publisher address

 @param integrity - policy for this source

 @returns record path derived from the complete source identity
 */
function receiptPath({
  url,
  integrity,
  cached,
}: Receipt,): string {
  /**
   Hash the URL so its path separators cannot create directories.
   */
  const key = createHash('sha256',)
    .update(url,)
    .digest('hex',);
  // First-seen nightly pins bind the build address. A publisher receipt instead
  // belongs to the verified content, so an interrupted replacement cannot
  // invalidate offline use of the previous download.
  if (integrity === NIGHTLY)
    return join(
      IMAGES_DIR,
      '.verification',
      integrity,
      key,
    );
  if (cached === undefined)
    throw new ImageVerificationError(`Missing local digest for ${url}.`,);
  return join(
    IMAGES_DIR,
    '.verification',
    integrity,
    key,
    cached,
  );
}

/**
 Read the recorded digest without treating a missing file as proof.

 @param source - source and kind of evidence to match

 @returns digest when the cache carries one

 @throws Error on malformed or unreadable evidence

 @example
 ```ts
 const { digest } = await previousDigest({ url, integrity: 'reactos-nightly' });
 ```
 */
export async function previousDigest(source: Receipt,): Promise<{ readonly digest?: ImageDigest }> {
  if ((source.integrity !== NIGHTLY) && (source.cached === undefined))
    return {};
  /**
   Record for this exact source.
   */
  const path = receiptPath(source,);
  try {
    /**
     The record is the raw hex digest, with no filename or delimiter.
     */
    const hex = await readFile(
      path,
      'utf8',
    );
    return { digest: checkedSha256({
      hex,
      source: path,
    },), };
  }
  catch (error) {
    if ((source.integrity !== NIGHTLY) && (error instanceof ImageVerificationError)) {
      tagged({
        tag: previousDigest.name,
        l,
      },)
        .warn(`Checking ${source.url} against its publisher because the local record is invalid. ${String(error,)}`,);
      return {};
    }
    if (!hasErrorCode({
      code: 'ENOENT',
      error,
    },))
      throw error;
    tagged({
      tag: previousDigest.name,
      l,
    },)
      .debug(`no verification record for ${source.url}: ${String(error,)}`,);
    return {};
  }
}

/**
 Store the digest in the image cache. A concurrent first nightly observation wins.
 Recheck that winner before using a build another process downloaded too.

 @param source - identity of this download

 @param hex - checksum that matched the bytes

 @throws Error when the record cannot be written or the same nightly yielded different bytes

 @example
 ```ts
 await rememberDigest({ source, hex });
 ```
 */
export async function rememberDigest({
  source,
  hex,
}: {
  readonly source: Receipt;
  readonly hex: string;
},): Promise<void> {
  /**
   Only a moving publisher's new release may change the expected digest for its address.
   */
  const result = await writeCacheFileIntoPlace({
    destPath: receiptPath({
      ...source,
      cached: hex,
    },),
    replace: source.integrity !== NIGHTLY,
    write: async function store(temporaryPath,) {
      await writeFile(
        temporaryPath,
        hex,
      );
    },
  },);
  if (result === 'kept-existing') {
    /**
     A simultaneous bake published evidence first.
     */
    const { digest, } = await previousDigest(source,);
    if (digest === undefined)
      throw new ImageVerificationError(`Verification record for ${source.url} disappeared during the download. Retry the bake.`,);
    requireDigest({
      source: source.url,
      expected: digest,
      actual: hex,
    },);
  }
}

//endregion Cache evidence for moving releases and nightly builds
