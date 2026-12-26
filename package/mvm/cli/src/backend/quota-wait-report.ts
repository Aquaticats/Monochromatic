/**
 One place for the words every wait for room prints, its periodic report and
 the time it waited.

 A wait at Google Cloud, Beam or the backend that asks every place tells the
 reader the same facts in the same words: the first line carries the full
 facts and the ways out, and every line after it is short and carries only what
 changes: elapsed time, tries, and who holds processors now.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import type { ReadonlyDeep, } from 'type-fest';

//region Constants

/**
 Seconds in one minute, for the report interval and elapsed text.
 */
const SECONDS_PER_MINUTE = 60;

/**
 Milliseconds in one second, for the report interval and elapsed text.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Minutes between two progress lines when nothing changed.
 */
const REPORT_INTERVAL_MINUTES = 3;

/**
 Interval between two progress lines of one wait, in milliseconds.

 A retry happens every 20 seconds, so three minutes is nine tries. A 40 minute
 wait prints about fourteen lines: enough that a reader sees the command is
 still working, and few enough that the log still reads as a log. The interval
 is measured from the last line printed, and a change of reason or place
 prints at once.
 */
export const QUOTA_WAIT_REPORT_INTERVAL_MS: number = REPORT_INTERVAL_MINUTES
  * SECONDS_PER_MINUTE
  * MILLISECONDS_PER_SECOND;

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
  lastReason?: string;
  lastQuota?: string;
};

/**
 One provider's known processor holding.
 */
export type QuotaWaitHolderKnown = {
  readonly known: true;
  readonly provider: string;
  readonly mvmVcpus: number;
  readonly callerVcpus: number;
};

/**
 One provider's unknown processor holding.
 */
export type QuotaWaitHolderUnknown = {
  readonly known: false;
  readonly provider: string;
  readonly why: string;
};

/**
 One provider's known or unknown processor holding.
 */
export type QuotaWaitHolderPart = QuotaWaitHolderKnown | QuotaWaitHolderUnknown;

/**
 What is known about the processors mvm's own machines hold now, provider by
 provider, so one unread provider does not hide the others.
 */
export type QuotaWaitHolders = {
  readonly callerPrefix: string;
  readonly parts: readonly QuotaWaitHolderPart[];
};

/**
 Reads the processors mvm's own machines hold now.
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
   Whole seconds before the clock's zero is applied.
   */
  const flooredSeconds = Math.floor(milliseconds / MILLISECONDS_PER_SECOND,);
  /**
   Whole seconds waited, never negative.
   */
  const seconds = (flooredSeconds < 0) ? 0 : flooredSeconds;
  if (seconds < SECONDS_PER_MINUTE)
    return `${String(seconds,)} s`;
  /**
   Whole minutes waited.
   */
  const minutes = Math.floor(seconds / SECONDS_PER_MINUTE,);
  /**
   Seconds past those minutes.
   */
  const rest = seconds % SECONDS_PER_MINUTE;
  return `${String(minutes,)} min ${String(rest,)} s`;
}

/**
 Backends a wait at one named place can try instead, in the order they are offered.
 */
const OTHER_PLACES = [
  'gcloud',
  'beam',
  'aws',
] as const;

/**
 The shared ways out of a wait, in words a person can type. A caller who chose
 `auto` is told no other backend, because `auto` asks every place already, and
 fewer processors are offered only when the request asks for more than one.

 @param chosenBackend - backend the caller named, such as `gcloud`, `beam` or `auto`

 @param requestVcpus - virtual CPUs this create asks for

 @returns one clause naming the options that end the wait another way

 @example
 ```ts
 quotaWaitWayOut({ chosenBackend: 'gcloud', requestVcpus: 8 });
 // '--backend auto asks every place, --backend beam or --backend aws asks one other place, ...'
 ```
 */
