/**
 Network aliases OpenSnitch 1.8.0 loads from `/etc/opensnitchd/network_aliases.json`.

 `rule.LoadAliases` reads a JSON object mapping each alias name to a list of CIDR strings,
 skips CIDR strings that do not parse,
 and keeps an empty network list for an alias whose CIDRs all failed.
 A missing file or malformed JSON leaves the cache empty.

 @module
 */

import { readFile, } from 'node:fs/promises';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  type NetworkCidr,
  parseNetworkCidr,
} from './opensnitch-network-address.ts';
import { isRecord, } from './opensnitch-toolchain-rule-directory.ts';

/**
 Module logger for network alias loading.
 */
const l = tagged({ tag: 'opensnitch-network-aliases', },);

/**
 Path the daemon loads network aliases from,
 from `daemon/main.go` at tag `v1.8.0`.
 */
export const NETWORK_ALIASES_PATH = '/etc/opensnitchd/network_aliases.json';

/**
 Parsed alias names to their CIDR networks.
 */
export type NetworkAliases = ReadonlyMap<string, readonly NetworkCidr[]>;

/**
 Result of reading one alias's JSON value.
 */
type StringArrayRead =
  | {
    /**
     Value is an array of strings.
     */
    readonly ok: true;

    /**
     Strings of the array.
     */
    readonly strings: readonly string[];
  }
    | {
    /**
     Value is not an array of strings.
     */
      readonly ok: false;
    };

/**
 Reports whether a JSON value is an array of strings.

 @param value - JSON value.

 @returns Whether it is a string array.

 @example
 ```ts
 isStringArray({ value: ['127.0.0.0/8'] }); // true
 ```
 */
function readStringArray(
  { value, }: { readonly value: unknown; },
): StringArrayRead {
  if (!Array.isArray(value,))
    return { ok: false, };
  /**
   Elements checked so far.
   */
  const strings: string[] = [];
  for (const entry of value) {
    if ((typeof entry) !== 'string')
      return { ok: false, };
    strings.push(entry,);
  }
  return {
    ok: true,
    strings,
  };
}

/**
 Parses the alias file's JSON text the way `rule.LoadAliases` does.

 @param text - JSON text of the alias file.

 @returns Alias table; empty when the JSON is not an object of string arrays.

 @example
 ```ts
 parseNetworkAliases({ text: '{"LAN": ["127.0.0.0/8"]}' });
 ```
 */
export function parseNetworkAliases({ text, }: { readonly text: string; },): NetworkAliases {
  /**
   Parsed JSON value or failure.
   */
  const parsed = (function parseJson(): { readonly value: unknown; } | { readonly failure: string; } {
    try {
      return { value: JSON.parse(text,), };
    }
    catch (error) {
      return { failure: String(error,), };
    }
  })();
  if ('failure' in parsed) {
    l.debug(`network aliases JSON did not parse: ${parsed.failure}`,);
    return new Map();
  }
  if (!isRecord(parsed.value,)) {
    l.debug('network aliases JSON is not an object',);
    return new Map();
  }
  /**
   Alias table built from the JSON object.
   */
  const aliases = new Map<string, readonly NetworkCidr[]>();
  for (const [name, rawNetworks,] of Object.entries(parsed.value,)) {
    /**
     Alias networks when the JSON value is an array of strings.
     */
    const strings = readStringArray({ value: rawNetworks, },);
    if (!strings.ok) {
      l.debug(`network alias ${name} is not an array of strings`,);
      return new Map();
    }
    /**
     Parsed CIDR networks of this alias,
     bad CIDR strings skipped as the daemon skips them.
     */
    const networks: NetworkCidr[] = [];
    for (const rawNetwork of strings.strings) {
      /**
       Parsed CIDR network.
       */
      const parsedNetwork = parseNetworkCidr({ text: rawNetwork, },);
      if (parsedNetwork.ok)
        networks.push(parsedNetwork.network,);
    }
    aliases.set(
      name,
      networks,
    );
  }
  return aliases;
}

/**
 Reads the daemon's network alias file.
 A missing or unreadable file yields an empty alias table, as the daemon keeps its cache empty.

 @param path - Alias file path.

 @returns Alias table.

 @example
 ```ts
 await readNetworkAliases();
 ```
 */
export async function readNetworkAliases(
  { path = NETWORK_ALIASES_PATH, }: { readonly path?: string; } = {},
): Promise<NetworkAliases> {
  /**
   File text or read failure.
   */
  const text = await (async function readAliasFile(): Promise<{ readonly text: string; } | { readonly failure: string; }> {
    try {
      return { text: await readFile(
        path,
        'utf8',
      ), };
    }
    catch (error) {
      return { failure: String(error,), };
    }
  })();
  if ('failure' in text) {
    l.debug(`network aliases ${path} could not be read: ${text.failure}`,);
    return new Map();
  }
  /**
   Alias table parsed from the file.
   */
  const aliases = parseNetworkAliases({ text: text.text, },);
  l.debug(`loaded ${String(aliases.size,)} network alias(es) from ${path}`,);
  return aliases;
}
