/**
 How long each container task took on a hosted runner, which sizes the matrix jobs of the container tests check. A task
 no run has measured counts as {@link DEFAULT_CONTAINER_TEST_MILLISECONDS}.

 @module
 */

/**
 The time of a task no run has measured.
 */
export const DEFAULT_CONTAINER_TEST_MILLISECONDS = 600_000;

/**
 Each task's measured time, by its address.
 */
export const CONTAINER_TEST_MILLISECONDS: Readonly<Record<string, number>> = {};