export function quotaWaitWayOut({
  chosenBackend,
  requestVcpus,
}: {
  readonly chosenBackend?: string;
  readonly requestVcpus?: number;
},): string {
  /**
   Options that name one other place, joined as a choice.
   */
  const otherPlaces = OTHER_PLACES
    .filter(function isNotChosen(place,) {
      return place !== chosenBackend;
    },)
    .map(function optionOf(place,) {
      return `--backend ${place}`;
    },)
    .join(' or ',);
  /**
   Ways out, each with what it does, in the order a person would try them.
   */
  const ways = [
    ...((chosenBackend === 'auto')
      ? []
      : [
        '--backend auto asks every place',
        `${otherPlaces} asks one other place`,
      ]),
    ...(((requestVcpus !== undefined) && (requestVcpus > 1))
      ? [`a smaller --vcpus than ${String(requestVcpus,)} finds room sooner`,]
      : []),
    '--quota-wait-seconds ends the wait after that time',
  ];
  return ways.join(', ',);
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
  readonly lead: string;
  readonly shortLead: string;
  readonly quota: string;
  readonly reason: string;
  readonly chosenBackend?: string;
  readonly requestVcpus?: number;
};

/**
 The key that decides whether a change of reason or place prints at once.

 @param description - current place, quota and refusal words

 @returns a stable key of the three

 @example
 ```ts
 quotaWaitReportKey({ lead: 'on Beam', quota: 'the account quota', reason: 'full', shortLead: 'on Beam' });
 ```
 */
export function quotaWaitReportKey(description: QuotaWaitDescription,): string {
  return `${description.lead}\u0000${description.quota}\u0000${description.reason}`;
}

/**
 Whether this refusal prints a line: the first one, one whose reason or place
 changed since the last line, or one at least the report interval after the
 last line.

 @param intervalMs - longest silence between two lines

 @param key - key of the current place, quota and refusal words

 @param now - current clock reading in milliseconds

 @param state - what this wait has done so far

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
  readonly state: ReadonlyDeep<QuotaWaitReportState>;
},): boolean {
  if ((!state.told) || (state.lastReportedAt === undefined))
    return true;
  if (state.lastKey !== key)
    return true;
  return (now - state.lastReportedAt) >= intervalMs;
}

/**
 How the processors held read, provider by provider.

 @param holders - known and unknown parts

 @returns one clause naming each provider's count or what is not known

 @example
 ```ts
 quotaWaitHoldersText({ callerPrefix: 'dev', parts: [{ known: true, provider: 'Google Cloud', mvmVcpus: 8, callerVcpus: 4 }] });
 ```
 */
export function quotaWaitHoldersText(holders: QuotaWaitHolders,): string {
  /**
   One clause per provider, in the order the reading gave them.
   */
  const parts = holders.parts
    .map(function partText(part,) {
      return part.known
        ? `${part.provider} holds ${String(part.mvmVcpus,)} vCPUs (${String(part.callerVcpus,)} under caller's prefix "${holders.callerPrefix}")`
        : `${part.provider} is not known: ${part.why}`;
    },);
  return (parts.length === 0) ? 'no processor count was read' : parts.join('; ',);
}

/**
 Builds the first line of a wait: full facts and the ways out.

 @param acceptedClause - how the provider accepts the request, or omitted

 @param chosenBackend - backend the caller named

 @param deadlineSeconds - caller's deadline in seconds, or absent

 @param description - where, which quota and the refusal words

 @param holders - what is known about mvm's machines' processors

 @param now - current clock reading in milliseconds

 @param state - what this wait has done so far

 @returns the first line

 @example
 ```ts
 quotaWaitFirstLine({ description: { lead: 'on Beam for mvm-dev', shortLead: 'on Beam for mvm-dev', quota: 'the account quota is full', reason: 'full', requestVcpus: 4 }, holders: { callerPrefix: 'dev', parts: [] }, now: 0, state: { told: true, tries: 1 } });
 ```
 */
