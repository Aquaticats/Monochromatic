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

import {
  NEURALWATT_DEEPSEEK_FLEX_MODEL,
  NEURALWATT_DEEPSEEK_STANDARD_MODEL,
  NEURALWATT_KIMI_FLEX_MODEL,
  OPENCODE_GO_DEEPSEEK_MODEL,
  type PooledModel,
  QWEN_PLAN_DEEPSEEK_MODEL,
  QWEN_PLAN_QWEN4_MAX_MODEL,
  VIRTUAL_REVIEWER_ID,
  VIRTUAL_SELECTION_PROVIDER,
  VIRTUAL_WRITER_ID,
  WRITER_AND_REVIEWER_MODELS,
} from '@monochromatic-dev/pi-shared-model-pool/ts';

/**
 One provider pool: the provider and model that share an account's room, how many runs it takes at once, and how long a run on
 it may last.
 */
export type ProviderPool = {
  /**
   The name the counts are printed under.
   */
  readonly name: string;

  /**
   The provider a run on this pool names on its command line.
   */
  readonly provider: string;

  /**
   The model a run on this pool names on its command line.
   */
  readonly model: string;

  /**
   How many runs of this pool may be going at once, or {@link CLOSED_POOL_LIMIT} while it takes no new run.
   */
  readonly limit: number;

  /**
   How much longer a run on this pool may last than the same name on a standard pool, because the pool answers more slowly.
   */
  readonly wallFactor: number;

  /**
   Whether a run that names no model of its own may take this pool, or whether only a run naming this model takes it.
   */
  readonly takesDefaultRuns: boolean;

  /**
   Why this pool takes no run now, when the owner has set it aside: a weekly or monthly quota nearly spent, a provider
   refusing. A closed pool keeps the room it has, so the reason and the number it returns to are both still readable, and a
   caller reopens it by naming its limit again (`PI_RUNS_POOL_LIMITS`).
   */
  readonly closed?: {
    readonly reason: string;
  };
};

/**
 The limit a pool carries when it takes no new run and keeps no other number. A pool the owner set aside with a number it returns
 to, such as Neuralwatt's Kimi pool, keeps that number and carries a `closed` reason instead. A pool with a weekly limit carried
 this limit too while its week was spent.

 A closed pool keeps its place in the table because its runs are still counted where they are, and because a run that names the
 launcher's default provider and model is still read as a default run, which the first pool with room then takes.
 */
export const CLOSED_POOL_LIMIT = 0;

/**
 The qwen plan's DeepSeek pool, which only a run naming its own model takes, and which the owner reopened for the short reviews on
 2026-11-18.

 The owner, 2026-11-18: "Add my qwen individual token plan deepseek-v4.1-flash-1017 to the deepseek pool." and "Orderings: qwen
 individual token plan first." Those words supersede the removal of 2026-11-13T14:5x-05:00, "Remove Qwen hosted Deepseek from the
 pool.", which had closed this pool at {@link CLOSED_POOL_LIMIT} for five days.

 The model is the 1214 checkpoint since 2026-12-15, when the owner wrote "Change Qwen's to deepseek-v4.1-flash-1214 too."
 (`doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md`, "Qwen's member is its 1214 checkpoint too").

 The limit is 5, taken from {@link QWEN_PLAN_QWEN4_MAX} on the same plan rather than measured on this model: that comment
 reads the plan's answer "429 ... Allocated quota exceeded" as its limit on tokens a second or a minute, its own advice of six to
 eight agents on its largest personal tier, and a retry after about a minute as what lets a run live through the answer. Nothing
 has measured this model, so nothing argues for a different number.

 No session lowers this row, and neither row of this plan moves without the owner. The owner's answer of 2026-11-30, "Only your
 word (Recommended)", decides both: "both rows stay at 5 and change only when you say so; a session that sees a quota ending reports
 it to you, with the runs going counted by hand from the run feeds (no tool counts them)"
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`, "The two rows on the Qwen
 Token Plan"). So a quota ending is reported and this number stands until those words change it.

 `takesDefaultRuns` is true since 2026-11-26, because the owner's order of that day puts this pool first for writers and for
 short reviews:

 - `doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md`, "The writers' order": the owner answered "Qwen,
   opencode-go, flex (Recommended)", and this pool's DeepSeek model is the first of the three.
 - The same record, "The writers' order": "Qwen's room is 5 runs at once, the figure the pool table took from another model on the
   same plan, until a run measures this model's." So the limit stays the number written below until a run measures one.

The order it stands first in is {@link PROVIDER_POOLS}. Because a pool that takes default runs is no pin (only a pool one model
names is), a run that names `opencode-go` or the flex pool is placed on the first pool of that order with room, which is this one
while it has room. A coordinator that wants one command on another pool closes this one for that command with
`PI_RUNS_POOL_LIMITS=qwen-plan-deepseek=0`.

 What it was before the removal: the owner, 2026-11-11T17:5x-05:00: "I think there's no point to withholding all Qwen quota to Qwen
 itself. Please replace the neuralwatt standard deepseek pool with qwen-token-plan-individual  deepseek-v4.1-flash-1017". So
 default runs went here first, where they had gone to standard Neuralwatt, with the 18 slots that pool had.

 Those 18 were the size the owner had just given the pool this replaced, 2026-11-11T17:0x-05:00: "Change flex concurrency to
 22-2=20 per model and normal concurrency to 20-2=18 per model. Neuralwatt said to keep 1 to 2 below the limit because \"a slot
 frees up a moment after your client sees the response finish, so a request sent straight away can land as the 23rd\"."
 Neuralwatt's 429 of 2026-11-11T01:19Z, "Concurrent limit reached for deepseek-ai/DeepSeek-V4.1-Flash: 6/6 slots in use. ...
 Your subscription is in overage with auto-renew off, so pay-as-you-go limits apply until it renews.", ended 16 runs while the
 pool read 20, so the slot that frees a moment late is what the two spare slots cover.
 */
