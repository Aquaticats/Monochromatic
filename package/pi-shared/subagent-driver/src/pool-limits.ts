/**
 The provider pools the Pi runs of one machine share, what each of them holds, and which of them a run may take. Each limit
 sits beside the owner's words or the measured refusal it came from, because a number without its reason is a guess nobody can
 weigh.

 The pools are not the work a run does: they are how many runs a provider account answers at once. A run on another account, or
 on a provider nobody pools, is outside all of them.

 A pool whose limit is {@link CLOSED_POOL_LIMIT} takes no new run at all: the runs already on it are still counted where they
 are, and a run that names it is still read as a run naming it.

 Which provider and model a pool runs, and the order the virtual selections ask them in, are not written here: they come from
 `@monochromatic-dev/pi-shared-model-pool`, the one record the router plugin reads too.

 @module
 */

import { NEURALWATT_DEEPSEEK_STANDARD_MODEL, } from '@monochromatic-dev/pi-shared-model-pool/ts';
import {
  CLOSED_POOL_LIMIT,
  NEURALWATT_KIMI_FLEX,
  PROVIDER_POOLS,
  type ProviderPool,
  type VirtualPool,
  VIRTUAL_POOLS,
} from './the-pool-table-and-virtual-selections.ts';

export {
  CLOSED_POOL_LIMIT,
  NEURALWATT_DEEPSEEK_FLEX,
  NEURALWATT_KIMI_FLEX,
  NEURALWATT_STANDARD,
  OPENCODE_GO,
  PROVIDER_POOLS,
  QWEN_PLAN_DEEPSEEK,
  QWEN_PLAN_QWEN4_MAX,
  VIRTUAL_POOLS,
  VIRTUAL_REVIEWER,
  VIRTUAL_WRITER,
  type ProviderPool,
  type VirtualPool,
} from './the-pool-table-and-virtual-selections.ts';

/**
 The variable that sets one or more pools' limits for one command, as `name=<n>` pairs separated by commas, so a pool whose
 provider has a weekly or monthly quota is closed and reopened without a code change.

 A limit of zero closes the pool, and any number above zero is the room it takes again, so
 `PI_RUNS_POOL_LIMITS=neuralwatt-kimi-flex=20` reopens the pool the owner closed, and `PI_RUNS_POOL_LIMITS=opencode-go=0` closes
 the pool whose week is spent.
 */
export const POOL_LIMITS_VARIABLE = 'PI_RUNS_POOL_LIMITS';

/**
 A limits setting this command cannot use, such as a pool it does not have or a limit that is not a whole number.
 */
export class PoolLimitsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'PoolLimitsError';
}

/**
 Reads the limits a caller set, from the value of {@link POOL_LIMITS_VARIABLE}.

 Every pair is checked before anything is counted: a name no pool has, or a limit that is not a whole number, is refused rather
 than silently counting a pool the caller meant to close.

 @param listed - the variable's value, empty when the caller set nothing

 @returns the limit each named pool was given

 @throws PoolLimitsError when a pair is not `name=<whole number>` or names no pool

 @example
 ```ts
 const limits = limitsIn({ listed: 'opencode-go=20,neuralwatt-kimi-flex=0', },);
 ```
 */
export function limitsIn({ listed, }: { readonly listed: string },): ReadonlyMap<string, number> {
  /**
   The limits read so far, by pool name.
   */
  const limits = new Map<string, number>();
  for (const pair of listed.split(',',)) {
    if (pair.trim() === '') {
      continue;
    }
    /**
     Where the pool's name ends.
     */
    const split = pair.indexOf('=',);
    /**
     The pool's name, as the caller wrote it.
     */
    const name = (split === (-1)) ? '' : pair.slice(
      0,
      split,
    )
      .trim();
    /**
     The limit, as the caller wrote it.
     */
    const written = (split === (-1)) ? '' : pair.slice(split + 1,)
      .trim();
    if ((!PROVIDER_POOLS.some(function isNamed(pool,) {
      return pool.name === name;
    },)) || (!isWholeNumber(written,))) {
      throw new PoolLimitsError(`${POOL_LIMITS_VARIABLE} holds "${pair}", which is no <pool name>=<whole number> of this table: ${PROVIDER_POOLS.map(function nameOf(pool,) {
        return pool.name;
      },)
        .join(', ',)}`);
    }
    limits.set(
      name,
      Number(written,),
    );
  }
  return limits;
}

/**
 Reads whether text is a whole number.

 @param text - the text to read

 @returns whether it is one or more digits and nothing else

 @example
 ```ts
 const whole = isWholeNumber('20',);
 ```
 */