export function quotaWaitFirstLine({
  acceptedClause,
  chosenBackend,
  deadlineSeconds,
  description,
  holders,
  now,
  state,
}: {
  readonly acceptedClause?: string;
  readonly chosenBackend?: string;
  readonly deadlineSeconds?: number;
  readonly description: QuotaWaitDescription;
  readonly holders: QuotaWaitHolders;
  readonly now: number;
  readonly state: ReadonlyDeep<QuotaWaitReportState>;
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
   Clause naming the processors this create asks for, or empty text.
   */
  const asks = ((description.requestVcpus ?? 0) > 0)
    ? ` this create asks for ${String(description.requestVcpus,)} vCPUs;`
    : '';
  /**
   Backend the caller named, from this call or the description.
   */
  const backend = chosenBackend ?? description.chosenBackend;
  /**
   Processors the create asks for, when the description names them.
   */
  const vcpus = description.requestVcpus;
  /**
   The ways out a person can type.
   */
  const waysOut = quotaWaitWayOut({
    ...((backend === undefined) ? {} : { chosenBackend: backend, }),
    ...((vcpus === undefined) ? {} : { requestVcpus: vcpus, }),
  },);
  return `waiting for room ${description.lead}: ${description.quota} (${description.reason});${asks} ${String(tries,)} ${
    (tries === 1) ? 'try' : 'tries'
  } in ${elapsed}; processors held now: ${quotaWaitHoldersText(holders,)}; ways out: ${waysOut}; retrying until ${
    acceptedClause ?? 'the provider accepts it'
  } or ${quotaWaitEndingText(deadlineSeconds)}`;
}

/**
 Builds a repeated line of a wait: short, only what changes.

 @param description - current place, quota and refusal words

 @param holders - what is known about mvm's machines' processors now

 @param now - current clock reading in milliseconds

 @param state - what this wait has done so far

 @returns the repeated line

 @example
 ```ts
 quotaWaitRepeatedLine({ description: { lead: 'on Beam for mvm-dev', shortLead: 'on Beam for mvm-dev', quota: 'full', reason: 'full' }, holders: { callerPrefix: 'dev', parts: [] }, now: 180_000, state: { told: true, tries: 9, startedAt: 0 } });
 ```
 */
export function quotaWaitRepeatedLine({
  description,
  holders,
  now,
  state,
}: {
  readonly description: QuotaWaitDescription;
  readonly holders: QuotaWaitHolders;
  readonly now: number;
  readonly state: ReadonlyDeep<QuotaWaitReportState>;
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
   Clause naming the refusal words when they changed, or empty text.
   */
  const changedReason = (state.lastReason !== undefined) && (state.lastReason !== description.reason)
    ? `; refusal now: (${description.reason})`
    : '';
  /**
   Clause naming the quota when it changed, or empty text.
   */
  const changedQuota = (state.lastQuota !== undefined) && (state.lastQuota !== description.quota)
    ? `; quota now: ${description.quota}`
    : '';
  return `still waiting for room ${description.shortLead}: ${String(tries,)} ${
    (tries === 1) ? 'try' : 'tries'
  } in ${elapsed}; processors held now: ${quotaWaitHoldersText(holders,)}${changedReason}${changedQuota}; ways out: see the first line`;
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
 const holders = await readQuotaWaitHoldersSafely({ callerPrefix: 'dev-', read: async () => ({ callerPrefix: 'dev-', parts: [] }) });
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
      parts: [{
        known: false,
        provider: 'the provider',
        why: caughtValueText(error,),
      },],
    };
  }
}

/**
 Prints one line of a wait when it is due, the first full line once and the
 rest short, and records when it printed.

 @param acceptedClause - how the provider accepts the request

 @param callerPrefix - caller's machine-name prefix

 @param chosenBackend - backend the caller named

 @param deadlineSeconds - caller's deadline in seconds, or absent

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
  chosenBackend,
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
  readonly chosenBackend?: string;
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
  /**
   Whether this is the first line of the wait.
   */
  const first = state.lastReportedAt === undefined;
  rl.info(first
    ? quotaWaitFirstLine({
      ...((acceptedClause === undefined) ? {} : { acceptedClause, }),
      ...((chosenBackend === undefined) ? {} : { chosenBackend, }),
      ...((deadlineSeconds === undefined) ? {} : { deadlineSeconds, }),
      description,
      holders,
      now,
      state,
    },)
    : quotaWaitRepeatedLine({
      description,
      holders,
      now,
      state,
    },),);
  state.lastReportedAt = now;
  state.lastKey = key;
  state.lastReason = description.reason;
  state.lastQuota = description.quota;
  return true;
}

//endregion Reporting
