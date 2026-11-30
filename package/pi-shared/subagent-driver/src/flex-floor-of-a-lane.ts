/**
 One read of the account's flex-lane concurrency, from the endpoint Neuralwatt publishes it on, and the owner's margin below it.

 The owner's answer of 2026-11-30, "Read flex_floor at start (Recommended)"
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`, "The two Neuralwatt
 flex limits"): "before it starts a run, the driver reads the model's `flex_floor` from Neuralwatt's endpoint and sets that lane's
 limit to it minus 2; the key comes from the Neuralwatt plugin's own credential chain."
 So the number is the account's, read at the start, and the 2 is the owner's margin, typed here because it is the owner's and not a
 provider's.

 The endpoint is the one Neuralwatt documents
 (https://docs.neuralwatt.com/guides/rate-limits.md, "Checking your current limit"), and the fields are the ones the
 `rate-limit-fallback` plugin already reads for the same lane (`package/pi-plugin/rate-limit-fallback/src/quota-endpoints.ts`,
 `neuralWattEvidence`): a model-scoped answer holds one row, and a row of the flex lane carries `flex_floor`.

 Nothing here returns the key or the request: a failure names what kind of failure it was, never the text a transport failure
 carries, because that text can echo the request the key was sent in. The plugin's own quota read keeps the same rule.

 @module
 */

//region Constants

/**
 The suffix Neuralwatt puts on the model id of its flex lane. The endpoint reports `flex_floor` for the lane of the model id it was
 asked about, and the plugin reads the publication's field by the id the pool asked for rather than by the row's own name
 (`memberId.endsWith('-flex')` in `quota-endpoints.ts`), so this is the same rule.
 */
export const FLEX_LANE_MODEL_SUFFIX = '-flex';

/**
 The host Neuralwatt's endpoint answers on, which is the only address other than this machine's own that the account's key is sent
 to.
 */
const NEURALWATT_HOST = 'api.neuralwatt.com';

/**
 The names a loopback host is written with, which are the addresses a test's stand-in endpoint answers on.
 */
const LOOPBACK_HOSTS: ReadonlySet<string> = new Set([
  '127.0.0.1',
  '::1',
  '[::1]',
  'localhost',
],);

/**
 Neuralwatt's per-model rate-limit endpoint, the one the plugin already reads when a member refuses.

 The endpoint is itself rate-limited to two requests a second per customer
 (https://docs.neuralwatt.com/guides/rate-limits.md), and one start reads at most one lane's row of it.
 */
export const FLEX_FLOOR_ENDPOINT = 'https://api.neuralwatt.com/v1/rate_limits';

/**
 The variable that names another endpoint than {@link FLEX_FLOOR_ENDPOINT}, which is the seam a test of a start uses so no test
 reaches Neuralwatt. It is a seam beside the driver's other two (`PI_RUNS_PROCESS_FOLDER`, `PI_RUNS_FREE_SPACE_BYTES`), and no
 launcher sets it for a run of this machine.
 */
export const FLEX_FLOOR_ENDPOINT_VARIABLE = 'PI_RUNS_FLEX_FLOOR_URL';

/**
 The owner's margin below the floor the account publishes, typed because it is the owner's own number and no provider's.

 The owner, 2026-11-11T17:0x-05:00: "Change flex concurrency to 22-2=20 per model and normal concurrency to 20-2=18 per model.
 Neuralwatt said to keep 1 to 2 below the limit because \"a slot frees up a moment after your client sees the response finish, so a
 request sent straight away can land as the 23rd\"."
 (`doc/planning/every-typed-limit-someone-else-owns-in-the-pi-packages-and-how-each-would-be-read-from-its-owner.md`,
 `neuralwatt-flex`). The decision of 2026-11-30 reads the floor at a start and keeps this 2 beside it: "the 2 stays typed"
 because it is the owner's margin.
 */
export const FLEX_LANE_MARGIN: number = 2;

/**
 Longest one read may take, from the measurement of the same endpoint the `rate-limit-fallback` plugin's own quota read is bounded
 by (`QUOTA_READ_TIMEOUT_MS` in `package/pi-plugin/rate-limit-fallback/src/member-capacity.ts`): twenty alternating rounds against
 it, the highest read 464.4 ms and the nearest-rank 95th percentile 402.7 ms, with no read failed or timed out. Two seconds covers
 that highest reading 4.3 times over.

 The half second above that bound is what a start is given beside it: a start that waited out the whole bound is a start whose lane
 read failed, which is an answer this read is allowed to give.
 */
