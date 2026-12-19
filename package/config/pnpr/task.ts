/**
 Package tasks for `@monochromatic-dev/config-pnpr`, replacing the
 `mise.toml` tasks CI ran through `mise run` with node-native definitions for
 `@monochromatic-dev/monorepo-task-cli`.
 */

import {
  buildImageNodeScriptStep,
  publishDryRunNodeScriptStep,
  publishNodeScriptStep,
  startImageNodeScriptStep,
} from './src/node-script-task-steps.ts';
import type {
  PackageTaskFile,
} from '../../monorepo-task/cli/src/types.ts';

export default {
  'build': { extends: 'build', },
  'build:js': { extends: 'build:js', },
  'build:js:node': { extends: 'build:js:node', },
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
  'test:unit': {
    extends: 'test:unit',
    depends: ['build',],
  },
  'generate:config': {
    description: 'Write the pnpr config.yaml from the workspace manifests',
    run: 'node --disable-warning=ExperimentalWarning src/generate-config.ts',
  },
  'check:config': {
    description: 'Fail when the pnpr config.yaml differs from the generator',
    run: 'node --disable-warning=ExperimentalWarning src/generate-config.ts --check',
  },
  'inspect:tarballs': {
    description: 'Fail when any packed tarball in NPM_PACK_DIR or RUNNER_TEMP/changeset-pack-* lacks a file its manifest names or still exports ./ts source subpaths',
    run: 'node src/check-packed-tarballs.ts',
  },
  'smoke:tarballs': {
    description: 'Fail when any packed tarball in NPM_PACK_DIR or RUNNER_TEMP/changeset-pack-* cannot be installed and imported or started outside the workspace',
    run: 'node src/smoke-packed-tarballs.ts',
  },
  'publish': {
    description: 'Publish missing pnpr versions',
    run: publishNodeScriptStep,
  },
  'publish:dry-run': {
    description: 'Show which pnpr versions a publish would send',
    run: publishDryRunNodeScriptStep,
  },
  'build:image': {
    description: 'Build the pnpr container image with podman under bounded resources',
    env: { TMPDIR: '/dev/shm', },
    run: buildImageNodeScriptStep,
  },
  'start:image': {
    description: 'Run the pnpr container image under bounded resources',
    depends: ['build:image',],
    run: startImageNodeScriptStep,
  },
} satisfies PackageTaskFile;
