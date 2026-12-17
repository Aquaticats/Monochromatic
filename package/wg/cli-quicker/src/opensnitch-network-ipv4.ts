/**
 IPv4 text parsing and formatting as Go's `net` package does it.

 @module
 */

import {
  BYTE_VALUES,
  FOURTH_BYTE,
  INVALID,
  IPV4_BYTES,
  IPV4_MAPPED_BYTES,
  MAPPED_PREFIX_ZEROES,
  MAX_OCTET,
  OCTET_FF,
  parseUnsignedDecimal,
  SECOND_BYTE,
  THIRD_BYTE,
} from './opensnitch-network-number.ts';

/**
 Parses one dotted IPv4 address into four bytes.

 @param text - Dotted address text.

 @returns Four bytes, or why the text is not an IPv4 address.

 @example
 ```ts
 parseIpv4Bytes({ text: '127.0.0.1' });
 ```
 */
export function parseIpv4Bytes(
  { text, }: { readonly text: string; },
): { readonly bytes: readonly number[]; } | { readonly reason: string; } {
  /**
   Dot-separated parts.
   */
  const parts = text.split('.',);
  if (parts.length !== IPV4_BYTES) {
    return {
      reason: 'IPv4 address must have four decimal parts',
    };
  }
  /**
   Octets read so far.
   */
  const bytes: number[] = [];
  for (const part of parts) {
    /**
     Numeric value of the part.
     */
    const value = parseUnsignedDecimal({ text: part, },);
    if ((value === INVALID) || (value > MAX_OCTET)) {
      return {
        reason: `IPv4 part is not 0 to ${String(MAX_OCTET,)}: ${part}`,
      };
    }
    bytes.push(value,);
  }
  return { bytes, };
}

/**
 Reports whether sixteen bytes are an IPv4-mapped IPv6 address.

 @param bytes - IPv6 bytes.

 @returns Whether Go's `net.IP.To4` treats them as IPv4.

 @example
 ```ts
 isIpv4Mapped({ bytes });
 ```
 */
export function isIpv4Mapped({ bytes, }: { readonly bytes: readonly number[]; },): boolean {
  for (let index = 0; index < MAPPED_PREFIX_ZEROES; index += 1) {
    if (bytes[index] !== 0)
      return false;
  }
  return (bytes[MAPPED_PREFIX_ZEROES] === OCTET_FF)
    && (bytes[MAPPED_PREFIX_ZEROES + SECOND_BYTE] === OCTET_FF);
}

/**
 Formats four bytes as dotted IPv4.

 @param bytes - Four IPv4 bytes.

 @returns Dotted address text.

 @example
 ```ts
 ipv4Text({ bytes: [127, 0, 0, 1] }); // '127.0.0.1'
 ```
 */
export function ipv4Text({ bytes, }: { readonly bytes: readonly number[]; },): string {
  return bytes
    .slice(
    0,
    IPV4_BYTES,
    )
    .join('.',);
}

/**
 Builds one 16-bit IPv6 group from its two bytes.

 @param high - High byte.

 @param low - Low byte.

 @returns Group value.

 @example
 ```ts
 groupFromBytes({ high: 0xdb, low: 8 }); // 0x0db8
 ```
 */
export function groupFromBytes(
  {
    high,
    low,
  }: {
    readonly high: number;
    readonly low: number;
  },
): number {
  return (high * BYTE_VALUES) + low;
}

/**
 High byte of a 16-bit IPv6 group.

 @param group - Group value.

 @returns High byte.

 @example
 ```ts
 groupHighByte({ group: 0x0db8 }); // 0x0d
 ```
 */
export function groupHighByte({ group, }: { readonly group: number; },): number {
  return Math.floor(
    group / BYTE_VALUES,
  );
}

/**
 Low byte of a 16-bit IPv6 group.

 @param group - Group value.

 @returns Low byte.

 @example
 ```ts
 groupLowByte({ group: 0x0db8 }); // 0xb8
 ```
 */
export function groupLowByte({ group, }: { readonly group: number; },): number {
  return group % BYTE_VALUES;
}

/**
 Two 16-bit groups of the dotted IPv4 tail of an IPv6 address.

 @param bytes - Four IPv4 bytes.

 @returns Two group values.

 @example
 ```ts
 ipv4TailGroups({ bytes: [192, 0, 2, 1] }); // [0xc000, 0x0201]
 ```
 */
export function ipv4TailGroups(
  { bytes, }: { readonly bytes: readonly number[]; },
): {
  readonly first: number;
  readonly second: number
} {
  return {
    first: groupFromBytes({
      high: bytes[0] ?? 0,
      low: bytes[SECOND_BYTE] ?? 0,
    },),
    second: groupFromBytes({
      high: bytes[THIRD_BYTE] ?? 0,
      low: bytes[FOURTH_BYTE] ?? 0,
    },),
  };
}

/**
 Four IPv4 bytes shortened from an IPv4-mapped IPv6 address.

 @param bytes - Sixteen IPv6 bytes.

 @returns Four IPv4 bytes.

 @example
 ```ts
 mappedIpv4Bytes({ bytes });
 ```
 */
export function mappedIpv4Bytes({ bytes, }: { readonly bytes: readonly number[]; },): readonly number[] {
  return bytes.slice(MAPPED_PREFIX_ZEROES + 2,);
}

/**
 IPv4-mapped IPv6 prefix followed by four IPv4 bytes.

 @param bytes - Four IPv4 bytes.

 @returns Sixteen IPv6 bytes.

 @example
 ```ts
 ipv4MappedBytes({ bytes: [192, 0, 2, 1] });
 ```
 */
export function ipv4MappedBytes({ bytes, }: { readonly bytes: readonly number[]; },): readonly number[] {
  return [
    ...Array.from(
      { length: MAPPED_PREFIX_ZEROES, },
      function zero(): number {
        return 0;
      },
    ),
    OCTET_FF,
    OCTET_FF,
    ...bytes.slice(
      0,
      IPV4_MAPPED_BYTES,
    ),
  ];
}
