/**
 The build manifest `dist/site-build.json`, and the cache classes a served file
 falls in.

 One walk of `dist/` after the compression stage lists every file a visitor is
 served, with its digest, its size, its content type and its cache class. The
 publish tasks read it: `publish:aws` copies each entry's metadata onto the S3
 object, `publish:verify` compares a response against the entry, and the origin's
 Caddy block carries the same two cache classes as header rules.

 What the walk leaves out, and why:

 - a `.zst` companion, because no visitor asks for one by name: the origin's
   `precompressed` picks it for a request that accepts `zstd`, and the archive
   accounts for its bytes;
 - `site-build.json` itself, because it is written before its own digest could
   be taken, so it lists every file but not itself;
 - the package's own built artifact under `final/`, the dependency tree under
   `node_modules/`, hidden directories, and the build's `*.tsbuildinfo` and
   `*.jsonl` leftovers, none of which is a page a visitor may fetch.

 The three cache classes are written here and nowhere else: a name holding a
 ten-hex fingerprint is `immutable`, every other served file revalidates, and an
 error response is `no-store`, which only a server configuration sets, so no
 manifest entry carries it.

 @module
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { sha256Buffer, } from './fingerprint-naming.ts';
import {
  SITE_BUILD_MANIFEST_FILE,
  siteBuildServedPaths,
} from './site-build-walk.ts';

//region Names and classes

/**
 File name of the manifest, written at the top of `dist/`.
 
 Re-exported from the walk module, which owns the constant because it reads the
 name to leave the manifest out of its own result.
 */
export { SITE_BUILD_MANIFEST_FILE, } from './site-build-walk.ts';

/**
 Version of the manifest's own shape, so a reader can refuse a form it does not
 know instead of misreading one.
 */
export const SITE_BUILD_SCHEMA_VERSION = 1;

/**
 Cache class of a file whose name holds a content fingerprint: it is never
 revalidated, because a change to its bytes changes its name.
 */
export const IMMUTABLE_CACHE_CONTROL = 'public, max-age=31536000, immutable';

/**
 Cache class of every served file without a fingerprint: a reader revalidates it
 on each visit, which is what makes a new build visible at once.
 */
export const REVALIDATE_CACHE_CONTROL = 'no-cache';

/**
 Cache class of an error response, which only a server configuration sets: a
 missing fingerprinted asset must not be pinned for a year by the immutable
 class its name would otherwise earn.
 */
export const ERROR_RESPONSE_CACHE_CONTROL = 'no-store';

/**
 Hex characters a content fingerprint is spelled with, as
 `fingerprint-naming.ts` writes one.
 */
const FINGERPRINT_HEX_LENGTH = 10;

/**
 One hexadecimal digit, lowercase, the alphabet a fingerprint uses.
 */
const HEX_DIGITS = new Set([
  '0',
  '1',
  '2',
  '3',
  '4',
  '5',
  '6',
  '7',
  '8',
  '9',
  'a',
  'b',
  'c',
  'd',
  'e',
  'f',
],);

/**
 Length of an ISO-8601 timestamp with second precision, before the trailing `Z`.
 */
const ISO_SECONDS_LENGTH = 19;

/**
 Length of a full commit hash, as `git rev-parse` writes one.
 */
const FULL_COMMIT_HASH_LENGTH = 40;

/**
 What a served file's cache class is called: a fingerprinted name, or every
 other name.
 */
export type ServedFileKind = 'immutable' | 'revalidating';

/**
 One served file as the manifest records it.
 */
export type SiteBuildFileEntry = {
  readonly sha256: string;
  readonly bytes: number;
  readonly contentType: string;
  readonly cacheControl: string;
};

/**
 The manifest itself: one build id, the commit it was built from, the clock the
 walk ran at, the languages the content holds, and one entry per served file.
 */
export type SiteBuildManifest = {
  readonly schemaVersion: number;
  readonly build: string;
  readonly commit: string;
  readonly builtAt: string;
  readonly languages: readonly string[];
  readonly files: Readonly<Record<string, SiteBuildFileEntry>>;
};

/**
 Report whether one dot-separated segment of a file name is a fingerprint: ten
 lowercase hex characters, with a dot on each side.

 @internal

 @param segments - the name split on its dots

 @param index - position of the segment under test

 @returns true when that segment is a fingerprint bounded by dots
 */
