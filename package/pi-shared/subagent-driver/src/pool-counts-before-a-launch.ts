/**
 The counts a command reads before it places a run: the pools at the limits their caller set, each flex lane at the account's own
 published limit, and the runs going now counted the way the pool gate counts them.

 The table is built here rather than in each command, so a launch that places a run on one pool, a launch that places it on a virtual
 selection, and the gate that counts them all count the same runs against the same table at the same account limits.

 The flex lanes' limits are read, not typed: this is the one place a start spends a request on the account's `flex_floor`
 (`flex-floor-of-a-lane.ts`) and finds the key it sends (`neuralwatt-key-of-the-account.ts`). A lane whose read failed takes no new
 run at that start, which is the fallback the owner's decision of 2026-11-30 left to be decided, and the line naming the lane and its
 failure goes to this command's standard error.

 @module
 */

import {
  type GoingRun,
  LAUNCHER_ENTRY_NAMES,
  REPLACED_LAUNCHER_ENTRY_NAMES,
  goingRunsNow,
} from './going-runs.ts';
import {
  type FlexFloorReading,
  flexFloorEndpointOf,
  flexFloorReadMillisecondsOf,
  readFlexFloorOfAModel,
} from './flex-floor-of-a-lane.ts';
import {
  type NeuralwattKey,
  resolveNeuralwattKey,
} from './neuralwatt-key-of-the-account.ts';
import type { EnvironmentOfThisMachine, } from './secret-values-in-the-files-of-this-machine.ts';
import {
  POOL_LIMITS_VARIABLE,
  PoolLimitsError,
  type PoolMembership,
  type ProviderPool,
  limitsIn,
  poolsWithTheseLimits,
} from './pool-limits.ts';
import {
  flexLanesAStartReads,
  poolsAtTheAccountsFlexFloor,
} from './pools-at-the-accounts-flex-floor.ts';
import type { RunCommand, } from './run-command.ts';
import { PiUnitsUnreadableError, } from './running-pi-units.ts';

//region The caller's own limits

/**
 Reads the limits a caller set, which say which pools take runs, how many, and why a closed one is closed.

 @param environment - the environment the command runs with, whose `PI_RUNS_POOL_LIMITS` sets the pools' limits

 @returns the limit each named pool was given, by the pool's name

 @throws PoolLimitsError when the setting names no pool of the table or holds anything but a whole number, which the caller
 answers by naming the setting and its fault and starting nothing

 @example
 ```ts
 const limits = limitsTheCallerSet({ environment: process.env, },);
 ```
 */
export function limitsTheCallerSet({
  environment,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
},): ReadonlyMap<string, number> {
  return limitsIn({ listed: environment[POOL_LIMITS_VARIABLE] ?? '', },);
}

/**
 Reads the pools at the limits the caller set, which say which pools take runs, how many, and why a closed one is closed.

 @param environment - the environment the command runs with, whose `PI_RUNS_POOL_LIMITS` sets the pools' limits

 @returns the pools at those limits

 @throws PoolLimitsError when the setting names no pool of the table or holds anything but a whole number, which the caller
 answers by naming the setting and its fault and starting nothing

 @example
 ```ts
 const pools = poolsWithTheCallersLimits({ environment: process.env, },);
 ```
 */
export function poolsWithTheCallersLimits({
  environment,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
},): readonly ProviderPool[] {
  return poolsWithTheseLimits({ limits: limitsTheCallerSet({ environment, },), },);
}

//endregion The caller's own limits

//region The table a start counts against

/**
 Writes a line to this command's standard error, which is where every launcher of this package reports what a reader must see
 without it becoming part of the line the command answers with.

 @param line - what to write

 @example
 ```ts
 writeToStandardError('neuralwatt-flex: the account\'s flex_floor could not be read ...',);
 ```
 */
function writeToStandardError(line: string,): void {
  process.stderr
    .write(`${line}\n`,);
}

/**
 Reads one flex lane's account floor, with the key this account holds for the read.

 @param lane - the lane whose floor is read

 @param key - the key the account resolved, or why none answered

 @param endpoint - the endpoint the read asks

 @param milliseconds - the bound of the read

 @returns what the read answered

 @example
 ```ts
 const reading = await readOneLane({
   lane: NEURALWATT_DEEPSEEK_FLEX,
   key: { key: 'sk-a', home: 'environment' },
   endpoint: FLEX_FLOOR_ENDPOINT,
 },);
 ```
 */
async function readOneLane({
  lane,
  key,
  endpoint,
  milliseconds,
}: {
  readonly lane: ProviderPool;
  readonly key: NeuralwattKey;
  readonly endpoint: string;
  readonly milliseconds: number;
},): Promise<FlexFloorReading> {
  if ('absent' in key) {
    return { failed: `no key to read it with: ${key.absent}`, };
  }
  return await readFlexFloorOfAModel({
    model: lane.model,
    apiKey: key.key,
    endpoint,
    milliseconds,
  },);
}

