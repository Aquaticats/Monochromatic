/**
 Package tasks for `@monochromatic-dev/test-harness-core-matrix`, replacing the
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
  'lint': {
    description: 'Type check this package and lint it, each after the build both read',
    depends: [
      'lint:types',
      'lint:oxlint',
    ],
  },
  'lint:oxlint': {
    extends: 'lint:oxlint',
    depends: ['build:js:node',],
  },
  'format:oxlint': {
    extends: 'format:oxlint',
    depends: ['build:js:node',],
  },
  'lint:types': { extends: 'lint:types', },
  'test': {
    description: 'Run matrix self-tests against the built artifact (builds first)',
    depends: ['build',],
    run: [
      'node src/cell-timeout.unit.test.ts',
      'node src/container-limits.unit.test.ts',
      'node src/distro.unit.test.ts',
      'node src/matrix.unit.test.ts',
      'node src/pnpm-store-mount.unit.test.ts',
      'node src/reading-the-lock-file.unit.test.ts',
      'node src/runtime.unit.test.ts',
      'node src/container.unit.test.ts',
      'node src/cachyos-image.unit.test.ts',
      'node src/discover.unit.test.ts',
      'node src/locked-rust-toolchain.unit.test.ts',
      'node src/locked-tool-build-arguments.unit.test.ts',
      'node src/container-image-rebuild-on-changed-inputs.unit.test.ts',
      'node src/function-return-type-annotations.unit.test.ts',
      'node src/raw-console-in-library-sources.unit.test.ts',
      'node src/stderr-forwarded-through-logger.unit.test.ts',
      'node src/the-tasks-that-read-the-built-copy-build-it-first.unit.test.ts',
    ],
  },
} satisfies PackageTaskFile;
