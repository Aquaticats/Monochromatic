/**
 One batch started in turn: waiting until no worktree add is in flight and the rounds going leave room for the whole batch,
 starting it, and then saying which of its rounds did not start.

 A round has started when its unit is active or it has one more run folder than it had before the start. An earlier shape took any
 run folder as a start, so a round resumed from a finished run, whose first folder already stood, read as started when its start
 had failed.

 @module
 */

import { wordsInCommand, } from './launchers-whose-unit-has-ended.ts';

/**
 The words a worktree add is written with, which is what tells one from every other call of Git.
 */
const WORKTREE_ADD_WORDS = 'worktree add';

/**
 What starting one batch was asked for, and what it read before it started.
 */
export type BatchTurnRequest = {
  /**
   The batch list's name, which its file and its unit are named from.
   */
  readonly batch: string;

  /**
   The batch list's path.
   */
  readonly batchFile: string;

  /**
   The rounds the list names.
   */
  readonly rounds: readonly string[];

  /**
   How many rounds may be going at once, counting this batch's rounds.
   */
  readonly mostRoundsAtOnce: number;
};

/**
 Reads the room a batch needs: the rounds going may not reach the count the batch would take them past.

 @param mostRoundsAtOnce - how many rounds may be going at once

 @param rounds - how many rounds this batch starts

 @returns the number of rounds that may be going before this batch starts

 @example
 ```ts
 const room = roomForBatch({ mostRoundsAtOnce: 64, rounds: 3 },);
 ```
 */
export function roomForBatch({
  mostRoundsAtOnce,
  rounds,
}: {
  readonly mostRoundsAtOnce: number;
  readonly rounds: number;
},): number {
  return mostRoundsAtOnce - rounds;
}

/**
 Counts the `git worktree add` calls in flight, from the process listing.

 Two commands count: Git itself, and this repository's wrapper, whose own name begins with `monochromatic`.

 @param listing - what `ps -eo comm=,args=` printed

 @returns how many adds are in flight

 @example
 ```ts
 const adds = addsInFlightOf({ listing: 'git     git worktree add /w feat/a\nnode    node x\n', },);
 ```
 */
export function addsInFlightOf({ listing, }: { readonly listing: string },): number {
  return listing
    .split('\n',)
    .filter(function isAnAdd(line,) {
      /**
       The words of the line, which the command's own name comes first in.
       */
      const [command = '', ...rest] = wordsInCommand({ command: line.trim(), },);
      /**
       The words after the command's own name, which is where an add is written.
       */
      const words = rest.join(' ',);
      return ((command === 'git') || command.startsWith('monochromatic',))
        && (words.includes(WORKTREE_ADD_WORDS,));
    },)
    .length;
}

/**
 Counts the Pi runs going, from the unit listing.

 @param listing - what `systemctl --user list-units --type=service --state=running --no-legend --plain` printed

 @returns how many runs are going

 @example
 ```ts
 const running = roundsGoingOf({ listing: 'pi-a.service loaded active running a\npi-b.service loaded active running b\nlaunch-c.service loaded active running c\n', },);
 ```
 */
export function roundsGoingOf({ listing, }: { readonly listing: string },): number {
  return listing
    .split('\n',)
    .filter(function isARun(line,) {
      return line.trim()
        .startsWith('pi-',);
    },)
    .length;
}

/**
 Says whether a batch may start now: nothing is making a worktree, and the rounds going leave the room it needs.

 @param adds - how many worktree adds are in flight

 @param roundsGoing - how many rounds are going

 @param room - the number of rounds that may be going before this batch starts

 @returns whether it may start

 @example
 ```ts
 const ready = mayStartNow({ adds: 0, roundsGoing: 4, room: 60 },);
 ```
 */
export function mayStartNow({
  adds,
  roundsGoing,
  room,
}: {
  readonly adds: number;
  readonly roundsGoing: number;
  readonly room: number;
},): boolean {
  return (adds === 0) && (roundsGoing <= room);
}

/**
 What one round of a batch is doing, as the launcher reads it after the start.
 */
