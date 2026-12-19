/**
 Library entry for `@monochromatic-dev/monorepo-task-pants-build`: builds and
 checks the `sandbox-deps.json` manifest that Pants sandbox setup reads.

 @module
 */

export {
  checkSandboxDeps,
  sandboxDepsText,
  writeSandboxDeps,
} from './commands.ts';

export {
  parseCli,
  runCli,
} from './cli.ts';

export {
  buildSandboxManifest,
  parseLockImporters,
} from './sandbox.ts';
