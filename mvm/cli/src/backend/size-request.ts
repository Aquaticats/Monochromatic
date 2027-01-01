/**
 What a caller asked a machine to have, and the refusal a backend raises when
 nothing it may use fits.

 The two numbers are floors, not exact values: a provider sells sizes it chose,
 so a request for `--vcpus 2 --memory 4` gives a machine with at least two
 virtual CPUs and at least four gibibytes of memory, and a size no smaller than
 it must be. Which of the sizes that meet both a backend takes is the backend's
 own rule: OVHcloud reads the hourly prices and takes the cheapest that fits, the
 smallest numbers when no price can be read, and the Hetzner backend takes the
 smallest type that fits. Naming a size outright, through `--server-type` or the
 provider's own environment variable, is the other way to size a machine, and the
 two ways are never combined: they can disagree, and the refusal says so.

 @module
 */

import { memoryGiBForProcessors, } from './memory-for-a-rented-machine.ts';

export { memoryGiBForProcessors, } from './memory-for-a-rented-machine.ts';

//region Names

/**
 Smallest number of virtual CPUs a request may carry, because a machine with none
 runs no work.
 */
export const MINIMUM_VCPUS = 1;

/**
 Smallest memory a request may carry, in gibibytes.
 */
export const MINIMUM_MEMORY_GIB = 1;

/**
 Smallest disk a request may carry, in gibibytes.
 */
export const MINIMUM_DISK_GIB = 1;

/**
 How the request is written when nothing was asked.
 */
const NOTHING_ASKED = 'nothing';

/**
 Answer for a number that was not given, so absence travels as a distinct value
 rather than a nullish union.
 */
export const NO_NUMBER: unique symbol = Symbol(
  'returned for a number the caller did not give',
);

/**
 The option the CLI's own parser offers to name a size outright.

 A refusal names it only for a caller that has it: `mvm create` and `mvm sizes`
 parse it and `mvm run` does not, so sending a person of a run to an option that
 command rejects costs them an unknown-option error and a second try.
 */
export const SERVER_TYPE_FLAG = '--server-type';

//endregion Names

//region The request

/**
 The size a caller asked a machine to have; either number may be absent.
 
 @example
 ```ts
 const request: SizeRequest = { vcpus: 2, memoryGiB: 4 };
 ```
 */
export type SizeRequest = {
  /**
   Fewest virtual CPUs the machine may have.
   */
  readonly vcpus?: number;
  /**
   Least memory the machine may have, in gibibytes.
   */
  readonly memoryGiB?: number;
  /**
   Least disk the machine may have, in gibibytes.
   */
  readonly diskGiB?: number;
};

/**
 Builds a request from two possibly absent numbers, so a caller never writes the
 same spread three times.
 
 @param vcpus - fewest virtual CPUs asked for, or {@link NO_NUMBER}
 
 @param memoryGiB - least memory asked for in gibibytes, or {@link NO_NUMBER}
 
 @returns the request, carrying only the numbers that were given
 
 @example
 ```ts
 sizeRequest({ memoryGiB: NO_NUMBER, vcpus: 2 }); // { vcpus: 2 }
 ```
 */
export function sizeRequest({
  diskGiB = NO_NUMBER,
  memoryGiB,
  vcpus,
}: {
  readonly diskGiB?: number | typeof NO_NUMBER;
  readonly memoryGiB: number | typeof NO_NUMBER;
  readonly vcpus: number | typeof NO_NUMBER;
},): SizeRequest {
  return {
    ...((diskGiB === NO_NUMBER) ? {} : { diskGiB, }),
    ...((memoryGiB === NO_NUMBER) ? {} : { memoryGiB, }),
    ...((vcpus === NO_NUMBER) ? {} : { vcpus, }),
  };
}

/**
 Whether neither number was given, which is the case in which a create is given
 the default floors, {@link floorsInEffect}.
 
 @param request - the request under test
 
 @returns whether the request carries no number
 
 @example
 ```ts
 isEmptySizeRequest({ request: {} }); // true
 ```
 */
export function isEmptySizeRequest({
  request,
}: {
  readonly request: SizeRequest;
},): boolean {
  return (request.vcpus === undefined) && (request.memoryGiB === undefined)
    && (request.diskGiB === undefined);
}