export type RoundStanding = {
  /**
   The round's name.
   */
  readonly name: string;

  /**
   Whether its unit is active.
   */
  readonly unitActive: boolean;

  /**
   How many run folders it had before the start.
   */
  readonly foldersBefore: number;

  /**
   How many run folders it has now.
   */
  readonly foldersNow: number;

  /**
   Whether a start-failure log was written after the start began.
   */
  readonly failedAfterTheStartBegan: boolean;
};

/**
 What one round is doing, once a start has run.
 */
export const ROUND_NOT_STARTED: unique symbol = Symbol(
  'the round has neither started nor left a failure log since its start began',
);

/**
 Reads what one round is doing: started, failed to start, or neither yet.

 @param round - the round, its unit and its folders

 @returns whether it started, failed, or is neither yet

 @example
 ```ts
 const standing = standingOfRound({ name: 'a', unitActive: false, foldersBefore: 1, foldersNow: 2, failedAfterTheStartBegan: false },);
 ```
 */
export function standingOfRound(round: RoundStanding,): 'started' | 'failed' | typeof ROUND_NOT_STARTED {
  if (round.unitActive || (round.foldersNow > round.foldersBefore)) {
    return 'started';
  }
  if (round.failedAfterTheStartBegan) {
    return 'failed';
  }
  return ROUND_NOT_STARTED;
}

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
 Reads the line a launcher prints when the command that starts the batch's unit has ended.

 @param batch - the batch list's name

 @param status - the status that command ended with

 @returns the line

 @example
 ```ts
 const line = startEndedLineOf({ batch: 'a', status: 0 },);
 ```
 */
