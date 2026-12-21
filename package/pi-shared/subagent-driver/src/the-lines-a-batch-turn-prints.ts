/**
 The lines a turn that starts batches prints: what is starting, why a wait for room expired, what the start ended with, which
 round failed to start, and how many rounds have not started.

 @module
 */

import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';

/**
 Reads the line a launcher prints when it starts one batch, naming the batch, its rounds, and the rounds going.

 @param batch - the batch list's name

 @param rounds - how many rounds it starts

 @param roundsGoing - how many rounds were going at that moment

 @returns the line

 @example
 ```ts
 const line = startingLineOf({ batch: 'a', rounds: 2, roundsGoing: 7 },);
 ```
 */
export function startingLineOf({
  batch,
  rounds,
  roundsGoing,
}: {
  readonly batch: string;
  readonly rounds: number;
  readonly roundsGoing: number;
},): string {
  return `starting ${batch} (${String(rounds,)} rounds; ${String(roundsGoing,)} running)`;
}

/**
 Reads the line a launcher prints when the wait for room before a batch's start reaches its deadline.

 The line names the batch that remains unstarted, the wait deadline it outlasted, and what the last look at the machine saw: the
 worktree adds in flight, the rounds running, and the room the batch needed. No round of the batch is named as started.

 @param batch - the batch list's name

 @param waitDeadlineMilliseconds - how long the wait for room was allowed to take

 @param adds - how many worktree adds were in flight at the last look

 @param roundsGoing - how many rounds were going at the last look

 @param room - the number of rounds that may be going before this batch starts

 @param rounds - how many rounds the batch names

 @returns the line

 @example
 ```ts
 const line = waitForRoomExpiredLineOf({ batch: 'a', waitDeadlineMilliseconds: 15_000, adds: 1, roundsGoing: 4, room: 62, rounds: 2 },);
 ```
 */
export function waitForRoomExpiredLineOf({
  batch,
  waitDeadlineMilliseconds,
  adds,
  roundsGoing,
  room,
  rounds,
}: {
  readonly batch: string;
  readonly waitDeadlineMilliseconds: number;
  readonly adds: number;
  readonly roundsGoing: number;
  readonly room: number;
  readonly rounds: number;
},): string {
  return `${batch} was not started: --wait-deadline-seconds=${String(waitDeadlineMilliseconds / MILLISECONDS_PER_SECOND)} expired while waiting for room (worktree adds in flight: ${String(adds)}, rounds running: ${String(roundsGoing)}, room for ${String(room)}); its ${String(rounds)} rounds did not start`;
}

/**
 Reads the line a launcher prints when the command that starts the batch's unit has ended.

 A start whose command answered `0` has started the batch: that command waits for the unit's start-up to be over, so a status of
 `0` is the manager's own word that the unit came up. A start whose command answered anything else says which state the unit is in
 instead, because the one refusal that is no failure is a unit that was already running: the manager names a unit once, so a batch
 whose unit stands is a batch that already started, and this start started nothing.

 @param batch - the batch list's name

 @param status - the status the command that starts the batch's unit ended with

 @param unit - the batch's unit, with its suffix

 @param unitState - what the manager says the unit is doing, which the caller reads only when the status is not `0`

 @param outputFile - where the unit writes both of its streams

 @returns the line

 @example
 ```ts
 const line = startEndedLineOf({ batch: 'a', status: 0, unit: 'launch-a.service', outputFile: '/runs/a.out' },);
 ```
 */
export function startEndedLineOf({
  batch,
  status,
  unit,
  unitState,
  outputFile,
}: {
  readonly batch: string;
  readonly status: number;
  readonly unit: string;
  readonly unitState?: string;
  readonly outputFile: string;
},): string {
  if (unitState === undefined) {
    return `the start of ${batch} ended with status ${String(status,)}`;
  }
  return batchStartedOf({ unitState, },)
    ? `the start of ${batch} ended with status ${String(status,)}; its unit ${unit} is ${unitState}, so the batch is already running and this start started nothing`
    : `the start of ${batch} ended with status ${String(status,)}; its unit ${unit} is ${unitState}, so the batch did not start, and the unit's own reason is in ${outputFile}`;
}

/**
 Says whether a unit's state is one of a unit that is up, which is what a batch started in its own unit leaves behind.

 `active` is a unit that is working and `activating` one the manager has started and is still bringing up; a unit that is
 `inactive`, `failed`, `deactivating` or `unknown` is not one this answers for.

 @param unitState - what the manager says the unit is doing

 @returns whether the batch's unit is up

 @example
 ```ts
 const up = batchStartedOf({ unitState: 'active' },);
 ```
 */
export function batchStartedOf({ unitState, }: { readonly unitState: string },): boolean {
  return (unitState === 'active') || (unitState === 'activating');
}

/**
 Reads the line a launcher prints for one round that did not start.

 @param name - the round's name

 @returns the line

 @example
 ```ts
 const line = failedToStartLineOf({ name: 'a' },);
 ```
 */
export function failedToStartLineOf({ name, }: { readonly name: string },): string {
  return `FAILED TO START: ${name} (see ${name}-start-failure.log)`;
}

/**
 Reads the line a launcher prints once it has waited out its bound: how many of its rounds have not started, and how many failed.

 @param batch - the batch list's name

 @param open - how many rounds have not started

 @param rounds - how many rounds the batch names

 @param failed - how many rounds failed to start

 @param roundsGoing - how many rounds are going now

 @returns the line

 @example
 ```ts
 const line = batchStandingLineOf({ batch: 'a', open: 0, rounds: 2, failed: 0, roundsGoing: 9 },);
 ```
 */
export function batchStandingLineOf({
  batch,
  open,
  rounds,
  failed,
  roundsGoing,
}: {
  readonly batch: string;
  readonly open: number;
  readonly rounds: number;
  readonly failed: number;
  readonly roundsGoing: number;
},): string {
  return `${batch}: ${String(open,)} of ${String(rounds,)} rounds not yet started, ${String(failed,)} failed to start; ${String(roundsGoing,)} rounds running`;
}
