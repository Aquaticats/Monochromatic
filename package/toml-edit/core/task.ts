/**
 Package tasks for `@monochromatic-dev/toml-edit-core`, replacing the
 `mise.toml` tasks CI ran through `mise run` with node-native definitions for
 `@monochromatic-dev/monorepo-task-cli`.
 */

import type { PackageTaskFile, } from '../../monorepo-task/cli/src/types.ts';

export default {
  'build': { extends: 'build', },
  'build:js': { extends: 'build:js', },
  'build:js:browser': { extends: 'build:js:browser', },
  'build:js:node': { extends: 'build:js:node', },
  'watch:build': { extends: 'watch:build', },
  'watch:build:js': { extends: 'watch:build:js', },
  'watch:build:js:browser': { extends: 'watch:build:js:browser', },
  'watch:build:js:node': { extends: 'watch:build:js:node', },
  'lint': { extends: 'lint', },
  'lint:oxlint': { extends: 'lint:oxlint', },
  'format:oxlint': { extends: 'format:oxlint', },
  'lint:types': { extends: 'lint:types', },
  'test:unit': { extends: 'test:unit', },
  'buildAndTest': {
    description: 'Build the neutral bundle, then run unit tests against the built dist',
    depends: [
      'build',
      'test:unit',
    ],
  },
  'test:mutation': {
    description: 'Run container-isolated mutation testing against the full toml-edit unit suite',
    usage: 'arg "[args]" var=#true help="Optional mutation-test flags and package-relative source files"',
    run: {
      shell: 'node --input-type=module-typescript -e',
      run: `
const args = parseUsageArgs(process.env.usage_args ?? '')
runWorkspaceNode('package/mutation-test/cli', 'cli', ['--package', 'package/toml-edit/core', '--full-suite', ...args])
`,
    },
  },
} satisfies PackageTaskFile;
