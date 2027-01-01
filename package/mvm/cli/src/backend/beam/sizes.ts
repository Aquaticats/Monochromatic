/**
 Printing what a Beam create with the same arguments would ask for, without
 making anything.

 @module
 */

import {
  floorsInEffect,
  memoryGiBArgument,
  sizeRequest,
  vcpusArgument,
  type SizeRequest,
} from '../size-request.ts';
import type {
  SizesAnswer,
  SizesRequest,
} from '../types.ts';
import { readBeamPriceList, } from '../price-lists/beam-price-list.ts';
import { refuseDiskSizeOnProvider, } from '../disk-size-providers.ts';
import {
  locationRefusal,
  namedSizeRefusal,
} from './failure.ts';
import {
  beamAllocation,
  beamSizesLines,
} from './size.ts';

/**
 Prints what a create with the same arguments would allocate on Beam, tier by
 tier, without making anything.

 @param location - location named by the caller, which Beam refuses because
 Beam's own scheduling places every machine

 @param memoryGiB - least memory requested, in gibibytes, or omitted

 @param overrideFlag - option the calling command parses to name a size, which
 Beam refuses

 @param serverType - size named outright, which Beam refuses

 @param vcpus - fewest virtual CPUs requested, or omitted

 @returns the listing's lines

 @throws Error when a size was named outright, because Beam has none to name

 @example
 ```ts
 const answer = await beamSizes({ memoryGiB: 8, vcpus: 4 });
 ```
 */
export async function beamSizes({
  diskGiB,
  location,
  memoryGiB,
  overrideFlag,
  rental,
  serverType,
  vcpus,
}: SizesRequest,): Promise<SizesAnswer> {
  refuseDiskSizeOnProvider({
    ...((diskGiB === undefined) ? {} : { diskGiB, }),
    provider: 'beam',
  },);
  if ((serverType !== undefined) && (serverType !== '')) {
    throw new Error(namedSizeRefusal({
      ...(overrideFlag === undefined ? {} : { overrideFlag, }),
      serverType,
    },),);
  }
  if ((location !== undefined) && (location !== '')) {
    throw new Error(locationRefusal({ location, },),);
  }
  /**
   The floors this listing asks about, read exactly as a create reads them.
   */
  const request: SizeRequest = sizeRequest({
    memoryGiB: memoryGiBArgument(memoryGiB,),
    vcpus: vcpusArgument(vcpus,),
  },);
  /**
   The floors in effect, naming whether the default set both numbers.
   */
  const floors = floorsInEffect({
    named: false,
    request,
  },);
  /**
   The numbers a create would ask for.
   */
  const allocation = beamAllocation({ request: floors.request, },);
  /**
   Beam's published tier rates read from its dated copy or its pricing page.
   */
  const prices = await readBeamPriceList();
  return {
    lines: beamSizesLines({
      allocation,
      floors,
      prices,
      ...((rental === undefined) ? {} : { rental, }),
    },),
  };
}