export const FLEX_FLOOR_READ_MILLISECONDS: number = 2_500;

/**
 The variable that gives one read a bound of the caller's own, in milliseconds, which is the seam a test of a start on a loaded
 machine uses: a start's code is what a test of the wiring checks, and a four-second stall of the scheduler is the machine and not
 the wiring. It sits beside the driver's three other seams (`PI_RUNS_PROCESS_FOLDER`, `PI_RUNS_FREE_SPACE_BYTES`,
 `PI_RUNS_START_UP_ANSWER_MILLISECONDS`), and no launcher sets it for a run of this machine.
 */
export const FLEX_FLOOR_READ_MILLISECONDS_VARIABLE = 'PI_RUNS_FLEX_FLOOR_MILLISECONDS';

/**
 Reads the bound one read gets: the shipped one, or the one the environment names for a test.

 @param environment - the driver's own environment

 @returns the bound, in milliseconds

 @example
 ```ts
 const bound = flexFloorReadMillisecondsOf({ environment: process.env, },);
 ```
 */
export function flexFloorReadMillisecondsOf({
  environment,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>
},): number {
  /**
   What the environment names, when it names anything.
   */
  const named = environment[FLEX_FLOOR_READ_MILLISECONDS_VARIABLE]
    ?.trim();
  if ((named === undefined) || (named === '')) {
    return FLEX_FLOOR_READ_MILLISECONDS;
  }
  /**
   The bound as a number, which a word that is no number does not make.
   */
  const asked = Number(named,);
  // A bound that is not a positive, finite number of milliseconds is no bound, so the shipped one stands rather than a read that
  // could wait forever or not at all.
  return ((Number.isFinite(asked,)) && (asked > 0)) ? asked : FLEX_FLOOR_READ_MILLISECONDS;
}

//endregion Constants

//region Which endpoint a start reads

/**
 Reads the endpoint one start reads a floor from: Neuralwatt's own, or the one {@link FLEX_FLOOR_ENDPOINT_VARIABLE} names while it
 names this machine.

 The key is sent to that endpoint, so the only address beside Neuralwatt's that this reads is a loopback one: a variable naming
 another host would send the account's key to whoever answers there, and this refuses it rather than send it.

 @param environment - the environment the command runs with

 @returns the endpoint, or why the one named is not read

 @example
 ```ts
 const read = flexFloorEndpointOf({ environment: process.env, },);
 ```
 */
export function flexFloorEndpointOf({
  environment,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>
},): { readonly endpoint: string } | { readonly refused: string } {
  /**
   The endpoint the environment names, when it names one.
   */
  const named = environment[FLEX_FLOOR_ENDPOINT_VARIABLE]
    ?.trim();
  if ((named === undefined) || (named === '')) {
    return { endpoint: FLEX_FLOOR_ENDPOINT, };
  }
  /**
   What the named endpoint parses to, or nothing when it is no URL at all.
   */
  const parsed = URL.parse(named,);
  if (parsed === null) {
    return { refused: `${FLEX_FLOOR_ENDPOINT_VARIABLE} holds a text that is no URL`, };
  }
  if ((!LOOPBACK_HOSTS.has(parsed.hostname,)) && (parsed.hostname !== NEURALWATT_HOST)) {
    return {
      refused: `${FLEX_FLOOR_ENDPOINT_VARIABLE} names ${parsed.hostname}, which is neither Neuralwatt nor this machine, so the account's key is not sent there`,
    };
  }
  return { endpoint: parsed.href, };
}

//endregion Which endpoint a start reads

//region Types

/**
 What one read answered: the account's floor for one model, or why it was not read.

 A failure is a phrase for a reader and never holds the request, the key or the text a transport failure carries.
 */
export type FlexFloorReading =
  | {
    /**
     The concurrency Neuralwatt enforces for this account's flex lane on this model, in requests in flight.
     */
    readonly floor: number;
  }
    | {
    /**
     Why the floor was not read, as a phrase a line on standard error carries.
     */
      readonly failed: string;
    };

//endregion Types

//region The bound of one read

/**
 The name a bound's own rejection carries, both from `AbortSignal.timeout` and from this module's own timer.
 */
