/**
 One place for the words every wait for room prints, its periodic report and
 the time it waited.

 A wait at Google Cloud, Beam, AWS or the backend that asks every place tells
 the reader the same facts in the same words: where it waits, which quota is
 full, how long it has waited, how many tries it made, how many processors
 mvm's own machines hold, how many of those carry the caller's prefix, and the
 commands that end the wait another way.

 @module
 */

//region Constants

/**
 Interval between two progress lines of one wait, in milliseconds.

 A retry happens every 20 seconds, so three minutes is nine tries. A 40 minute
 wait prints about fourteen lines: enough that a reader sees the command is
 still working, and few enough that the log still reads as a log. The interval
 is measured from the last line printed, and a change of reason or place
 prints at once.
 */
export const QUOTA_WAIT_REPORT_INTERVAL_MS = 3 * 60 * 1000;

//endregion Constants

//region State

/**
 What one wait for room has done so far.

 `told` says the wait began, which is what the accepted line checks.
 `tries` counts refusals this wait handled, starting at one.
 */
export type QuotaWaitReportState = {
  startedAt?: number;
  deadlineAt?: number;
  told: boolean;
  tries?: number;
  lastReportedAt?: number;
  lastKey?: string;
};

/**
 What is known about the processors mvm's own machines hold now.
 */
export type QuotaWaitHolders =
  | {
    readonly known: true;
    readonly mvmVcpus: number;
    readonly callerVcpus: number;
    readonly callerPrefix: string;
  }
  | {
    readonly known: false;
    readonly why: string;
    readonly callerPrefix: string;
  };

/**
 Reads the processors mvm's own machines hold now, or says why it cannot.
 */
export type ReadQuotaWaitHolders = () => Promise<QuotaWaitHolders>;

//endregion State

//region Lines

/**
 Formats a duration a person reads at a glance.

 @param milliseconds - time waited in milliseconds

 @returns words such as `0 s` or `2 min 5 s`

 @example
 ```ts
 quotaWaitElapsedText(125_000); // '2 min 5 s'
 ```
 */
export function quotaWaitElapsedText(milliseconds: number,): string {
  /**
   Whole seconds waited, never negative.
   */
  const seconds = Math.max(0, Math.floor(milliseconds / 1_000,),);
  if (seconds < 60)
    return `${String(seconds,)} s`;
  /**
   Whole minutes waited.
   */
  const minutes = Math.floor(seconds / 60,);
  /**
   Seconds past those minutes.
   */
  const rest = seconds % 60;
  return `${String(minutes,)} min ${String(rest,)} s`;
}

/**
 The shared way out of a wait, in words a person can type.

 @returns one clause naming every command that ends the wait another way

 @example
 ```ts
 quotaWaitWayOut();
 ```
 */
export function quotaWaitWayOut(): string {
  return 'to do something else: use --backend auto to ask every place, another backend with --backend beam, --backend aws or --backend hetzner, fewer processors with --vcpus 2, or a deadline with --quota-wait-seconds';
}

/**
 The words that say how a wait ends when no deadline was given.

 @param deadlineSeconds - caller's deadline in seconds, or absent for none

 @returns the ending clause

 @example
 ```ts
 quotaWaitEndingText(60); // '60 seconds pass'
 ```
 */
export function quotaWaitEndingText(deadlineSeconds?: number,): string {
  return (deadlineSeconds === undefined)
    ? 'the process receives SIGINT or SIGTERM'
    : `${String(deadlineSeconds,)} seconds pass`;
}

/**
 What one wait says on each line it prints.
 */
export type QuotaWaitDescription = {
  /**
   Words after `waiting for room`: where and for what machine, such as
   `on Google Cloud for mvm-dev in us-central1-a on the SPOT model`.
   */
  readonly lead: string;
  /**
   Which quota is full and where, such as `Quota 'CPUS_ALL_REGIONS' is full for
   all regions`, or why that is not known.
   */
  readonly quota: string;
  /**
   The provider's own refusal words, masked.
   */
  readonly reason: string;
};

/**
 The key that decides whether a change of reason or place prints at once.

 @param description - current place, quota and refusal words

 @returns a stable key of the three

 @example
 ```ts
 quotaWaitReportKey({ lead: 'on Beam', quota: 'the account quota', reason: 'full' });
 ```
 */
export function quotaWaitReportKey(description: QuotaWaitDescription,): string {
  return `${description.lead}\u0000${description.quota}\u0000${description.reason}`;
}

/**
 Whether this refusal prints a line: the first one, one whose reason or place
 changed since the last line, or one at least the report interval after the
 last line.

 @param state - what this wait has done so far

 @param key - key of the current place, quota and refusal words

 @param now - current clock reading in milliseconds

 @param intervalMs - longest silence between two lines

 @returns whether a line is printed now

 @example
 ```ts
 quotaWaitReportDue({ state: { told: false }, key: 'k', now: 0 },); // true
 ```
 */
export function quotaWaitReportDue({
  intervalMs = QUOTA_WAIT_REPORT_INTERVAL_MS,
  key,
  now,
  state,
}: {
  readonly intervalMs?: number;
  readonly key: string;
  readonly now: number;
  readonly state: QuotaWaitReportState;
},): boolean {
  if ((state.told !== true) || (state.lastReportedAt === undefined))
    return true;
  if (state.lastKey !== key)
    return true;
  return (now - state.lastReportedAt) >= intervalMs;
}

