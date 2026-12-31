/**
 The words a person reads about a Hetzner server type: its size order, what it
 holds, and what an hour of it costs.

 One type described here is described the same way everywhere it appears: in the
 line a create prints, in the rows a listing prints, in the refusal that names the
 types nearest an ask, and in the answer an MCP caller is given.

 @module
 */

import { compareBy, } from '@monochromatic-dev/compare-by-core/ts';

import type { HetznerServerType, } from './types.ts';
import {
  hourlyPriceOfType,
  NOT_OFFERED,
} from './server-type-price.ts';

//region Describing a type

/**
 Reads one server type's cores.

 @param type - server type to read

 @returns its cores
 */
function typeCores(type: HetznerServerType,): number {
  return type.cores;
}

/**
 Reads one server type's memory.

 @param type - server type to read

 @returns its memory in gigabytes
 */
function typeMemory(type: HetznerServerType,): number {
  return type.memory;
}

/**
 Reads one server type's disk.

 @param type - server type to read

 @returns its disk in gigabytes
 */
function typeDisk(type: HetznerServerType,): number {
  return type.disk;
}

/**
 Reads one server type's name.

 @param type - server type to read

 @returns its name
 */
function typeName(type: HetznerServerType,): string {
  return type.name;
}

/**
 Orders server types smallest first: cores, then memory, then disk, then name.
 Pure, and used by both the choice and the refusal.
 
 @param types - types to order
 
 @returns a new array in ascending size order
 
@example
 ```ts
 orderServerTypes({ types }); // [cx23, cx33, ...]
 ```
 */
export function orderServerTypes({
  types,
}: {
  readonly types: readonly HetznerServerType[];
},): readonly HetznerServerType[] {
  return types.toSorted(compareBy<HetznerServerType>({
    keys: [
      {
        select: typeCores,
      },
      {
        select: typeMemory,
      },
      {
        select: typeDisk,
      },
      {
        select: typeName,
        strings: 'locale',
      },
    ],
    label: orderServerTypes.name,
  },),);
}

/**
 Describes one server type as a person reads it in a report or a refusal.
 
 @param type - server type to describe
 
 @returns its name with its cores, memory and disk
 
@example
 ```ts
 describeServerType(type); // 'cx23 (2 cores, 4 GB of memory, 40 GB of disk)'
 ```
 */
export function describeServerType(type: HetznerServerType,): string {
  return `${type.name} (${String(type.cores,)} cores, ${String(type.memory,)} GB of memory, ${String(type.disk,)} GB of disk)`;
}

/**
 Says what an hour of one server type costs, in the words a listing and a refusal
 use, naming what the figure leaves out.
 
 @param currency - currency the account's prices are quoted in, `''` when unread
 
 @param locations - location codes the price was read for
 
 @param type - server type to price
 
 @returns the hourly gross price with what it does and does not include
 
@example
 ```ts
 describeTypeHour({ currency: 'EUR', locations: ['fsn1'], type });
 // '0.0080 EUR per hour gross, which includes VAT as Hetzner states it and excludes the public IPv4 address every server also gets'
 ```
 */
export function describeTypeHour({
  currency,
  locations,
  type,
}: {
  readonly currency: string;
  readonly locations: readonly string[];
  readonly type: HetznerServerType;
},): string {
  /**
   The type's hourly gross price in the requested locations, as Hetzner states it.
   */
  const price = hourlyPriceOfType({
    locations,
    type,
  },);
  if (price === NOT_OFFERED) {
    return 'no hourly price is stated for the requested locations, so a create there would be refused as out of stock';
  }
  /**
   The currency, when the account's pricing header could be read.
   */
  const money = (currency === '') ? '' : `${currency} `;
  return `${String(price,)} ${money}per hour gross, which includes VAT as Hetzner states it and excludes the public IPv4 address every server also gets`;
}

//endregion Describing a type
