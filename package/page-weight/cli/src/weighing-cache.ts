/**
 Reads and wire sizes shared by every page of one `page-weight` run, so a file that two pages name is read and
 measured once.

 @module
 */

import { readFile, } from 'node:fs/promises';

import {
  wireSize,
  WIRE_SIZE_UNAVAILABLE,
} from './size.ts';

/**
 Result of measuring a file's wire size: its bytes, or the sentinel when the file cannot be measured.
 */
export type WireSizeResult = number | typeof WIRE_SIZE_UNAVAILABLE;

/**
 Reads and wire sizes shared by every page of one run, so a file that two pages name is read and measured once.
 */
export type WeighingCache = {
  /**
   File contents already asked for, by absolute path.
   */
  readonly textReads: Map<string, Promise<string>>;
  /**
   Wire sizes already asked for, by absolute path.
   */
  readonly wireSizes: Map<string, Promise<WireSizeResult>>;
};

/**
 Makes an empty cache for one run that weighs several pages.

 @returns cache whose reads and wire sizes every page of the run shares

 @example
 ```ts
 const cache = createWeighingCache();
 ```
 */
export function createWeighingCache(): WeighingCache {
  return {
    textReads: new Map(),
    wireSizes: new Map(),
  };
}

/**
 Reads a UTF-8 text file once per run, reusing the read another page already asked for.

 @param absolutePath - absolute filesystem path

 @param reads - text reads already asked for, by path

 @returns file contents as a string

 @example
 ```ts
 const source = await readTextOnce({ absolutePath, reads: cache.textReads });
 ```
 */
export function readTextOnce(
  {
    absolutePath,
    reads,
  }: {
    readonly absolutePath: string;
    readonly reads: Map<string, Promise<string>>;
  },
): Promise<string> {
  /**
   Read another page already started for this path, when there is one.
   */
  const alreadyRead = reads.get(absolutePath,);
  if (alreadyRead !== undefined)
    return alreadyRead;
  /**
   The one read of this file for the run.
   */
  const reading = readFile(
    absolutePath,
    'utf8',
  );
  reads.set(
    absolutePath,
    reading,
  );
  return reading;
}

/**
 Measures one file's wire size once per run, reusing the measurement another page already asked for.

 @param asset - absolute path of the asset

 @param sizes - wire sizes already asked for, by path

 @returns the asset's wire size, or `WIRE_SIZE_UNAVAILABLE`

 @example
 ```ts
 const size = await wireSizeOnce({ asset, sizes: cache.wireSizes });
 ```
 */
export function wireSizeOnce(
  {
    asset,
    sizes,
  }: {
    readonly asset: string;
    readonly sizes: Map<string, Promise<WireSizeResult>>;
  },
): Promise<WireSizeResult> {
  /**
   Measurement another page already started for this path, when there is one.
   */
  const alreadyMeasured = sizes.get(asset,);
  if (alreadyMeasured !== undefined)
    return alreadyMeasured;
  /**
   The one measurement of this file for the run.
   */
  const measuring = wireSize(asset,);
  sizes.set(
    asset,
    measuring,
  );
  return measuring;
}
