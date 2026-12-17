/**
 IPv6 text parsing and formatting as Go's `net` package does it.

 @module
 */

import {
  groupFromBytes,
  groupHighByte,
  groupLowByte,
  ipv4TailGroups,
  parseIpv4Bytes,
} from './opensnitch-network-ipv4.ts';
import {
  HEX_BASE,
  INVALID,
  IPV6_GROUPS,
  parseIpv6Group,
} from './opensnitch-network-number.ts';

/**
 Byte index of one IPv6 group's high byte.
 */
const GROUP_HIGH_OFFSET = 2;

/**
 Replaces a dotted IPv4 tail of an IPv6 address with two hexadecimal groups.

 @param text - IPv6 address text that may end in dotted IPv4.

 @returns Text with no dotted part, or the same text when it holds none.

 @example
 ```ts
 expandIpv4Tail({ text: '::ffff:192.0.2.1' }); // '::ffff:c000:201'
 ```
 */
function expandIpv4Tail({ text, }: { readonly text: string; },): string {
  /**
   Last colon in the address text.
   */
  const lastColon = text.lastIndexOf(':',);
  if (lastColon === INVALID)
    return text;
  /**
   Text after the last colon.
   */
  const tail = text.slice(lastColon + 1,);
  if (!tail.includes('.',))
    return text;
  /**
   Parsed dotted tail.
   */
  const ipv4 = parseIpv4Bytes({ text: tail, },);
  if ('reason' in ipv4)
    return text;
  /**
   Two hexadecimal groups of the tail.
   */
  const groups = ipv4TailGroups({ bytes: ipv4.bytes, },);
  /**
   Text before the tail.
   */
  const prefix = text.slice(
    0,
    lastColon + 1,
  );
  return `${prefix}${groups.first
    .toString(HEX_BASE,)}:${groups.second
      .toString(HEX_BASE,)}`;
}

/**
 Splits colon-separated IPv6 groups.

 @param text - Group list, possibly empty.

 @returns Group values, or why a group is invalid.

 @example
 ```ts
 parseIpv6Groups({ text: '2001:db8::1' });
 ```
 */
function parseIpv6Groups(
  { text, }: { readonly text: string; },
): { readonly groups: readonly number[]; } | { readonly reason: string; } {
  if (text === '') {
    return {
      groups: [],
    };
  }
  /**
   Separated group texts.
   */
  const parts = text.split(':',);
  /**
   Parsed group values.
   */
  const groups: number[] = [];
  for (const part of parts) {
    /**
     Numeric value of the group.
     */
    const value = parseIpv6Group({ text: part, },);
    if (value === INVALID) {
      return {
        reason: `IPv6 group is not one to four hexadecimal digits: ${part}`,
      };
    }
    groups.push(value,);
  }
  return { groups, };
}

/**
 Parses sixteen IPv6 bytes into eight groups.

 @param bytes - IPv6 bytes.

 @returns Eight 16-bit group values.

 @example
 ```ts
 ipv6Groups({ bytes }); // [0x2001, 0xdb8, 0, 0, 0, 0, 0, 1]
 ```
 */
function ipv6Groups({ bytes, }: { readonly bytes: readonly number[]; },): readonly number[] {
  /**
   Groups read from the bytes.
   */
  const groups: number[] = [];
  for (let index = 0; index < IPV6_GROUPS; index += 1) {
    /**
     Index of this group's high byte.
     */
    const highIndex = index * GROUP_HIGH_OFFSET;
    groups.push(
      groupFromBytes({
        high: bytes[highIndex] ?? 0,
        low: bytes[highIndex + 1] ?? 0,
      },),
    );
  }
  return groups;
}

/**
 Formats eight 16-bit IPv6 groups in RFC 5952 text.

 @param groups - Eight IPv6 group values.

 @returns Compressed lowercase IPv6 text.

 @example
 ```ts
 formatIpv6Groups({ groups: [0x2001, 0xdb8, 0, 0, 0, 0, 0, 1] }); // '2001:db8::1'
 ```
 */
