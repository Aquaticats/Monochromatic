// run result for inspect-ignored-guards.
/**
 A container run recorded in `results.json` and echoed as one JSON line.
 */
export type RunResult = {
  readonly name: string;
  readonly phase: string;
  readonly test: string;
// oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors node:child_process spawnSync returns, where status/code and signal are number | null and error is Error | undefined.
  readonly status: number | null;
  readonly accepted: boolean;
  readonly failureText?: string;
};
