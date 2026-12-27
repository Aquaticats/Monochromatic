// Types the shared guard-case loop exchanges with every guard inspection.
/**
 A phase of one guard case.
 */
export type GuardCasePhase = 'baseline' | 'removed' | 'restored';

/**
 One file edit that removes a guard, either a literal anchor replacement or a computed alteration.
 */
export type GuardTestEdit = {
  readonly file: string;
  readonly before?: string;
  readonly after?: string;
  readonly occurrence?: number;
  readonly alter?: (text: string) => string;
};

/**
 The fields every guard case shares: its name, protected test, optional edits, failure texts, and control flag.
 */
export type GuardTestCase = {
  readonly name: string;
  readonly test: string;
  readonly file?: string;
  readonly before?: string;
  readonly after?: string;
  readonly occurrence?: number;
  readonly alter?: (text: string) => string;
  readonly also?: readonly GuardTestEdit[];
  readonly failure?: string | readonly string[];
  readonly control?: boolean;
};

/**
 How many tests a run reported, or `unread` when its output carried no runner summary.
 */
export type GuardTestMatch = 'none' | 'one' | 'several' | 'unread';

/**
 What one test run reported: its status, combined output, matched-test count, and whether its single test passed.
 */
export type GuardTestObservation = {
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors node:child_process spawnSync returns, where status/code and signal are number | null and error is Error | undefined.
  readonly status: number | null;
  readonly output: string;
  readonly match: GuardTestMatch;
  readonly passed: boolean;
};

/**
 One request to run a test in the disposable copy.
 */
export type GuardTestRunRequest<T extends GuardTestCase> = {
  readonly item: T;
  readonly phase: GuardCasePhase;
  readonly runName: string;
};

/**
 One run handed to a script's recorder after its outcome is known.
 */
export type GuardCaseRunRecord<T extends GuardTestCase> = {
  readonly item: T;
  readonly runName: string;
  readonly phase: GuardCasePhase;
  readonly test: string;
  readonly observation: GuardTestObservation;
  readonly accepted: boolean;
  readonly expectedFailure: 'pass' | readonly string[];
};

/**
 One verdict line printed after the runs.
 */
export type GuardCaseVerdict = {
  readonly guardCase: string;
  readonly verdict: 'passed' | 'red';
  readonly reason: string;
};

/**
 The result of a whole selected-case run.
 */
export type GuardCaseRunResult = {
  readonly verdicts: readonly GuardCaseVerdict[];
  readonly exitStatus: 0 | 1;
  readonly runs: number;
};

/**
 How baselines are ordered relative to the cases.
 */
export type GuardBaselineOrder = 'lazy' | 'all-first' | 'per-case';

/**
 When restored runs happen relative to the cases.
 */
export type GuardRestoredOrder = 'per-case' | 'all-last';

/**
 The options one guard inspection hands to the shared case loop.
 */
export type RunGuardCasesOptions<T extends GuardTestCase> = {
  readonly cases: readonly T[];
  readonly source: string;
  readonly runTest: (request: GuardTestRunRequest<T>) => Promise<GuardTestObservation>;
  readonly onRun?: (record: GuardCaseRunRecord<T>) => Promise<void>;
  readonly baselineOrder?: GuardBaselineOrder;
  readonly restoredOrder?: GuardRestoredOrder;
  readonly baselineKeyOf?: (item: T) => string;
  readonly runNameOf?: (request: {
    readonly item: T;
    readonly phase: GuardCasePhase;
    readonly test: string;
  }) => string;
  readonly failureMode?: 'some' | 'every';
  readonly summary?: (result: GuardCaseRunResult) => string;
};

/**
 A run that matched one test and passed, or one that did not.
 */
export type PassJudgement =
  | {
    readonly accepted: true;
  }
    | {
      readonly accepted: false;
      readonly reason: string;
    };

/**
 A removed run that failed with its expected text, or one that did not.
 */
export type RemovalJudgement =
  | {
    readonly accepted: true;
  }
    | {
      readonly accepted: false;
      readonly reason: string;
    };

/**
 A baseline that passed, or a reason it was red.
 */
export type BaselineJudgement =
  | {
    readonly passed: true;
  }
    | {
      readonly passed: false;
      readonly reason: string;
    };
