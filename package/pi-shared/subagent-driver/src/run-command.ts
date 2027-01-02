/**
 Running one command and reading what it printed, moved to `@monochromatic-dev/installing-a-user-unit-core-ts` so another unit
 installer uses one copy. This file re-exports it for the imports of this package.

 @module
 */

export {
  COMMAND_OUTPUT_BYTES,
  type CommandOutput,
  outputOfACommandThatThrew,
  type RunCommand,
  runCommandShowingItsOutput,
  runCommandWithChildProcess,
  type ShownCommandEnding,
} from '@monochromatic-dev/installing-a-user-unit-core-ts/ts/running-a-command.ts';