export const QWEN_PLAN_DEEPSEEK: ProviderPool = {
  name: 'qwen-plan-deepseek',
  provider: QWEN_PLAN_DEEPSEEK_MODEL.provider,
  model: QWEN_PLAN_DEEPSEEK_MODEL.id,
  limit: 5,
  wallFactor: 1,
  takesDefaultRuns: true,
};

/**
 Neuralwatt's standard DeepSeek pool, which no new run takes since the owner closed it on 2026-12-15.

 The owner, 2026-12-15: "Change Neuralwatt's flex to flex 10, closing the standard Neuralwatt pool."
 (`doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md`, "Synthetic's member is its 1214 checkpoint, and
 Neuralwatt's flex pool is flex-10"). That is the retirement the owner set on 2026-12-04: "Re-open the Neuralwatt standard pool,
 placed just before the flex pool. Retire it whenever flex-10 goes live."

 The row stays, at {@link CLOSED_POOL_LIMIT}, so that a run already on standard Neuralwatt is counted where it is, and so that a run
 naming the launcher's default provider and model still reads as a default run and is placed on the first pool with room. Its
 `closed` field carries the reason a command refusing a run that names this pool shows its caller.

 A caller reopens it for one command with `PI_RUNS_POOL_LIMITS=neuralwatt=<runs>`. The account's own limit was 20 when it was last
 open: `GET https://api.neuralwatt.com/v1/rate_limits` answered an `effective_concurrency` of 20 for this model at
 2026-12-15T08:21:35-05:00.

 It was closed once before, from 2026-11-11, when the owner wrote "I think there's no point to withholding all Qwen quota to Qwen
 itself. Please replace the neuralwatt standard deepseek pool with qwen-token-plan-individual  deepseek-v4.1-flash-1017", until
 2026-12-04.
 */
export const NEURALWATT_STANDARD: ProviderPool = {
  name: 'neuralwatt',
  provider: NEURALWATT_DEEPSEEK_STANDARD_MODEL.provider,
  model: NEURALWATT_DEEPSEEK_STANDARD_MODEL.id,
  limit: CLOSED_POOL_LIMIT,
  wallFactor: 1,
  takesDefaultRuns: true,
  closed: {
    reason: 'the owner retired it on 2026-12-15, when the flex pool moved to flex-10',
  },
};

