/**
 Stages static files and package metadata for the Electron app directory.
 
 @example
 ```ts
 await stageFileManagerApp();
 ```
 */

import { cp, } from 'node:fs/promises';
import { join, } from 'node:path';

import { ELECTRON_BUILD_FOLDER, } from '@monochromatic-dev/electron-infra-core/ts/build-folder.ts';
import { stageElectronApp, } from '@monochromatic-dev/electron-infra-core/ts/stage.ts';

/**
 Stages this package's no-Vite Electron app output.
 
 @example
 ```ts
 await stageFileManagerApp();
 ```
 */
async function stageFileManagerApp(): Promise<void> {
  /**
   `dist/`, or the folder a whole-app build collects in.
   */
  const built = join(
    process.cwd(),
    ELECTRON_BUILD_FOLDER,
  );
  await stageElectronApp({
    packageRoot: process.cwd(),
    appOutDir: join(
      built,
      'app',
    ),
    staticAssets: [
      'index.html',
      'styles.css',
    ],
  },);

  // The preload bundle builds into its own preload folder; staging assembles the app folder.
  await cp(
    join(
      built,
      'preload',
      'preload.cjs',
    ),
    join(
      built,
      'app',
      'preload.cjs',
    ),
  );
}

await stageFileManagerApp();
