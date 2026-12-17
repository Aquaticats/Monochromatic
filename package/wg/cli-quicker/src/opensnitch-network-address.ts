/**
 IPv4 and IPv6 addresses and network ranges as OpenSnitch 1.8.0 compares them.

 `Operator.Match` passes `con.DstIP.String()` to `dest.ip` and the raw `net.IP` to `dest.network`,
 and `net.IP.String()` and `net.IPNet.Contains` follow Go's `net` package:
 IPv6 text is compressed lowercase RFC 5952 form, an IPv4-mapped IPv6 address prints as dotted IPv4,
 and a CIDR with host bits set keeps its masked network.

 @module
 */

import {
  ipv4Text,
  isIpv4Mapped,
  mappedIpv4Bytes,
  parseIpv4Bytes,
} from './opensnitch-network-ipv4.ts';
import {
  formatIpv6Bytes,
  parseIpv6Bytes,
} from './opensnitch-network-ipv6.ts';
import {
  BITS_PER_BYTE,
  INVALID,
  IPV4_FAMILY,
  IPV6_FAMILY,
  type IpFamily,
  MAX_IPV4_PREFIX,
  MAX_IPV6_PREFIX,
  parseUnsignedDecimal,
} from './opensnitch-network-number.ts';

export {
  IPV4_FAMILY,
  IPV6_FAMILY,
  parseUnsignedDecimal,
} from './opensnitch-network-number.ts';

/**
 Parsed IPv4 or IPv6 address.
 */
export type IpAddress = {
  /**
   Address family, from the text's own syntax.
   */
  readonly family: IpFamily;

  /**
   Network bytes: four for IPv4, sixteen for IPv6.
   */
  readonly bytes: readonly number[];

  /**
   Go `net.IP.String()` text for the address.
   */
  readonly text: string;
};

/**
 Parsed CIDR network.
 */
export type NetworkCidr = {
  /**
   Address family of the network.
   */
  readonly family: IpFamily;

  /**
   Masked network bytes.
   */
  readonly bytes: readonly number[];

  /**
   Prefix length in bits.
   */
  readonly prefixBits: number;
};

/**
 Result of parsing an address.
 */
export type IpAddressParse =
  | {
    /**
     Address was parsed.
     */
    readonly ok: true;

    /**
     Parsed address.
     */
    readonly address: IpAddress;
  }
    | {
    /**
     Address was not parsed.
     */
      readonly ok: false;

    /**
     Why the text is not an address.
     */
      readonly reason: string;
    };

/**
 Result of parsing a CIDR network.
 */
export type NetworkCidrParse =
  | {
    /**
     Network was parsed.
     */
    readonly ok: true;

    /**
     Parsed network.
     */
    readonly network: NetworkCidr;
  }
    | {
    /**
     Network was not parsed.
     */
      readonly ok: false;

    /**
     Why the text is not a CIDR network.
     */
      readonly reason: string;
    };

/**
 Parses an IPv4 or IPv6 address the way Go's `net.ParseIP` does and returns Go's text form.

 @param text - Address text.

 @returns Parsed address, or why the text is not an address.

 @example
 ```ts
 parseIpAddress({ text: '2001:0db8::1' }); // address.text '2001:db8::1'
 ```
 */
export function parseIpAddress({ text, }: { readonly text: string; },): IpAddressParse {
  if (text.includes(':',)) {
    /**
     Bytes of the IPv6 address.
     */
    const parsed = parseIpv6Bytes({ text, },);
    if ('reason' in parsed) {
      return {
        ok: false,
        reason: parsed.reason,
      };
    }
    /**
     Go text of the IPv6 address.
     */
    const canonical = isIpv4Mapped({ bytes: parsed.bytes, },)
      ? ipv4Text({ bytes: mappedIpv4Bytes({ bytes: parsed.bytes, },), },)
      : formatIpv6Bytes({ bytes: parsed.bytes, },);
    return {
      ok: true,
      address: {
        family: IPV6_FAMILY,
        bytes: parsed.bytes,
        text: canonical,
      },
    };
  }
  /**
   Bytes of the IPv4 address.
   */
  const parsed = parseIpv4Bytes({ text, },);
  if ('reason' in parsed) {
    return {
      ok: false,
      reason: parsed.reason,
    };
  }
  return {
    ok: true,
    address: {
      family: IPV4_FAMILY,
      bytes: parsed.bytes,
      text: ipv4Text({ bytes: parsed.bytes, },),
    },
  };
}

/**
 Masks bytes with a prefix length.

 @param bytes - Address bytes.

 @param prefixBits - Prefix length in bits.

 @returns Masked network bytes.

 @example
 ```ts
 maskNetworkBytes({ bytes: [127, 0, 0, 1], prefixBits: 8 }); // [127, 0, 0, 0]
 ```
 */
