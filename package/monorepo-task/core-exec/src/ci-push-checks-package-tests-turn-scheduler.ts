/**
 The turns packages of the package tests check take: as many at once as the pool holds, and a package whose tests need
 the machine alone runs after the others end and starts none beside it.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

//region The scheduler

/**
 What one package's run takes and releases to hold its turn.
 */
export type PackageTestTurnScheduler = {
  /**
   Waits for a turn and takes it, or answers false when the deadline passed first.
   */
  readonly takeTurn: (request: {
    readonly isAlone: boolean;
    readonly deadlinePassed: () => boolean;
  },) => Promise<boolean>;
  /**
   Releases the turn of one package that ended.
   */
  readonly release: (isAlone: boolean,) => void;
  /**
   Wakes every package waiting for a turn to start.
   */
  readonly wake: () => void;
};

/**
 Makes the turn scheduler of one shard: it counts the packages holding a slot, a package waiting for a turn alone holds
 later packages from starting, and a package that needs the machine alone starts only when no package runs.

 @returns the scheduler

 @example
 ```ts
 const scheduler = packageTestTurnSchedulerOf();
 const started = await scheduler.takeTurn({ isAlone: false, deadlinePassed: () => false });
 scheduler.release(false);
 ```
 */
export function packageTestTurnSchedulerOf(): PackageTestTurnScheduler {
  /**
   How many packages hold a slot now, how many wait for a turn alone, and whether one runs alone now.
   */
  const state = {
    activeCount: 0,
    waitingAloneCount: 0,
    aloneRunning: false,
  };
  /**
   Resolves the packages waiting for their turn to start.
   */
  const turnWaiters: (() => void)[] = [];
  /**
   Wakes every package waiting for a turn to start.
   */
  function wake(): void {
    for (const resolve of turnWaiters.splice(0,)) resolve();
  }
  return {
    wake,
    async takeTurn({
      isAlone,
      deadlinePassed,
    }: {
      readonly isAlone: boolean;
      readonly deadlinePassed: () => boolean;
    },): Promise<boolean> {
      if (deadlinePassed()) return false;
      if (isAlone) state.waitingAloneCount += 1;
      /**
       Whether this package may start now.
       */
      const turnAllowed = isAlone
        ? function aloneTurn(): boolean {
          return (state.activeCount === 0) && (!state.aloneRunning);
        }
        : function sharedTurn(): boolean {
          return (!state.aloneRunning) && (state.waitingAloneCount === 0);
        };
      /* oxlint-disable eslint/no-await-in-loop -- it waits for every running package to end before it may start. */
      while (!turnAllowed()) {
        /**
         The promise that wakes this package when a running package ends.
         */
        const turn = Promise.withResolvers<void>();
        turnWaiters.push(turn.resolve,);
        await turn.promise;
      }
      /* oxlint-enable eslint/no-await-in-loop */
      if (isAlone) {
        state.waitingAloneCount -= 1;
        if (deadlinePassed()) {
          wake();
          return false;
        }
        state.aloneRunning = true;
      }
      else if (deadlinePassed()) {
        wake();
        return false;
      }
      state.activeCount += 1;
      return true;
    },
    release(isAlone: boolean,): void {
      if (isAlone) state.aloneRunning = false;
      state.activeCount -= 1;
      wake();
    },
  };
}

//endregion The scheduler
