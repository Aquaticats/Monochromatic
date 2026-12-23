/**
 Child process for `reactos-template-choice.unit.test.ts`: chooses a ReactOS
 template against the build sources its arguments name and prints the outcome as
 one line of JSON. The images folder is read from `XDG_CACHE_HOME`, which the
 test points at a throwaway folder, so it runs as its own process. The answer's
 line starts with `CHOICE `, because mvm's own log lines share standard output.

 The third argument says what a bake does: `real` bakes (no test reaches it),
 `first-fails` fails the first bake and writes a template for the next, and
 `all-fail` fails every bake.

 @module
 */

import {
  readdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  CACHE_DIR,
  IMAGES_DIR,
  NO_PICTURE,
  REACTOS_IMAGE,
  ReactosBakeError,
  type ReactosBuild,
  reactosTemplateForCreate,
  VMS_DIR,
} from '../dist/final/node/index.mjs';
import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';

/**
 The stand-in's two addresses, and what a bake does, as the test passes them.
 */
/**
 Disposable home this child was started with.
 */
const { HOME: home, } = process.env;
if (home === undefined)
  throw new Error('the ReactOS template choice fixture needs HOME set to its disposable home',);
assertMvmFoldersInsideHome({
  home,
  mvmFolders: {
    CACHE_DIR,
    IMAGES_DIR,
    VMS_DIR,
  },
});

/**
 The stand-in's two addresses, and what a bake does, as the test passes them.
 */
const [masterCommitsUrl = '', buildServiceUrl = '', bakeMode = 'real',] = process.argv
  .slice(2,);

/**
 How many bakes were asked for so far.
 */
const bakes = { count: 0, };

/**
 A bake that fails as the mode says, without starting a machine.

 @returns the template written
 */
async function standInBake({ build, }: { readonly build: ReactosBuild; },): Promise<string> {
  bakes.count += 1;
  if ((bakeMode === 'all-fail') || ((bakeMode === 'first-fails') && (bakes.count === 1))) {
    throw new ReactosBakeError({
      build,
      cause: new Error('the install did not finish',),
      picturePath: NO_PICTURE,
      stage: 'install',
    },);
  }
  /**
   Where the stand-in writes the build's template.
   */
  const path = join(
    IMAGES_DIR,
    `${REACTOS_IMAGE.templateFilePrefix}${build.id}.qcow2`,
  );
  await writeFile(
    path,
    'baked by the stand-in',
  );
  return path;
}

try {
  /**
   The template the create would use, and the notes it would print.
   */
  const choice = await reactosTemplateForCreate({
    ...((bakeMode === 'real') ? {} : { bake: standInBake, }),
    sources: {
      bootcdFolderUrl: 'http://127.0.0.1:9/bootcd/',
      buildServiceUrl,
      masterCommitsUrl,
    },
    spec: REACTOS_IMAGE,
  },);
  console.log(`CHOICE ${JSON.stringify({
    files: await readdir(IMAGES_DIR,),
    notes: choice.notes,
    templatePath: choice.templatePath,
  },)}`,);
}
catch (error) {
  console.log(`CHOICE ${JSON.stringify({
    error: String(error,),
    files: await readdir(IMAGES_DIR,),
  },)}`,);
}