const TIMEOUT_ERROR_NAME = 'TimeoutError';

/**
 The read reached its bound before the endpoint answered, which is a failed read like any other and never a floor.
 */
export class FlexFloorReadBoundError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'FlexFloorReadBoundError';
}

/**
 A bound that rejects when it passes, and is cleared when the read that holds it ends.

 The timer is one Node keeps, not the unref'd timer `AbortSignal.timeout` owns: a start whose only pending work was that one would
 end with an unsettled await instead of closing the lane, which is the wrong answer for a lane nothing was read for.

 @param milliseconds - how long the read may last

 @returns the promise the read races, and what clears the timer when the read ends

 @example
 ```ts
 {
   using theBound = aBoundOf({ milliseconds: 2_500 });
   const answer = await Promise.race([fetch(url), theBound.promise]);
 }
 ```
 */
function aBoundOf({ milliseconds, }: { readonly milliseconds: number },): {
  readonly promise: Promise<never>;
  readonly [Symbol.dispose]: () => void
} {
  /**
   The promise the read races, and the rejection the bound passes to it.
   */
  const bound = Promise.withResolvers<never>();
  /**
   The timer that settles the bound, which the read clears when it ends first.
   */
  const timer = setTimeout(
    bound.reject,
    milliseconds,
    new FlexFloorReadBoundError(`the read did not answer within ${String(milliseconds,)} ms`,),
  );
  return {
    promise: bound.promise,
    [Symbol.dispose]: function clearTheTimer(): void {
      clearTimeout(timer,);
    },
  };
}

//endregion The bound of one read

//region The limit a floor gives

/**
 Reads the room a lane takes from the floor the account published for it: the floor less the owner's margin, and no run at all
 when the margin leaves nothing.

 @param floor - the concurrency the account published for the lane

 @returns the runs the lane may take beside the margin, which is zero when the floor is the margin or below it

 @example
 ```ts
 const limit = limitOfAFlexFloor({ floor: 22, },); // 20
 ```
 */
export function limitOfAFlexFloor({ floor, }: { readonly floor: number },): number {
  return Math.max(
    0,
    floor - FLEX_LANE_MARGIN,
  );
}

//endregion The limit a floor gives

//region Reading one lane

/**
 Reads one property of an untrusted JSON value, without taking a primitive for a record. This is the reading the
 `rate-limit-fallback` plugin's own quota parser makes of the same answer (`field` in `rate-limit-evidence.ts`).

 @param value - the parsed answer

 @param key - the property to read

 @returns what the answer holds there, or nothing when it holds no such property

 @example
 ```ts
 const rows = field({ value: { models: [] }, key: 'models', },);
 ```
 */
function field({
  value,
  key,
}: {
  readonly value: unknown;
  readonly key: string
},): unknown {
  if (
    ((typeof value) !== 'object')
      || (value === null)
      || (!(key in value))
  ) {
    return undefined;
  }
  return Reflect.get(
    value,
    key,
  );
}

/**
 Reads an answer's body as the untrusted value it is: `Response.json` hands back a value whose shape nothing has checked, and the
 field reads above are what check it.

 @param response - the endpoint's answer

 @returns what the body parsed to

 @example
 ```ts
 const body = await readAnswerBody({ response: await fetch(url,), },);
 ```
 */
async function readAnswerBody({ response, }: { readonly response: Response },): Promise<unknown> {
  return await response.json();
}

/**
 Says what kind of failure a read ended with, and never more: a transport failure's message can echo the request it was made in,
 and the request carries the key.

 @param error - what the read threw

 @returns the error's own name, with the operating system's code when it carries one

 @example
 ```ts
 const why = kindOfReadFailure(anErrorWithACauseCode,); // 'TypeError ECONNREFUSED'
 ```
 */
function kindOfReadFailure(error: unknown,): string {
  if (
    ((typeof error) !== 'object')
      || (error === null)
  ) {
    return 'a failure that is not an error';
  }
  /**
   The failure's own name.
   */
  const name = field({
    value: error,
    key: 'name',
  },);
  /**
   What the failure carries as its cause, which is where a `fetch` keeps the operating system's answer.
   */
  const cause = field({
    value: error,
    key: 'cause',
  },);
  /**
   The operating system's own code, on the failure or on its cause.
   */
  const code = [
    field({
      value: cause,
      key: 'code',
    },),
    field({
      value: error,
      key: 'code',
    },),
  ].find(function isACode(candidate,) {
    return (typeof candidate) === 'string';
  },);
  /**
   The name as a reader sees it.
   */
  const named = ((typeof name) === 'string') ? name : 'an error with no name';
  return ((typeof code) === 'string') ? `${named} ${code}` : named;
}

