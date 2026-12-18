// run result for inspect-language-lifecycle-guards.
/**
 One test run recorded in `results.json` and echoed as one JSON line.
 */
export type RunResult = {
  readonly name: string;
  readonly test: string;
  readonly expect: 'pass' | readonly string[];
// oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors node:child_process spawnSync returns, where status/code and signal are number | null and error is Error | undefined.
  readonly status: number | null;
  readonly accepted: boolean;
};
