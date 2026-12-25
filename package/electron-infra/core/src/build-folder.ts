/**
 Where the build steps of an Electron app package write.

 The whole-app build (`build-app-beside-dist.ts`) sets `ELECTRON_BUILD_FOLDER` to a folder of its own beside `dist/`
 and moves the result in when every step has succeeded. A step run by itself writes into `dist/`.

 @module
 */

/**
 Name of the environment variable that says where this run's build steps write.
 */
export const ELECTRON_BUILD_FOLDER_VARIABLE = 'ELECTRON_BUILD_FOLDER';

/**
 Folder this process's build steps write into.
 */
export const ELECTRON_BUILD_FOLDER: string = process.env[ELECTRON_BUILD_FOLDER_VARIABLE] ?? 'dist';
