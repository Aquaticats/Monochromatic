/**
 The readers of the two capture records and of the AVIF record: each checks the record's shape before a field is read
 from it, and names the command that writes the record a reader is missing.

 @example
 ```ts
 import { readCapturesRecord, } from './records-readers.ts';

 const record = await readCapturesRecord('/work/captures.json',);
 ```

 @packageDocumentation
 */

import { readFile, } from 'node:fs/promises';

import {
  CheckFailureError,
} from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';
import { pathExists, } from '@monochromatic-dev/music-player-desktop-e2e/ts/files.ts';

import type {
  ListedAndroidImage,
  ListedImage,
} from './capture-list.ts';
import type { Measurement, } from './avif-settings.ts';
import type {
  AndroidCapturesRecord,
  AvifRecord,
  CapturesRecord,
} from './records.ts';

/**
 Narrows a record's image list to one platform's image type, after checking that every entry names itself.

 The check is what makes the narrowing honest: both records are written by this package, so an entry with no name is a
 record this package did not write, and the reader refuses it rather than reading fields that may not be there.

 @param images - the list the record holds

 @param path - the record's file, which a refusal names

 @returns the list, narrowed to the caller's image type

 @throws CheckFailureError when an entry names nothing

 @example
 ```ts
 asListed({ images, path },);
 ```
 */
function asListed(
  {
    images,
    path,
  }: {
    readonly images: readonly unknown[];
    readonly path: string;
  },
): readonly { readonly name: string }[] {
  if (!isNamedList(images,))
    throw new CheckFailureError(`${path} holds an image entry with no name`,);
  return images.filter(function isObject(entry,): entry is { readonly name: string } {
    return ((typeof entry) === 'object') && (entry !== null);
  },);
}

/**
 Tells whether every entry of a record's image list is an object with a name, which is all the readers rely on.

 @param images - the list the record holds

 @returns whether each entry names itself

 @example
 ```ts
 isNamedList([{ name: 'a', },]); // true
 ```
 */
function isNamedList(images: readonly unknown[],): boolean {
  return images.every(function isNamed(entry,): boolean {
    return ((typeof entry) === 'object') && (entry !== null)
      && ('name' in entry);
  },);
}

/**
 Tells whether a decoded JSON value has the shape of a capture record, before its images are read as the list of a
 platform that names its own image fields.

 @param value - what `JSON.parse` returned

 @returns whether it holds the record's own fields

 @example
 ```ts
 isCapturesRecord({ commit: 'a', host: 'b', images: [], },); // true
 ```
 */
export function isCapturesRecord(value: unknown,): value is {
  readonly commit: string;
  readonly host: string;
  readonly images: readonly unknown[];
} {
  if ((typeof value) !== 'object')
    return false;
  if (value === null)
    return false;
  return ('commit' in value)
    && ('host' in value)
    && ('images' in value)
    && Array.isArray(value.images,);
}

/**
 Reads the desktop capture record.

 @param path - the record's file

 @returns the record

 @throws CheckFailureError when it is not there or is not readable as a record

 @example
 ```ts
 const record = await readCapturesRecord('/work/captures.json',);
 ```
 */
export async function readCapturesRecord(path: string,): Promise<CapturesRecord> {
  if (!await pathExists(path,))
    throw new CheckFailureError(
      `${path} is not there; capture the gallery first with `
        + '"pants --no-pantsd export-codegen //package/music-player/readme-gallery:capture.desktop"',
    );
  /**
   The record as parsed JSON, whose shape the fields are read against by `isCapturesRecord`.
   */
  const parsed: unknown = JSON.parse(await readFile(
    path,
    'utf8',
  ),);
  if (!isCapturesRecord(parsed,))
    throw new CheckFailureError(`${path} is not a capture record: it holds no images list`,);
  return {
    commit: parsed.commit,
    host: parsed.host,
    // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- the list's entries are checked above
    images: asListed({
      images: parsed.images,
      path,
    },) as readonly ListedImage[],
  };
}