/**
 Reads one model's `flex_floor` from Neuralwatt's endpoint, bounded.

 The answer's row is read the way the plugin reads it: a model-scoped lookup answers one row, and only that row's `flex_floor` is
 this lane's. A body that holds no such count is a failed read rather than a floor of nothing, so a lane never takes a number the
 account did not publish.

 @param model - the model id the lane runs, which the endpoint is asked about

 @param apiKey - the account's key, which goes in the request's authorization header and nowhere else

 @param endpoint - the endpoint to read

 @param fetchQuota - the transport, injectable so a test reads a stand-in

 @param milliseconds - the bound of the read

 @returns the floor the account published, or why it was not read

 @example
 ```ts
 const read = await readFlexFloorOfAModel({
   model: 'deepseek-v4.1-flash-flex',
   apiKey: 'sk-a',
   endpoint: FLEX_FLOOR_ENDPOINT,
   fetchQuota: fetch,
   milliseconds: 2_500,
 },);
 ```
 */
export async function readFlexFloorOfAModel({
  model,
  apiKey,
  endpoint,
  fetchQuota = globalThis.fetch,
  milliseconds = FLEX_FLOOR_READ_MILLISECONDS,
}: {
  readonly model: string;
  readonly apiKey: string;
  readonly endpoint: string;
  readonly fetchQuota?: typeof globalThis.fetch;
  readonly milliseconds?: number;
},): Promise<FlexFloorReading> {
  /**
   The endpoint asked about this exact model, which is how the plugin scopes its own read.
   */
  const url = new URL(endpoint,);
  url.searchParams
    .set(
    'model',
    model,
    );
  /**
   The signal the transport is handed, which is what cancels a request that is already open when the bound passes.
   */
  const signal = AbortSignal.timeout(milliseconds,);
  try {
    /**
     The bound of this read, which ends the read whatever transport it was handed: a transport that ignores the signal would
     otherwise hold a start open for as long as the endpoint stayed silent.
     */
    using theBound = aBoundOf({ milliseconds, },);
    /**
     What the endpoint answered, or the bound's own rejection when it answered nothing in time.
     */
    const response = await Promise.race([
      fetchQuota(
        url,
        {
          headers: { authorization: `Bearer ${apiKey}`, },
          redirect: 'error',
          signal,
        },
      ),
      theBound.promise,
    ],);
    if (!response.ok) {
      await response.body
        ?.cancel();
      return { failed: `the endpoint answered HTTP ${String(response.status,)}`, };
    }
    /**
     The body, read once and kept nowhere.
     */
    const body = await readAnswerBody({ response, },);
    /**
     The answer's rows, of which a model-scoped lookup has one.
     */
    const rows = field({
      value: body,
      key: 'models',
    },);
    /**
     The one row this model's answer holds.
     */
    const row: unknown = (Array.isArray(rows,) && (rows.length === 1)) ? rows[0] : undefined;
    /**
     The concurrency the row publishes for the flex lane.
     */
    const floor = field({
      value: row,
      key: 'flex_floor',
    },);
    if ((typeof floor) !== 'number') {
      return { failed: 'the answer holds no flex_floor for this model', };
    }
    if ((!Number.isSafeInteger(floor,)) || (floor < 0)) {
      return { failed: `the answer holds flex_floor ${String(floor,)}, which is no count of requests`, };
    }
    return { floor, };
  }
  catch (error) {
    // The transport rejects with the signal's own reason when the bound passes, which is a `TimeoutError` and not a floor: a read
    // that reached its bound is named as that, whichever of the two clocks passed first.
    if ((error instanceof FlexFloorReadBoundError) || ((Error.isError(error,)) && (error.name === TIMEOUT_ERROR_NAME))) {
      return { failed: `the read did not answer within ${String(milliseconds,)} ms`, };
    }
    return { failed: kindOfReadFailure(error,), };
  }
}

//endregion Reading one lane
