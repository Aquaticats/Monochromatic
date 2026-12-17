/**
 The retry of a start that systemd refused because a unit of that name is still
 loaded, until libvirt's session daemon answers or the caller's deadline runs
 out.

 A unit whose daemon is exiting still holds its name for a moment, and the
 daemon's socket is already gone, so a single refused start cannot be told apart
 from a daemon that is merely slow; retrying the start until the deadline covers
 both, and is what makes a caller that arrives while the previous daemon exits
 wait instead of failing.

 The clock, the wait, the start and the question libvirt is asked are handed in,
 so a test can run this policy on a clock of its own: how many starts a deadline
 holds then follows from what the test gave it, never from how fast the machine
 was.

 @module
 */

import { ANSWER_POLL_INTERVAL_MS, } from './session-daemon-question.ts';
import type { SessionDaemonFallbackReason, } from './session-daemon-fallback.ts';

//region Shapes

/**
 Milliseconds between two start attempts while a unit of the same name is still
 loaded, as it is while the daemon a previous caller started is exiting.

 Basis: measured here on 2026-11-21, a unit name was refused for as long as its
 unit ran, and a probe asking for the same name every 25 ms was accepted again
 2.054 s after the start, 54 ms after that unit's two-second main process was due
 to exit. A quarter of a second therefore finds a freed name promptly without a
 busy loop.
 */
export const START_RETRY_INTERVAL_MS = 250;

/**
 This attempt started the unit.
 */
export type StartClaimed = { readonly state: 'claimed'; };

/**
 This attempt was refused because a unit of that name is loaded, as it is while a
 daemon a previous caller started is still running or exiting.
 */
export type StartAlreadyLoaded = { readonly state: 'already-loaded'; };

/**
 mvm has no user manager to start a unit in, so the daemon has to be started the
 way it was before.
 */
export type StartFallback = {
  readonly reason: SessionDaemonFallbackReason;
  readonly state: 'fallback';
};

/**
 What one `systemd-run` attempt did.
 */
export type StartOutcome = StartAlreadyLoaded | StartClaimed | StartFallback;

/**
 What a start attempt is handed: milliseconds left of the caller's deadline, which
 the attempt narrows with the deadline of its own tool.
 */
export type StartAttemptBudget = { readonly remainingMs: number; };

/**
 What the attempts before a start answered, so a start the deadline cuts off can
 keep the help about a unit name that was still loaded.
 */
export type EarlierStarts = {
  /**
   Whether the attempt just before this one was refused because a unit of that
   name is loaded; an attempt that started the unit ends that.
   */
  readonly lastStartRefused: boolean;
};

/**
 Runs one start attempt, and reports what it did.

 `remainingMs` is never below the retry interval for a later attempt, so an
 attempt is never handed a budget too small to start anything and report its own
 timeout instead of the deadline mvm advertises.

 `earlierStarts` says what the attempts before this one answered.
 */
export type StartAttempt = (
  budget: StartAttemptBudget,
  earlierStarts: EarlierStarts,
) => Promise<StartOutcome>;

/**
 Asks libvirt whether a session daemon answers, within what is left of the
 caller's deadline.
 */
export type DaemonAnswerQuestion = (budget: StartAttemptBudget,) => Promise<boolean>;

/**
 Everything the retry takes from the world outside it, so a test can hand it a
 clock, a start that refuses and a question that never answers.
 */
export type StartRetryPlayers = {
  /**
   Whether a session daemon answers now.
   */
  readonly answers: DaemonAnswerQuestion;
  /**
   Milliseconds since the epoch, as the loop reads its own deadline.
   */
  readonly now: () => number;
  /**
   One start attempt of the unit.
   */
  readonly start: StartAttempt;
  /**
   Waits the given number of milliseconds.
   */
  readonly waitFor: (milliseconds: number,) => Promise<void>;
};

/**
 The retry ended because libvirt's session daemon answers, so the caller goes on.
 */
export type StartRetryAnswered = { readonly state: 'answered'; };

/**
 The retry ended because this host can give mvm no unit of its own, so the daemon
 has to be started the way it was before.
 */
export type StartRetryFallback = {
  readonly reason: SessionDaemonFallbackReason;
  readonly state: 'fallback';
};

/**
 The retry ended because the caller's deadline ran out first; `lastStartRefused`
 says whether the last attempt was refused because the unit name stayed loaded,
 which is what the failure then reports.
 */
export type StartRetryDeadline = {
  readonly lastStartRefused: boolean;
  readonly state: 'deadline';
};

/**
 What the retry ended with.
 */
export type StartRetryOutcome = StartRetryAnswered | StartRetryDeadline | StartRetryFallback;

//endregion Shapes

//region The retry

/**
 Starts the unit, and starts it again whenever systemd says a unit of that name
 is still loaded, until its daemon answers or the deadline runs out.

 The first attempt always runs, so a caller with a very short deadline still
 tries once; a later one needs a whole retry interval of the deadline left.

 @param deadlineMs - Milliseconds the whole retry may take, counted from its own first reading of the clock

 @param players - Clock, wait, start and question, so a test can run this on a clock of its own

 @returns What ended the retry

 @example
 ```ts
 await retryStartsUntil({ deadlineMs: 30_000, players: { answers: daemonAnswers, now: Date.now, start: startA, waitFor: wait } });
 ```
 */
export async function retryStartsUntil({
  deadlineMs,
  players,
}: {
  readonly deadlineMs: number;
  readonly players: StartRetryPlayers;
},): Promise<StartRetryOutcome> {
  /**
   When the retry ends, on the clock it was handed.
   */
  const deadline = players.now() + deadlineMs;
  /**
   Progress of the loop, in one `const` container so no root-level `let` widens the scope of the statements after it.

   `attempted`: this call already ran one start attempt, so the next needs a full retry interval left.
   `claimed`: this call already started the unit, so no further start is needed.
   `lastStartRefused`: the last attempt was refused because a unit of that name is loaded.
   `nextStartAt`: when the next start attempt may run; zero so the first one runs at once.
   */
  const progress = {
    attempted: false,
    claimed: false,
    lastStartRefused: false,
    nextStartAt: 0,
  };
  while (players.now() < deadline) {
    /**
     Milliseconds left of the caller's deadline, which no single step may outlast.
     */
    const remainingMs = Math.max(
      1,
      deadline - players.now(),
    );
    if ((!progress.claimed)
      && (players.now() >= progress.nextStartAt)
      && ((!progress.attempted) || (remainingMs >= START_RETRY_INTERVAL_MS))) {
      /**
       What this attempt did.
       */
      // oxlint-disable-next-line no-await-in-loop -- each attempt reports on the one before it
      const outcome = await players.start(
        { remainingMs, },
        { lastStartRefused: progress.lastStartRefused, },
      );
      if (outcome.state === 'fallback') {
        return {
          reason: outcome.reason,
          state: 'fallback',
        };
      }
      progress.attempted = true;
      progress.claimed = outcome.state === 'claimed';
      progress.lastStartRefused = outcome.state === 'already-loaded';
      progress.nextStartAt = players.now() + START_RETRY_INTERVAL_MS;
    }
    // oxlint-disable-next-line no-await-in-loop -- each question depends on the answer to the one before it
    if (await players.answers({ remainingMs, },)) {
      return { state: 'answered', };
    }
    // oxlint-disable-next-line no-await-in-loop -- deliberate serial polling delay
    await players.waitFor(ANSWER_POLL_INTERVAL_MS,);
  }
  return {
    lastStartRefused: progress.lastStartRefused,
    state: 'deadline',
  };
}

//endregion The retry