function maskNetworkBytes(
  {
    bytes,
    prefixBits,
  }: {
    readonly bytes: readonly number[];
    readonly prefixBits: number;
  },
): readonly number[] {
  /**
   Full bytes the prefix keeps.
   */
  const fullBytes = Math.floor(
    prefixBits / BITS_PER_BYTE,
  );
  /**
   Remaining bits in the next byte.
   */
  const remainingBits = prefixBits % BITS_PER_BYTE;
  return bytes.map(function maskByte(
    byte,
    index,
  ): number {
    if (index < fullBytes)
      return byte;
    if ((index === fullBytes) && (remainingBits > 0)) {
      /**
       Number of possible high-bit values.
       */
      const block = 2 ** (BITS_PER_BYTE - remainingBits);
      return Math.floor(
        byte / block,
      ) * block;
    }
    return 0;
  },);
}

/**
 Parses a CIDR network the way Go's `net.ParseCIDR` does, keeping its masked network bytes.

 @param text - CIDR text such as `127.0.0.0/8`.

 @returns Parsed network, or why the text is not a CIDR network.

 @example
 ```ts
 parseNetworkCidr({ text: '127.0.0.0/8' });
 ```
 */
export function parseNetworkCidr({ text, }: { readonly text: string; },): NetworkCidrParse {
  /**
   Position of the slash.
   */
  const slash = text.indexOf('/',);
  if ((slash === INVALID) || (text.lastIndexOf('/',) !== slash)) {
    return {
      ok: false,
      reason: `network must have one / and a prefix length: ${text}`,
    };
  }
  /**
   Parsed base address.
   */
  const base = parseIpAddress({
    text: text.slice(
      0,
      slash,
    ),
  },);
  if (!base.ok)
    return base;
  /**
   Prefix length text.
   */
  const prefixText = text.slice(slash + 1,);
  /**
   Numeric prefix length.
   */
  const prefixBits = parseUnsignedDecimal({ text: prefixText, },);
  /**
   Largest allowed prefix length for the address family.
   */
  const maxPrefix = base.address
    .family
    === IPV4_FAMILY ? MAX_IPV4_PREFIX : MAX_IPV6_PREFIX;
  if ((prefixBits === INVALID) || (prefixBits > maxPrefix)) {
    return {
      ok: false,
      reason: `prefix length must be 0 to ${String(maxPrefix,)}: ${text}`,
    };
  }
  return {
    ok: true,
    network: {
      family: base.address
        .family,
      bytes: maskNetworkBytes({
        bytes: base.address
          .bytes,
        prefixBits,
      },),
      prefixBits,
    },
  };
}

/**
 Reports whether an address is inside a CIDR network the way Go's `net.IPNet.Contains` does.

 An IPv4-mapped IPv6 address is compared as its four IPv4 bytes,
 so it does not fall inside an IPv6 network.

 @param network - Masked CIDR network.

 @param address - Address to test.

 @returns Whether the network contains the address.

 @example
 ```ts
 networkContains({ network, address }); // true for 127.0.0.1 inside 127.0.0.0/8
 ```
 */
export function networkContains(
  {
    network,
    address,
  }: {
    readonly network: NetworkCidr;
    readonly address: IpAddress;
  },
): boolean {
  /**
   Bytes Go's Contains compares after its `To4` shortening.
   */
  const comparedBytes = ((address.family === IPV6_FAMILY)
    && isIpv4Mapped({ bytes: address.bytes, },))
    ? mappedIpv4Bytes({ bytes: address.bytes, },)
    : address.bytes;
  if (comparedBytes.length
    !== network.bytes
      .length)
    return false;
  /**
   Full bytes the prefix keeps.
   */
  const fullBytes = Math.floor(
    network.prefixBits / BITS_PER_BYTE,
  );
  /**
   Remaining bits in the next byte.
   */
  const remainingBits = network.prefixBits % BITS_PER_BYTE;
  for (let index = 0; index < fullBytes; index += 1) {
    if (comparedBytes[index] !== network.bytes[index])
      return false;
  }
  if (remainingBits === 0)
    return true;
  /**
   Number of possible high-bit values of the partial byte.
   */
  const block = 2 ** (BITS_PER_BYTE - remainingBits);
  /**
   Partial byte of the address.
   */
  const addressByte = comparedBytes[fullBytes] ?? 0;
  /**
   Partial byte of the network.
   */
  const networkByte = network.bytes[fullBytes] ?? 0;
  return Math.floor(
    addressByte / block,
  ) === Math.floor(
    networkByte / block,
  );
}
