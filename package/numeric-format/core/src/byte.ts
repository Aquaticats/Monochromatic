/**
 IEC binary byte formatter (KiB / MiB / GiB) for developer-facing
 size display.
 
 Not covered by `Intl.NumberFormat` because the CLDR unit list used
 by `Intl.supportedValuesOf("unit")` contains only SI decimal byte
 units (`byte`, `kilobyte`, `megabyte`, `gigabyte`, `terabyte`,
 `petabyte`). The IEC binary units (`kibibyte`, `mebibyte`,
 `gibibyte`) are absent, so any consumer that needs `KiB` / `MiB` /
 `GiB` display has to hand-roll the format. For SI byte display,
 call `Intl.NumberFormat` directly instead of this helper.
 
 @module
 */

import {
  BYTES_PER_GIB,
  BYTES_PER_KIB,
  BYTES_PER_MIB,
} from '@monochromatic-dev/const-core/ts';
import { NonFiniteNumberError, } from './errors.ts';

/**
 KiB in one MiB, derived from {@link BYTES_PER_MIB} and {@link BYTES_PER_KIB}.
 
 @example
 ```ts
 const kib = BYTES_PER_MIB / KIB_PER_MIB;
 ```
 */
const KIB_PER_MIB = BYTES_PER_MIB / BYTES_PER_KIB;

/**
 MiB in one GiB, derived from {@link BYTES_PER_GIB} and {@link BYTES_PER_MIB}.
 
 @example
 ```ts
 const mib = BYTES_PER_GIB / MIB_PER_GIB;
 ```
 */
const MIB_PER_GIB = BYTES_PER_GIB / BYTES_PER_MIB;

/**
 Format a byte count as a human-readable IEC binary string.
 
 - GiB scale (at or above {@link BYTES_PER_GIB}): one decimal, e.g. `1.5 GiB`
 - MiB scale (at or above {@link BYTES_PER_MIB}): one decimal, e.g. `123.4 MiB`
 - KiB scale (at or above {@link BYTES_PER_KIB}): whole KiB, e.g. `512 KiB`, `1 KiB`
 - sub-KiB: raw bytes, e.g. `422 B`, `0 B`
 
 Negative counts clamp to zero, and fractional counts round to the nearest byte.
 The displayed unit follows the rounded value, so a value that rounds up to a
 boundary carries the larger unit: `1_048_064` bytes renders `1.0 MiB`,
 never `1024 KiB`.
 
 @param bytes - raw byte count; negative values clamp to zero and fractional values round to the nearest byte
 
 @returns formatted size with IEC binary unit suffix
 
 @throws when {@link NonFiniteNumberError} signals a non-finite count
 
 @example
 formatBytes(1_048_576); // "1.0 MiB"
 formatBytes(1_073_741_824); // "1.0 GiB"
 formatBytes(2_048); // "2 KiB"
 formatBytes(422); // "422 B"
 */
export function formatBytes(bytes: number,): string {
  if (!Number.isFinite(bytes,))
    throw new NonFiniteNumberError({
      formatter: formatBytes.name,
      value: bytes,
    },);
  /**
   Whole non-negative byte count after clamping and rounding.
   */
  const wholeBytes = Math.max(
    0,
    Math.round(bytes,),
  );
  if (wholeBytes >= BYTES_PER_GIB)
    return `${(wholeBytes / BYTES_PER_GIB).toFixed(1,)} GiB`;
  if (wholeBytes >= BYTES_PER_MIB) {
    /**
     One-decimal MiB figure before checking whether rounding reached GiB.
     */
    const renderedMib = (wholeBytes / BYTES_PER_MIB).toFixed(1,);
    if (Number(renderedMib,) < MIB_PER_GIB)
      return `${renderedMib} MiB`;
    return `${(wholeBytes / BYTES_PER_GIB).toFixed(1,)} GiB`;
  }
  if (wholeBytes >= BYTES_PER_KIB) {
    /**
     Whole-KiB figure before checking whether rounding reached MiB.
     */
    const renderedKib = (wholeBytes / BYTES_PER_KIB).toFixed(0,);
    if (Number(renderedKib,) < KIB_PER_MIB)
      return `${renderedKib} KiB`;
    return `${(wholeBytes / BYTES_PER_MIB).toFixed(1,)} MiB`;
  }
  return `${wholeBytes} B`;
}
