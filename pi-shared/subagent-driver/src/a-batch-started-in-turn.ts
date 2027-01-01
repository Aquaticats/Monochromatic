/**
 One batch started in turn: waiting until no worktree add is in flight and the rounds going leave room for the whole batch, up to
 its wait deadline, starting it, and then saying which of its rounds did not start.

 A wait for room that reaches its deadline refuses to start the batch, names what it waited for, and looks at no round.

 A round has started when its unit is active, or when it has one more run folder than it had before the start and no failure log
 was written since the start began. A failed start recorded for this attempt is failure even when it allocated a run folder first;
 an active unit stays started and an earlier start's failure log is separate. An earlier shape took any run folder as a start, so a
 round resumed from a finished run, whose first folder already stood, read as started when its start had failed.

 @module
 */

import {
  batchOutputFileOf,
  batchUnitServiceNameOf,
} from './batch-run-as-a-unit.ts';
import { wordsInCommand, } from './launchers-whose-unit-has-ended.ts';
import {
  batchStartedOf,
  batchStandingLineOf,
  failedToStartLineOf,
  startEndedLineOf,
  startingLineOf,
  waitForRoomExpiredLineOf,
} from './the-lines-a-batch-turn-prints.ts';

/**
 The words a worktree add is written with, which is what tells one from every other call of Git.
 */
const WORKTREE_ADD_WORDS = 'worktree add';

/**
 The suffix every systemd service unit's name ends with.
 */
const SERVICE_UNIT_SUFFIX = '.service';

/**
 How long a launcher waits for a batch's rounds to start, in seconds, when the caller names none.

 Forty minutes is the session's own bound, kept as it was: a batch of one round started within a minute in the log of 2026-12-01
 and 2026-12-02, and the longest a launcher's queueing took was about five. A caller that starts this launcher under a bound of
 its own reads this number to size it, which is why it is the module's own and not the command's: the wait and its shipped bound
 stand together.
 */
