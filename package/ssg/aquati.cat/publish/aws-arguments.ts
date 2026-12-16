/**
 The `aws` command lines one mirror publish is made of, and which bucket keys a
 new build prunes.

 Every command is built here as an argument vector, never as a shell string, so
 the tasks pass words to the CLI rather than a line to a shell, and a test can
 read the exact arguments the publish would send.

 The order those commands run in belongs to `aws-publish.ts`; this module only
 says what one step looks like. Two of its facts are load bearing and are stated
 where they are built: the rollback copy lives under `builds/<version>/`, which no
 manifest names, and the prune therefore skips that prefix by name.

 @module
 */

import {
  contentTypeForFileName,
  REVALIDATE_CACHE_CONTROL,
  SITE_BUILD_MANIFEST_FILE,
  type SiteBuildManifest,
} from '../src/build/publish-manifest.ts';

//region Names

/**
 Prefix under the bucket's root where each build's rollback copy lives.

 Nothing in the prefix is named by a manifest, so the prune has to skip it or it
 would delete the copy the same run just wrote.
 */
export const ROLLBACK_PREFIX = 'builds/';

/**
 File name of the signature the release carries beside its checksum manifest.
 */
const SIGNATURE_FILE_NAME = 'SHA256SUMS.gpg';

/**
 File name of the checksum manifest the signature covers.
 */
const CHECKSUMS_FILE_NAME = 'SHA256SUMS';

/**
 Extension of the archive a release carries.
 */
const ARCHIVE_EXTENSION = '.tar';

/**
 Prefix of that archive's own name, which ends with the build id.
 */
const ARCHIVE_NAME_PREFIX = 'aquati.cat_';

/**
 What `aws` answers when a listing found nothing, with `--output json`.
 */
const EMPTY_LISTING = 'null';

/**
 Argument every command sends first: which command of the CLI it is.
 */
const CLI_PROGRAM = 'aws';

/**
 Content type of the rollback copy's JSON manifest, which is read by a person or
 a later run rather than served.
 */
const JSON_CONTENT_TYPE = 'application/json';

//endregion Names

//region Two paths a publish needs

/**
 The archive name a release carries for one build.

 @internal

 @param build - build id the release is named for

 @returns the archive's file name, as the release job writes it

 @example
 ```ts
 archiveNameForBuild('2026.12.03.041500-4f3a1b2c9d0e');
 // 'aquati.cat_2026.12.03.041500-4f3a1b2c9d0e.tar'
 ```
 */
export function archiveNameForBuild(build: string,): string {
  return `${ARCHIVE_NAME_PREFIX}${build}${ARCHIVE_EXTENSION}`;
}

/**
 Every release asset a rollback copy holds, in the order the release job writes
 them.

 @internal

 @param build - build id the release is named for

 @returns the three asset names

 @example
 ```ts
 releaseAssetNames('2026.12.03.041500-4f3a1b2c9d0e');
 // ['aquati.cat_2026.12.03.041500-4f3a1b2c9d0e.tar', 'SHA256SUMS', 'SHA256SUMS.gpg']
 ```
 */
export function releaseAssetNames(build: string,): readonly string[] {
  return [
    archiveNameForBuild(build,),
    CHECKSUMS_FILE_NAME,
    SIGNATURE_FILE_NAME,
  ];
}

//endregion Two paths a publish needs

//region One command each

/**
 The address one key has under one bucket.

 @internal

 @param bucket - bucket name, with no scheme and no slashes

 @param key - key, as the manifest spells it

 @returns the S3 address that key is written to

 @example
 ```ts
 objectAddress({ bucket: 'aquaticats-aquati-cat-site', key: 'en/about.html' });
 // 's3://aquaticats-aquati-cat-site/en/about.html'
 ```
 */
export function objectAddress(
  {
    bucket,
    key,
  }: {
    readonly bucket: string;
    readonly key: string;
  },
): string {
  return `s3://${bucket}/${key}`;
}

