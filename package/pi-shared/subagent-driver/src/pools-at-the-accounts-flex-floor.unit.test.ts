/**
 Which flex lanes one start reads a floor for, and what a reading leaves each of them.

 Every read here is handed in, so nothing in this file reaches Neuralwatt.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  CLOSED_POOL_LIMIT,
  FLEX_LANE_MARGIN,
  NEURALWATT_DEEPSEEK_FLEX,
  NEURALWATT_KIMI_FLEX,
  OPENCODE_GO,
  PROVIDER_POOLS,
  QWEN_PLAN_QWEN4_MAX_PREVIEW,
  VIRTUAL_WRITER,
  type FlexFloorReading,
  type PoolMembership,
  type ProviderPool,
  flexLanesAStartReads,
  isAFlexLane,
  membershipOfAVirtualSelection,
  poolNamed,
  poolsAtTheAccountsFlexFloor,
  poolsWithTheseLimits,
  roomIn,
} from '../dist/final/node/index.mjs';

/**
 What a lane's limit is read as, by the lane's name, from the table the pools answer with.

 @param pools - the table

 @param name - the lane's name

 @returns the room the lane takes now

 @example
 ```ts
 const room = roomOf({ pools, name: 'neuralwatt-flex' });
 ```
 */
function roomOf({ pools, name, }: {
  readonly pools: readonly ProviderPool[];
  readonly name: string;
},): number {
  /**
   The lane the table holds under that name.
   */
  const lane = pools.find(function isNamed(pool,) {
    return pool.name === name;
  },);
  if (lane === undefined) {
    throw new Error(`the table holds no pool named ${name}`,);
  }
  return roomIn(lane,);
}

/**
 Reads what a failed lane's `closed` reason says.

 @param pools - the table

 @param name - the lane's name

 @returns the reason, or empty text when the lane carries none

 @example
 ```ts
 const why = closedReasonOf({ pools, name: 'neuralwatt-flex' });
 ```
 */
function closedReasonOf({ pools, name, }: {
  readonly pools: readonly { readonly name: string; readonly closed?: { readonly reason: string } }[];
  readonly name: string;
},): string {
  /**
   The lane the table holds under that name.
   */
  const lane = pools.find(function isNamed(pool,) {
    return pool.name === name;
  },);
  return lane?.closed
    ?.reason ?? '';
}

/**
 A read that answers one floor for every lane it is asked about.

 @param floor - the floor the account publishes

 @returns the read

 @example
 ```ts
 const read = readingAFloorOf(22);
 ```
 */
function readingAFloorOf({ floor, }: { readonly floor: number },): (lane: unknown) => Promise<FlexFloorReading> {
  return function readALane() {
    return Promise.resolve({ floor, },);
  };
}

/**
 A read that fails, naming why it failed.

 @param failed - why the read failed

 @returns the read

 @example
 ```ts
 const read = failingToRead({ failed: 'the endpoint answered HTTP 500' });
 ```
 */
function failingToRead({ failed, }: { readonly failed: string },): (lane: unknown) => Promise<FlexFloorReading> {
  return function readALane() {
    return Promise.resolve({ failed, },);
  };
}

/**
 The lines a reported read wrote.

 @returns the lines, and the report the table was given

 @example
 ```ts
 const told = collectingLines();
 ```
 */