/**
 Describes a request as the floors it sets, for an error a person reads.
 
 @param request - the request to describe
 
 @returns one clause per number given, joined with `and`, or `nothing` when empty
 
 @example
 ```ts
 describeSizeRequest({ request: { vcpus: 2, memoryGiB: 4 } });
 // 'at least 2 vCPUs and at least 4 GiB of memory'
 ```
 */
export function describeSizeRequest({
  request,
}: {
  readonly request: SizeRequest;
},): string {
  /**
   One clause per number given, in the order a person reads them.
   */
  const clauses: string[] = [];
  if (request.vcpus !== undefined) {
    clauses.push(`at least ${String(request.vcpus,)} vCPUs`,);
  }
  if (request.memoryGiB !== undefined) {
    clauses.push(`at least ${String(request.memoryGiB,)} GiB of memory`,);
  }
  if (request.diskGiB !== undefined) {
    clauses.push(`at least ${String(request.diskGiB,)} GiB of disk`,);
  }
  if (clauses.length === 0) {
    return NOTHING_ASKED;
  }
  return clauses.join(' and ',);
}

//endregion The request

//region The floors a create that writes neither number is given

/**
 Fewest virtual CPUs a create is given when the caller wrote no number at all.
 
 The owner decided on 2026-11-28 that "a create with neither number is given the
 floors 4 vCPUs and 8 GiB on every backend, for create, run and the MCP tools,
 and the backend's own order picks among the sizes that fit"
 (`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
 "A create without the numbers gets 4 vCPUs and 8 GiB"). Every backend and every
 command that makes a machine without numbers reads the two numbers here, so they
 are written once and cannot drift apart.
 
 A caller who writes one number of the two is left to that number alone: the
 member of the pair the caller did not write stays unconstrained, and the
 backend's own order picks the size.
 
 @example
 ```ts
 DEFAULT_FLOOR_VCPUS; // 4
 ```
 */
export const DEFAULT_FLOOR_VCPUS: number = 4;

/**
 Least memory, in gibibytes, a create is given when the caller wrote no number.
 
 Stated in gibibytes, which is the unit a create states memory in and the unit a
 provider's own size list uses: a size OVHcloud lists with 8 meets it, and that
 machine holds 8000 MiB (7.81 GiB).
 
 @example
 ```ts
 DEFAULT_FLOOR_MEMORY_GIB; // 8
 ```
 */
export const DEFAULT_FLOOR_MEMORY_GIB: number = 8;

/**
 The virtual CPUs and memory in gibibytes a container is made with when the
 caller wrote neither number, and the number for one the caller left out beside
 the other.

 A container is not a catalogue of sizes but two numbers a host is asked for, so
 both numbers are its own. Podman and Beam's container sandbox read this one
 constant, their `sizes` listings read it through them, and the README's words
 for a create that writes no number state the same two numbers.

 The two numbers are the default floors a create on any backend gets, because a
 job whose container dies of memory loses all of its work and is run again; a
 whole `cargo build --release --tests` of this repository's crate reached 7.29
 GiB of anonymous memory in a guest that finished it, and four jobs took an
 out-of-memory kill at 7.34 GiB (`doc/planning/mvm-create-takes-vcpus-and-memory-and-picks-a-size.md`,
 "The workload on record"). At Beam's published rates (read 2026-12-19) a sandbox
 at these two numbers costs 0.0360 USD per hour on the spot tier a create asks
 first and 0.2800 USD per hour on the performance tier, where 1 vCPU and 1 GiB
 cost 0.0077 USD per hour on spot and 0.0600 USD per hour on performance.

 @example
 ```ts
 DEFAULT_CONTAINER_ALLOCATION; // { memoryGiB: 8, vcpus: 4 }
 ```
 */
export const DEFAULT_CONTAINER_ALLOCATION: {
  readonly memoryGiB: number;
  readonly vcpus: number;
} = {
  memoryGiB: DEFAULT_FLOOR_MEMORY_GIB,
  vcpus: DEFAULT_FLOOR_VCPUS,
};

/**
 The two numbers a container is made with: each one the caller wrote, and
 {@link DEFAULT_CONTAINER_ALLOCATION}'s number for one left out or both.

 @param memoryGiB - memory the caller wrote, when any

 @param vcpus - processors the caller wrote, when any

 @returns the memory in gibibytes and the virtual CPUs the container gets

 @example
 ```ts
 containerAllocation({ vcpus: 2 }); // { memoryGiB: 8, vcpus: 2 }
 ```
 */
