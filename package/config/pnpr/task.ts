/**
 Package tasks for `@monochromatic-dev/config-pnpr`, replacing the
 `mise.toml` tasks CI ran through `mise run` with node-native definitions for
 `@monochromatic-dev/monorepo-task-cli`.
 */

import type { PackageTaskFile, } from '../../monorepo-task/cli/src/types.ts';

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
    run: 'node src/publish-missing-versions.ts',
  },
  'publish:dry-run': {
    description: 'Show which pnpr versions a publish would send',
    run: 'node src/publish-missing-versions.ts --dry-run',
  },
  'build:image': {
    description: 'Build the pnpr container image with podman under bounded resources',
    env: { TMPDIR: '/dev/shm', },
    run: {
      shell: 'node --input-type=module-typescript -e',
      run: `
const { execFileSync } = await import('node:child_process');
const { resolve } = await import('node:path');
const { pathToFileURL } = await import('node:url');
const { pnprImageBuildArguments: imageBuildLimitArguments } = await import(pathToFileURL(resolve(process.cwd(), 'src/container-arguments.ts')).href);
execFileSync('podman', ['build', ...imageBuildLimitArguments(), '--tag', 'localhost/config-pnpr:dev', '--file', 'Containerfile', '.'], { stdio: 'inherit' });
`,
    },
  },
  'start:image': {
    description: 'Run the pnpr container image under bounded resources',
    depends: ['build:image',],
    run: {
      shell: 'node --input-type=module-typescript -e',
      run: `
const { execFileSync } = await import('node:child_process');
const { resolve } = await import('node:path');
const { pathToFileURL } = await import('node:url');
const { pnprContainerLimitArguments: containerLimitArguments } = await import(pathToFileURL(resolve(process.cwd(), 'src/container-arguments.ts')).href);
execFileSync('podman', ['run', '--rm', '--init', '--name', 'config-pnpr', ...containerLimitArguments(), '--publish', '127.0.0.1:17677:7677', '--env', 'PNPR_SECRET=local-throwaway-secret-0123456789abcdef', '--env', 'PNPR_PUBLIC_URL=http://127.0.0.1:17677', 'localhost/config-pnpr:dev'], { stdio: 'inherit' });
`,
    },
  },
} satisfies PackageTaskFile;
