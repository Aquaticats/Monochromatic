/**
 The loop of the agent watch: looks at the session's agents, prints the notices a look makes as they happen, and ends at the
 first look that has a line to act on or at its deadline.

 The loop prints nothing itself: the caller hands it where lines go, and it returns the lines to print and nothing else.

 @module
 */

/**
 The line the watch ends with when its deadline passes with no agent to act on.
 */
export const AGENT_WATCH_DEADLINE_LINE = 'DEADLINE passed, every code round still runs';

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
 Waits, bounded, for an agent that ended, went silent or is spinning, and prints a look's notices as they happen.

 @param look - one look at the session's agents

 @param now - where the wait reads the time

 @param wait - how the wait passes time

 @param report - where a notice is printed as soon as a look makes it

 @param deadline - when the wait must be over

 @param intervalMilliseconds - how long to wait between looks

 @returns the lines to act on, or {@link AGENT_WATCH_DEADLINE_LINE} when the deadline passed

 @example
 ```ts
 const lines = await waitForAgentFindings({ look, now: Date.now, wait, report: console.log, deadline, intervalMilliseconds: 10_000 },);
 ```
 */
export async function waitForAgentFindings({
  look,
  now,
  wait,
  report,
  deadline,
  intervalMilliseconds,
}: AgentWatchWaitRequest,): Promise<readonly string[]> {
  /* oxlint-disable eslint/no-await-in-loop -- a look, then a wait, then the next look: the wait is what keeps the watch up
     while the agents work, and a promise per look would put every look at once. See doc/lint/sequential-awaits.md. */
  for (;;) {
    /**
     What the session's agents look like now.
     */
    const found = await look();
    for (const notice of found.notices) {
      report(notice,);
    }
    if (found.lines
      .length
      > 0) {
      return found.lines;
    }
    /**
     How much of the deadline is left.
     */
    const left = deadline - now();
    if (left <= 0) {
      return [AGENT_WATCH_DEADLINE_LINE,];
    }
    await wait(Math.min(
      intervalMilliseconds,
      left,
    ),);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}