/**
 Builds one line of a wait.

 @param acceptedClause - how the provider accepts the request, or omitted for `the provider accepts it`

 @param deadlineSeconds - caller's deadline in seconds, or absent for none

 @param description - where, which quota and the refusal words

 @param holders - what is known about mvm's machines' processors

 @param now - current clock reading in milliseconds

 @param state - what this wait has done so far, with at least one try

 @returns one line a reader sees in the log

 @example
 ```ts
 quotaWaitLine({ description: { lead: 'on Beam for mvm-dev on the spot tier', quota: 'the account quota is full', reason: 'full' }, holders: { known: true, mvmVcpus: 0, callerVcpus: 0, callerPrefix: 'dev' }, state: { told: true, tries: 1 }, now: 0 });
 ```
 */
export function quotaWaitLine({
  acceptedClause,
  deadlineSeconds,
  description,
  holders,
  now,
  state,
}: {
  readonly acceptedClause?: string;
  readonly deadlineSeconds?: number;
  readonly description: QuotaWaitDescription;
  readonly holders: QuotaWaitHolders;
  readonly now: number;
  readonly state: QuotaWaitReportState;
},): string {
  /**
   How long this wait has lasted.
   */
  const elapsed = quotaWaitElapsedText(now - (state.startedAt ?? now),);
  /**
   Whole number of tries this wait made.
   */
  const tries = state.tries ?? 1;
  /**
   How the processors mvm's machines hold read.
   */
  const holdersClause = holders.known
    ? `mvm's running machines hold ${String(holders.mvmVcpus,)} vCPUs, ${String(holders.callerVcpus,)} of them under the caller's prefix "${holders.callerPrefix}"`
    : `how many processors mvm's machines hold is not known: ${holders.why} (caller's prefix "${holders.callerPrefix}")`;
  return `waiting for room ${description.lead}: ${description.quota} (${description.reason}); ${String(tries,)} ${
    (tries === 1) ? 'try' : 'tries'
  } in ${elapsed}; ${holdersClause}; ${quotaWaitWayOut()}; retrying until ${
    acceptedClause ?? 'the provider accepts it'
  } or ${quotaWaitEndingText(deadlineSeconds)}`;
}

//endregion Lines

//region Reporting

/**
 Reads the processors mvm's machines hold, saying what is not known when the
 reading fails.

 @param callerPrefix - caller's machine-name prefix

 @param read - reading that asks the provider's listing

 @returns what is known, with the failure as the reason when the read failed

 @example
 ```ts
 const holders = await readQuotaWaitHoldersSafely({ callerPrefix: 'dev-', read: async () => ({ known: true, mvmVcpus: 0, callerVcpus: 0, callerPrefix: 'dev-' }) });
 ```
 */
export async function readQuotaWaitHoldersSafely({
  callerPrefix,
  read,
}: {
  readonly callerPrefix: string;
  readonly read: () => Promise<QuotaWaitHolders>;
},): Promise<QuotaWaitHolders> {
  try {
    return await read();
  }
  catch (error: unknown) {
    return {
      callerPrefix,
      known: false,
      why: Error.isError(error,) ? error.message : String(error,),
    };
  }
}

/**
 Prints one line of a wait when it is due, and records when it printed.

 @param acceptedClause - how the provider accepts the request, or omitted

 @param callerPrefix - caller's machine-name prefix

 @param deadlineSeconds - caller's deadline in seconds, or absent for none

 @param description - where, which quota and the refusal words

 @param forced - whether to print even when the interval has not passed

 @param intervalMs - longest silence between two lines

 @param now - current clock reading in milliseconds

 @param readHolders - reads what processors mvm's machines hold

 @param rl - logger the line prints through

 @param state - what this wait has done so far, updated when a line prints

 @returns whether a line printed

 @example
 ```ts
 await reportQuotaWait({ state, description, callerPrefix: 'dev-', readHolders, rl, now: Date.now() });
 ```
 */
export async function reportQuotaWait({
  acceptedClause,
  callerPrefix,
  deadlineSeconds,
  description,
  forced = false,
  intervalMs = QUOTA_WAIT_REPORT_INTERVAL_MS,
  now,
  readHolders,
  rl,
  state,
}: {
  readonly acceptedClause?: string;
  readonly callerPrefix: string;
  readonly deadlineSeconds?: number;
  readonly description: QuotaWaitDescription;
  readonly forced?: boolean;
  readonly intervalMs?: number;
  readonly now: number;
  readonly readHolders: ReadQuotaWaitHolders;
  readonly rl: { readonly info: (message: string,) => void; };
  readonly state: QuotaWaitReportState;
},): Promise<boolean> {
  /**
   Key of this place, quota and refusal words.
   */
  const key = quotaWaitReportKey(description,);
  if ((!forced) && (!quotaWaitReportDue({
    intervalMs,
    key,
    now,
    state,
  },)))
    return false;
  /**
   What processors mvm's machines hold now, or why that is not known.
   */
  const holders = await readQuotaWaitHoldersSafely({
    callerPrefix,
    read: readHolders,
  },);
  rl.info(quotaWaitLine({
    ...((acceptedClause === undefined) ? {} : { acceptedClause, }),
    ...((deadlineSeconds === undefined) ? {} : { deadlineSeconds, }),
    description,
    holders,
    now,
    state,
  },),);
  state.lastReportedAt = now;
  state.lastKey = key;
  return true;
}

//endregion Reporting
