/**
 Package tasks for `@monochromatic-dev/config-pnpr`, replacing the
 `mise.toml` tasks CI ran through `mise run` with node-native definitions for
 `@monochromatic-dev/monorepo-task-cli`.
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';

import type { PackageTaskFile, TaskFunction, } from '../../monorepo-task/cli/src/types.ts';

/**
 Run a package script through the Node command on `PATH` without a shell wrapper,
 so task-run and Pants start the same command for the probe.

 @param script - Package-relative script path

 @param args - Script arguments

 @returns Task body starting that command
 */
function nodeScriptStep(script: string, args: readonly string[],): TaskFunction {
  return async function runNodeScript({ cwd, env, },): Promise<void> {
    const child = spawn(
      'node',
      [
        script,
        ...args,
      ],
      {
        cwd,
        env: { ...env, },
        stdio: 'inherit',
      },
    );
    const [code, signal,] = await once(
      child,
      'exit',
    );
    if (code !== 0) {
      throw new Error(`${script} exited with ${sequenceText(code, signal,)}`,);
    }
  };
}

/**
 Render how a child process ended for an error message.

 @param code - Exit status, or null when a signal ended it

 @param signal - Signal name, or null when it exited

 @returns exit or signal text
 */
function sequenceText(code: number | null, signal: NodeJS.Signals | null,): string {
  if (code !== null) {
    return `status ${String(code,)}`;
  }
  return signal === null ? 'no status' : `signal ${signal}`;
}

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
    run: nodeScriptStep('src/publish-missing-versions.ts', [],),
  },
  'publish:dry-run': {
    description: 'Show which pnpr versions a publish would send',
    run: nodeScriptStep('src/publish-missing-versions.ts', ['--dry-run',],),
  },
} satisfies PackageTaskFile;
