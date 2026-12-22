/**
 The preparation-phase barrier shared by the shared-file scenarios:
 a wrapper is held after it captured its changes and before the service receives its request,
 so two agents prepare against the same branch and the first can land before the second is released.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { BARRIER_TIMEOUT_MS, } from './barrier-fixture.ts';
import type { AttemptRecord, } from './ledger-fixture.ts';
import { waitForMarker, } from './process-fixture.ts';
import type {
  Expectations,
  ScenarioContext,
} from './scenario-model-fixture.ts';
import {
  type StartedAttempt,
  startAttempt,
} from './worker-fixture.ts';

//region Constants

/**
 Environment variable that pauses a wrapper at a named preparation phase.
 */
const PHASE_SIGNAL_VARIABLE = 'CLI_GIT_TEST_ONLY_PHASE_SIGNAL';

/**
 Preparation phase reached after capture and before the service receives the request.
 */
const PREPARED_PHASE = 'service-prepared';

/**
 First occurrence of the preparation phase in one wrapper process.
 */
const PREPARED_OCCURRENCE = 1;

/**
 A wrapper may prepare again after the service sends the commit back to replay onto a moved branch.
 The later occurrences are released in advance so only the first preparation waits.
 */
const LATER_PREPARED_OCCURRENCES = 4;

/**
 Marker file the paused wrapper writes at the preparation phase.
 */
const PREPARED_MARKER = `${PREPARED_PHASE}-${String(PREPARED_OCCURRENCE,)}.reached`;

/**
 Release file whose appearance lets the paused wrapper continue.
 */
const PREPARED_RELEASE = `${PREPARED_PHASE}-${String(PREPARED_OCCURRENCE,)}.release`;

//endregion Constants

//region Types

/**
 How a wrapper's wait for the preparation marker ended.
 */
export type PreparedArrival = 'marker' | 'settled' | 'timeout';

/**
 Wrapper held at the preparation phase, with the directory its marker pair lives in.
 */
export type PreparedAttempt = Readonly<{
  /**
   The started commit.
   */
  attempt: StartedAttempt;
  /**
   How the wait for the preparation marker ended.
   */
  arrival: PreparedArrival;
  /**
   Directory holding the reached marker and the release file.
   */
  directory: string;
}>;

/**
 One prepared agent and how its marker wait ended.
 */
export type PreparedArrivalEntry = Readonly<{
  /**
   Agent label.
   */
  label: string;
  /**
   How the wait for the preparation marker ended.
   */
  arrival: PreparedArrival;
}>;

//endregion Types

//region Preparation

/**
 Creates the marker directory and starts a commit held before it is sent to the service.

 @param context - scenario context

 @param label - unique agent label

 @param paths - explicit paths

 @returns the held attempt, its directory, and the marker wait result

 @example
 ```ts
 await startPreparedAttempt({ context, label: 'first', paths: ['shared.txt'] });
 ```
 */
export async function startPreparedAttempt({
  context,
  label,
  paths,
}: Readonly<{
  context: ScenarioContext;
  label: string;
  paths: readonly string[];
}>,): Promise<PreparedAttempt> {
  /**
   Directory of this agent's marker pair, separate from the other agent's directory.
   */
  const directory = join(
    context.repository
      .markerDir,
    `${label}-prepared`,
  );
  await mkdir(
    directory,
    { recursive: true, },
  );
  await Promise.all(Array.from(
    { length: LATER_PREPARED_OCCURRENCES - 1, },
    function laterRelease(
      _unused,
      index,
    ) {
      /**
       Later occurrence number, starting at the second.
       */
      const occurrence: number = PREPARED_OCCURRENCE
        + index
        + 1;
      return writeFile(
        join(
          directory,
          `${PREPARED_PHASE}-${String(occurrence,)}.release`,
        ),
        '',
      );
    },
  ),);
  /**
   Started commit held after preparation.
   */
  const attempt = await startAttempt({
    ...context,
    label,
    paths,
    mode: 'explicit',
    env: {
      [PHASE_SIGNAL_VARIABLE]: `${PREPARED_PHASE}:pause:${directory}`,
    },
  },);
  /**
   Whether the commit reached its preparation marker.
   */
  const arrival = await waitForMarker({
    path: join(
      directory,
      PREPARED_MARKER,
    ),
    timeoutMs: BARRIER_TIMEOUT_MS,
    isSettled: attempt.running
      .isSettled,
  },);
  return {
    attempt,
    arrival,
    directory,
  };
}