/**
 Neuralwatt's DeepSeek flex pool, which a run that names no model of its own takes when `opencode-go` has no room or is
 closed: the owner prefers that pool since 2026-11-16, and the pools before this one in the table are closed or take only their
 own model.

 The owner, 2026-11-10: "You can use -flex postfix on neuralwatt models. They have their own separate pool of 22 slots. They're
 around 100% slower than standard in practice." A flex run therefore gets twice the wall clock, which is what `wallFactor` is
 for.

 The lane runs at its `flex-10` tier since 2026-12-15, which waits 60 seconds at most for capacity where plain flex waits five minutes
 at most (https://docs.neuralwatt.com/guides/flex-tier.md, "Pricing"). No run on that tier has been timed, so the factor stays the one
 the owner's words on plain flex gave.

 The limit a start counts this lane at is not this number: it is the account's own `flex_floor`, read from Neuralwatt's endpoint
 before the run starts, less the owner's margin of 2 (`flex-floor-of-a-lane.ts`, `pools-at-the-accounts-flex-floor.ts`). The owner
 decided that on 2026-11-30, "Read flex_floor at start (Recommended)"
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`, "The two Neuralwatt
 flex limits"), and the 2 stays typed because it is the owner's margin. So the 20 here is the last number on record, the reading of
 2026-11-09 less that margin, and it is what the row carries for a caller that builds the table without a read (a test, or
 `poolsWithTheseLimits` alone): a start of this machine never counts the lane at it. A start whose read fails counts this lane at
 no run and says why on standard error, and a run that names no model of its own goes on to the next pool of the owner's order.

 The owner, 2026-11-11T17:0x-05:00 set that last reading's number: "Change flex concurrency to 22-2=20 per model and normal
 concurrency to 20-2=18 per model. Neuralwatt said to keep 1 to 2 below the limit because \"a slot frees up a moment after your
 client sees the response finish, so a request sent straight away can land as the 23rd\"." The Kimi flex 429 at 2026-11-11T21:4xZ
 ("max 22 in flight at once") was that race, so the two slots left free are what covers it. The reading of 2026-11-09
 (`doc/planning/pi-agent-concurrency-limit-and-the-2026-11-09-trial.md`) is where its 22 comes from.
 */
export const NEURALWATT_DEEPSEEK_FLEX: ProviderPool = {
  name: 'neuralwatt-flex',
  provider: NEURALWATT_DEEPSEEK_FLEX_MODEL.provider,
  model: NEURALWATT_DEEPSEEK_FLEX_MODEL.id,
  limit: 20,
  wallFactor: 2,
  takesDefaultRuns: true,
};

/**
 The `opencode-go` pool, which a run that names no model of its own takes first.

 Its account has a weekly limit. The owner, 2026-11-11T17:1x-05:00: "Be careful with opencode go as it has a weekly limit and
 I'm 99% through the weekly limit." The pool was closed from then until the owner, 2026-11-16 between 14:40 and 14:46 (-05:00),
 wrote: "My opencode-go limits have been reset." So it is open again at 20, the limit it had before it was closed.

 Its place is the owner's. On 2026-11-11 the owner ranked it below Neuralwatt's flex: "In practice, opencode-go may have worse
 inference quality and worse speed than neuralwatt's flex, so prefer neuralwatt." On 2026-11-16, shortly before 14:54 (-05:00),
 the owner reversed that: "Prefer opencode-go over neuralwatt because opencode-go uses my less versatile sub." So it stands
 before both Neuralwatt pools in {@link PROVIDER_POOLS}, and Neuralwatt's flex pool takes what this one has no room for.

 Its wall factor is the flex pool's, 2, on the owner's words that its speed may be worse than flex's: a run moved here from a
 caller that asked for a standard pool's wall clock is given no less time than flex would give it. No timing of this pool has
 been taken since it reopened, so the factor is a floor read from those words and is measured from this pool's own runs.

 When its week is spent again it is closed for one command, or for a unit's whole life, with
 `PI_RUNS_POOL_LIMITS=opencode-go=0`, and here once the owner says so.
 */
export const OPENCODE_GO: ProviderPool = {
  name: 'opencode-go',
  provider: OPENCODE_GO_DEEPSEEK_MODEL.provider,
  model: OPENCODE_GO_DEEPSEEK_MODEL.id,
  limit: 20,
  wallFactor: 2,
  takesDefaultRuns: true,
};

/**
 Neuralwatt's Kimi flex pool, which only a run naming its model takes, and which no new run takes since the owner closed it on
 2026-11-15.

 The owner, 2026-11-15T23:2x-05:00: "I just checked my bills and found that Kimi K3.1 Pro is almost prohibitively expensive.
 Please use Sonnet for reviews and audits from now on. Close the Kimi pool for now, but let the already running runs finish.
 Anyway, I'll probably figure out something better in the next week." So the pool carries a `closed` reason and keeps its
 limit of 20, the number it returns to, and a caller reopens it for one command with `PI_RUNS_POOL_LIMITS=neuralwatt-kimi-flex=20`.
 Runs already going on the pool are still counted there and left to end.

 What the limit was set from: the owner, 2026-11-10: "Neuralwatt rate limits are per model." and "Use 22 against Kimi K3.1 Pro flex from neuralwatt for now,
 until upstream clarifies or we hit something." The 7 that a 2026-11-11 Kimi flex 429 named ("max 7 in flight at once") was an
 assumption never measured, and the owner restored 22 the same night with "Why did you downgrade everything to 6 and 7?". The
 owner then set every flex pool with "Change flex concurrency to 22-2=20 per model", which is where 20 comes from: 20 of 28
 reviews on it ended at turn 16 to 37 while the table read 22. Only a measured refusal seen since sets any lower number.

 A start that names this lane while the lane is open counts it at the account's own `flex_floor`, read before the run starts, less
 the owner's margin of 2, exactly as the DeepSeek flex lane is read (the owner's answer of 2026-11-30, "Read flex_floor at
 start (Recommended)", `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "The two Neuralwatt flex limits"). While the owner's closure stands, a start reads no floor for this lane at all: the lane takes
 no new run, so nothing could be set by a reading, and no request is spent on it.
 */
