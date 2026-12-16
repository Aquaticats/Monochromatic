/**
 Cross-process lock around the shared shadow log's section.
 */
export function withShadowLogLock(
  logPath: string,
  work: () => Promise<void>,
  bounds?: {
    readonly staleMs?: number;
    readonly retryBudgetMs?: number;
    readonly retryIntervalMs?: number;
  },
): Promise<void>;
