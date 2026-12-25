/**
 How long each fuzz task took on a hosted runner, which sizes the matrix jobs of the fuzz check: the `fuzz-task-time`
 lines of manual runs of `.github/workflows/push-checks.yml`, each on a runner that had built nothing. A task no run has
 measured counts as {@link DEFAULT_FUZZ_TASK_MILLISECONDS}.

 @module
 */

/**
 The time of a task no run has measured.
 */
export const DEFAULT_FUZZ_TASK_MILLISECONDS = 600_000;

/**
 Each task's measured time, by its address.
 */
export const FUZZ_TASK_MILLISECONDS: Readonly<Record<string, number>> = {};
