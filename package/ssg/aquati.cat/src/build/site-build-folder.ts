/**
 Where the site's build steps write.

 The whole-site build (`build-the-site.ts`) sets `SITE_BUILD_FOLDER` to a folder of its own beside `dist/` and moves
 the result in when every step has succeeded, so `dist/` is never emptied. A step run by itself writes into `dist/`.

 @module
 */

/**
 The built site, as it is uploaded and served.
 */
export const SITE_FOLDER = 'dist';

/**
 Name of the environment variable that says where this run's build steps write.
 */
export const SITE_BUILD_FOLDER_VARIABLE = 'SITE_BUILD_FOLDER';

/**
 Folder this process's build steps write into.
 */
export const SITE_BUILD_FOLDER: string = process.env[SITE_BUILD_FOLDER_VARIABLE] ?? SITE_FOLDER;