/**
 The command that lists every key under one bucket.

 @internal

 @param bucket - bucket to list

 @returns the argument vector, query included so the answer is keys alone

 @example
 ```ts
 listArguments({ bucket: 'aquaticats-aquati-cat-site' });
 ```
 */
export function listArguments({ bucket, }: { readonly bucket: string; },): readonly string[] {
  return [
    CLI_PROGRAM,
    's3api',
    'list-objects-v2',
    '--bucket',
    bucket,
    '--query',
    'Contents[].Key',
    '--output',
    'json',
  ];
}

/**
 The command that uploads one served file with its own metadata.

 @internal

 @param bucket - bucket the file is written into

 @param key - key the file is written as

 @param sourcePath - file on this machine to read

 @param contentType - type the object answers with

 @param cacheControl - class the object answers with

 @returns the argument vector

 @example
 ```ts
 uploadArguments({
   bucket: 'aquaticats-aquati-cat-site',
   key: 'en/about.html',
   sourcePath: 'dist/en/about.html',
   contentType: 'text/html; charset=utf-8',
   cacheControl: 'no-cache',
 });
 ```
 */
export function uploadArguments(
  {
    bucket,
    key,
    sourcePath,
    contentType,
    cacheControl,
  }: {
    readonly bucket: string;
    readonly key: string;
    readonly sourcePath: string;
    readonly contentType: string;
    readonly cacheControl: string;
  },
): readonly string[] {
  return [
    CLI_PROGRAM,
    's3',
    'cp',
    sourcePath,
    objectAddress({
      bucket,
      key,
    },),
    '--cache-control',
    cacheControl,
    '--content-type',
    contentType,
  ];
}

/**
 The command that deletes one key.

 @internal

 @param bucket - bucket the key lives in

 @param key - key to remove

 @returns the argument vector

 @example
 ```ts
 deleteArguments({ bucket: 'aquaticats-aquati-cat-site', key: 'old-page.html' });
 ```
 */
export function deleteArguments(
  {
    bucket,
    key,
  }: {
    readonly bucket: string;
    readonly key: string;
  },
): readonly string[] {
  return [
    CLI_PROGRAM,
    's3',
    'rm',
    objectAddress({
      bucket,
      key,
    },),
  ];
}

/**
 The command that writes one key's contents to standard output.

 @internal

 @param bucket - bucket the key lives in

 @param key - key to read

 @returns the argument vector, whose `-` target is standard output

 @example
 ```ts
 readArguments({ bucket: 'aquaticats-aquati-cat-site', key: 'site-build.json' });
 ```
 */
export function readArguments(
  {
    bucket,
    key,
  }: {
    readonly bucket: string;
    readonly key: string;
  },
): readonly string[] {
  return [
    CLI_PROGRAM,
    's3',
    'cp',
    objectAddress({
      bucket,
      key,
    },),
    '-',
  ];
}

/**
 The command that reads one key's own headers back without downloading it.

 @internal

 @param bucket - bucket the key lives in

 @param key - key to read

 @returns the argument vector

 @example
 ```ts
 headArguments({ bucket: 'aquaticats-aquati-cat-site', key: 'site-build.json' });
 ```
 */
export function headArguments(
  {
    bucket,
    key,
  }: {
    readonly bucket: string;
    readonly key: string;
  },
): readonly string[] {
  return [
    CLI_PROGRAM,
    's3api',
    'head-object',
    '--bucket',
    bucket,
    '--key',
    key,
  ];
}

/**
 The command that copies one file into a build's rollback prefix.

 The copy revalidates rather than never expiring: it is downloaded by a later
 rollback or by a person, never served to a visitor.

 @internal

 @param bucket - bucket the copy is written into

 @param build - build id the copy belongs to

 @param fileName - asset name inside the release

 @param sourcePath - file on this machine to read

 @returns the argument vector

 @example
 ```ts
 rollbackCopyArguments({
   bucket: 'aquaticats-aquati-cat-site',
   build: '2026.12.03.041500-4f3a1b2c9d0e',
   fileName: 'SHA256SUMS',
   sourcePath: 'release-assets/SHA256SUMS',
 });
 ```
 */