function formatIpv6Groups({ groups, }: { readonly groups: readonly number[]; },): string {
  /**
   Longest run of two or more zero groups found so far.
   */
  const run = {
    start: INVALID,
    length: 0,
  };
  /**
   Current zero run while scanning.
   */
  const current = {
    start: INVALID,
    length: 0,
  };
  for (const [index, group,] of groups.entries()) {
    if (group === 0) {
      if (current.start === INVALID) {
        current.start = index;
        current.length = 1;
      }
      else
        current.length += 1;
      if ((current.length >= 2) && (current.length > run.length)) {
        run.start = current.start;
        run.length = current.length;
      }
      continue;
    }
    current.start = INVALID;
    current.length = 0;
  }
  /**
   Groups spelled in lowercase hexadecimal,
   none with leading zeros.
   */
  const hex = groups.map(function toHex(group,): string {
    return group.toString(HEX_BASE,);
  },);
  if (run.start === INVALID)
    return hex.join(':',);
  /**
   Groups before the compressed run.
   */
  const left = hex
    .slice(
    0,
    run.start,
    )
    .join(':',);
  /**
   Groups after the compressed run.
   */
  const right = hex
    .slice(run.start + run.length,)
    .join(':',);
  if ((left !== '') && (right !== ''))
    return `${left}::${right}`;
  if (left !== '')
    return `${left}::`;
  if (right !== '')
    return `::${right}`;
  return '::';
}

/**
 Sixteen IPv6 bytes built from eight groups.

 @param groups - Eight groups.

 @returns Sixteen bytes.

 @example
 ```ts
 ipv6BytesFromGroups({ groups }); // [0x20, 0x01, ...]
 ```
 */
function ipv6BytesFromGroups({ groups, }: { readonly groups: readonly number[]; },): readonly number[] {
  /**
   Bytes built from the groups.
   */
  const bytes: number[] = [];
  for (const group of groups) {
    bytes.push(
      groupHighByte({ group, },),
      groupLowByte({ group, },),
    );
  }
  return bytes;
}

/**
 Parses colon-separated IPv6 text into sixteen bytes.

 @param text - IPv6 address text.

 @returns Sixteen bytes, or why the text is not an IPv6 address.

 @example
 ```ts
 parseIpv6Bytes({ text: '2001:db8::1' });
 ```
 */
export function parseIpv6Bytes(
  { text, }: { readonly text: string; },
): { readonly bytes: readonly number[]; } | { readonly reason: string; } {
  /**
   Text with any dotted IPv4 tail replaced by two groups.
   */
  const expanded = expandIpv4Tail({ text, },);
  if (expanded.includes('.',)) {
    return {
      reason: `IPv6 address has an invalid dotted part: ${text}`,
    };
  }
  /**
   Index of `::`, or negative one when absent.
   */
  const compression = expanded.indexOf('::',);
  if ((compression !== INVALID) && expanded.includes(
    '::',
    compression + 2,
  )) {
    return {
      reason: `IPv6 address has more than one :: : ${text}`,
    };
  }
  if (compression === INVALID) {
    /**
     Groups of an uncompressed address.
     */
    const parsed = parseIpv6Groups({ text: expanded, },);
    if ('reason' in parsed)
      return { reason: parsed.reason, };
    if (parsed.groups
      .length
      !== IPV6_GROUPS) {
      return {
        reason: `IPv6 address must have ${String(IPV6_GROUPS,)} groups: ${text}`,
      };
    }
    return { bytes: ipv6BytesFromGroups({ groups: parsed.groups, },), };
  }
  /**
   Groups before `::`.
   */
  const left = parseIpv6Groups({
    text: expanded.slice(
      0,
      compression,
    ),
  },);
  if ('reason' in left)
    return { reason: left.reason, };
  /**
   Groups after `::`.
   */
  const right = parseIpv6Groups({
    text: expanded.slice(compression + 2,),
  },);
  if ('reason' in right)
    return { reason: right.reason, };
  /**
   Number of groups the compression has to stand for.
   */
  const missing = (IPV6_GROUPS
    - left.groups
      .length)
    - right.groups
      .length;
  if (missing < 1) {
    return {
      reason: `IPv6 address has no zero group for :: : ${text}`,
    };
  }
  /**
   All eight groups including the compressed zeroes.
   */
  const groups = [
    ...left.groups,
    ...Array.from(
      { length: missing, },
      function zeroGroup(): number {
        return 0;
      },
    ),
    ...right.groups,
  ];
  return { bytes: ipv6BytesFromGroups({ groups, },), };
}

/**
 Formats sixteen IPv6 bytes in Go's `net.IP.String()` form.

 @param bytes - Sixteen IPv6 bytes.

 @returns Compressed lowercase IPv6 text.

 @example
 ```ts
 formatIpv6Bytes({ bytes });
 ```
 */
export function formatIpv6Bytes({ bytes, }: { readonly bytes: readonly number[]; },): string {
  return formatIpv6Groups({ groups: ipv6Groups({ bytes, },), },);
}
