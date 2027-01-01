/**
 The command a brief names for running the repository linter on changed files.

 The brief names the checkout's chromapm exposure folder, which step two of the cache-folder decision left as the only
 linter folder.

 @module
 */

/**
 The new exposure link path a brief names.
 */
const LINTER_PATH = '@CHECKOUT@/.cache/chromapm-bin/monochromatic-lint';

/**
 The sentence a brief carries for running the linter from the worktree's root on every changed file.

 @example
 ```ts
 const text = `run (\`${LINTER_COMMAND_IN_A_BRIEF}\`)`;
 ```
 */
export const LINTER_COMMAND_IN_A_BRIEF: string = `\`${LINTER_PATH} <path>\``;
