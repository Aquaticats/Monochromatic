import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core';

import { environmentOfAnImageBuild, } from './image-build-temporary-folder.ts';

/**
 A machine on which only the given folder stands on an overlay file system.

 @param overlay - that folder

 @returns answer for each folder

 @example
 ```ts
 const isOverlay = onlyOverlay('/var/tmp');
 ```
 */
function onlyOverlay(overlay: string,): (folder: string,) => Promise<boolean> {
  return async function isOverlay(folder: string,): Promise<boolean> {
    return await Promise.resolve(folder === overlay,);
  };
}

await describe({
  name: environmentOfAnImageBuild.name,
  children: [
    it({
      name: 'puts the temporary files into memory where the folder of Podman stands on an overlay',
      fn: async () => {
        expect(await environmentOfAnImageBuild({
          environment: { PATH: '/fixture/bin', },
          isOverlay: onlyOverlay('/var/tmp',),
        },),).toEqual({
          PATH: '/fixture/bin',
          TMPDIR: '/dev/shm',
        },);
      },
    },),
    it({
      name: 'asks for the folder TMPDIR names when there is one',
      fn: async () => {
        expect(await environmentOfAnImageBuild({
          environment: { TMPDIR: '/fixture/tmp', },
          isOverlay: onlyOverlay('/fixture/tmp',),
        },),).toEqual({ TMPDIR: '/dev/shm', },);
      },
    },),
    it({
      name: 'leaves the temporary files on the disk of every other machine, where a large layer has room',
      fn: async () => {
        expect(await environmentOfAnImageBuild({
          environment: { PATH: '/fixture/bin', },
          isOverlay: onlyOverlay('/elsewhere',),
        },),).toEqual({ PATH: '/fixture/bin', },);
      },
    },),
  ],
},);