/**
 Reads the Android capture record.

 @param path - the record's file

 @returns the record

 @throws CheckFailureError when it is not there or is not readable as a record

 @example
 ```ts
 const record = await readAndroidCapturesRecord('/work/android-captures.json',);
 ```
 */
export async function readAndroidCapturesRecord(path: string,): Promise<AndroidCapturesRecord> {
  if (!await pathExists(path,))
    throw new CheckFailureError(
      `${path} is not there; capture the Android gallery first with `
        + '"pants --no-pantsd export-codegen //package/music-player/readme-gallery:capture.android"',
    );
  /**
   The record as parsed JSON, whose shape the fields are read against by `isCapturesRecord`.
   */
  const parsed: unknown = JSON.parse(await readFile(
    path,
    'utf8',
  ),);
  if (!isCapturesRecord(parsed,))
    throw new CheckFailureError(`${path} is not a capture record: it holds no images list`,);
  return {
    commit: parsed.commit,
    host: parsed.host,
    // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- the list's entries are checked above
    images: asListed({
      images: parsed.images,
      path,
    },) as readonly ListedAndroidImage[],
  };
}

/**
 Tells whether a decoded JSON value has the shape of one kept AVIF measurement: its bytes, its score and the settings it
 was encoded with.

 @param value - one measurement as `JSON.parse` returned it

 @returns whether it holds those fields with the types the list of captures reads

 @example
 ```ts
 isMeasurement({ bytes: 5, score: 100, settings: { kind: 'lossless', }, },); // true
 ```
 */
export function isMeasurement(value: unknown,): value is Measurement {
  if (((typeof value) !== 'object') || (value === null))
    return false;
  if ((!('bytes' in value)) || (!('score' in value))
    || (!('settings' in value)))
    return false;
  if (((typeof value.bytes) !== 'number') || ((typeof value.score) !== 'number'))
    return false;
  return ((typeof value.settings) === 'object') && (value.settings !== null)
    && ('kind' in value.settings);
}

/**
 Tells whether a decoded JSON value has the shape of the AVIF record: an images list whose every entry names its image,
 holds the measurement that was kept and holds the list of every measurement.

 @param value - what `JSON.parse` returned

 @returns whether it is the record the AVIF command writes

 @example
 ```ts
 isAvifRecord({ images: [], },); // true
 ```
 */
export function isAvifRecord(value: unknown,): value is AvifRecord {
  if (((typeof value) !== 'object') || (value === null))
    return false;
  if ((!('images' in value)) || (!Array.isArray(value.images,)))
    return false;
  return value.images
    .every(function isEntry(entry: unknown,): boolean {
      if (((typeof entry) !== 'object') || (entry === null))
        return false;
      if ((!('name' in entry)) || (!('chosen' in entry))
        || (!('measurements' in entry)))
        return false;
      return ((typeof entry.name) === 'string') && isMeasurement(entry.chosen,)
        && Array.isArray(entry.measurements,);
    },);
}

/**
 Reads the record an earlier AVIF run wrote, or a record with no images when no run has written one, so a run narrowed
 to one image keeps what the earlier run measured for every other image.

 @param path - the record's file

 @returns the record, or one with no images when the file is not there

 @throws CheckFailureError when the file is there but is not an AVIF record

 @example
 ```ts
 const previous = await readAvifRecordOrNone('/work/avif-measurements.json',);
 ```
 */
export async function readAvifRecordOrNone(path: string,): Promise<AvifRecord> {
  if (!await pathExists(path,))
    return { images: [], };
  /**
   The record as parsed JSON, whose shape `isAvifRecord` checks before an entry is kept.
   */
  const parsed: unknown = JSON.parse(await readFile(
    path,
    'utf8',
  ),);
  if (!isAvifRecord(parsed,))
    throw new CheckFailureError(
      `${path} is not an AVIF record: an image entry lacks its name, its kept measurement or its measurements`,
    );
  return parsed;
}
