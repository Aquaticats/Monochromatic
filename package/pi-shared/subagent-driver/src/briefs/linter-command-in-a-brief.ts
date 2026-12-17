/**
 The command a brief names for running the repository linter on changed files.

 The new exposure folder comes first, and the older folder is named for a checkout that the new chromapm release has not
 changed yet, so a round can still start the linter there.

 @module
 */

/**
 The new exposure link path a brief names.
 */
const LINTER_PATH = '@CHECKOUT@/.cache/chromapm-bin/monochromatic-lint';

/**
 The older exposure link path a brief names for a checkout the new chromapm has not changed yet.
 */
const LEGACY_LINTER_PATH = '@CHECKOUT@/.cache/toolchain-bin/monochromatic-lint';

/**
 The sentence a brief carries for running the linter from the worktree's root on every changed file.

 @example
 ```ts
 const text = `run (\`${LINTER_COMMAND_IN_A_BRIEF}\`)`;
 ```
 */
export const LINTER_COMMAND_IN_A_BRIEF: string =
  `\`${LINTER_PATH} <path>\` (or \`${LEGACY_LINTER_PATH} <path>\` while a checkout has not yet been changed by the new chromapm)`;