export const NEURALWATT_KIMI_FLEX: ProviderPool = {
  name: 'neuralwatt-kimi-flex',
  provider: NEURALWATT_KIMI_FLEX_MODEL.provider,
  model: NEURALWATT_KIMI_FLEX_MODEL.id,
  limit: 20,
  wallFactor: 2,
  takesDefaultRuns: false,
  closed: {
    reason: 'the owner closed the Kimi pool on 2026-11-15 because Kimi K3.1 Pro costs almost prohibitively much',
  },
};

/**
 The qwen plan's Qwen 4 Max pool, which only a run naming that model takes, and which every review of a change runs on.

 It ran the model's preview until 2026-12-15. The plan's listing no longer held the preview that day, and the owner, asked which model
 the pool should use, chose "Use qwen4-max (Recommended)"
 (`doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md`, "The review pool runs qwen4-max"). Everything measured
 below was measured on the preview.

 The owner, 2026-11-11T16:3x-05:00: "qwen-token-plan-individual  qwen4-max-preview is now available in Pi. Check if it can
 replace Kimi or Sonnet." Then, 2026-11-11T19:27-05:00: "Make the Qwen 4 pool 18, and use it for reviews INSTEAD of Kimi."
 So the limit was the owner's number, 18, until 2026-11-13.

 The limit now is measured. On 2026-11-13, between 13:56:41 and 15:15:53 (-05:00), the plan answered eighteen runs on this
 model "429 ... Allocated quota exceeded ... insufficient_quota", which its error-code page gives as a limit on tokens a second
 or a minute, and Pi 1.5.2 never retries that answer (`@earendil-works/pi-ai/dist/utils/retry.js` lists `insufficient_quota`
 and `quota exceeded` as not retryable), so each one ended its run. Counted from every run's feed and summary of that day:
 each ending came with six to nine runs on this model going; by minute, none in the 278 minutes with five or fewer going, one
 in the 40 minutes at six, five in the 21 at seven, one in the 5 at eight, one in the single minute at nine. Six to nine runs
 on the plan's DeepSeek model were going beside them each time, and whether the plan counts those against the same limit is
 not shown. On 2026-11-13 the owner asked the coordinating session to fix issues found in the driver and tools.

 Corrected the same day at 15:45: five does not prevent the answer. Between 15:36:05 and 15:41:05 it ended three more runs with
 only two and three runs on this model going (by minute then: two of the 297 minutes at five or fewer held an ending, against
 eight of the 67 at six or more), and the runs it ended had contexts from 27,598 to 523,600 tokens while runs of 118,179 to
 599,191 finished, so neither the count of runs nor the size of a run's context tells which request is refused.

 That lowering is past and this row does not move that way again: the owner's answer of 2026-11-30, "Only your word (Recommended)",
 decides that "both rows stay at 5 and change only when you say so; a session that sees a quota ending reports it to you, with the
 runs going counted by hand from the run feeds (no tool counts them)"
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`, "The two rows on the Qwen
 Token Plan"). So a session reports a quota ending and lowers nothing.

 What the provider says of the plan (its Token Plan FAQ, read 2026-11-13,
 https://docs.modelstudio.console.alibabacloud.com/en/model-studio/token-plan-personal-faq): the rate limits "are adjusted
 dynamically based on overall load" and "cannot be increased"; a caller that is limited should "wait about 1 minute before
 retrying"; and the concurrency it recommends for the personal edition is "1-2 Agents" on its smallest tier and "6-8 Agents" on
 its largest. So five stays as a number inside what the largest tier is recommended, where 18 was more than twice it, and what
 lets a run live through the answer is a retry after about a minute, not this number. A first form of this comment said to
 lower the number by one at each such ending; that rule is withdrawn, because the answer comes at any count and the rule would
 only walk the pool down to nothing.
 */
