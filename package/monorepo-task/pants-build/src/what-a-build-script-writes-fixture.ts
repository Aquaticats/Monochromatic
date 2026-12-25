/**
 What the scripts that build steps run write, where the script's name or text says so.

 @module
 */

/**
 What a build step's script writes, where it is less than its package's whole `dist`. A script is named by its first
 argument; an inline script by its target's address. A build step this does not name is taken to write all of `dist`, so a
 new kind of build step is over-reported and never missed.
 */
export const SCRIPT_FOLDERS: ReadonlyMap<string, readonly string[]> = new Map<string, readonly string[]>([
  [
    // The whole-site build of `package/ssg/aquati.cat`: its bundles, and the pages and assets around them.
    'src/build/build-the-site.ts',
    [
      'dist',
      'dist/client',
      'dist/final/node',
    ],
  ],
  [
    'bin/build-rust-library.ts',
    ['dist/native',],
  ],
  [
    'dist/tools/build-stage.mjs',
    ['dist/app',],
  ],
  // Builds a container image and writes no file of the checkout.
  [
    'src/build-image.ts',
    [],
  ],
  [
    'package/done/variant-postcss:build.css',
    ['dist/css',],
  ],
  [
    'package/done/variant-postcss:_build.js_step_0',
    ['dist/css',],
  ],
],);

/**
 Script by which an Electron app package builds its whole app beside `dist/`, naming the folders it replaces.
 */
export const WHOLE_APP_BUILD = 'src/build-the-app.ts';

/**
 The folders of `dist/` a whole-app build says it replaces.

 @param text - the script's text

 @param path - its path, to name it when it lists none

 @returns folder names under `dist/`

 @throws Error when the script lists no folders

 @example
 ```ts
 foldersAWholeAppBuildReplaces({ text: "ownedFolders: ['app',],", path: 'package/a/b/src/build-the-app.ts', },); // ['app']
 ```
 */
export function foldersAWholeAppBuildReplaces({
  text,
  path,
}: {
  readonly text: string;
  readonly path: string;
},): readonly string[] {
  /**
   The script's text from the list on.
   */
  const [, listed,] = text.split('ownedFolders: [',);
  if (listed === undefined) throw new Error(`${path} does not list the folders it replaces`,);
  return listed.slice(
    0,
    listed.indexOf(']',),
  )
    .split(',',)
    .map(function unquoted(quoted,) {
      return quoted.trim()
        .slice(
        1,
        -1,
        );
    },)
    .filter(function isNamed(folder,) {
      return folder !== '';
    },);
}
