/**
 The loop of the agent watch: looks at the session's agents, prints the notices a look makes as they happen, tries a failing read
 of the watch's own state files again within its deadline, and ends at the first look that has a line to act on or at its
 deadline.

 The loop prints nothing itself: the caller hands it where lines go, and it returns the lines to print and the reason it ended.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

/**
 The line the watch ends with when its deadline passes with no agent to act on.
 */
export const AGENT_WATCH_DEADLINE_LINE = 'DEADLINE passed, every code round still runs; no agent ended';

/**
 A look that failed, as a symbol so no failure line can be mistaken for one.
 */
const NO_FAILURE: unique symbol = Symbol('the last look answered');

/**
 What one look of the agent watch found.
 */
export type AgentWatchLook = {
  /**
   The lines to act on, one per ended, silent or spinning agent.
   */
  readonly lines: readonly string[];

  /**
   The lines to print as they happen: a turn-cap send-back that ran and one that failed.
   */
  readonly notices: readonly string[];
};

/**
 What the wait ended with: the lines to print, and whether an agent's end was the reason.
 */
export type AgentWatchWaitEnding = {
  /**
   The lines to print, ending with the line naming why the wait ended.
   */
  readonly lines: readonly string[];

  /**
   Whether an agent's end ended the wait; false for its deadline or a state file it could not read.
   */
  readonly endedByAgent: boolean;
};

/**
 What the wait needs.
 */
export type AgentWatchWaitRequest = {
  /**
   One look at the session's agents.
   */
  readonly look: () => Promise<AgentWatchLook>;

  /**
   Where the wait reads the time, as milliseconds since the epoch.
   */
  readonly now: () => number;

  /**
   How the wait passes time, which a test replaces so it neither waits nor needs a clock.
   */
  readonly wait: (milliseconds: number) => Promise<void>;

  /**
   Where a notice is printed as soon as a look makes it.
   */
  readonly report: (line: string) => void;

  /**
   When the wait must be over, as milliseconds since the epoch.
   */
  readonly deadline: number;

  /**
   How long to wait between looks.
   */
  readonly intervalMilliseconds: number;
};

/**
 Turns a failure of one look into one line a reader acts on.

 @param error - what the look threw

 @returns the failure as one line, without line breaks

 @example
 ```ts
 const line = failureLineOf(new Error('reading keys.txt took too long'));
 ```
 */
function failureLineOf(error: unknown,): string {
  return caughtValueText(error,)
    .replaceAll(
    '\n',
    ' ',
    )
    .trim();
}

/**
 Takes one look, answering what it found or the one-line failure it threw.

 @param look - one look at the session's agents

 @returns the look's finding, or the line naming why the look failed

 @example
 ```ts
 const looked = await lookOrFailure({ look });
 ```
 */
async function lookOrFailure({ look, }: { readonly look: () => Promise<AgentWatchLook> },): Promise<{
  readonly found?: AgentWatchLook;

  /**
   Why the look failed, when it did.
   */
  readonly failure?: string;
}> {
  try {
    return { found: await look(), };
  }
  catch (error) {
    return { failure: failureLineOf(error,), };
  }
}

/**
 Waits, bounded, for an agent that ended, went silent or is spinning, and prints a look's notices as they happen.

 A read of the watch's own state files that fails or takes too long is named in one line and tried again on the next look,
 within the watch's own deadline; a watch that ends for a reason other than an agent's end says so in its last line, and the
 caller reads {@link AgentWatchWaitEnding.endedByAgent} to end with a failing status.

 @param look - one look at the session's agents

 @param now - where the wait reads the time

 @param wait - how the wait passes time

 @param report - where a notice is printed as soon as a look makes it

 @param deadline - when the wait must be over

 @param intervalMilliseconds - how long to wait between looks

 @returns the lines to act on and whether an agent's end ended the wait

 @example
 ```ts
 const ending = await waitForAgentFindings({ look, now: Date.now, wait, report: console.log, deadline, intervalMilliseconds: 10_000 },);
 ```
 */
export async function waitForAgentFindings({
  look,
  now,
  wait,
  report,
  deadline,
  intervalMilliseconds,
}: AgentWatchWaitRequest,): Promise<AgentWatchWaitEnding> {
  /**
   The failure of the last look, cleared by a look that answered.
   */
  const state: { failure: string | typeof NO_FAILURE } = { failure: NO_FAILURE, };
  /* oxlint-disable eslint/no-await-in-loop -- a look, then a wait, then the next look: the wait is what keeps the watch up
     while the agents work, and a promise per look would put every look at once. See doc/lint/sequential-awaits.md. */
  for (;;) {
    /**
     What the session's agents look like now, or the line naming why this look could not read them.
     */
    const looked = await lookOrFailure({ look, },);
    /**
     What the look found, or why it failed.
     */
    const {
      found,
      failure,
    } = looked;
    if (found !== undefined) {
      state.failure = NO_FAILURE;
      for (const notice of found.notices) {
        report(notice,);
      }
      /**
       The lines to act on this look found.
       */
      const { lines, } = found;
      if (lines.length > 0) {
        return {
          lines,
          endedByAgent: true,
        };
      }
    }
    else {
      state.failure = failure ?? 'the look failed without a message';
      report(`STATE READ FAILED: ${state.failure}; looking again`,);
    }
    /**
     How much of the deadline is left.
     */
    const left = deadline - now();
    if (left <= 0) {
      return (state.failure === NO_FAILURE)
        ? {
          lines: [AGENT_WATCH_DEADLINE_LINE,],
          endedByAgent: false,
        }
        : {
          lines: [`DEADLINE passed and the watch's state files could not be read: ${state.failure}`,],
          endedByAgent: false,
        };
    }
    await wait(Math.min(
      intervalMilliseconds,
      left,
    ),);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}
