/**
 The pools at the account's own flex-lane limit: which lanes one start reads, and what the pools look like when a lane's read
 answered or failed.

 The owner's decision of 2026-11-30 makes each flex lane's limit the account's published `flex_floor` less the owner's 2, read
 before a run starts (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "The two Neuralwatt flex limits"). This is the half of that reading that decides the table: the read itself lives in
 `flex-floor-of-a-lane.ts`, and the wiring that finds the key lives in `pool-counts-before-a-launch.ts`.

 Three rules hold here, all of them from that record or from the coordinating session's pick for the case it left open:

 - a lane that takes no new run is not read. The owner's closure of the Kimi lane stands, so a start that names no Kimi model
   spends no request on it.
 - a lane whose read failed, or whose floor the owner's margin leaves nothing of, takes no new run at that start, and a run that
   names no lane goes to the next pool of the owner's order. No typed number stands in for a reading.
 - a pool a caller named in `PI_RUNS_POOL_LIMITS` keeps the caller's number over the reading: the variable is the hand override,
   so its lane is neither read nor moved by a reading.

 @module
 */

import { runsOnAFlexLane, } from '@monochromatic-dev/pi-shared-model-pool/ts';
import {
  FLEX_LANE_MARGIN,
  type FlexFloorReading,
  limitOfAFlexFloor,
} from './flex-floor-of-a-lane.ts';
import {
  CLOSED_POOL_LIMIT,
  type PoolMembership,
  type ProviderPool,
  poolTakesNoNewRun,
} from './pool-limits.ts';
import { NEURALWATT_PROVIDER, } from './neuralwatt-key-of-the-account.ts';

//region Which lanes a start reads

/**
 Says whether a pool is one of Neuralwatt's flex lanes, which are the two rows this reading governs: the model id names the lane, at
 any tier, and the provider is the account the endpoint belongs to.

 @param pool - the pool to ask about

 @returns whether the pool is a flex lane

 @example
 ```ts
 const flex = isAFlexLane({ pool: NEURALWATT_DEEPSEEK_FLEX, },); // true
 ```
 */
export function isAFlexLane({ pool, }: { readonly pool: ProviderPool },): boolean {
  if (pool.provider !== NEURALWATT_PROVIDER) {
    return false;
  }
  return runsOnAFlexLane(pool.model,);
}

/**
 Says whether a lane takes a new run and that no caller set its number by hand, which is what makes its reading the one a start
 counts it at.

 @param lane - the lane to ask about

 @param namedByTheCaller - the pool names `PI_RUNS_POOL_LIMITS` set, whose lanes keep the caller's number

 @returns whether this start reads this lane

 @example
 ```ts
 const read = takesANewRun({ lane: NEURALWATT_DEEPSEEK_FLEX, namedByTheCaller: new Set(), },); // true
 ```
 */
function takesANewRun({
  lane,
  namedByTheCaller,
}: {
  readonly lane: ProviderPool;
  readonly namedByTheCaller: ReadonlySet<string>
},): boolean {
  return (!poolTakesNoNewRun({ pool: lane, },)) && (!namedByTheCaller.has(lane.name,));
}

/**
 Reads the flex lanes one start reads a floor for: the lanes the run could be counted in, that take new runs, and that no caller
 set by hand.

 A run whose own pool takes default runs may be moved onto any pool that takes them, so every such flex lane is one it could be
 counted in. A run pinned to a pool only its own model takes is counted in that pool alone, so only that lane is read, which is
 the one case the Kimi lane is ever read in.

 @param requested - the membership the run's own provider and model name, as the table ships it

 @param pools - the table at the limits the caller set, which is what a lane's room and a caller's override are read from

 @param namedByTheCaller - the pool names `PI_RUNS_POOL_LIMITS` set, whose lanes keep the caller's number

 @returns the lanes to read, in the table's order

 @example
 ```ts
 const lanes = flexLanesAStartReads({
   requested: poolNamed({ provider: 'neuralwatt', model: 'deepseek-v4.1-flash', },),
   pools: PROVIDER_POOLS,
   namedByTheCaller: new Set(),
 },);
 ```
 */
