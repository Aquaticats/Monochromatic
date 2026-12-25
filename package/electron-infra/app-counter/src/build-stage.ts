/**
 Stages static files and package metadata for Electron Packager.
 
 @example
 ```ts
 await stageElectronCounterApp();
 ```
 */

import { join, } from 'node:path';

import { ELECTRON_BUILD_FOLDER, } from '@monochromatic-dev/electron-infra-core/ts/build-folder.ts';
import { stageElectronApp, } from '@monochromatic-dev/electron-infra-core/ts/stage.ts';

/**
 Stages this package's no-Vite Electron app output.
 
 @example
 ```ts
 await stageElectronCounterApp();
 ```
 */
async function stageElectronCounterApp(): Promise<void> {
  await stageElectronApp({
    packageRoot: process.cwd(),
    // `dist/app`, or `app` in the folder a whole-app build collects in.
    appOutDir: join(
      process.cwd(),
      ELECTRON_BUILD_FOLDER,
      'app',
    ),
    staticAssets: [
      'index.html',
      'styles.css',
    ],
  },);
}

await stageElectronCounterApp();
