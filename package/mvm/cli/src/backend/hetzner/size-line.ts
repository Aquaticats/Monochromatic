/**
 The one line a Hetzner create prints about the machine it takes, which is also
 the line an MCP caller is answered with.

 The line is built here rather than where the machine is made, so the words a
 person reads are compared with a record in a test and not with a second
 hand-written sentence: the size, what the type holds and what an hour of it costs
 all come from the record the walk read.

 A create that wrote neither number says so on this line, beside the size and the
 hour, so a person who forgot the numbers sees what was chosen for them, that the
 floors were the default's, and what the machine costs.

 @module
 */

import {
  describeFloors,
  type SizeFloors,
} from '../size-request.ts';
import {
  NOT_SIZED,
  type ChosenServerType,
} from './server-types.ts';
import {
  describeServerType,
  describeTypeHour,
} from './server-type-words.ts';
import type { HetznerServerType, } from './types.ts';

//region The line a create prints

/**
 The line a Hetzner create prints about the machine it takes.
 
 A type a person named is made exactly as typed and has no floor walk behind it, so
 its line says only which type it is. A walk's line names the floors in effect and
 the type that fits them, and a walk the default floors set also names the hour,
 which is the clause a person who wrote no number needs to see what was chosen for
 them.
 
 @param currency - currency the account's prices are quoted in, `''` when unread
 
 @param floors - the floors the walk read, which are the caller's own or the default's
 
 @param locations - location codes the hour is read for
 
 @param record - the type the walk chose, or {@link NOT_SIZED} for a named type
 
 @param serverTypeName - the slug to provision, which a named type's line prints
 
 @returns one line naming the size, what it holds and what an hour of it costs
 
 @example
 ```ts
 describeChosenSize({ currency: 'EUR', floors, locations: ['fsn1'], record, serverTypeName: 'cx33' });
 // 'size at least 4 vCPUs and at least 8 GiB of memory fits cx33 (4 cores, 8 GB of memory, 80 GB of disk)'
 ```
 */
export function describeChosenSize({
  currency,
  floors,
  locations,
  record,
  serverTypeName,
}: {
  readonly currency: string;
  readonly floors: SizeFloors;
  readonly locations: readonly string[];
  readonly record: HetznerServerType | typeof NOT_SIZED;
  readonly serverTypeName: string;
},): string {
  if (record === NOT_SIZED) {
    return `server type ${serverTypeName}, named outright and made as typed`;
  }
  /**
   The type with the numbers it is sold with.
   */
  const holding = describeServerType(record,);
  if (floors.fromDefault) {
    return `${describeFloors(floors,)} fit ${holding}, ${
      describeTypeHour({
        currency,
        locations,
        type: record,
      },)
    }`;
  }
  return `size ${describeFloors(floors,)} fits ${holding}`;
}

//endregion The line a create prints

/**
 The line a Hetzner create prints, from the walk that chose the type.
 
 @param chosen - the type the walk chose, with the floors it read
 
 @param currency - currency the account's prices are quoted in, `''` when unread
 
 @param locations - location codes the hour is read for
 
 @returns one line naming the size, what it holds and what an hour of it costs
 
 @example
 ```ts
 describeChosenMachine({ chosen, currency: 'EUR', locations: ['fsn1'] });
 ```
 */
export function describeChosenMachine({
  chosen,
  currency,
  locations,
}: {
  readonly chosen: ChosenServerType;
  readonly currency: string;
  readonly locations: readonly string[];
},): string {
  return describeChosenSize({
    currency,
    floors: chosen.floors,
    locations,
    record: chosen.record,
    serverTypeName: chosen.serverTypeName,
  },);
}
