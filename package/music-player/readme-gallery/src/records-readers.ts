/**
 The readers of the two capture records: each checks the record's shape before a field is read from it, and names the
 command that writes the record a reader is missing.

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
import type {
  AndroidCapturesRecord,
  CapturesRecord,
} from './records.ts';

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
        + '"mise run //package/music-player/readme-gallery:capture:desktop"',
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
    images: parsed.images as readonly ListedImage[],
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
        + '"mise run //package/music-player/readme-gallery:capture:android"',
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
    images: parsed.images as readonly ListedAndroidImage[],
  };
}