export function containerAllocation({
  memoryGiB,
  vcpus,
}: {
  readonly memoryGiB?: number;
  readonly vcpus?: number;
},): {
  readonly memoryGiB: number;
  readonly vcpus: number;
} {
  return {
    memoryGiB: memoryGiB ?? DEFAULT_CONTAINER_ALLOCATION.memoryGiB,
    vcpus: vcpus ?? DEFAULT_CONTAINER_ALLOCATION.vcpus,
  };
}

/**
 Size, in gibibytes, of the disk a Linux machine gets where mvm chooses it: on
 this host and on Google Cloud.

 A machine whose create wrote no numbers has to hold this repository's own build,
 which is why it gets the two floors above. A 20 GiB disk did not: on 2026-12-22 a
 whole gate of the Git wrapper filled one on Google Cloud before its test suite
 started. On 2026-12-10 the same gate had run to its end on an OVHcloud machine with
 50 GB (`package/git-policy/cli/doc/the-gate-after-the-split-2026-12-10.md`), and
 Beam's machines come with 50 GiB.

 On this host the disk is thin, so the number is what a guest may write and not
 what it takes.

 @example
 ```ts
 DEFAULT_LINUX_DISK_GIB; // 50
 ```
 */
export const DEFAULT_LINUX_DISK_GIB: number = 50;

/**
 The floors a create has in effect, and whose they are.
 
 A backend reads this instead of the bare request wherever it either chooses a
 size or says which size it chose, so the line a create prints and the listing
 that repeats it can say that the numbers were the default's.
 
 @example
 ```ts
 floorsInEffect({ named: false, request: {} });
 // { fromDefault: true, request: { memoryGiB: 8, vcpus: 4 } }
 ```
 */
export type SizeFloors = {
  /**
   The floors in effect: the caller's own, or the default's for the number the
   caller left out.
   */
  readonly request: SizeRequest;
  /**
   Whether the caller wrote neither number, so the floors above are the default's.
   */
  readonly fromDefault: boolean;
};

/**
 Reads the floors in effect for one ask, filling both numbers from the default
 only when the caller wrote neither.
 
 A size named outright is made exactly as typed, so no floor applies to it and the
 request is answered as it arrived; a caller who wrote one number is answered with
 that number alone, because the other is a floor that caller never set.
 
 @param named - whether the caller named a size outright, which no floor accompanies
 
 @param request - the floors the caller wrote, possibly neither
 
 @returns the floors in effect and whether the default set them
 
 @example
 ```ts
 floorsInEffect({ named: false, request: { vcpus: 2 } });
 // { fromDefault: false, request: { vcpus: 2 } }
 ```
 */
export function floorsInEffect({
  named,
  request,
}: {
  readonly named: boolean;
  readonly request: SizeRequest;
},): SizeFloors {
  if (named) {
    return {
      fromDefault: false,
      request,
    };
  }
  if ((request.vcpus !== undefined) || (request.memoryGiB !== undefined)) {
    /**
     Processors in effect for the memory ratio, defaulting when the caller named only memory.
     */
    const vcpus = request.vcpus ?? DEFAULT_FLOOR_VCPUS;
    return {
      fromDefault: false,
      request: {
        ...request,
        memoryGiB: memoryGiBForProcessors({
          ...((request.memoryGiB === undefined) ? {} : { memoryGiB: request.memoryGiB, }),
          vcpus,
        },),
      },
    };
  }
  return {
    fromDefault: true,
    request: {
      ...((request.diskGiB === undefined) ? {} : { diskGiB: request.diskGiB, }),
      memoryGiB: DEFAULT_FLOOR_MEMORY_GIB,
      vcpus: DEFAULT_FLOOR_VCPUS,
    },
  };
}

/**
 Describes the floors in effect in the words a create's line and a listing's
 header use, saying where the numbers came from when the default set them.
 
 @param fromDefault - whether the default set the floors, which the phrase then says
 
 @param request - the floors in effect
 
 @returns one noun phrase naming the floors and, for the default's, why they apply
 
 @example
 ```ts
 describeFloors({ fromDefault: true, request: { memoryGiB: 8, vcpus: 4 } });
 // "the default's floors of at least 4 vCPUs and at least 8 GiB of memory (the caller wrote no number)"
 ```
 */