export const START_DEADLINE_SECONDS = 2_400;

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
 Reads the names of the Pi runs going, from the unit listing.

 A line of `systemctl list-units` begins with the unit's name, which is `pi-<the run's name>.service`.

 @param listing - what `systemctl --user list-units --no-legend --plain` printed

 @returns the run names in the order systemd listed them

 @example
 ```ts
 const names = roundsNamedInUnitListingOf({ listing: 'pi-a.service loaded active running a\nlaunch-c.service loaded active running c\n', },);
 ```
 */
export function roundsNamedInUnitListingOf({ listing, }: { readonly listing: string },): readonly string[] {
  return listing
    .split('\n',)
    .map(function trimmed(line,) {
      return line.trim();
    },)
    .filter(function isARun(line,) {
      return line.startsWith('pi-',);
    },)
    .map(function nameOf(line,) {
      /**
       The unit's name, which is the first word of the line.
       */
      const unit = line.split(' ',)[0] ?? '';
      /**
       The unit's name without its `pi-` prefix.
       */
      const runName = unit.slice('pi-'.length,);
      return runName.endsWith(SERVICE_UNIT_SUFFIX,)
        ? runName.slice(
          0,
          -SERVICE_UNIT_SUFFIX.length,
        )
        : runName;
    },);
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
  /**
   The names of the runs the listing holds.
   */
  const names = roundsNamedInUnitListingOf({ listing, },);
  return names.length;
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
  if (round.unitActive) {
    return 'started';
  }
  if (round.failedAfterTheStartBegan) {
    return 'failed';
  }
  if (round.foldersNow > round.foldersBefore) {
    return 'started';
  }
  return ROUND_NOT_STARTED;
}

/**
 What starting one batch in turn ended with: the lines a reader acts on, whether the batch started, and how many of the batch's
 rounds have not started.
 */
export type BatchTurnEnding = {
  /**
   The lines to print, in the order they happened.
   */
  readonly lines: readonly string[];

  /**
   Whether the batch started: its unit was up once the start had gone, or false when the manager could not bring it up or the
   wait for room reached its deadline. A batch whose unit stands is a batch that started, and one whose unit the manager could not
   bring up or whose wait expired started nothing.
   */
  readonly started: boolean;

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

 Every question is a seam: the process listing, the unit listing and its states, the run folders, the modification times, the
 command that starts the batch's unit, and the state that unit is in once the start has gone. A test hands each one over, so no test
 starts a batch, asks a manager or reads a real folder.

 A batch whose wait for room reaches its deadline starts nothing, looks at no round, and answers one line naming the batch that
 remains unstarted and what the last look at the machine saw.

 A batch whose unit is not up once the start has gone is not waited on: nothing of it is running, so there are no rounds to look
 for, and the batch's ending line is the whole of what a reader is given. Its own reason is in the unit's output file, which that
 line names.

 @param batch - the batch list's name

 @param batchFile - the batch list's path, which its unit and its output file are named from

 @param rounds - the rounds the list names

 @param mostRoundsAtOnce - how many rounds may be going at once, counting this batch's

 @param waitDeadlineMilliseconds - how long the wait for room before the start may take

 @param addsInFlight - how many worktree adds are in flight

 @param roundsGoing - how many rounds are going

 @param startUnit - starts the batch's unit, and answers the status that ended with

 @param batchUnitState - what the manager says the batch's unit is doing now, which is read only when that status is not `0`

 @param roundStanding - what one round of the batch is doing now

 @param wait - how the wait passes time

 @param periodMilliseconds - how long to wait between two looks

 @param deadlineMilliseconds - how long the wait for the rounds to start may take

 @param now - the clock the deadline is read from

 @returns the lines to print, whether the batch started, and what its rounds are doing

 @example
 ```ts
 const ending = await startOneBatchInTurn({ batch: 'a', batchFile: '/runs/a.json', rounds: ['r'], mostRoundsAtOnce: 64, waitDeadlineMilliseconds: 86_400_000, addsInFlight, roundsGoing, startUnit, batchUnitState, roundStanding, wait, periodMilliseconds: 11_000, deadlineMilliseconds: 2_400_000, now: Date.now });
 ```
 */
export async function startOneBatchInTurn({
  batch,
  batchFile,
  rounds,
  mostRoundsAtOnce,
  waitDeadlineMilliseconds,
  addsInFlight,
  roundsGoing,
  startUnit,
  batchUnitState,
  roundStanding,
  wait,
  periodMilliseconds,
  deadlineMilliseconds,
  now,
}: {
  readonly batch: string;
  readonly batchFile: string;
  readonly rounds: readonly string[];
  readonly mostRoundsAtOnce: number;
  readonly waitDeadlineMilliseconds: number;
  readonly addsInFlight: () => Promise<number>;
  readonly roundsGoing: () => Promise<number>;
  readonly startUnit: () => Promise<number>;
  readonly batchUnitState: () => Promise<string>;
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
  if (room < 0) {
    /**
     Smallest cap that admits the whole batch on an idle machine.
     */
    const size = String(rounds.length,);
    /**
     Setting to change when the batch must stay together.
     */
    const cap = String(mostRoundsAtOnce,);
    return {
      lines: [
        `${batch} was not started: its ${size} rounds exceed --most-rounds-at-once=${cap}. Split the batch or raise the cap to at least ${size}.`,
      ],
      started: false,
      open: rounds.length,
      failed: [],
    };
  }
  /**
   When the wait for room gives up.
   */
  const waitDeadline = now() + waitDeadlineMilliseconds;
  /**
   Reuse the count that admitted the batch. A second read could take us past the deadline.
   */
  const lines: string[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- the wait is the point: a worktree add in flight or a full machine is waited for,
     not asked about twice at once. See doc/lint/sequential-awaits.md. */
  for (;;) {
    /**
     How many worktree adds are in flight at this look.
     */
    const adds = await addsInFlight();
    /**
     How many rounds are going at this look.
     */
    const going = await roundsGoing();
    /**
     How much of the wait deadline is left.
     */
    const left = waitDeadline - now();
    if (left <= 0) {
      return {
        lines: [waitForRoomExpiredLineOf({
          batch,
          waitDeadlineMilliseconds,
          adds,
          roundsGoing: going,
          room,
          rounds: rounds.length,
        },),],
        started: false,
        open: rounds.length,
        failed: [],
      };
    }
    if (mayStartNow({
      adds,
      roundsGoing: going,
      room,
    },)) {
      lines.push(startingLineOf({
        batch,
        rounds: rounds.length,
        roundsGoing: going,
      },),);
      break;
    }
    await wait(Math.min(
      periodMilliseconds,
      left,
    ),);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  /**
   The status the command that starts the batch's unit ended with.
   */
  const status = await startUnit();
  /**
   What the manager says the batch's unit is doing, which is asked only when that command answered something other than `0`: a
   status of `0` is its own word that the unit came up, and a refusal is no failure when the unit was already running.
   */
  const unitState = (status === 0) ? undefined : await batchUnitState();
  /**
   Whether the batch started: its unit is up, whether this start is what brought it up or it was already there.
   */
  const started = (status === 0) || batchStartedOf({ unitState: unitState ?? '', },);
  lines.push(startEndedLineOf({
    batch,
    status,
    unit: batchUnitServiceNameOf({ batchFile, },),
    ...((unitState === undefined) ? {} : { unitState, }),
    outputFile: batchOutputFileOf({ batchFile, },),
  },),);
  if (!started) {
    // Nothing of this batch is running, so there is no round to look for: the ending line names the unit's own reason, and the
    // batch's file stays where a caller keeps it.
    return {
      lines,
      started,
      open: rounds.length,
      failed: [],
    };
  }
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
    started,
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