function isWholeNumber(text: string,): boolean {
  if (text === '') {
    return false;
  }
  for (const character of text) {
    if ((character < '0') || (character > '9')) {
      return false;
    }
  }
  return true;
}

/**
 Reads the pools with the limits a caller set: a pool named with a limit above zero is open at that limit, and one named with
 zero is closed, saying that a caller closed it.

 @param limits - the limit each named pool was given

 @param pools - the table to apply them to, which is the shipped one unless a test passes another

 @returns the pools, in the order given, each with its own limit

 @example
 ```ts
 const pools = poolsWithTheseLimits({ limits: new Map([['opencode-go', 0],]), },);
 ```
 */
export function poolsWithTheseLimits({
  limits,
  pools = PROVIDER_POOLS,
}: {
  readonly limits: ReadonlyMap<string, number>;
  readonly pools?: readonly ProviderPool[];
},): readonly ProviderPool[] {
  return pools.map(function atItsLimit(pool,) {
    /**
     The limit this caller gave this pool, when it gave one.
     */
    const limit = limits.get(pool.name,);
    if (limit === undefined) {
      return pool;
    }
    return {
      name: pool.name,
      provider: pool.provider,
      model: pool.model,
      limit,
      wallFactor: pool.wallFactor,
      takesDefaultRuns: pool.takesDefaultRuns,
      // A pool a caller closes says so, and a pool the owner had already closed says both: the caller's zero is what takes no new
      // run now, and the owner's reason is why the pool was set aside in the first place. A reader told only about the zero would
      // take a mistyped setting for the whole story.
      ...((limit > 0)
        ? {}
        : { closed: { reason: closedReasonOf({ pool, },), }, }),
    };
  },);
}

/**
 Says why a pool a caller closed takes no new run: the caller's zero, and, for a pool the owner had already closed, the owner's own
 reason after it.

 @param pool - the pool as it ships, which carries the owner's reason when the owner closed it

 @returns the reason the pool takes no new run now

 @example
 ```ts
 const reason = closedReasonOf({ pool: NEURALWATT_KIMI_FLEX, },);
 ```
 */
function closedReasonOf({ pool, }: { readonly pool: ProviderPool },): string {
  /**
   What the caller's zero says, which is what takes no new run now.
   */
  const byTheCaller = `${POOL_LIMITS_VARIABLE} set its limit to zero`;
  /**
   The owner's own closing of this pool, when it carries one.
   */
  const { closed, } = pool;
  if (closed === undefined) {
    return byTheCaller;
  }
  /**
   The owner's reason, which follows the caller's zero rather than standing in for it.
   */
  const byTheOwner = closed.reason;
  return `${byTheCaller}, and ${byTheOwner}`;
}

/**
 The provider a run gets when its command line names none, which is what the launcher the coordinator used wrote into every run
 it started itself.
 */
export const PROVIDER_OF_A_RUN_NAMING_NONE: string = NEURALWATT_DEEPSEEK_STANDARD_MODEL.provider;

/**
 The model a run gets when its command line names none. Standard Neuralwatt's model still reads as a default run although that
 pool is closed, so a run naming nothing lands on the first pool with room.
 */
export const MODEL_OF_A_RUN_NAMING_NONE: string = NEURALWATT_DEEPSEEK_STANDARD_MODEL.id;

/**
 The start of the run name of an audit. Audits run on other accounts and are in no pool, so a counted pool never holds one.
 */
export const AUDIT_RUN_PREFIX = 'sol-';

/**
 The start of the run name of a Kimi run. The owner: "Kimi trials don't count within 20 slots because 20 is neuralwatt's
 effective concurrency and kimi runs on Synthetic." A Kimi run that does name a pool, such as Neuralwatt's Kimi flex, is
 counted in it like any other run.
 */
export const KIMI_RUN_PREFIX = 'kimi-';

/**
 What a run's pool membership is: the pool it holds a slot in, the virtual selection whose router it names, every pool it could
 be running on when nothing could be read about it, or the fact that no shared pool holds it.

 A run on a virtual selection holds no slot at all: its router starts every request at the first member and moves the request on
 when a member refuses before any output, so the run takes no member's room and the gate counts it in no pool. The owner,
 2026-11-26, asked how the pool gate counts such a run: "No count (Recommended)", because the router moves a refused request on
 by itself. A run whose pool is unknown holds a slot in each pool it could be running on, never in one guessed pool: the scratch
 launcher answered `opencode-go` for every unit whose launcher had gone, which is how runs sat on standard Neuralwatt while its
 count read empty until 2026-11-11.
 */