export function flexLanesAStartReads({
  requested,
  pools,
  namedByTheCaller,
}: {
  readonly requested: PoolMembership;
  readonly pools: readonly ProviderPool[];
  readonly namedByTheCaller: ReadonlySet<string>;
},): readonly ProviderPool[] {
  /**
   Every flex lane that takes a new run and that no caller set by hand.
   */
  const readable = pools.filter(function isReadable(lane,) {
    if (!isAFlexLane({ pool: lane, },)) {
      return false;
    }
    return takesANewRun({
      lane,
      namedByTheCaller,
    },);
  },);
  if (requested.holds === 'a-pool') {
    /**
     The pool the run's own provider and model name.
     */
    const { pool, } = requested;
    // A run whose own pool takes default runs can be moved onto the first such pool with room, wherever its model points; a run
    // on a pool only its own model takes stays there, so only that lane's floor can decide whether it starts.
    if (pool.takesDefaultRuns) {
      return readable;
    }
    return readable.filter(function isTheRunsOwnLane(lane,) {
      return lane.name === pool.name;
    },);
  }
  if (requested.holds === 'a-virtual-selection') {
    /**
     The members the selection's router may send a request to.
     */
    const { pools: members, } = requested;
    // A run on a virtual selection holds no slot, but its router may send a request to any member it names, and every member's
    // room is printed beside every count: a member's room still has to be the account's.
    return readable.filter(function isAMember(lane,) {
      return members.some(function isThisPool(member,) {
        return member.name === lane.name;
      },);
    },);
  }
  // A pair no pool holds, and a run whose pool could not be read, are counted in no lane: nothing this start places can be
  // bounded by one.
  return [];
}

//endregion Which lanes a start reads

//region The table the readings make

/**
 One lane's reading, named by the lane it was for.
 */
type ReadingOfOneLane = {
  readonly name: string;
  readonly reading: FlexFloorReading;
};

/**
 What a lane's reading leaves it: no new run and the reason, or the room it takes.
 */
type LaneAfterItsReading =
  | {
    readonly left: 'no-new-run';
    readonly reason: string;
  }
    | {
      readonly left: 'room';
      readonly limit: number
    };

/**
 Says what a lane's reading leaves it: no new run with the reason, or the room the account's floor gives beside the owner's margin.

 @param reading - what the read answered

 @returns the reason the lane is closed now, or the room it takes

 @example
 ```ts
 const left = whatALaneIsLeft({ reading: { floor: 14 }, },); // { left: 'room', limit: 12 }
 ```
 */
function whatALaneIsLeft({ reading, }: { readonly reading: FlexFloorReading },): LaneAfterItsReading {
  if ('failed' in reading) {
    return {
      left: 'no-new-run',
      reason: `the account's flex_floor could not be read at this start (${reading.failed})`,
    };
  }
  /**
   The room the account's floor leaves beside the owner's margin.
   */
  const limit = limitOfAFlexFloor({ floor: reading.floor, },);
  if (limit !== CLOSED_POOL_LIMIT) {
    return {
      left: 'room',
      limit,
    };
  }
  return {
    left: 'no-new-run',
    reason: `the account's flex_floor is ${String(reading.floor,)}, and the owner's margin of ${String(FLEX_LANE_MARGIN,)} leaves no run`,
  };
}

/**
 Says what one lane is at its reading: the floor less the owner's margin, or no new run with the reason.

 @param lane - the lane the reading was for

 @param reading - what the read answered

 @returns the lane at its reading

 @example
 ```ts
 const lane = laneAtItsReading({ lane: NEURALWATT_DEEPSEEK_FLEX, reading: { floor: 14 }, },);
 ```
 */