function isFingerprintSegment(
  {
    segments,
    index,
  }: {
    readonly segments: readonly string[];
    readonly index: number;
  },
): boolean {
  if ((index === 0) || (index === (segments.length - 1)))
    return false;
  /**
   The segment this position holds.
   */
  const segment = segments[index] ?? '';
  if (segment.length !== FINGERPRINT_HEX_LENGTH)
    return false;
  return Array.from(segment,)
    .every(function isLowercaseHexDigit(character: string,) {
      return HEX_DIGITS.has(character,);
    },);
}

/**
 Report whether a file name carries a ten-hex content fingerprint, which is the
 whole test for the immutable class.

 The name is split on its dots, so the shape found is exactly the one the
 fingerprinting stage writes: a dot, ten lowercase hex characters, then a dot.

 @internal

 @param fileName - base name of a served file, without directories

 @returns true when the name holds a fingerprint

 @example
 ```ts
 isFingerprintedFileName('styles.ff45fb5dc8.css'); // true
 isFingerprintedFileName('pagefind.ca_7acc381eb7.pf_meta'); // false
 ```
 */
export function isFingerprintedFileName(fileName: string,): boolean {
  /**
   The name's segments, the fingerprint being one of the middle ones.
   */
  const segments = fileName.split('.',);
  return segments.some(function isFingerprintAt(
    _segment: string,
    index: number,
  ) {
    return isFingerprintSegment({
      segments,
      index,
    },);
  },);
}

/**
 Pit a served file in one of the two classes a manifest entry may carry.

 @internal

 @param fileName - base name of a served file, without directories

 @returns the class the name falls in

 @example
 ```ts
 servedFileKind('en/about.html'); // 'revalidating'
 ```
 */
export function servedFileKind(fileName: string,): ServedFileKind {
  return isFingerprintedFileName(fileName,) ? 'immutable' : 'revalidating';
}

/**
 The `Cache-Control` value a class is served with.

 @internal

 @param kind - class the file falls in

 @returns the header value for that class

 @example
 ```ts
 cacheControlForKind('immutable'); // 'public, max-age=31536000, immutable'
 ```
 */
export function cacheControlForKind(kind: ServedFileKind,): string {
  return (kind === 'immutable')
    ? IMMUTABLE_CACHE_CONTROL
    : REVALIDATE_CACHE_CONTROL;
}

//endregion Names and classes

//region Content types

/**
 Content type per extension a build writes, so an S3 object answers with the
 type its consumer needs instead of an opaque default.

 Every text form names its charset, because the content's languages include
 characters a reader must not guess the encoding of. A pagefind index part
 carries no type a consumer reads, so it is served as opaque bytes.
 */
const CONTENT_TYPES: Readonly<Record<string, string>> = {
  '.html': 'text/html; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.json': 'application/json',
  '.webmanifest': 'application/manifest+json',
  '.txt': 'text/plain; charset=utf-8',
  '.mdx': 'text/markdown; charset=utf-8',
  '.xml': 'application/xml',
  '.woff2': 'font/woff2',
  '.ico': 'image/vnd.microsoft.icon',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg',
  '.avif': 'image/avif',
  '.pdf': 'application/pdf',
  '.wasm': 'application/wasm',
  '.pagefind': 'application/octet-stream',
  '.pf_fragment': 'application/octet-stream',
  '.pf_index': 'application/octet-stream',
  '.pf_meta': 'application/octet-stream',
};

/**
 Type given to a file whose extension the table does not name.

 @internal
 */
const DEFAULT_CONTENT_TYPE = 'application/octet-stream';

/**
 The content type a served file is answered with.

 @internal

 @param fileName - base name of a served file, without directories

 @returns the type the edge records for that file

 @example
 ```ts
 contentTypeForFileName('manifest.webmanifest'); // 'application/manifest+json'
 ```
 */
export function contentTypeForFileName(fileName: string,): string {
  /**
   Offset of the extension's dot; -1 when the name carries no extension.
   */
  const lastDot = fileName.lastIndexOf('.',);
  if (lastDot === (-1))
    return DEFAULT_CONTENT_TYPE;
  /**
   Extension in lowercase, because a name's case says nothing about its type.
   */
  const extension = fileName.slice(lastDot,)
    .toLowerCase();
  return CONTENT_TYPES[extension] ?? DEFAULT_CONTENT_TYPE;
}