export type PoolMembership =
  | {
    readonly holds: 'a-pool';
    readonly pool: ProviderPool;
  }
    | {
      readonly holds: 'a-virtual-selection';
      readonly virtual: VirtualPool;
      readonly pools: readonly ProviderPool[];
    }
    | {
      readonly holds: 'some-pools';
      readonly pools: readonly ProviderPool[];
    }
    | { readonly holds: 'no-pool' };

/**
 Reads every pool a run of one name could be running on, for a run whose own command line could not be read.

 The name is the only evidence left, and it is the same evidence that decides whether a readable run is in a pool at all: an
 audit runs on another account, a Kimi run on a provider no pool of the DeepSeek kind holds, and any other run could name any
 model and so could be on any pool. Holding a slot in each of them holds the room that run may have taken; guessing one pool
 under-counted the others and is what this replaces.

 @param runName - the run's name

 @param pools - the pools to read, which are the shipped ones unless a caller set their limits

 @returns every pool such a run could hold, or nothing when its name rules every pool out

 @example
 ```ts
 const pools = poolsARunOfThatNameCouldHold({ runName: 'copy-route', },);
 ```
 */
export function poolsARunOfThatNameCouldHold({
  runName,
  pools = PROVIDER_POOLS,
}: {
  readonly runName: string;
  readonly pools?: readonly ProviderPool[];
},): readonly ProviderPool[] {
  if (runName.startsWith(AUDIT_RUN_PREFIX,)) {
    return [];
  }
  if (runName.startsWith(KIMI_RUN_PREFIX,)) {
    return pools.filter(function isTheKimiPool(pool,) {
      return pool.name === NEURALWATT_KIMI_FLEX.name;
    },);
  }
  return pools;
}

/**
 Reads whether a pool takes a new run at all: a pool whose limit is {@link CLOSED_POOL_LIMIT}, and one a caller marked closed
 whatever its limit says, so this agrees with the room `roomIn` reads.

 @param pool - the pool to ask about

 @returns whether no new run may take the pool

 @example
 ```ts
 const closed = poolTakesNoNewRun({ pool: NEURALWATT_STANDARD, },);
 ```
 */
export function poolTakesNoNewRun({ pool }: { readonly pool: ProviderPool },): boolean {
  return (pool.limit === CLOSED_POOL_LIMIT) || (pool.closed !== undefined);
}

/**
 Reads the pool a run's command line names.

 @param provider - the provider the run names

 @param model - the model the run names

 @returns the pool that provider and model belong to, or nothing when they belong to none

 @example
 ```ts
 const pool = poolNamed({ provider: 'neuralwatt', model: 'deepseek-v4.1-flash', },);
 ```
 */
export function poolNamed({
  provider,
  model,
}: {
  readonly provider: string;
  readonly model: string;
}): PoolMembership {
  /**
   The pool that this provider and model share.
   */
  const found = PROVIDER_POOLS.find(function isNamed(pool,) {
    return (pool.provider === provider) && (pool.model === model);
  },);
  return (found === undefined) ? { holds: 'no-pool', } : {
    holds: 'a-pool',
    pool: found,
  };
}

/**
 Reads the pool a table holds under the same name as another, so a limit a caller set applies to a pool whose provider and model
 came from the shipped table.

 A count is taken against the pools a caller handed over, which carry the limits a caller set, while the pool a run's own words
 name comes from the shipped table, which knows neither that limit nor a closing. Reading the room off the shipped pool is how a
 pool closed through the variable still took runs that named its model.

 @param pool - the pool another table names

 @param pools - the table to read it from

 @returns that table's pool of that name, or the pool given when the table holds none

 @example
 ```ts
 const counted = poolOfThatNameIn({ pool: QWEN_PLAN_QWEN4_MAX, pools: tallies.pools, },);
 ```
 */
export function poolOfThatNameIn({
  pool,
  pools,
}: {
  readonly pool: ProviderPool;
  readonly pools: readonly ProviderPool[];
},): ProviderPool {
  /**
   The table's pool of that name, when it holds one.
   */
  const held = pools.find(function isTheSamePool(candidate,) {
    return candidate.name === pool.name;
  },);
  return held ?? pool;
}

/**
 Reads which pool a run counts against.

 @param runName - the run's name, which says whether it is an audit or a Kimi run

 @param pool - the pool its command line names, when one was read

 @param pools - the pools to read, which are the shipped ones unless a caller set their limits

 @returns the pool it holds a slot in, every pool it could be running on when nothing names one, or that no shared pool holds
 it

 @example
 ```ts
 const membership = membershipOf({ runName: 'kimi-review-1', },);
 ```
 */
