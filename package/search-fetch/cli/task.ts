/**
 Package tasks for `@monochromatic-dev/search-fetch-cli`, replacing the
 `mise.toml` tasks CI ran through `mise run` with node-native definitions for
 `@monochromatic-dev/monorepo-task-cli`.
 */

import type { PackageTaskFile, } from '../../monorepo-task/cli/src/types.ts';

export default {
  'build': { extends: 'build', },
  'build:js': { extends: 'build:js', },
  'build:js:node': { extends: 'build:js:node', },
  'watch:build': { extends: 'watch:build', },
  'watch:build:js': { extends: 'watch:build:js', },
  'watch:build:js:node': { extends: 'watch:build:js:node', },
  'lint': { extends: 'lint', },
  'lint:types': { extends: 'lint:types', },
  'buildAndLint:types': { extends: 'buildAndLint:types', },
  'lint:oxlint': {
    extends: 'lint:oxlint',
    depends: ['build:js:node'],
  },
  'format:oxlint': {
    extends: 'format:oxlint',
    depends: ['build:js:node'],
  },
  'test:unit': {
    extends: 'test:unit',
    depends: ['build:js:node'],
  },
  'buildAndTest': {
    description: 'Build the node search-fetch CLI bin, then run unit tests against the built artifact',
    depends: [
      'build',
      'test:unit',
    ],
  },
} satisfies PackageTaskFile;