//endregion Content types

//region Writing and reading

/**
 A manifest that cannot describe a build: an id or commit the publish could not
 address, or a value at the manifest's own path that is not this shape.
 */
export class SiteBuildManifestError extends Error {
  /**
   Build one manifest error.

   @internal

   @param message - what is wrong with the manifest, naming the value it is about

   @param options - standard error options; `cause` chains a read or parse failure
   */
  constructor(
    message: string,
    options?: Readonly<ErrorOptions>,
  ) {
    super(
      message,
      options,
    );
    this.name = 'SiteBuildManifestError';
  }
}

/**
 The ISO-8601 instant of a walk, at the second precision the manifest records.

 @internal

 @param instant - clock the walk read

 @returns the same instant as `2026-12-03T04:15:00Z`
 */
function utcSecondStamp(instant: Date,): string {
  return `${instant.toISOString()
    .slice(
      0,
      ISO_SECONDS_LENGTH,
    )
  }Z`;
}

/**
 Refuse a build id or a commit the release could not address.

 @internal

 @param build - build id stamped into the manifest

 @param commit - commit the build was made from

 @throws SiteBuildManifestError when either is empty or malformed
 */
function requireAddressableBuild(
  {
    build,
    commit,
  }: {
    readonly build: string;
    readonly commit: string;
  },
): void {
  if (build.trim() === '') {
    throw new SiteBuildManifestError(
      'the build id is empty, so no release and no check could name this build',
    );
  }
  if (commit.length !== FULL_COMMIT_HASH_LENGTH) {
    throw new SiteBuildManifestError(
      `the commit is ${commit.length} characters, and a full hash is ${FULL_COMMIT_HASH_LENGTH}`,
    );
  }
  /**
   Offset of the first character of the commit that is no lowercase hex digit,
   or -1 when every character is one.
   */
  const offendingOffset = Array.from(commit,)
    .findIndex(function isNotHexDigit(character: string,) {
      return !HEX_DIGITS.has(character,);
    },);
  if (offendingOffset !== (-1)) {
    throw new SiteBuildManifestError(
      `the commit holds ${commit.charAt(offendingOffset,)} at offset ${offendingOffset}, which is no lowercase hex digit`,
    );
  }
}

/**
 Read one file's bytes, naming what could not be read.

 @internal

 @param filePath - file to read

 @param description - what the file is, named in the failure

 @returns the file's bytes

 @throws SiteBuildManifestError when the file cannot be read
 */
async function readFileBytes(
  {
    filePath,
    description,
  }: {
    readonly filePath: string;
    readonly description: string;
  },
): Promise<Buffer> {
  try {
    return await readFile(filePath,);
  }
  catch (cause) {
    throw new SiteBuildManifestError(
      `cannot read ${description}: ${String(cause,)}`,
      { cause, },
    );
  }
}

/**
 Read one file's text, naming what could not be read.

 @internal

 @param filePath - file to read

 @param description - what the file is, named in the failure

 @returns the file's text

 @throws SiteBuildManifestError when the file cannot be read
 */
async function readFileText(
  {
    filePath,
    description,
  }: {
    readonly filePath: string;
    readonly description: string;
  },
): Promise<string> {
  try {
    return await readFile(
      filePath,
      'utf8',
    );
  }
  catch (cause) {
    throw new SiteBuildManifestError(
      `cannot read ${description}: ${String(cause,)}`,
      { cause, },
    );
  }
}

/**
 Read one served file and build its manifest entry.

 @internal

 @param distDir - build output directory

 @param relativePath - path under `distDir`, with `/` separators

 @returns the entry for that file

 @throws SiteBuildManifestError when the file cannot be read
 */
