/**
 A bounded listing read with nothing else holding its process open: the control for a read whose
 bound has to answer instead of the process ending on an await nothing settles.

 Node counts no `AbortSignal.timeout` timer as work, so a process whose only pending work is that
 timer ends while the timer is still pending. A module whose top-level await is one
 `fetchNeuralWattListing` therefore ended, while the read's bound was such a timer, on Node's own
 `Warning: Detected unsettled top-level await` with exit status 13: no failure printed, and the
 line naming the bound never written. The probes of 2026-12-06 measured both halves of that shape
 (arm `alone` of the abort-signal probe, arm `unsettled` of the unsettled-await probe).

 The first argument names the arm this run plays:

 - `bound`: the fetcher settles only when the signal the read handed it aborts, so the read ends
   at its bound.
 - `answers`: the fetcher answers at once, so the read ends with a listing.

 The bound is `BOUND_MS`, the 5 ms the two neighbour cases pass to the same read.

 Standard error carries the failure it caught and the class name its cause carries, or nothing when
 the read answered. Standard output carries the listing the read answered with. Both streams carry
 the timers that still keep this process alive once the read has settled, so a reader sees a bound
 cleared rather than leaked.

 Run: `node src/a-bounded-read-with-nothing-else-pending.fixture.ts bound`.

 @module
 */

import { once, } from 'node:events';
import {
  stderr,
  stdout,
} from 'node:process';

import {
  fetchNeuralWattListing,
  type NeuralWattListingEntry,
  type NeuralWattListingFetcher,
  type NeuralWattListingResponse,
} from '../dist/final/node/index.mjs';

//region Inputs

/**
 The bound the read is given: the 5 ms the two neighbour cases pass to the same read.
 */
const BOUND_MS = 5;

/**
 One arm of this fixture: a read that ends at its bound, or one that answers.
 */
type FixtureArm = 'bound' | 'answers';

/**
 The arms this fixture plays, in the order they are named to a run that asks for another one.
 */
const ARMS: readonly FixtureArm[] = [
  'bound',
  'answers',
];

/**
 Whether a value names an arm, so an argument this fixture does not know is refused rather than
 read as another arm.

 @param value - first argument the run was given

 @returns `true` for a name this fixture plays
 */
function isAnArm(value: unknown,): value is FixtureArm {
  return (value === 'bound') || (value === 'answers');
}

/**
 The arm a run asked for, or a thrown error naming the arms there are.

 @param given - first argument the run was given

 @returns the arm to play

 @throws Error when the argument names no arm this fixture plays
 */
function theArmOf(given: unknown,): FixtureArm {
  if (isAnArm(given,))
    return given;
  throw new Error(
    `this fixture plays one arm of ${ARMS.join(' or ',)}, and was given ${String(given,)}`,
  );
}

/**
 Arm this run plays, which the case that spawns this fixture writes.
 */
const arm: FixtureArm = theArmOf(process.argv[2],);

//endregion Inputs

//region The fetcher of each arm

/**
 A fetcher that settles only when the signal the read handed it aborts, the shape the two
 neighbour cases hand the same read: this ends when, and only when, the read's bound aborts it.

 @param signal - signal the listing read hands its transport

 @returns nothing, since it never answers

 @throws DOMException named `TimeoutError` once the bound aborts the signal
 */
async function theFetcherThatSettlesOnlyOnItsSignal({
  signal,
}: {
  readonly signal: AbortSignal;
},): Promise<NeuralWattListingResponse> {
  await once(
    signal,
    'abort',
  );
  /**
   Reason the signal carries: `AbortSignal.timeout` and this repository's own bound both make it
   a `DOMException` named `TimeoutError`, which the read preserves as the failure's cause.
   */
  const reason: unknown = signal.reason;
  if (Error.isError(reason,))
    throw reason;
  throw new Error(`the read's bound aborted its signal with ${String(reason,)}`,);
}

/**
 The body the fetcher that answers at once sends: one model, as the endpoint would.

 @returns the decoded body the read narrows
 */
function theAnsweredBody(): Promise<unknown> {
  return Promise.resolve({ data: [{ id: 'answered-model', },], },);
}

/**
 A fetcher that answers at once, so one arm shows a read that works and leaves no timer behind.

 @returns one OK response carrying one model
 */
function theFetcherThatAnswersAtOnce(): Promise<NeuralWattListingResponse> {
  return Promise.resolve({
    ok: true,
    status: 200,
    json: theAnsweredBody,
  },);
}

//endregion The fetcher of each arm

//region What this run says

/**
 Text of a caught value, naming the class it carries when it is an error.

 @param value - value the read threw

 @returns text naming what the read threw
 */
function textOf(value: unknown,): string {
  if (Error.isError(value,))
    return `${value.name}: ${value.message}`;
  return String(value,);
}

/**
 Class name of a caught error's cause, which is how a bound's expiry reads.

 @param value - value the read threw

 @returns the cause's class name, or `none` when it carries no error as its cause
 */
function causeNameOf(value: unknown,): string {
  if (!Error.isError(value,))
    return 'none';
  /**
   The failure's own cause, which the read's transport preserves.
   */
  const { cause, } = value;
  if (!Error.isError(cause,))
    return 'none';
  return cause.name;
}

/**
 Says the listing the read answered with, on standard output.

 @param listing - entries the read answered with
 */
function sayTheListing(listing: readonly NeuralWattListingEntry[],): void {
  /**
   Identifiers of the entries, in the order the read answered with them.
   */
  const ids = listing.map(function idOf(entry,) {
    return String(entry.id,);
  },);
  stdout.write(`the read answered, and its entries are: ${ids.join(', ',)}\n`,);
}

/**
 Says the failure the read threw and the class name its cause carries, on standard error.

 @param error - value the read threw
 */
function sayTheFailure(error: unknown,): void {
  stderr.write(`the read threw ${textOf(error,)}\n`,);
  stderr.write(`its cause is named: ${causeNameOf(error,)}\n`,);
}

/**
 Says how many timers still keep this process alive, which the read's bound must no longer be.
 */
function sayTheTimersLeft(): void {
  /**
   Resources Node counts as keeping this process alive.
   */
  const resources = process.getActiveResourcesInfo();
  /**
   Timers among them, which the read's bound is the only candidate for.
   */
  const timers = resources.filter(function isATimer(name,) {
    return name === 'Timeout';
  },);
  stderr.write(`timers keeping this process alive once the read settled: ${String(timers.length,)}\n`,);
}

//endregion What this run says

//region The read, which is this module's only top-level await

/**
 Fetcher of the arm this run plays.
 */
const fetcher: NeuralWattListingFetcher = arm === 'bound'
  ? theFetcherThatSettlesOnlyOnItsSignal
  : theFetcherThatAnswersAtOnce;

try {
  /**
   Entries the read answered with.
   */
  const listing = await fetchNeuralWattListing({
    fetcher,
    timeoutMs: BOUND_MS,
  },);
  sayTheListing(listing,);
}
catch (error) {
  sayTheFailure(error,);
}

sayTheTimersLeft();

//endregion The read, which is this module's only top-level await
