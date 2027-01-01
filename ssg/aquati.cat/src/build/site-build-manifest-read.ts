/**
 Reading and validating a build manifest: the shape checks every reader shares,
 whether the text came from `dist/site-build.json` or from a bucket's key.

 Split from `publish-manifest.ts`, which writes the manifest, so the writer stays
 about the walk and the reader about what a manifest may hold. A value read from
 the wire is not a value this process wrote, so every field is checked one by one
 and no cast claims a shape nothing has verified.

 @module
 */

import { readFile, } from 'node:fs/promises';

import {
  SITE_BUILD_SCHEMA_VERSION,
  SiteBuildManifestError,
  type SiteBuildFileEntry,
  type SiteBuildManifest,
} from './publish-manifest.ts';

//region Reading fields and refusing shapes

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

//endregion Reading fields and refusing shapes
