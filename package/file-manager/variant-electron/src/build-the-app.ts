/**
 Builds the whole file manager without ever emptying a folder of its `dist/`: every step writes into a folder of this run's
 own beside `dist/`, and the result is moved in when all have succeeded
 (`@monochromatic-dev/electron-infra-core/ts/build-app-beside-dist.ts`).

 Run via `pants --no-pantsd export-codegen //package/file-manager/variant-electron:build`, or `node src/build-the-app.ts` from the package folder
 with `rolldown` and `tsrs` on `PATH`.

 @module
 */

import { join, } from 'node:path';

import {
  buildAppBesideDist,
  type BuildStep,
} from '@monochromatic-dev/electron-infra-core/ts/build-app-beside-dist.ts';

/**
 Arguments that make Rolldown build one configuration of this package.

 @param config - configuration file

 @returns the step
 */
function bundle(config: string,): BuildStep {
  return {
    command: 'rolldown',
    args: [
      '--configLoader',
      'native',
      '--config',
      config,
    ],
  };
}

/**
 Compile one TypeScript project into a folder.

 @param project - project file

 @param outDir - folder it writes, in place of the one the project names

 @returns the step
 */
function compile({
  project,
  outDir,
}: {
  readonly project: string;
  readonly outDir: string;
},): BuildStep {
  return {
    command: 'tsrs',
    args: [
      '--project',
      project,
      '--outDir',
      outDir,
    ],
  };
}

await buildAppBesideDist({
  ownedFolders: [
    'app',
    'main',
    'preload',
    'tools',
  ],
  steps: function inOrder(folder: string,): readonly BuildStep[] {
    return [
      bundle('rolldown.main.config.ts',),
      bundle('rolldown.preload.config.ts',),
      compile({
        project: 'tsconfig.build.json',
        outDir: join(
          folder,
          'app',
        ),
      },),
      compile({
        project: 'tsconfig.main.json',
        outDir: join(
          folder,
          'main',
        ),
      },),
      bundle('rolldown.tools.config.ts',),
      // The tool the steps above built assembles the app folder.
      {
        command: process.execPath,
        args: [join(
          folder,
          'tools',
          'build-stage.mjs',
        ),],
      },
    ];
  },
},);