function collectingLines(): { readonly lines: string[]; readonly report: (line: string) => void } {
  /**
   The lines a lane's failure was told with.
   */
  const lines: string[] = [];
  return {
    lines,
    report: function report(line,) {
      lines.push(line,);
    },
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: isAFlexLane.name,
      children: [
        it({
          name: 'reads a lane as one when its model carries the lane suffix and its provider is the account the endpoint belongs to',
          fn: async () => {
            expect(isAFlexLane({ pool: NEURALWATT_DEEPSEEK_FLEX, },),).toBe(true,);
            expect(isAFlexLane({ pool: NEURALWATT_KIMI_FLEX, },),).toBe(true,);
            expect(isAFlexLane({ pool: OPENCODE_GO, },),).toBe(false,);
            expect(isAFlexLane({ pool: QWEN_PLAN_QWEN4_MAX_PREVIEW, },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: flexLanesAStartReads.name,
      children: [
        it({
          name: 'reads every open flex lane a run that names no model of its own may be moved onto',
          fn: async () => {
            /**
             What a start places on a run naming the launcher's default pair.
             */
            const requested: PoolMembership = poolNamed({
              provider: 'neuralwatt',
              model: 'deepseek-v4.1-flash',
            },);
            /**
             The lanes that start reads.
             */
            const lanes = flexLanesAStartReads({
              requested,
              pools: PROVIDER_POOLS,
              namedByTheCaller: new Set(),
            },);
            expect(lanes.map(function nameOf(lane,) {
              return lane.name;
            },),).toEqual([NEURALWATT_DEEPSEEK_FLEX.name,],);
          },
        },),
        it({
          name: 'reads no lane at all while the Kimi lane is closed, because no reading could give it room',
          fn: async () => {
            /**
             What a start places on a run naming the Kimi model.
             */
            const requested = poolNamed({
              provider: NEURALWATT_KIMI_FLEX.provider,
              model: NEURALWATT_KIMI_FLEX.model,
            },);
            expect(flexLanesAStartReads({
              requested,
              pools: PROVIDER_POOLS,
              namedByTheCaller: new Set(),
            },),).toEqual([],);
          },
        },),
        it({
          name: 'reads the Kimi lane for a run that names it while the lane is open, and no other lane',
          fn: async () => {
            /**
             The table with the Kimi lane reopened, which is what a run naming it counts against once the owner reopens it.
             */
            const reopened = poolsWithTheseLimits({ limits: new Map([[NEURALWATT_KIMI_FLEX.name, NEURALWATT_KIMI_FLEX.limit,],],), },);
            /**
             What a start places on a run naming the Kimi model.
             */
            const requested = poolNamed({
              provider: NEURALWATT_KIMI_FLEX.provider,
              model: NEURALWATT_KIMI_FLEX.model,
            },);
            expect(flexLanesAStartReads({
              requested,
              pools: reopened,
              namedByTheCaller: new Set(),
            },).map(function nameOf(lane,) {
              return lane.name;
            },),).toEqual([NEURALWATT_KIMI_FLEX.name,],);
          },
        },),
        it({
          name: 'reads the lanes a virtual selection\'s router may take, and no pool of its own',
          fn: async () => {
            expect(flexLanesAStartReads({
              requested: membershipOfAVirtualSelection({ virtual: VIRTUAL_WRITER, },),
              pools: PROVIDER_POOLS,
              namedByTheCaller: new Set(),
            },).map(function nameOf(lane,) {
              return lane.name;
            },),).toEqual([NEURALWATT_DEEPSEEK_FLEX.name,],);
          },
        },),
        it({
          name: 'reads no lane a caller set by hand, because the hand override is the number that stands',
          fn: async () => {
            /**
             What a start places on a run naming the default pair.
             */
            const requested = poolNamed({
              provider: 'neuralwatt',
              model: 'deepseek-v4.1-flash',
            },);
            expect(flexLanesAStartReads({
              requested,
              pools: PROVIDER_POOLS,
              namedByTheCaller: new Set([NEURALWATT_DEEPSEEK_FLEX.name,],),
            },),).toEqual([],);
            expect(flexLanesAStartReads({
              requested,
              pools: PROVIDER_POOLS,
              namedByTheCaller: new Set([OPENCODE_GO.name,],),
            },).map(function nameOf(lane,) {
              return lane.name;
            },),).toEqual([NEURALWATT_DEEPSEEK_FLEX.name,],);
          },
        },),
        it({
          name: 'reads no lane for a pair no pool holds and for a run counted in every pool, which nothing places',
          fn: async () => {
            expect(flexLanesAStartReads({
              requested: { holds: 'no-pool', },
              pools: PROVIDER_POOLS,
              namedByTheCaller: new Set(),
            },),).toEqual([],);
            expect(flexLanesAStartReads({
              requested: { holds: 'some-pools', pools: PROVIDER_POOLS, },
              pools: PROVIDER_POOLS,
              namedByTheCaller: new Set(),
            },),).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: poolsAtTheAccountsFlexFloor.name,
      children: [
        it({
          name: 'gives the lane the floor less the owner\'s margin, which is 20 runs at a floor of 22',
          fn: async () => {
            /**
             What the reporting would say, which this reading leaves nothing to say.
             */
            const told = collectingLines();
            /**
             The table at the account's floor.
             */
            const pools = await poolsAtTheAccountsFlexFloor({
              lanes: [NEURALWATT_DEEPSEEK_FLEX,],
              pools: PROVIDER_POOLS,
              readFloor: readingAFloorOf({ floor: 22, },),
              report: told.report,
            },);
            expect(roomOf({
              pools,
              name: NEURALWATT_DEEPSEEK_FLEX.name,
            },),).toBe(22 - FLEX_LANE_MARGIN,);
            expect(told.lines,).toEqual([],);
          },
        },),
        it({
          name: 'gives the lane 12 runs at a floor of 14, which is the example the owner chose the reading with',
          fn: async () => {
            /**
             The table at the account's floor.
             */
            const pools = await poolsAtTheAccountsFlexFloor({
              lanes: [NEURALWATT_DEEPSEEK_FLEX,],
              pools: PROVIDER_POOLS,
              readFloor: readingAFloorOf({ floor: 14, },),
              report: collectingLines()
                .report,
            },);
            expect(roomOf({
              pools,
              name: NEURALWATT_DEEPSEEK_FLEX.name,
            },),).toBe(12,);
          },
        },),
        it({
          name: 'closes the lane for that start when the read failed, and says so in one line naming the lane and the failure',
          fn: async () => {
            /**
             What the reporting would say.
             */
            const told = collectingLines();
            /**
             The table after the failed read.
             */
            const pools = await poolsAtTheAccountsFlexFloor({
              lanes: [NEURALWATT_DEEPSEEK_FLEX,],
              pools: PROVIDER_POOLS,
              readFloor: failingToRead({ failed: 'the endpoint answered HTTP 500', },),
              report: told.report,
            },);
            expect(roomOf({
              pools,
              name: NEURALWATT_DEEPSEEK_FLEX.name,
            },),).toBe(CLOSED_POOL_LIMIT,);
            expect(closedReasonOf({
              pools,
              name: NEURALWATT_DEEPSEEK_FLEX.name,
            },),).toBe('the account\'s flex_floor could not be read at this start (the endpoint answered HTTP 500)',);
            expect(told.lines,).toEqual([
              `${NEURALWATT_DEEPSEEK_FLEX.name}: the account's flex_floor could not be read at this start (the endpoint answered HTTP 500), so this lane takes no new run at this start`,
            ],);
          },
        },),
        it({
          name: 'closes the lane when the floor is the owner\'s margin or below it, naming the floor',
          fn: async () => {
            /**
             What the reporting would say.
             */
            const told = collectingLines();
            /**
             The table at a floor the margin leaves nothing of.
             */
            const pools = await poolsAtTheAccountsFlexFloor({
              lanes: [NEURALWATT_DEEPSEEK_FLEX,],
              pools: PROVIDER_POOLS,
              readFloor: readingAFloorOf({ floor: 1, },),
              report: told.report,
            },);
            expect(roomOf({
              pools,
              name: NEURALWATT_DEEPSEEK_FLEX.name,
            },),).toBe(CLOSED_POOL_LIMIT,);
            expect(told.lines,).toEqual([
              `${NEURALWATT_DEEPSEEK_FLEX.name}: the account's flex_floor is 1, and the owner's margin of ${String(FLEX_LANE_MARGIN,)} leaves no run, so this lane takes no new run at this start`,
            ],);
          },
        },),
        it({
          name: 'leaves every other pool exactly as the caller\'s table held it',
          fn: async () => {
            /**
             The table at one closed pool, which the reading must not move.
             */
            const withACallerClosing = poolsWithTheseLimits({ limits: new Map([[OPENCODE_GO.name, 0,],],), },);
            /**
             The table after the reading.
             */
            const pools = await poolsAtTheAccountsFlexFloor({
              lanes: [NEURALWATT_DEEPSEEK_FLEX,],
              pools: withACallerClosing,
              readFloor: readingAFloorOf({ floor: 22, },),
              report: collectingLines()
                .report,
            },);
            expect(roomOf({
              pools,
              name: OPENCODE_GO.name,
            },),).toBe(0,);
            expect(closedReasonOf({
              pools,
              name: OPENCODE_GO.name,
            },),).toContain('set its limit to zero',);
            expect(pools,).toHaveLength(PROVIDER_POOLS.length,);
          },
        },),
        it({
          name: 'reads nothing and answers the table as given when no lane is one a start may take',
          fn: async () => {
            /**
             What the read would answer, which this start must not ask.
             */
            const neverRead = function readALane(): Promise<FlexFloorReading> {
              throw new Error('no lane of this start may be read',);
            };
            expect(await poolsAtTheAccountsFlexFloor({
              lanes: [],
              pools: PROVIDER_POOLS,
              readFloor: neverRead,
              report: collectingLines()
                .report,
            },),).toBe(PROVIDER_POOLS,);
          },
        },),
      ],
    },),
  ],
},);