export function describeFloors({
  fromDefault,
  request,
}: SizeFloors,): string {
  /**
   The numbers themselves, in the words every backend already uses for a floor.
   */
  const asked = describeSizeRequest({ request, },);
  if (!fromDefault)
    return asked;
  return `the default's floors of ${asked} (${
    (request.diskGiB === undefined) ? 'the caller wrote no number' : 'the caller wrote no vCPUs or memory'
  })`;
}

//endregion The floors a create that writes neither number is given

//region Reading the numbers a caller gave

/**
 Reads one of the two numbers, refusing anything that is not a whole number of at
 least one.
 
 @param value - the value as it arrived, from a command line or an MCP call
 
 @param name - what the number is called in the refusal, such as `vcpus`
 
 @param minimum - the smallest value the number may carry
 
 @returns the number, in a list of one, or an empty list when the value was absent
 
 @throws Error when the value is absent from the type, not a number, not whole, or below the minimum
 
 @example
 ```ts
 positiveWholeNumber({ name: 'vcpus', value: 2, minimum: 1 }); // 2
 ```
 */
function positiveWholeNumber({
  minimum,
  name,
  value,
}: {
  readonly minimum: number;
  readonly name: string;
  readonly value: unknown;
},): readonly number[] {
  if (value === undefined) {
    return [];
  }
  if (((typeof value) !== 'number') || (!Number.isInteger(value,))
    || (value < minimum)) {
    throw new Error(
      `${name} must be a whole number of at least ${String(minimum,)}, and ${JSON.stringify(value,)} is not`,
    );
  }
  return [value,];
}

/**
 Reads the requested number of virtual CPUs.
 
 @param value - the value as it arrived, or `undefined` when it was not given
 
 @returns the number, in a list of one, or an empty list when the value was absent of virtual CPUs, or {@link NO_NUMBER}
 
 @throws Error when the value is not a whole number of at least {@link MINIMUM_VCPUS}
 
 @example
 ```ts
 vcpusArgument(2); // 2
 vcpusArgument(0); // throws
 ```
 */
export function vcpusArgument(value: unknown,): number | typeof NO_NUMBER {
  /**
   The number the value carried, or none.
   */
  const [vcpus,] = positiveWholeNumber({
    minimum: MINIMUM_VCPUS,
    name: 'vcpus',
    value,
  },);
  return vcpus ?? NO_NUMBER;
}

/**
 Reads the requested amount of memory, in gibibytes.
 
 @param value - the value as it arrived, or `undefined` when it was not given
 
 @returns the memory in gibibytes, or {@link NO_NUMBER}
 
 @throws Error when the value is not a whole number of at least {@link MINIMUM_MEMORY_GIB}
 
 @example
 ```ts
 memoryGiBArgument(4); // 4
 memoryGiBArgument(0); // throws
 ```
 */
export function memoryGiBArgument(value: unknown,): number | typeof NO_NUMBER {
  /**
   The number the value carried, or none.
   */
  const [memoryGiB,] = positiveWholeNumber({
    minimum: MINIMUM_MEMORY_GIB,
    name: 'memory',
    value,
  },);
  return memoryGiB ?? NO_NUMBER;
}

/**
 Reads the requested disk size, in gibibytes.

 @param value - the value as it arrived, or `undefined` when it was not given

 @returns the disk in gibibytes, or {@link NO_NUMBER}

 @throws Error when the value is not a whole number of at least {@link MINIMUM_DISK_GIB}

 @example
 ```ts
 diskGiBArgument(100); // 100
 diskGiBArgument(0); // throws
 ```
 */
export function diskGiBArgument(value: unknown,): number | typeof NO_NUMBER {
  /**
   The number the value carried, or none.
   */
  const [diskGiB,] = positiveWholeNumber({
    minimum: MINIMUM_DISK_GIB,
    name: 'disk-gib',
    value,
  },);
  return diskGiB ?? NO_NUMBER;
}

//endregion Reading the numbers a caller gave

//region Refusing a named size beside a number

/**
 Refuses a create that names a size outright and also sets a floor, because the
 two can disagree and neither is the other's correction.
 
 @param override - the size named by `--server-type` or its environment variable, `''` for none
 
 @param overrideOptions - how a caller names a size on this backend, for the refusal
 
 @param request - the floors the caller set
 
 @throws Error when both a named size and a floor were given
 
 @example
 ```ts
 refuseSizeAndOverride({ override: 'b3-8', overrideOptions: '--server-type', request: { vcpus: 2 } });
 ```
 */
