/**
 Package tasks for `@monochromatic-dev/agent-harness-shared-qwen-token-plan-individual-listing`,
 mirroring this package's `mise.toml` tasks as node-native definitions for
 `@monochromatic-dev/monorepo-task-cli`.

 CI reads only this file, so `build` has to be declared here for `pnpr-publish` to
 build the package before packing it (`doc/decision/mise-free-ci.md`). The build
 step that writes `src/generated/pi-owned-model-facts.ts` from the installed Pi
 is declared here beside the bundle it feeds, because a CI build of this package
 needs the generated file exactly as a local one does.
 `refresh-snapshot` stays in `mise.toml` alone: it fetches the live listing and
 the models.dev slice, so no CI path runs it.
 */

import type { PackageTaskFile, } from '../../monorepo-task/cli/src/types.ts';

export default {
  'build': {
    description: 'Write the generated Pi facts from the installed Pi, then bundle the package',
    depends: [
      '//package/agent-harness-shared/qwen-token-plan-individual-listing:build:generate',
      'build:js',
    ],
  },
  'build:generate': {
    description: 'Write src/generated/pi-owned-model-facts.ts from the installed Pi\'s Qwen catalog and its default window and cap',
    run: 'node src/generate-pi-owned-facts.ts',
  },
  'check:generated': {
    description: 'Fail with one line naming the task that writes the generated facts file when a checkout has never generated it',
    run: 'node src/generate-pi-owned-facts.ts --check',
  },
  'build:js': {
    description: 'Bundle the package once the generated facts file is there',
    depends: [
      '//package/agent-harness-shared/qwen-token-plan-individual-listing:build:generate',
      'check:generated',
    ],
    extends: 'build:js',
  },
  'build:js:node': {
    extends: 'build:js:node',
    depends: ['//package/agent-harness-shared/qwen-token-plan-individual-listing:build:generate',],
  },
  'watch:build': { extends: 'watch:build', },
  'watch:build:js': {
    description: 'Watch the bundle once the generated facts file is there',
    depends: [
      '//package/agent-harness-shared/qwen-token-plan-individual-listing:build:generate',
      'check:generated',
    ],
    extends: 'watch:build:js',
  },
  'watch:build:js:node': {
    extends: 'watch:build:js:node',
    depends: ['//package/agent-harness-shared/qwen-token-plan-individual-listing:build:generate',],
  },
  'lint': { extends: 'lint', },
  'lint:types': {
    description: 'Type check the package, which reads the generated Pi facts its build writes',
    depends: ['lint:types:check',],
  },
  'lint:types:check': {
    extends: 'lint:types',
    depends: ['//package/agent-harness-shared/qwen-token-plan-individual-listing:build:generate',],
  },
  'lint:oxlint': {
    extends: 'lint:oxlint',
    depends: ['//package/agent-harness-shared/qwen-token-plan-individual-listing:build:generate',],
  },
  'format:oxlint': {
    extends: 'format:oxlint',
    depends: ['//package/agent-harness-shared/qwen-token-plan-individual-listing:build:generate',],
  },
  'test:unit': { extends: 'test:unit', },
  'buildAndTest': {
    description: 'Build the Node bundle, then run unit tests against the built artifact',
    depends: [
      'build',
      'test:unit',
    ],
  },
} satisfies PackageTaskFile;
