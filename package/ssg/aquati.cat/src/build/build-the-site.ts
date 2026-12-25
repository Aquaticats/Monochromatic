/**
 Builds the whole site without ever emptying `dist/`.

 Every step writes into a folder of this run's own beside `dist/`: the browser bundle, the library bundle, the pages
 and assets, fingerprinting with the search index, and compression. When all have succeeded, each file is renamed into
 `dist/`, pages after the files they name, and what this build did not make is removed. So a file both the last build
 and this one make is there at every instant, a build that fails leaves the last site as it was, and two builds of one
 checkout can run at once.

 Run via `pants --no-pantsd export-codegen //package/ssg/aquati.cat:build` or `node src/build/build-the-site.ts` from
 the package folder, with `rolldown` and `pagefind` on `PATH`.

 @module
 */

import { buildBesideAndMoveIn, } from '@monochromatic-dev/config-rolldown/build-beside-and-move-in.ts';
import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';
import spawn from 'nano-spawn';

import {
  SITE_BUILD_FOLDER_VARIABLE,
  SITE_FOLDER,
} from './site-build-folder.ts';

/**
 Tagged logger for the whole-site build.
 */
const l = tagged({
  tag: 'build-the-site',
  l: logger,
},);

/**
 One program the build runs, with its arguments.
 */
type Step = {
  readonly command: string;
  readonly args: readonly string[];
};

/**
 Arguments that make Rolldown build one configuration of this package.

 @param config - configuration file

 @returns the step
 */
function bundle(config: string,): Step {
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
 The script of this package that one step runs, with the Node that runs this one.

 @param script - script, from the package folder

 @returns the step
 */
function script(path: string,): Step {
  return {
    command: process.execPath,
    args: [path,],
  };
}

/**
 The build's steps, each needing what the ones before it wrote.
 */
const STEPS: readonly Step[] = [
  bundle('rolldown.client.config.ts',),
  bundle('rolldown.node.config.ts',),
  script('src/build.ts',),
  script('src/build/postprocess.ts',),
  script('src/build/compress.ts',),
];

await buildBesideAndMoveIn({
  finalFolder: SITE_FOLDER,
  build: async function runEveryStep(folder: string,): Promise<void> {
    l.info(`building into ${folder}`,);
    for (const {
      command,
      args,
    } of STEPS) {
      // oxlint-disable-next-line no-await-in-loop -- each step reads what the one before it wrote
      await spawn(
        command,
        args,
        {
          stdio: 'inherit',
          env: { [SITE_BUILD_FOLDER_VARIABLE]: folder, },
        },
      );
    }
  },
  // A page is moved after the files it names.
  movedLast: function isPage(name: string,): boolean {
    return name.endsWith('.html',);
  },
},);

l.info(`${SITE_FOLDER}/ holds the new site`,);
