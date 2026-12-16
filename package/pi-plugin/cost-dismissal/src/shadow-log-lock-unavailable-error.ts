/**
 The refusal raised when the shared shadow log lock cannot be taken in time.

 Kept in its own module so `shadow-log-lock.ts` stays inside the code line
 limit.

 @module
 */

/**
 Error thrown when the log lock cannot be taken inside the retry budget.
 */
export class ShadowLogLockUnavailableError extends Error {
  /**
   Builds the refusal naming the lock and its retry budget.

   @param lockPath - lock directory that could not be taken

   @param retryBudgetMs - retry budget the lock take exceeded in milliseconds
   */
  constructor(
    {
      lockPath,
      retryBudgetMs,
    }: {
      readonly lockPath: string;
      readonly retryBudgetMs: number;
    },
  ) {
    super(`the shadow log lock ${lockPath} was still unavailable after ${String(retryBudgetMs,)}ms`,);
    this.name = 'ShadowLogLockUnavailableError';
  }
}
