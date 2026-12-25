/**
 Removes a lock or takeover entry only if it is still the one judged, exported for the package's test.
 */
export function removeJudgedEntry(
  path: string,
  kind: 'lock' | 'takeover',
  expected: {
    readonly ino: number;
    readonly dev: number;
    readonly mtimeMs: number;
    readonly owner?: object;
  },
): Promise<boolean>;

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