/**
 Releases a commit held at the preparation phase.

 @param directory - directory holding the agent's release file

 @example
 ```ts
 await releasePreparedAttempt(directory);
 ```
 */
export async function releasePreparedAttempt(directory: string,): Promise<void> {
  await writeFile(
    join(
      directory,
      PREPARED_RELEASE,
    ),
    '',
  );
}

//endregion Preparation

//region Expectations

/**
 Expectation that both agents reached the preparation phase before either landed.

 @param arrivals - preparation marker waits in agent order

 @returns expectation record

 @example
 ```ts
 preparedAttemptsExpectation([{ label: 'first', arrival: 'marker' }]);
 ```
 */
export function preparedAttemptsExpectation(arrivals: readonly PreparedArrivalEntry[],): Expectations[number] {
  /**
   Agents that settled or timed out before reaching the marker.
   */
  const missed = arrivals.filter(function notPrepared(entry,) {
    return entry.arrival !== 'marker';
  },);
  return {
    name: 'agents-prepared-before-either-landed',
    holds: missed.length === 0,
    detail: missed.map(function describe(entry,) {
      return `${entry.label} ended as ${entry.arrival} before the preparation marker`;
    },)
      .join('; ',),
  };
}

/**
 Whether one attempt captured exactly the intended text for a path.

 @param attempt - recorded attempt

 @param path - repository path

 @param intended - intended captured text

 @returns true when the attempt captured those bytes
 */
function capturedTextMatches({
  attempt,
  path,
  intended,
}: Readonly<{
  attempt: AttemptRecord;
  path: string;
  intended: string;
}>,): boolean {
  /**
   Captured entry of the path, when the attempt has one.
   */
  const captured = attempt.captured
    .find(function named(entry,) {
      return entry.path === path;
    },);
  if (captured?.bytes === undefined)
    return false;
  /**
   Captured bytes as canonical text.
   */
  const text: string = captured.bytes
    .toString('utf8',);
  return text === intended;
}

/**
 Expectation that each attempt captured the bytes its agent prepared.

 @param name - expectation name

 @param path - repository path whose captured bytes are compared

 @param attempts - finished attempts in agent order

 @param intendedByLabel - intended captured text by agent label

 @returns expectation record

 @example
 ```ts
 capturedTextExpectation({ name: 'prepared-content-matches-intended', path: 'a.txt', attempts, intendedByLabel });
 ```
 */
export function capturedTextExpectation({
  name,
  path,
  attempts,
  intendedByLabel,
}: Readonly<{
  name: string;
  path: string;
  attempts: readonly AttemptRecord[];
  intendedByLabel: ReadonlyMap<string, string>;
}>,): Expectations[number] {
  /**
   Attempts whose captured bytes differ from the intended preparation.
   */
  const mismatched = attempts.filter(function wrongCapture(attempt,) {
    /**
     Intended text for this attempt's agent, absent for an unexpected label.
     */
    const intended = intendedByLabel.get(attempt.label,);
    if (intended === undefined)
      return true;
    return !capturedTextMatches({
      attempt,
      path,
      intended,
    },);
  },);
  return {
    name,
    holds: mismatched.length === 0,
    detail: mismatched.map(function describe(attempt,) {
      return `${attempt.label} captured bytes other than the intended content`;
    },)
      .join('; ',),
  };
}

//endregion Expectations
