/**
 Resolves the on-wire transfer size for an asset.
 
 When a `.zst` companion exists alongside the requested file,
 its size is returned instead; this mirrors file servers that
 serve pre-compressed variants when the client advertises zstd support.
 Otherwise the raw file size is returned.
 */
import { stat, } from 'node:fs/promises';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

/**
 Sentinel returned by {@link wireSize} when neither the requested asset nor
 its `.zst` companion exists. A `unique symbol` rather than a falsy default
 because `0` is a valid wire size (an empty file); callers narrow with
 `=== WIRE_SIZE_UNAVAILABLE`.
 */
export const WIRE_SIZE_UNAVAILABLE: unique symbol = Symbol('page-weight wire size cannot be resolved',);

/**
 Returns the size in bytes of `absolutePath` when it is a regular file, or
 {@link WIRE_SIZE_UNAVAILABLE} otherwise.
 
 The single `stat` call both proves the path is a regular file and reads its
 size, so a file removed after the probe cannot reject a second stat. Any
 error accessing the path (permissions, I/O) is reported on stderr and yields
 {@link WIRE_SIZE_UNAVAILABLE}.
 
 @param absolutePath - absolute filesystem path to measure
 
 @returns file size in bytes, or {@link WIRE_SIZE_UNAVAILABLE}
 */
async function fileSize(
  absolutePath: string,
): Promise<number | typeof WIRE_SIZE_UNAVAILABLE> {
  try {
    /**
     Stat record used to distinguish files from directories and to read the size.
     */
    const info = await stat(absolutePath,);
    return info.isFile() ? info.size : WIRE_SIZE_UNAVAILABLE;
  }
  catch (error) {
    console.warn(
      `[page-weight] file readability probe failed for ${absolutePath}: ${caughtValueText(error,)}`,
    );
    return WIRE_SIZE_UNAVAILABLE;
  }
}

/**
 Resolves the wire size of a file, preferring a `.zst` companion when present.
 
 If `path.zst` exists as a regular file, its size is returned.
 Otherwise the raw size of `path` is returned.
 Returns {@link WIRE_SIZE_UNAVAILABLE} when neither form exists, letting
 callers decide how to handle dead references instead of silently
 zero-counting them.
 
 @param absolutePath - absolute path to the originally-requested asset
 
 @returns wire size in bytes, or {@link WIRE_SIZE_UNAVAILABLE} if the file is
   missing
 
 @example
 ```ts
 const bytes = await wireSize('/srv/www/styles.css');
 ```
 */
export async function wireSize(
  absolutePath: string,
): Promise<number | typeof WIRE_SIZE_UNAVAILABLE> {
  /**
   Candidate companion path; pre-compressed asset served when the client supports zstd.
   */
  const zstPath = `${absolutePath}.zst`;
  /**
   Wire size of the `.zst` companion, or {@link WIRE_SIZE_UNAVAILABLE} when absent.
   */
  const zstSize = await fileSize(zstPath,);
  if (zstSize !== WIRE_SIZE_UNAVAILABLE)
    return zstSize;
  return fileSize(absolutePath,);
}