export const QWEN_PLAN_QWEN4_MAX: ProviderPool = {
  name: 'qwen-token-plan',
  provider: QWEN_PLAN_QWEN4_MAX_MODEL.provider,
  model: QWEN_PLAN_QWEN4_MAX_MODEL.id,
  limit: 5,
  wallFactor: 1,
  takesDefaultRuns: false,
};

/**
 Every pool this driver counts. {@link PROVIDER_POOLS} puts them in order.
 */
const EVERY_POOL: readonly ProviderPool[] = [
  QWEN_PLAN_DEEPSEEK,
  OPENCODE_GO,
  NEURALWATT_DEEPSEEK_FLEX,
  NEURALWATT_STANDARD,
  NEURALWATT_KIMI_FLEX,
  QWEN_PLAN_QWEN4_MAX,
];

/**
 Reads the pools that run the models of a list, in the list's order.

 A model no pool runs, such as Synthetic's, adds nothing: such a run is counted nowhere.

 @param models - the models to read the pools of

 @returns one pool for each model a pool of {@link EVERY_POOL} runs

 @example
 ```ts
 const pools = poolsRunning({ models: WRITER_AND_REVIEWER_MODELS, },);
 ```
 */
function poolsRunning({ models, }: { readonly models: readonly PooledModel[] },): readonly ProviderPool[] {
  return models.flatMap(function poolOf(model,) {
    return EVERY_POOL.filter(function runsIt(pool,) {
      return (pool.provider === model.provider) && (pool.model === model.id);
    },);
  },);
}

/**
 The pools the virtual writer's and reviewer's members belong to, in the order the router asks those members.
 */
const POOLS_OF_THE_VIRTUAL_MEMBERS: readonly ProviderPool[] = poolsRunning({ models: WRITER_AND_REVIEWER_MODELS, },);

/**
 The pools a run is counted in: first those the virtual selections ask, in the order of the one record of it, and then the pools
 only a run naming their own model takes, and any closed one.

 This is also the order a run that names no model of its own takes them in, skipping each closed pool and each pool that takes
 only its own model, and the order the counts line prints them in.
 */
export const PROVIDER_POOLS: readonly ProviderPool[] = [
  ...POOLS_OF_THE_VIRTUAL_MEMBERS,
  ...EVERY_POOL.filter(function isOutsideTheVirtualMembers(pool,) {
    return !POOLS_OF_THE_VIRTUAL_MEMBERS.includes(pool,);
  },),
];

/**
 A virtual selection Pi's `rate-limit-fallback` plugin publishes: the provider and model a run names, and the pools that plugin's
 router may send that run to, in the plugin's own order.

 The members and their order are read from `@monochromatic-dev/pi-shared-model-pool`, which the plugin reads too, so the two cannot
 differ. The driver needs them to say where a refusal moves a run's request on.
 */
export type VirtualPool = {
  /**
   The provider a run on this virtual selection names.
   */
  readonly provider: string;

  /**
   The model a run on this virtual selection names.
   */
  readonly model: string;

  /**
   The pools the router may send its requests to, in the order it tries them, which is every pool those members belong to. A run
   on the selection holds no slot in any of them, so the list says what a refusal moves the request on to, and what the launcher
   names on its line; a member outside every pool of {@link PROVIDER_POOLS}, such as Synthetic, is not listed.
   */
  readonly memberPools: readonly ProviderPool[];
};

/**
 The plugin's virtual writer. Its members are the reviewer's since 2026-11-27, when the owner typed "Change writer's list to match
 the reviewer's list." (`doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md`, "The writer's members become the
 reviewer's").

 Synthetic's member belongs to no pool of this table, so `memberPools` leaves it out: the list says where a refusal moves the
 request on rather than where a run is counted.
 */
export const VIRTUAL_WRITER: VirtualPool = {
  provider: VIRTUAL_SELECTION_PROVIDER,
  model: VIRTUAL_WRITER_ID,
  memberPools: POOLS_OF_THE_VIRTUAL_MEMBERS,
};

/**
 The plugin's virtual reviewer, which asks the members {@link VIRTUAL_WRITER} asks.
 */
export const VIRTUAL_REVIEWER: VirtualPool = {
  provider: VIRTUAL_SELECTION_PROVIDER,
  model: VIRTUAL_REVIEWER_ID,
  memberPools: POOLS_OF_THE_VIRTUAL_MEMBERS,
};

/**
 Every virtual selection this driver knows, so a run started on one keeps the pair it named and is counted in no pool.
 */
export const VIRTUAL_POOLS: readonly VirtualPool[] = [
  VIRTUAL_WRITER,
  VIRTUAL_REVIEWER,
];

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
