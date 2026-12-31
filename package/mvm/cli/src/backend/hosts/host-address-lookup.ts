/**
 The addresses a host name has: the system resolver's all-address and
 IPv4-only answers beside each other, or the test override of them.

 @module
 */

import {
  lookup as lookupHost,
} from 'node:dns/promises';
import {
  isIPv4,
  isIPv6,
} from 'node:net';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

//region Constants

/**
 Environment variable naming the addresses a host name has, as a JSON object
 from host name to address texts, for tests whose four dead addresses no system
 name gives. When unset the system resolver answers.
 */
export const HOST_ADDRESSES_ENV = 'MVM_HOST_ADDRESSES';

/**
 Returned when the address override names nothing for one host name.
 */
const NOT_NAMED_BY_OVERRIDE: unique symbol = Symbol('JSON override lists other machine labels; system resolver supplies real results',);

/**
 Address family number of IPv4 addresses.
 */
const IPV4_FAMILY: HostAddressFamily = 4;

/**
 Address family number of IPv6 addresses.
 */
const IPV6_FAMILY: HostAddressFamily = 6;

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//endregion Constants

//region Types

/**
 Address family of one host address.
 */
export type HostAddressFamily = 4 | 6;

/**
 One address of a host name.
 */
export type HostAddress = {
  readonly address: string;
  readonly family: HostAddressFamily;
};

//endregion Types

//region Reading addresses

/**
 Whether a parsed JSON value is a plain object.

 @param value - value to check

 @returns whether it is an object and not a list
 */
function isJsonObject(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object')
    && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Reads the addresses one override names for one host name.

 @param hostname - host name asked

 @param text - JSON object from {@link HOST_ADDRESSES_ENV}

 @returns the addresses, empty when the text names none for that name, or
 {@link NOT_NAMED_BY_OVERRIDE} when it names nothing for that name
 */
function overrideAddressesOf({
  hostname,
  text,
}: {
  readonly hostname: string;
  readonly text: string;
},): readonly HostAddress[] | typeof NOT_NAMED_BY_OVERRIDE {
  /**
   Parsed override text.
   */
  const parsed: unknown = JSON.parse(text,);
  if ((!isJsonObject(parsed,))
    || (!Object.hasOwn(
      parsed,
      hostname,
    )))
    return NOT_NAMED_BY_OVERRIDE;
  /**
   Entry the override names for the host name.
   */
  const entries: unknown = parsed[hostname];
  if (!Array.isArray(entries,))
    return [];
  /**
   Addresses read so far, by address text.
   */
  const found = new Map<string, HostAddress>();
  for (const entry of entries) {
    if ((typeof entry) !== 'string')
      continue;
    /**
     Address text without surrounding spaces.
     */
    const address = entry.trim();
    if (isIPv6(address,)) {
      found.set(
        address,
        {
          address,
          family: IPV6_FAMILY,
        },
      );
    }
    else if (isIPv4(address,)) {
      found.set(
        address,
        {
          address,
          family: IPV4_FAMILY,
        },
      );
    }
  }
  return [...found.values(),];
}

/**
 Asks the resolver for every address of a host name, with the IPv4-only answer
 beside the all-address one, so an IPv4 address is reached even when an
 all-address look leads with dead IPv6 addresses.

 @param hostname - host name to look up

 @returns the addresses, each once

 @example
 ```ts
 await lookupHostAddresses({ hostname: 'localhost' });
 ```
 */
export async function lookupHostAddresses({
  hostname,
}: {
  readonly hostname: string;
},): Promise<readonly HostAddress[]> {
  /**
   Override text named by the environment, empty when unset.
   */
  const override = (process.env[HOST_ADDRESSES_ENV] ?? '')
    .trim();
  if (override !== '') {
    try {
      /**
       Addresses the override names for this host name, or the sentinel that it
       names none.
       */
      const overridden = overrideAddressesOf({
        hostname,
        text: override,
      },);
      if (overridden !== NOT_NAMED_BY_OVERRIDE)
        return overridden;
    }
    catch (error: unknown) {
      tagged({
        tag: lookupHostAddresses.name,
        l,
      },)
        .warn(`${HOST_ADDRESSES_ENV} is not a JSON object of host addresses: ${caughtValueText(error,)}`,);
      return [];
    }
  }
  /**
   Answers of the all-address look and the IPv4-only look.
   */
  const [all, ipv4] = await Promise.allSettled([
    lookupHost(
      hostname,
      {
        all: true,
        order: 'verbatim',
      },
    ),
    lookupHost(
      hostname,
      {
        all: true,
        family: IPV4_FAMILY,
        order: 'verbatim',
      },
    ),
  ],);
  /**
   Addresses found so far, each once.
   */
  const found = new Map<string, HostAddress>();
  for (const answer of [
    all,
    ipv4,
  ]) {
    if (answer.status !== 'fulfilled')
      continue;
    for (const entry of answer.value) {
      if ((entry.family !== IPV6_FAMILY) && (entry.family !== IPV4_FAMILY))
        continue;
      if (found.has(entry.address,))
        continue;
      /**
       Family of this address, IPv4 or IPv6.
       */
      const family: HostAddressFamily = (entry.family === IPV6_FAMILY) ? IPV6_FAMILY : IPV4_FAMILY;
      found.set(
        entry.address,
        {
          address: entry.address,
          family,
        },
      );
    }
  }
  return [...found.values(),];
}

/**
 The resolver in the shape the address probe asks it.

 @param hostname - host name to look up

 @returns the addresses, each once

 @example
 ```ts
 await lookupHostAddressesOfName('localhost');
 ```
 */
export async function lookupHostAddressesOfName(hostname: string,): Promise<readonly HostAddress[]> {
  return await lookupHostAddresses({ hostname, },);
}

//endregion Reading addresses
