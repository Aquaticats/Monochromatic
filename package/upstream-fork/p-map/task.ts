/**
 Package tasks for `@monochromatic-dev/upstream-fork-p-map`, replacing the
 `mise.toml` tasks CI ran through `mise run` with node-native definitions for
 `@monochromatic-dev/monorepo-task-cli`.
 */

import type { PackageTaskFile, } from '../../monorepo-task/cli/src/types.ts';

export default {
  'build': { extends: 'build', },
  'build:js': { extends: 'build:js', },
  'build:js:browser': { extends: 'build:js:browser', },
  'watch:build': { extends: 'watch:build', },
  'watch:build:js': { extends: 'watch:build:js', },
  'watch:build:js:browser': { extends: 'watch:build:js:browser', },
  'lint': { extends: 'lint', },
  'lint:oxlint': {
    extends: 'lint:oxlint',
    depends: ['build:js:browser'],
  },
  'format:oxlint': {
    extends: 'format:oxlint',
    depends: ['build:js:browser'],
  },
  'lint:types': { extends: 'lint:types', },
  'buildAndLint:types': { extends: 'buildAndLint:types', },
  'test:unit': {
    extends: 'test:unit',
    depends: ['build:js:browser'],
  },
  'buildAndTest': {
    description: 'Build the neutral bundle, then run every *.unit.test.ts against the built dist',
    depends: [
      'build',
      'test:unit',
    ],
  },
  'test:mutation': {
    description: 'Run container-isolated oxc mutation tests over this package',
    usage: 'arg "[args]" var=#true help="Optional mutation-test flags and package-relative source files"',
    dir: '../../..',
    run: {
      shell: 'node --input-type=module-typescript -e',
      run: `
const args = parseUsageArgs(process.env.usage_args ?? '')
runWorkspaceNode('package/mutation-test/cli', 'cli', ['--package', 'package/upstream-fork/p-map', '--report', 'package/upstream-fork/p-map/dist/mutation-report.json', ...args])
`,
    },
  },
} satisfies PackageTaskFile;