export function membershipOf({
  runName,
  pool,
  pools = PROVIDER_POOLS,
}: {
  readonly runName: string;
  readonly pool?: PoolMembership;
  readonly pools?: readonly ProviderPool[];
}): PoolMembership {
  if (runName.startsWith(AUDIT_RUN_PREFIX,)) {
    return { holds: 'no-pool', };
  }
  if (pool !== undefined) {
    return pool;
  }
  /**
   Every pool a run of this name could hold, which is where it holds a slot while nothing names one.
   */
  const couldHold = poolsARunOfThatNameCouldHold({
    runName,
    pools,
  },);
  return (couldHold.length === 0) ? { holds: 'no-pool', } : {
    holds: 'some-pools',
    pools: couldHold,
  };
}

/**
 The answer that a provider and model name no virtual selection, as a symbol so that no selection can be mistaken for it.
 */
export const NO_VIRTUAL_POOL: unique symbol = Symbol('the plugin publishes no such router model, only rate-limit-fallback/writer and /reviewer',);

/**
 Reads the virtual selection a provider and model name, or {@link NO_VIRTUAL_POOL} when they name none.

 @param provider - the provider a run names

 @param model - the model a run names

 @returns the selection this table holds under that pair, or nothing at all

 @example
 ```ts
 const virtual = virtualPoolNamed({ provider: 'rate-limit-fallback', model: 'writer', },);
 ```
 */
export function virtualPoolNamed({
  provider,
  model,
}: {
  readonly provider: string;
  readonly model: string;
}): VirtualPool | typeof NO_VIRTUAL_POOL {
  return VIRTUAL_POOLS.find(function isNamed(selection,) {
    return (selection.provider === provider) && (selection.model === model);
  },) ?? NO_VIRTUAL_POOL;
}

/**
 Reads what a run's own provider and model hold: one pool, the virtual selection its router names, or nothing at all when the
 pair belongs to no pool.

 This is the reading every counter takes, because a run on a virtual selection holds no slot in any pool: its router starts every
 request at the first member and moves the request on when a member refuses, so nothing about the members' room decides whether
 the run may start. The owner, 2026-11-26, asked how the pool gate counts such a run: "No count (Recommended)".

 @param provider - the provider the run names

 @param model - the model the run names

 @param pools - the pools a virtual selection's members are read from, which carry any limit a caller set

 @returns what the pair holds, as `poolNamed` reads a pool

 @example
 ```ts
 const holds = membershipOfSelection({ provider: 'rate-limit-fallback', model: 'writer', },);
 ```
 */
export function membershipOfSelection({
  provider,
  model,
  pools = PROVIDER_POOLS,
}: {
  readonly provider: string;
  readonly model: string;
  readonly pools?: readonly ProviderPool[];
}): PoolMembership {
  /**
   The virtual selection the pair names, when it names one.
   */
  const virtual = virtualPoolNamed({
    provider,
    model,
  },);
  if (virtual !== NO_VIRTUAL_POOL) {
    return membershipOfAVirtualSelection({
      virtual,
      pools,
    },);
  }
  return poolNamed({
    provider,
    model,
  },);
}

/**
 Reads the membership of a run on a virtual selection: the selection and the members its router may take, with those members read
 from the table being counted so a caller's limits reach whatever names them, and no slot in any of them.

 @param virtual - the selection the run names

 @param pools - the pools its members are read from, which carry any limit a caller set

 @returns the membership, which holds no pool

 @example
 ```ts
 const holds = membershipOfAVirtualSelection({ virtual: VIRTUAL_WRITER, },);
 ```
 */
export function membershipOfAVirtualSelection({
  virtual,
  pools = PROVIDER_POOLS,
}: {
  readonly virtual: VirtualPool;
  readonly pools?: readonly ProviderPool[];
},): PoolMembership {
  return {
    holds: 'a-virtual-selection',
    virtual,
    pools: virtual.memberPools
      .map(function asTheTableHoldsIt(pool,) {
        return poolOfThatNameIn({
          pool,
          pools,
        },);
      },),
  };
}

/**
 Reads the text a virtual selection is named by on a line or in a refusal: the provider and model a run names to take it.

 @param virtual - the selection to name

 @returns its provider and model, joined by a slash as a run writes them

 @example
 ```ts
 const named = virtualTextOf({ virtual: VIRTUAL_WRITER, },);
 ```
 */
export function virtualTextOf({ virtual, }: { readonly virtual: VirtualPool },): string {
  return `${virtual.provider}/${virtual.model}`;
}