export function refuseSizeAndOverride({
  override,
  overrideOptions,
  request,
}: {
  readonly override: string;
  readonly overrideOptions: string;
  readonly request: SizeRequest;
},): void {
  if ((override === '') || isEmptySizeRequest({ request, },)) {
    return;
  }
  throw new Error(
    `a size is named two ways at once: ${overrideOptions} names "${override}", and --vcpus, --memory or --disk-gib asks for ${
      describeSizeRequest({ request, },)
    }; name a size with ${overrideOptions} alone, or set --vcpus, --memory and --disk-gib and let the backend take the size that fits`,
  );
}

//endregion Refusing a named size beside a number

//region The ways one command names a size outright

/**
 The ways one command can name a size outright, in the words a refusal uses.
 
 A size is named outright by a flag the command parses and by the provider's own
 environment variable. Every command reads the variable, so it is always one of
 the ways; only some commands take the flag, so the caller states which flag it
 has and a command with none is answered with the variable alone.
 
 @param environmentVariable - the variable this backend reads a size named outright from
 
 @param flag - the option the calling command parses, omitted when it parses none
 
 @returns the ways, joined with `or`
 
 @example
 ```ts
 overrideWords({ environmentVariable: 'MVM_OVH_FLAVOR', flag: '--server-type' });
 // '--server-type or MVM_OVH_FLAVOR'
 overrideWords({ environmentVariable: 'MVM_OVH_FLAVOR' });
 // 'MVM_OVH_FLAVOR'
 ```
 */
export function overrideWords({
  environmentVariable,
  flag,
}: {
  readonly environmentVariable: string;
  readonly flag?: string;
},): string {
  return (flag === undefined) ? environmentVariable : `${flag} or ${environmentVariable}`;
}

//endregion The ways one command names a size outright

//region Refusing a size named for a clone

/**
 Refuses a size named outright for a clone, which keeps its source machine's size.
 
 A clone boots its source machine's own disk, so its size is the size that disk
 was made for. Making the clone anyway would hand a person a machine of another
 size than they named and say nothing, which is the failure this refusal
 prevents; a clone's size is named the one way this backend offers, which the
 refusal spells out.
 
 @param serverType - the size named for the clone, omitted when none was named
 
 @param words - how a person names a clone's size on this backend
 
 @throws Error when a size was named for the clone
 
 @example
 ```ts
 refuseNamedSizeOnClone({ serverType: 'b3-16', words: 'MVM_OVH_FLAVOR' });
 ```
 */
export function refuseNamedSizeOnClone({
  serverType,
  words,
}: {
  readonly serverType?: string;
  readonly words: string;
},): void {
  if (serverType === undefined) {
    return;
  }
  throw new Error(
    `a clone boots its source machine's own disk and keeps the size that disk was made for, so a size named for the clone cannot be honoured: "${serverType}" was named; a clone's size is named with ${words}, so name it there, or drop the size and clone as the source is`,
  );
}

//endregion Refusing a size named for a clone

//region The refusal when nothing fits

/**
 How many sizes a refusal names as nearest the ask, so the message stays short
 enough to read in a terminal while still naming an alternative.
 */
export const NEAREST_SIZES_NAMED = 3;

/**
 One size a refusal names as being close to the ask: what the machine would hold,
 how far off the ask it is, and what an hour of it costs.
 
 @example
 ```ts
 const near: NearestSize = { described: 'd2-8 (4 vCPUs, ...)', offBy: '2 more vCPUs than asked', price: '0.06392 CAD per hour' };
 ```
 */
export type NearestSize = {
  /**
   The size, with the numbers it holds and what it would be billed for.
   */
  readonly described: string;
  /**
   Which way, and by how much, its numbers stand off the ask.
   */
  readonly offBy: string;
  /**
   What an hour of it costs, or the empty string when no price could be read.
   */
  readonly price: string;
};

/**
 Nothing the backend may use satisfies the request, so the machine is not made.

 A create that asked for no number reaches this too, when every size the backend
 may use is in stock but belongs to a family it does not pick without being told
 one; the refusal then says a size has to be named outright.

 @example
 ```ts
 try { await resolveFlavorsThatFit({ priceChoice, region, request }); }
 catch (error) { if (error instanceof NoSizeFitsError) report(error.message); }
 ```
 */
