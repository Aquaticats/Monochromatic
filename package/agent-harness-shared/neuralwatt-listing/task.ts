/**
 Package tasks for `@monochromatic-dev/agent-harness-shared-neuralwatt-listing`,
 mirroring this package's `mise.toml` tasks as node-native definitions for
 `@monochromatic-dev/monorepo-task-cli`.

 CI reads only this file, so `build` has to be declared here for `pnpr-publish` to
 build the package before packing it (`doc/decision/mise-free-ci`).

 The listing recording is generated at build and Git ignores it, so every CI
 task that reads or bundles it names the generating task in its `depends`. A
 build step without the recording fails with one line naming that task, never a
 resolved-import trace: `check:listing-recording` runs before the bundler and
 before the type check, and `build:js:node` runs the generator first.
 */

import type { PackageTaskFile, } from '../../monorepo-task/cli/src/types.ts';

/**
 Fails with one line naming the task that writes the recording, unless this
 checkout already has it.
 */
const CHECK_RECORDING = {
  shell: 'node --input-type=module-typescript -e',
  run: [
    'const { existsSync } = await import(\'node:fs\')',
    'if (!existsSync(\'src/generated/neuralwatt-listing-recording.ts\')) {',
    // The one line a checkout without the recording is refused with: it names
    // the task that writes it, and nothing else.
    '  console.error(`This checkout has no Neuralwatt listing recording: it is generated at build and Git ignores it. Run the task //package/agent-harness-shared/neuralwatt-listing:generate:listing-recording (the build runs it) to write it.`)',
    '  process.exitCode = 1',
    '}',
  ].join('\n'),
};

export default {
  'build': { extends: 'build', },
  'build:js': { extends: 'build:js', },
  'build:js:node': {
    extends: 'build:js:node',
    depends: ['generate:listing-recording'],
  },
  'watch:build': { extends: 'watch:build', },
  'watch:build:js': { extends: 'watch:build:js', },
  'watch:build:js:node': {
    extends: 'watch:build:js:node',
    depends: ['generate:listing-recording'],
  },
  'lint': { extends: 'lint', },
  'lint:types': {
    extends: 'lint:types',
    depends: ['generate:listing-recording'],
  },
  'lint:oxlint': {
    extends: 'lint:oxlint',
    depends: ['generate:listing-recording'],
  },
  'format:oxlint': {
    extends: 'format:oxlint',
    depends: ['generate:listing-recording'],
  },
  'test:unit': {
    extends: 'test:unit',
    depends: ['build'],
  },
  'buildAndTest': {
    description: 'Build the Node bundle, then run unit tests against the built artifact',
    depends: [
      'build',
      'test:unit',
    ],
  },
  'generate:listing-recording': {
    description: 'Read the live Neuralwatt listing and write the recording modules the build bundles; Git ignores them',
    run: 'node src/listing-recording-writer.ts',
  },
  'check:listing-recording': {
    description: 'Fail with one line that names the task writing the recording, when this checkout has none',
    run: CHECK_RECORDING,
  },
} satisfies PackageTaskFile;
