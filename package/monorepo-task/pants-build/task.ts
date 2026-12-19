/**
 Package tasks for `@monochromatic-dev/monorepo-task-pants-build`, the
 generator of Pants BUILD files from the repository's mise task files.
 */

import type { PackageTaskFile, } from '../cli/src/types.ts';

export default {
  'build': { extends: 'build', },
  'build:js': { extends: 'build:js', },
  'build:js:node': { extends: 'build:js:node', },
  'lint:types': { extends: 'lint:types', },
  'lint:oxlint': { extends: 'lint:oxlint', },
  'format:oxlint': { extends: 'format:oxlint', },
  'test:unit': {
    extends: 'test:unit',
    depends: ['build',],
  },
  'write:builds': {
    description: 'Write or refresh Pants BUILD files for every package and the root',
    run: 'node src/generate.ts --all --write',
  },
  'write:root-builds': {
    description: 'Write the root BUILD file and sandbox-deps.json without writing package BUILD files',
    run: 'node src/generate.ts --write --root-only',
  },
  'write:root-build': {
    description: 'Write the root BUILD file without writing package BUILD files or sandbox-deps.json',
    run: 'node src/generate.ts --write --root-build-only',
  },
  'write:sandbox-deps': {
    description: 'Write sandbox-deps.json for the installed pnpm store entries without writing BUILD files',
    run: 'node src/generate.ts --write --sandbox-deps-only',
  },
  'check:builds': {
    description: 'Compare the Pants BUILD files with what the generator writes and fail naming each differing file',
    run: 'node src/generate.ts --all --check',
  },
  'compare:runners': {
    description: 'Compare every generator task for one package or the root through task-run and Pants in fresh copies',
    run: 'node src/generate.ts compare',
  },
} satisfies PackageTaskFile;
