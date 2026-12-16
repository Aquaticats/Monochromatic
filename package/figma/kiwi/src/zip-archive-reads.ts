/**
 Bounded reads and domain errors shared by the minimal ZIP extractor.
 
 @example
 ```ts
 ensureZipRange({ bufferLength: 22, length: 4, offset: 18, what: 'field' });
 ```
 */

/**
 Byte length of one uint32.
 */
const UINT32_BYTE_LENGTH = 4;

/**
 Byte length of one uint64.
 */
export const UINT64_BYTE_LENGTH = 8;

/**
 Bit count in one uint32 range step.
 */
const UINT32_BIT_COUNT = 32;

/**
 Value one increment of a uint64 high word contributes.
 */
const UINT32_RANGE = 2 ** UINT32_BIT_COUNT;

/**
 Largest high word whose combined uint64 stays a safe JavaScript integer.
 */
const MAX_SAFE_UINT64_HIGH = Math.floor(Number.MAX_SAFE_INTEGER / UINT32_RANGE,);

/**
 Builds a malformed-archive error naming the affected structure.
 
 @param detail - What the archive failed to provide.
 
 @returns Domain error for a malformed ZIP archive.
 
 @example
 ```ts
 malformedZip({ detail: 'field lies outside the archive' });
 ```
 */
export function malformedZip({ detail, }: { readonly detail: string; },): Error {
  return new Error(`Malformed ZIP archive: ${detail}`);
}

/**
 Verifies that a byte span fits inside the archive.
 
 @param bufferLength - Archive byte length.
 
 @param length - Requested span length.
 
 @param offset - Span start offset.
 
 @param what - Structure being read.
 
 @throws When the span lies outside the archive.
 
 @example
 ```ts
 ensureZipRange({ bufferLength: 22, length: 4, offset: 18, what: 'field' });
 ```
 */
export function ensureZipRange(
  {
    bufferLength,
    length,
    offset,
    what,
  }: {
    readonly bufferLength: number;
    readonly length: number;
    readonly offset: number;
    readonly what: string;
  },
): void {
  if ((offset > bufferLength) || (length > (bufferLength - offset))) {
    /**
     Bytes still readable from the requested offset.
     */
    const remaining = Math.max(
      bufferLength - offset,
      0,
    );
    throw malformedZip({
      detail: `${what} at offset ${offset} needs ${length} bytes, ${remaining} remain in the ${bufferLength}-byte archive`,
    },);
  }
}

/**
 Reads an unsigned 64-bit little-endian value that must stay exactly representable.
 
 @param offset - Field offset.
 
 @param view - ZIP DataView.
 
 @param what - Field being read.
 
 @returns Exact integer value.
 
 @throws When the value exceeds JavaScript's exact integer range.
 
 @example
 ```ts
 readUint64LE({ offset: 0, view: new DataView(new ArrayBuffer(8)), what: 'field' });
 ```
 */
export function readUint64LE(
  {
    offset,
    view,
    what,
  }: {
    readonly offset: number;
    readonly view: DataView;
    readonly what: string;
  },
): number {
  /**
   Low 32 bits of the field.
   */
  const low = view.getUint32(
    offset,
    true,
  );
  /**
   High 32 bits of the field.
   */
  const high = view.getUint32(
    offset + UINT32_BYTE_LENGTH,
    true,
  );
  if (high > MAX_SAFE_UINT64_HIGH)
    throw malformedZip({ detail: `${what} at offset ${offset} exceeds the largest exact JavaScript integer`, },);
  return (high * UINT32_RANGE) + low;
}
