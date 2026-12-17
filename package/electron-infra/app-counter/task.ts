/**
 CI build tasks for `@monochromatic-dev/electron-infra-app-counter`.
 */

import type { PackageTaskFile, } from '../../monorepo-task/cli/src/types.ts';

export default {
  'build': {
    description: 'Build the no-Vite ESM Electron app stage',
    depends: [
      'build:clean',
      'build:js:main',
      'build:ts:app',
      'build:ts:tools',
      'build:stage',
    ],
  },
  'build:clean': {
    description: 'Remove generated app, tool, and distribution outputs',
    run: {
      shell: 'node --input-type=module-typescript -e',
      run: "const { rmSync } = await import('node:fs')\nfor (const path of ['dist/app', 'dist/tools', 'dist/distribution']) {\n  rmSync(path, { recursive: true, force: true, })\n}",
    },
  },
  'build:js:main': {
    description: 'Bundle Electron main process to self-contained ESM',
    run: 'rolldown --configLoader native --config rolldown.main.config.ts',
  },
  'build:ts:app': {
    description: 'Compile shared counter and renderer TypeScript to browser ESM',
    run: 'tsrs --project tsconfig.build.json',
  },
  'build:ts:tools': {
    description: 'Bundle build, distribution, and Wayland test tools',
    run: 'rolldown --configLoader native --config rolldown.tools.config.ts',
  },
  'build:stage': {
    description: 'Copy static assets and write the staged app package manifest',
    run: 'node dist/tools/build-stage.mjs',
  },
} satisfies PackageTaskFile;