function laneAtItsReading({
  lane,
  reading,
}: {
  readonly lane: ProviderPool;
  readonly reading: FlexFloorReading;
},): ProviderPool {
  /**
   What this lane's reading leaves it.
   */
  const left = whatALaneIsLeft({ reading, },);
  if (left.left === 'no-new-run') {
    return {
      ...lane,
      limit: CLOSED_POOL_LIMIT,
      closed: { reason: left.reason, },
    };
  }
  return {
    ...lane,
    limit: left.limit,
  };
}

/**
 Says what a lane's line on standard error carries: the lane's name, what went wrong, and what that leaves.

 @param lane - the lane the reading was for

 @param reading - what the read answered

 @returns the line, or nothing when the reading gave the lane room

 @example
 ```ts
 const line = lineAboutALaneThatTakesNoRun({
   lane: NEURALWATT_DEEPSEEK_FLEX,
   reading: { failed: 'the endpoint answered HTTP 500' },
 },);
 ```
 */
function lineAboutALaneThatTakesNoRun({
  lane,
  reading,
}: {
  readonly lane: ProviderPool;
  readonly reading: FlexFloorReading;
},): { readonly line: string } | { readonly takesNewRuns: true } {
  /**
   What this lane's reading leaves it.
   */
  const left = whatALaneIsLeft({ reading, },);
  return (left.left === 'room')
    ? { takesNewRuns: true, }
    : { line: `${lane.name}: ${left.reason}, so this lane takes no new run at this start`, };
}

/**
 Reads one floor for each lane a start may take, and answers the table with each of those lanes at its reading.

 The reads go out together, because one start reads one lane in every state of the table today and two at most: a run that names a
 Kimi model while the DeepSeek flex lane takes default runs is the only shape with both, and the endpoint publishes room for two
 requests a second.

 @param lanes - the lanes to read

 @param pools - the table those lanes belong to

 @param readFloor - the read of one lane, which the caller binds to the key and the endpoint

 @param report - where a lane's line goes, which is the command's standard error

 @returns the table with each lane at its reading, or the table given when there is no lane to read

 @example
 ```ts
 const pools = await poolsAtTheAccountsFlexFloor({
   lanes: [NEURALWATT_DEEPSEEK_FLEX],
   pools: PROVIDER_POOLS,
   readFloor,
   report: console.error,
 },);
 ```
 */
export async function poolsAtTheAccountsFlexFloor({
  lanes,
  pools,
  readFloor,
  report,
}: {
  readonly lanes: readonly ProviderPool[];
  readonly pools: readonly ProviderPool[];
  readonly readFloor: (lane: ProviderPool,) => Promise<FlexFloorReading>;
  readonly report: (line: string,) => void;
},): Promise<readonly ProviderPool[]> {
  if (lanes.length === 0) {
    return pools;
  }
  /**
   What each lane's read answered, in the order the lanes are read.
   */
  const readings = await Promise.all(lanes.map(async function read(lane: ProviderPool,) {
    return {
      name: lane.name,
      reading: await readFloor(lane,),
    };
  },),);
  /**
   The lane each reading was for, by the lane's name.
   */
  const readingOfLane = new Map<string, FlexFloorReading>(readings.map(function asAPair(one: ReadingOfOneLane,) {
    return [
      one.name,
      one.reading,
    ] as const;
  },),);
  return pools.map(function atItsReading(pool,) {
    /**
     What this pool's read answered, when this start read one for it.
     */
    const reading = readingOfLane.get(pool.name,);
    if (reading === undefined) {
      return pool;
    }
    /**
     The line a reader is told, when the reading leaves this lane no room.
     */
    const about = lineAboutALaneThatTakesNoRun({
      lane: pool,
      reading,
    },);
    if ('line' in about) {
      report(about.line,);
    }
    return laneAtItsReading({
      lane: pool,
      reading,
    },);
  },);
}

//endregion The table the readings make