export function rollbackCopyArguments(
  {
    bucket,
    build,
    fileName,
    sourcePath,
  }: {
    readonly bucket: string;
    readonly build: string;
    readonly fileName: string;
    readonly sourcePath: string;
  },
): readonly string[] {
  return [
    CLI_PROGRAM,
    's3',
    'cp',
    sourcePath,
    objectAddress({
      bucket,
      key: `${ROLLBACK_PREFIX}${build}/${fileName}`,
    },),
    '--cache-control',
    REVALIDATE_CACHE_CONTROL,
    '--content-type',
    (fileName === SITE_BUILD_MANIFEST_FILE)
      ? JSON_CONTENT_TYPE
      : contentTypeForFileName(fileName,),
  ];
}

//endregion One command each

//region What the prune removes

/**
 The keys a new build prunes: everything under the bucket's root that the
 manifest does not name, except the manifest itself and the rollback prefix.

 The manifest is skipped because it is written after the prune, and the prefix is
 skipped because it holds the rollback copies the same run has just written and
 no manifest names them.

 @internal

 @param existingKeys - keys the bucket held before this publish

 @param manifest - the manifest this publish writes

 @returns the keys to remove, sorted so two runs of the same state agree

 @example
 ```ts
 prunableKeys({ existingKeys: ['old-page.html', 'site-build.json'], manifest });
 // ['old-page.html']
 ```
 */
export function prunableKeys(
  {
    existingKeys,
    manifest,
  }: {
    readonly existingKeys: readonly string[];
    readonly manifest: SiteBuildManifest;
  },
): readonly string[] {
  return existingKeys
    .filter(function isUnnamed(key: string,) {
      if (key === SITE_BUILD_MANIFEST_FILE)
        return false;
      if (key.startsWith(ROLLBACK_PREFIX,))
        return false;
      return manifest.files[key] === undefined;
    },)
    .toSorted(function byKey(
      left: string,
      right: string,
    ) {
      return (left < right) ? (-1) : 1;
    },);
}

/**
 Parse a listing's own answer, keeping what it held in the failure.

 @internal

 @param listingText - the answer as `aws` wrote it, named in the failure

 @param trimmed - the same answer trimmed, which is what is parsed

 @returns whatever the answer held

 @throws Error when the answer is not JSON
 */
function parseListingJson(
  {
    listingText,
    trimmed,
  }: {
    readonly listingText: string;
    readonly trimmed: string;
  },
): unknown {
  try {
    return JSON.parse(trimmed,);
  }
  catch (cause) {
    throw new Error(
      `the listing answered ${JSON.stringify(listingText,)}, which is not JSON: ${String(cause,)}`,
      { cause, },
    );
  }
}

/**
 The keys a listing answered with.

 @internal

 @param listingText - `aws` output for a keys-only listing

 @returns the keys, empty when the bucket held nothing

 @throws Error when the answer is neither a list of strings nor `null`

 @example
 ```ts
 parseKeyListing('["en/about.html","index.html"]');
 // ['en/about.html', 'index.html']
 ```
 */
export function parseKeyListing(listingText: string,): readonly string[] {
  /**
   The trimmed answer, which is `null` for a bucket with no keys.
   */
  const trimmed = listingText.trim();
  if (trimmed === EMPTY_LISTING)
    return [];
  /**
   The parsed answer, whose shape is checked below.
   */
  const parsed = parseListingJson({
    listingText,
    trimmed,
  },);
  if (!Array.isArray(parsed,)) {
    throw new Error(
      `the listing answered ${JSON.stringify(parsed,)}, and a keys-only listing is an array of strings`,
    );
  }
  return parsed.map(function toKey(value: unknown,) {
    if ((typeof value) !== 'string') {
      throw new Error(
        `the listing holds ${JSON.stringify(value,)}, and a keys-only listing holds strings`,
      );
    }
    return value;
  },);
}

//endregion What the prune removes
