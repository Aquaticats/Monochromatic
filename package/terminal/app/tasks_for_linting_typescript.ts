/**
 Package TypeScript lint tasks translated from the matching mise.toml for monorepo-task-cli.
 */

import type { PackageTaskFile, } from '../../monorepo-task/cli/src/types.ts';

/**
 Task declarations this module contributes to the package task file.
 */
const tasks: PackageTaskFile = {
  'buildAndLint:types': {
    extends: 'buildAndLint:types',
  },
  'lint:types': {
    description: 'Check the crate with cargo and Clippy and type-check the TypeScript',
    run: [
      'mise run lint:types:crate',
      'mise run lint:types:tooling',
    ],
  },
  'lint:types:crate': {
    description: 'Run the cargo check and Clippy with warnings denied',
    run: [
      'mise run lint',
      'mise run lint:clippy',
    ],
  },
  'lint:types:tooling': {
    description: 'Type-check the package TypeScript from its tsconfig',
    extends: 'lint:types',
  },
  'lint:oxlint': {
    extends: 'lint:oxlint',
  },
  'format:oxlint': {
    extends: 'format:oxlint',
  },
};

export default tasks;