/**
 Reads the table one start counts against: the limits the caller set, then each flex lane the start may take at the account's own
 published floor.

 A lane whose read failed, and a lane the account's floor leaves no room on beside the owner's margin, takes no new run at this
 start, and its line goes to standard error. No typed number stands in for a reading, and a run that names no lane goes to the next
 pool of the owner's order once this lane is closed.

 @param environment - the environment the command runs with, whose `PI_RUNS_POOL_LIMITS` sets the pools' limits and whose
 `PI_RUNS_FLEX_FLOOR_URL` names an endpoint of a test's own

 @param requested - the membership the run's own provider and model name, as the table ships it

 @param home - the home folder Pi's credential file is read from

 @param checkoutFolder - the checkout whose store the key is read from

 @param readFlexFloor - the read of one lane, injectable so a test hands in a stand-in endpoint's reading

 @param findKey - the key resolution, injectable so no test reads this account's key

 @param report - where a lane's line goes

 @returns the pools at those limits, each flex lane the start may take at its reading

 @throws PoolLimitsError when the setting names no pool of the table or holds anything but a whole number

 @example
 ```ts
 const pools = await poolsForTheCountsOfAStart({ environment: process.env, requested: poolNamed({ provider: 'neuralwatt', model: 'deepseek-v4.1-flash', },), home: '/home/a', checkoutFolder: '/repo', },);
 ```
 */
export async function poolsForTheCountsOfAStart({
  environment,
  requested,
  home,
  checkoutFolder,
  readFlexFloor = readOneLane,
  findKey = resolveNeuralwattKey,
  report = writeToStandardError,
}: {
  readonly environment: EnvironmentOfThisMachine;
  readonly requested: PoolMembership;
  readonly home: string;
  readonly checkoutFolder: string;
  readonly readFlexFloor?: (request: {
    readonly lane: ProviderPool;
    readonly key: NeuralwattKey;
    readonly endpoint: string;
    readonly milliseconds: number;
  },) => Promise<FlexFloorReading>;
  readonly findKey?: typeof resolveNeuralwattKey;
  readonly report?: (line: string,) => void;
},): Promise<readonly ProviderPool[]> {
  /**
   The limits the caller set, which a lane's reading never moves.
   */
  const limits = limitsTheCallerSet({ environment, },);
  /**
   The table at those limits.
   */
  const pools = poolsWithTheseLimits({ limits, },);
  /**
   The flex lanes this start reads a floor for.
   */
  const lanes = flexLanesAStartReads({
    requested,
    pools,
    namedByTheCaller: new Set(limits.keys(),),
  },);
  if (lanes.length === 0) {
    return pools;
  }
  /**
   The endpoint a reading asks, or the refusal of an endpoint the key would not be sent to.
   */
  const where = flexFloorEndpointOf({ environment, },);
  /**
   The bound one read gets, which is the shipped one unless a test names another.
   */
  const milliseconds = flexFloorReadMillisecondsOf({ environment, },);
  if ('refused' in where) {
    return await poolsAtTheAccountsFlexFloor({
      lanes,
      pools,
      readFloor: function failedEndpoint() {
        return Promise.resolve({ failed: where.refused, },);
      },
      report,
    },);
  }
  /**
   The key this account holds for the read, resolved once for every lane this start reads.
   */
  const key = await findKey({
    environment,
    home,
    checkoutFolder,
  },);
  return await poolsAtTheAccountsFlexFloor({
    lanes,
    pools,
    readFloor: function readWithThisKey(lane,) {
      return readFlexFloor({
        lane,
        key,
        endpoint: where.endpoint,
        milliseconds,
      },);
    },
    report,
  },);
}

//endregion The table a start counts against

/**
 Says what a unit whose own command line could not be read is counted as, which is the line the pool gate prints for the same
 problem.

 @param problem - what the manager answered
 */
function reportAUnitWhosePoolWasNotRead(problem: string,): void {
  process.stderr
    .write(`${problem}\n`,);
}

/**
 Reads the runs going now, counted the way the pool gate counts them: the launchers that have not made their unit yet, and the
 units systemd lists, each with the pool its own command line names.

 @param pools - the pools to count against

 @param processFolder - the folder holding one entry per process

 @param run - how a command is run

 @returns one entry per run going now

 @throws PiUnitsUnreadableError when systemd could not list the units, which the caller answers by refusing the start: a run
 started on a guessed count could take a pool that is full

 @example
 ```ts
 const runs = await runsGoingForTheCount({ pools, processFolder: '/proc', run: runCommandWithChildProcess, },);
 ```
 */
export async function runsGoingForTheCount({
  pools,
  processFolder,
  run,
}: {
  readonly pools: readonly ProviderPool[];
  readonly processFolder: string;
  readonly run: RunCommand;
},): Promise<readonly GoingRun[]> {
  return await goingRunsNow({
    run,
    processFolder,
    launcherEntryNames: [
      ...LAUNCHER_ENTRY_NAMES,
      ...REPLACED_LAUNCHER_ENTRY_NAMES,
    ],
    pools,
    onProblem: reportAUnitWhosePoolWasNotRead,
  },);
}