async function readServedFileEntry(
  {
    distDir,
    relativePath,
  }: {
    readonly distDir: string;
    readonly relativePath: string;
  },
): Promise<SiteBuildFileEntry> {
  /**
   The file's bytes, read once for both the digest and the size.
   */
  const bytes = await readFileBytes({
    filePath: join(
      distDir,
      relativePath,
    ),
    description: `${relativePath} under ${distDir}`,
  },);
  /**
   Base name, which decides both the cache class and the content type.
   */
  const fileName = relativePath.slice(relativePath.lastIndexOf('/',) + 1,);
  return {
    sha256: sha256Buffer(bytes,),
    bytes: bytes.byteLength,
    contentType: contentTypeForFileName(fileName,),
    cacheControl: cacheControlForKind(servedFileKind(fileName,),),
  };
}

/**
 Write `site-build.json` into a built `dist/`, listing every served file and no
 other.

 The walk runs before the file is written, so the manifest lists every file but
 itself, and `builtAt` records that walk's clock rather than a second clock a
 check could disagree with.

 @internal

 @param distDir - build output directory to walk

 @param build - build id the workflow stamped, written as the manifest's `build`

 @param commit - full commit the build was made from

 @param languages - language codes the content holds, written in order

 @param builtAt - instant to record; the current clock when absent

 @returns the manifest as written

 @throws SiteBuildManifestError when the build is unaddressable or a file cannot
   be read

 @example
 ```ts
 const manifest = await writeSiteBuildManifest({
   distDir: 'dist',
   build: '2026.12.03.041500-4f3a1b2c9d0e',
   commit: '4f3a1b2c9d0e4f3a1b2c9d0e4f3a1b2c9d0e4f3a1b2c',
   languages: ['ca', 'en', 'zh'],
 });
 ```
 */
export async function writeSiteBuildManifest(
  {
    distDir,
    build,
    commit,
    languages,
    builtAt,
  }: {
    readonly distDir: string;
    readonly build: string;
    readonly commit: string;
    readonly languages: readonly string[];
    readonly builtAt?: string;
  },
): Promise<SiteBuildManifest> {
  requireAddressableBuild({
    build,
    commit,
  },);
  /**
   Every served path, sorted, so two walks of the same tree write the same file.
   */
  const servedPaths = await siteBuildServedPaths({ distDir, },);
  /**
   One entry per served path, in the same sorted order.
   */
  const entries = await Promise.all(servedPaths.map(
    async function readEntry(filePath: string,) {
      return [
        filePath,
        await readServedFileEntry({
          distDir,
          relativePath: filePath,
        },),
      ] as const;
    },
  ),);
  /**
   The manifest, built in full before anything is written.
   */
  const manifest: SiteBuildManifest = {
    schemaVersion: SITE_BUILD_SCHEMA_VERSION,
    build,
    commit,
    builtAt: builtAt ?? utcSecondStamp(new Date(),),
    languages: [...languages,],
    files: Object.fromEntries(entries,),
  };
  await writeFile(
    join(
      distDir,
      SITE_BUILD_MANIFEST_FILE,
    ),
    `${JSON.stringify(
      manifest,
      undefined,
      2,
    )}\n`,
    'utf8',
  );
  return manifest;
}

/**
 Parse JSON text, keeping the parser's own words in the failure.

 @internal

 @param text - text to parse

 @param source - where the text came from, named in the failure

 @returns whatever the text holds

 @throws SiteBuildManifestError when the text is not JSON
 */
function parseJsonText(
  {
    text,
    source,
  }: {
    readonly text: string;
    readonly source: string;
  },
): unknown {
  try {
    return JSON.parse(text,);
  }
  catch (cause) {
    throw new SiteBuildManifestError(
      `${source} is not JSON: ${String(cause,)}`,
      { cause, },
    );
  }
}

/**
 Read one field of a value whose shape is still unknown.

 `Reflect.get` rather than an assertion, because a manifest read from the bucket
 or over the wire is not a value this process wrote: every field is read as
 `unknown` and checked below, and no cast claims a shape nothing has verified.

 @internal

 @param value - the object to read from, already known to be an object

 @param name - field to read

 @returns the field's value, or undefined when the object holds none

 @example
 ```ts
 const build = readField({ value: manifest, name: 'build' });
 ```
 */
function readField(
  {
    value,
    name,
  }: {
    readonly value: object;
    readonly name: string;
  },
): unknown {
  return Reflect.get(
    value,
    name,
  );
}

/**
 Report whether one value is a served file's entry.

 Every field is checked, because a manifest read from the bucket or over the wire
 is not a value this code wrote in this process.

 @internal

 @param value - candidate entry

 @returns true when the value holds a digest, a size and both strings
 */
