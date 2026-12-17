/**
 CI build tasks for `@monochromatic-dev/file-manager-variant-electron`.
 */

import type { PackageTaskFile, } from '../../monorepo-task/cli/src/types.ts';

export default {
  'build': {
    description: 'Build the no-Vite ESM Electron app stage',
    depends: [
      'build:clean',
      'build:js:main',
      'build:js:preload',
      'build:ts:app',
      'build:ts:main',
      'build:ts:tools',
      'build:stage',
    ],
  },
  'build:clean': {
    description: 'Remove generated app and tool outputs',
    run: {
      shell: 'node --input-type=module-typescript -e',
      run: "const { rmSync } = await import('node:fs')\nfor (const path of ['dist/app', 'dist/main', 'dist/preload', 'dist/tools']) {\n  rmSync(path, { recursive: true, force: true, })\n}",
    },
  },
  'build:js:main': {
    description: 'Bundle Electron main process to self-contained ESM',
    run: 'rolldown --configLoader native --config rolldown.main.config.ts',
  },
  'build:js:preload': {
    description: 'Bundle the sandboxed preload script to CommonJS',
    run: 'rolldown --configLoader native --config rolldown.preload.config.ts',
  },
  'build:ts:app': {
    description: 'Compile renderer-side TypeScript to browser ESM',
    run: 'tsrs --project tsconfig.build.json',
  },
  'build:ts:main': {
    description: 'Compile main-process modules to Node ESM the unit tests import',
    run: 'tsrs --project tsconfig.main.json',
  },
  'build:ts:tools': {
    description: 'Bundle build and Wayland test tools',
    run: 'rolldown --configLoader native --config rolldown.tools.config.ts',
  },
  'build:stage': {
    description: 'Copy static assets and write the staged app package manifest',
    run: 'node dist/tools/build-stage.mjs',
  },
} satisfies PackageTaskFile;
