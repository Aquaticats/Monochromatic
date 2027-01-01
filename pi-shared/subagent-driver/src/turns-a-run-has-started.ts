/**
 Counts the turns Pi started in a run, and apart from them the turns that are not Pi's own automatic retry attempts, so a run
 that only waits out a rate limit is not told that it nears its turn cap.

 @module
 */

/**
 The turns of one run.
 */
export type TurnsOfARun = {
  readonly turnStarted: () => number;
  readonly retryAsked: () => void;
  readonly retryEnded: () => void;
  readonly all: () => number;
  readonly withoutPiRetries: () => number;
};

/**
 Starts counting the turns of one run.

 @returns the counter

 @example
 ```ts
 const turns = startCountingTurnsOfARun();
 const second = turns.turnStarted() + 1;
 ```
 */
export function startCountingTurnsOfARun(): TurnsOfARun {
  /**
   What was counted so far, and whether the next turn is an attempt Pi's own automatic retry asked for.
   */
  const counted: {
    all: number;
    withoutPiRetries: number;
    retryOwed: boolean;
  } = {
    all: 0,
    withoutPiRetries: 0,
    retryOwed: false,
  };
  return {
    turnStarted: function turnStarted(): number {
      counted.all += 1;
      counted.withoutPiRetries += counted.retryOwed ? 0 : 1;
      counted.retryOwed = false;
      return counted.all;
    },
    retryAsked: function retryAsked(): void {
      counted.retryOwed = true;
    },
    retryEnded: function retryEnded(): void {
      counted.retryOwed = false;
    },
    all: function all(): number {
      return counted.all;
    },
    withoutPiRetries: function withoutPiRetries(): number {
      return counted.withoutPiRetries;
    },
  };
}