function isSiteBuildFileEntry(value: unknown,): value is SiteBuildFileEntry {
  if (((typeof value) !== 'object') || (value === null))
    return false;
  return ((typeof readField({
    value,
    name: 'sha256',
  },)) === 'string')
    && ((typeof readField({
      value,
      name: 'bytes',
    },)) === 'number')
    && ((typeof readField({
      value,
      name: 'contentType',
    },)) === 'string')
    && ((typeof readField({
      value,
      name: 'cacheControl',
    },)) === 'string');
}

/**
 Report whether one value is a build manifest this code can read.

 A type guard rather than an assertion: every field is checked one by one, so a
 corrupt manifest is refused where it is read instead of failing later at the
 first file a publish tries to copy.

 @internal

 @param value - candidate manifest

 @returns true when the value is a schema version this code knows and holds a
   build id, a commit, the walk's clock, the languages and one entry per file

 @example
 ```ts
 isSiteBuildManifest(JSON.parse(text)); // true for a manifest this code wrote
 ```
 */
export function isSiteBuildManifest(value: unknown,): value is SiteBuildManifest {
  if (((typeof value) !== 'object') || (value === null))
    return false;
  if (readField({
    value,
    name: 'schemaVersion',
  },) !== SITE_BUILD_SCHEMA_VERSION)
    return false;
  if (((typeof readField({
    value,
    name: 'build',
  },)) !== 'string') || ((typeof readField({
    value,
    name: 'commit',
  },)) !== 'string'))
    return false;
  if (((typeof readField({
    value,
    name: 'builtAt',
  },)) !== 'string') || ((typeof readField({
    value,
    name: 'languages',
  },)) !== 'object'))
    return false;
  /**
   The languages list, whose every member is checked below.
   */
  const languages = readField({
    value,
    name: 'languages',
  },);
  if ((languages === null) || (!Array.isArray(languages,)))
    return false;
  if (!languages.every(function isLanguageCode(code: unknown,) {
    return (typeof code) === 'string';
  },))
    return false;
  /**
   The files map, whose every entry is checked below.
   */
  const files = readField({
    value,
    name: 'files',
  },);
  if (((typeof files) !== 'object') || (files === null))
    return false;
  return Object.values(files,)
    .every(function isEntry(entry: unknown,) {
      return isSiteBuildFileEntry(entry,);
    },);
}

/**
 Read a manifest's text, refusing a shape this code would misread.

 One place validates the manifest's own shape, so a file read from disk and one
 read over the wire are refused by the same rules.

 @internal

 @param text - the manifest's contents

 @param source - where the text came from, named in every failure

 @returns the manifest it holds

 @throws SiteBuildManifestError when the text is not JSON, or is not a manifest
   this code knows

 @example
 ```ts
 const manifest = parseSiteBuildManifest({ text, source: 'dist/site-build.json' });
 ```
 */
export function parseSiteBuildManifest(
  {
    text,
    source,
  }: {
    readonly text: string;
    readonly source: string;
  },
): SiteBuildManifest {
  /**
   The parsed value, whose own shape decides the rest.
   */
  const parsed = parseJsonText({
    text,
    source,
  },);
  if (!isSiteBuildManifest(parsed,)) {
    throw new SiteBuildManifestError(
      `${source} does not hold a schema ${String(SITE_BUILD_SCHEMA_VERSION,)} build manifest`,
    );
  }
  return parsed;
}

/**
 Read a manifest back from disk, refusing a shape this code would misread.

 @internal

 @param manifestPath - path of the `site-build.json` to read

 @returns the manifest it holds

 @throws SiteBuildManifestError when the file is absent, or its text is refused
   by {@link parseSiteBuildManifest}

 @example
 ```ts
 const manifest = await readSiteBuildManifest('dist/site-build.json');
 ```
 */
export async function readSiteBuildManifest(manifestPath: string,): Promise<SiteBuildManifest> {
  /**
   The file's text, read once.
   */
  const text = await readFileText({
    filePath: manifestPath,
    description: `the build manifest at ${manifestPath}`,
  },);
  return parseSiteBuildManifest({
    text,
    source: manifestPath,
  },);
}

//endregion Writing and reading