export function startEndedLineOf({
  batch,
  status,
}: {
  readonly batch: string;
  readonly status: number;
},): string {
  return `the start of ${batch} ended with status ${String(status,)}`;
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

/**
 What starting one batch in turn ended with: the lines a reader acts on, and how many of the batch's rounds have not started.
 */
export type BatchTurnEnding = {
  /**
   The lines to print, in the order they happened.
   */
  readonly lines: readonly string[];

  /**
   How many of the batch's rounds had not started when the wait gave up or found them all started.
   */
  readonly open: number;

  /**
   The rounds that failed to start.
   */
  readonly failed: readonly string[];
};

/**
 Looks at a batch's rounds until every one has started or left a failure log, or until the wait's deadline passes.

 @param look - one look at every round

 @param periodMilliseconds - how long to wait between two looks

 @param deadline - when the wait gives up

 @param now - the clock the deadline is read from

 @param wait - how the wait passes time

 @returns the rounds as the last look found them

 @example
 ```ts
 const standing = await lookUntilStarted({ look, periodMilliseconds: 15_000, deadline, now: Date.now, wait });
 ```
 */
async function lookUntilStarted({
  look,
  periodMilliseconds,
  deadline,
  now,
  wait,
}: {
  readonly look: () => Promise<readonly RoundStanding[]>;
  readonly periodMilliseconds: number;
  readonly deadline: number;
  readonly now: () => number;
  readonly wait: (milliseconds: number) => Promise<void>;
},): Promise<readonly RoundStanding[]> {
  /**
   What the last look found.
   */
  const first = await look();
  if (
    (now() >= deadline)
      || (first.filter(function isOpen(round,) {
        return standingOfRound(round,) === ROUND_NOT_STARTED;
      },)
        .length
        === 0)
  ) {
    return first;
  }
  /* oxlint-disable eslint/no-await-in-loop -- one look after another, which is what a wait for a start is. See
     doc/lint/sequential-awaits.md. */
  for (;;) {
    await wait(periodMilliseconds,);
    /**
     What this look found.
     */
    const standing = await look();
    if (
      (now() >= deadline)
        || (standing.filter(function isOpen(round,) {
          return standingOfRound(round,) === ROUND_NOT_STARTED;
        },)
          .length
          === 0)
    ) {
      return standing;
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

/**
 Starts one batch in turn and says what each of its rounds is doing.

 Every question is a seam: the process listing, the unit listing and its states, the run folders, the modification times, and the
 command that starts the batch's unit. A test hands each one over, so no test starts a batch, asks a manager or reads a real folder.

 @param batch - the batch list's name

 @param rounds - the rounds the list names

 @param mostRoundsAtOnce - how many rounds may be going at once, counting this batch's

 @param addsInFlight - how many worktree adds are in flight

 @param roundsGoing - how many rounds are going

 @param startUnit - starts the batch's unit, and answers the status that ended with

 @param roundStanding - what one round of the batch is doing now

 @param wait - how the wait passes time

 @param periodMilliseconds - how long to wait between two looks

 @param deadlineMilliseconds - how long the wait for the rounds to start may take

 @param now - the clock the deadline is read from

 @returns the lines to print and what the batch's rounds are doing

 @example
 ```ts
 const ending = await startOneBatchInTurn({ batch: 'a', batchFile: '/runs/a.json', rounds: ['r'], mostRoundsAtOnce: 64, addsInFlight, roundsGoing, startUnit, roundStanding, wait });
 ```
 */
export async function startOneBatchInTurn({
  batch,
  rounds,
  mostRoundsAtOnce,
  addsInFlight,
  roundsGoing,
  startUnit,
  roundStanding,
  wait,
  periodMilliseconds,
  deadlineMilliseconds,
  now,
}: {
  readonly batch: string;
  readonly rounds: readonly string[];
  readonly mostRoundsAtOnce: number;
  readonly addsInFlight: () => Promise<number>;
  readonly roundsGoing: () => Promise<number>;
  readonly startUnit: () => Promise<number>;
  readonly roundStanding: (name: string) => Promise<RoundStanding>;
  readonly wait: (milliseconds: number) => Promise<void>;
  readonly periodMilliseconds: number;
  readonly deadlineMilliseconds: number;
  readonly now: () => number;
}): Promise<BatchTurnEnding> {
  /**
   The room this batch needs.
   */
  const room = roomForBatch({
    mostRoundsAtOnce,
    rounds: rounds.length,
  },);
  /* oxlint-disable eslint/no-await-in-loop -- the wait is the point: a worktree add in flight or a full machine is waited for,
     not asked about twice at once. See doc/lint/sequential-awaits.md. */
  while (!mayStartNow({
    adds: await addsInFlight(),
    roundsGoing: await roundsGoing(),
    room,
  },)) {
    await wait(periodMilliseconds,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  /**
   The lines this batch's start prints, in the order they happened.
   */
  const lines: string[] = [startingLineOf({
    batch,
    rounds: rounds.length,
    roundsGoing: await roundsGoing(),
  },),];
  /**
   The status the command that starts the batch's unit ended with.
   */
  const status = await startUnit();
  lines.push(startEndedLineOf({
    batch,
    status,
  },));
  /**
   When the wait for the rounds began and when it gives up.
   */
  const deadline = now() + deadlineMilliseconds;
  /**
   One look at every round of the batch.

   @returns what each round is doing now
   */
  async function look(): Promise<readonly RoundStanding[]> {
    return await Promise.all(rounds.map(async function standingOf(name,) {
      return await roundStanding(name,);
    },));
  }

  /**
   What each round is doing now.
   */
  const standing = await lookUntilStarted({
    look,
    periodMilliseconds,
    deadline,
    now,
    wait,
  },);
  for (const round of standing) {
    if (standingOfRound(round,) === 'failed') {
      lines.push(failedToStartLineOf({ name: round.name, },),);
    }
  }
  /**
   The rounds that had not started when the wait ended.
   */
  const open = standing.filter(function isOpen(round,) {
    return standingOfRound(round,) === ROUND_NOT_STARTED;
  },);
  lines.push(batchStandingLineOf({
    batch,
    open: open.length,
    rounds: rounds.length,
    failed: standing.filter(function isFailed(round,) {
      return standingOfRound(round,) === 'failed';
    },)
      .length,
    roundsGoing: await roundsGoing(),
  },),);
  return {
    lines,
    open: open.length,
    failed: standing
      .filter(function isFailed(round,) {
        return standingOfRound(round,) === 'failed';
      },)
      .map(function nameOf(round,) {
        return round.name;
      },),
  };
}