export class NoSizeFitsError extends Error {
  /**
   What the caller asked, as {@link describeSizeRequest} renders it.
   */
  readonly asked: string;

  /**
   How many sizes in stock the family rule left out, or zero when it left none.
   */
  readonly leftOut: number;

  /**
   The largest size the family rule left out, described, or `''` when it left none.
   */
  readonly largestLeftOut: string;

  /**
   The flexible twins the provider lists and has none of in stock, named, whose
   plain sizes were left out rather than made without their twin.
   */
  readonly twinsOutOfStock: readonly string[];

  /**
   The sizes closest to the ask, in the order they were chosen, so a person can
   pick one to name outright.
   */
  readonly nearest: readonly NearestSize[];

  /**
   @param asked - the floors the caller set, described back
 
   @param largest - the largest size the backend could have used, described, or `''` when it had none
 
   @param largestLeftOut - the largest such size, described, or `''` when none was left out
 
   @param leftOut - how many sizes in stock the family rule left out
 
   @param overrideOptions - how a caller names a size on this backend
 
   @param place - where the search ran, such as `region BHS5 on OVHcloud`
 
   @param twinsOutOfStock - the flexible twins the provider lists and has none of in stock
   
   @param nearest - the sizes closest to the ask, with what an hour of each costs
   */
  constructor({
    asked,
    largest,
    largestLeftOut = '',
    leftOut = 0,
    nearest = [],
    overrideOptions,
    place,
    twinsOutOfStock = [],
  }: {
    readonly asked: string;
    readonly largest: string;
    readonly largestLeftOut?: string;
    readonly leftOut?: number;
    readonly nearest?: readonly NearestSize[];
    readonly overrideOptions: string;
    readonly place: string;
    readonly twinsOutOfStock?: readonly string[];
  },) {
    /**
     What was refused, as the first clause a person reads: the floors asked back,
     or, when nothing was asked, that a size has to be named outright.
     */
    const refused = (asked === NOTHING_ASKED)
      ? `nothing ${place} can be made without being told a size`
      : `nothing ${place} can be made with ${asked}`;
    /**
     The sizes whose twin is out of stock, as one clause, or `''` when none was.
     */
    const twinsLeftOut = (twinsOutOfStock.length === 0)
      ? ''
      : `, and ${String(twinsOutOfStock.length,)} size${(twinsOutOfStock.length === 1) ? '' : 's'} ${(twinsOutOfStock.length === 1) ? 'was' : 'were'} left out because the flexible twin the provider lists for ${(twinsOutOfStock.length === 1) ? 'it' : 'them'} is out of stock: ${twinsOutOfStock.join(', ',)}`;
    /**
     The sizes nearest the ask, each with its numbers, how far off it stands and
     what an hour of it costs, as one clause, or `''` when none was named.
     */
    const nearestClause = (nearest.length === 0)
      ? ''
      : `, and the ${String(nearest.length,)} size${(nearest.length === 1) ? '' : 's'} nearest the ask ${
        (nearest.length === 1) ? 'is' : 'are'
      }: ${
        nearest.map(function oneNearest(size,) {
          return `${size.described}, ${size.offBy}${
            (size.price === '') ? ', with no hourly price read' : `, at ${size.price}`
          }`;
        },)
          .join('; ',)
      }`;
    super(
      `${refused}: ${
        (largest === '') ? 'no size it may use is in stock there' : `the largest size it could have used was ${largest}`
      }${
        (leftOut === 0)
          ? ''
          : `, and ${String(leftOut,)} size${(leftOut === 1) ? '' : 's'} in stock ${(leftOut === 1) ? 'was' : 'were'} left out as a family mvm does not pick without being told${
            (largestLeftOut === '') ? '' : `, the largest being ${largestLeftOut}`
          }`
      }${twinsLeftOut}${nearestClause}; name a size outright with ${overrideOptions}`,
    );
    this.name = 'NoSizeFitsError';
    this.nearest = nearest;
    this.asked = asked;
    this.largestLeftOut = largestLeftOut;
    this.leftOut = leftOut;
    this.twinsOutOfStock = twinsOutOfStock;
  }
}

//endregion The refusal when nothing fits
