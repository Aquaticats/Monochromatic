/**
 Discovery over this repository finds every scenario Git tracks, though it lists
 only the folders down to a package's.

 @module
 */

import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { listFilesWithGit, } from '@monochromatic-dev/test-harness-core/ts/list-files-with-git.ts';

import { discoverRecordingPackages, } from '../dist/final/node/index.mjs';

/**
 Absolute path of the repository's top folder.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

await describe({
  name: discoverRecordingPackages.name,
  children: [
    it({
      name: 'finds every tracked scenario of the repository, at whatever depth its package stands',
      fn: async () => {
        /**
         Scenarios discovery finds.
         */
        const found = new Set((await discoverRecordingPackages({ repositoryRoot: REPOSITORY_ROOT, },))
          .flatMap(function scenarios(held,) {
            return held.scenarioPaths;
          },),);
        /**
         Every scenario Git tracks below `package/`, however deep.
         */
        const tracked = await listFilesWithGit({
          repositoryRoot: REPOSITORY_ROOT,
          filesAskedFor: 'tracked',
          pathspecs: [':(glob)package/**/asset/readme/**/*.scenario.ts',],
        },);
        expect(tracked.length,).toBeGreaterThan(0,);
        expect(tracked.filter(function isMissed(path,): boolean {
          return !found.has(path,);
        },),).toEqual([],);
      },
    },),
  ],
},);
