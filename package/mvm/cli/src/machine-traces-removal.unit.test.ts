/**
 Unit test for the machine traces removal script's place in the recipe digest.

 @module
 */

import { createHash, } from 'node:crypto';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';

import {
  DEV_TOOLS_CACHYOS_PACKAGES,
  DEV_TOOLS_PACKAGES,
  devToolsPinsOf,
  devToolsRecipeOf,
  machineTracesRemovalScript,
  PACMAN_HOOKS_IN_A_CONTAINER_COMMAND,
} from '../dist/final/node/index.mjs';
import { it, } from './fixture.test-limits.ts';

/**
 Workspace root holding the lock the recipe is generated from.
 */
const REPO_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);

await describe({
  name: 'the machine traces removal in the recipe digest',
  children: [
    it({
      name: 'is part of the recipe digest, in both of CachyOS\'s ways of clearing, so a changed removal or container step bakes anew',
      fn: async () => {
        const pins = await devToolsPinsOf({ root: REPO_ROOT, },);
        await Promise.all(([
          {
            cleanup: machineTracesRemovalScript(),
            packages: DEV_TOOLS_PACKAGES,
            system: 'ubuntu',
            ubuntuRelease: '26.04',
          },
          {
            cleanup: [
              machineTracesRemovalScript({ pacmanKeyringMadeBy: 'boot-service', },),
              machineTracesRemovalScript({ pacmanKeyringMadeBy: 'image-build', },),
            ].join('\n',),
            containerImage: { containerImageSteps: PACMAN_HOOKS_IN_A_CONTAINER_COMMAND, },
            packages: DEV_TOOLS_CACHYOS_PACKAGES,
            system: 'cachyos',
          },
        ] as const).map(async function digestCovers(entry,) {
          const { cleanup, packages, system, } = entry;
          const { digest, script, } = await devToolsRecipeOf({ root: REPO_ROOT, system, },);
          expect(
            createHash('sha256',)
              .update(JSON.stringify({
                cleanup,
                ...('containerImage' in entry ? entry.containerImage : {}),
                compiledProgramDeliveryVersion: 1,
                packages,
                pins,
                ...('ubuntuRelease' in entry ? { ubuntuRelease: entry.ubuntuRelease, } : {}),
              },),)
              .update('\n',)
              .update(script.replaceAll(digest, '__MVM_DEV_TOOLS_DIGEST__',),)
              .digest('hex',)
              .slice(0, digest.length,),
          ).toBe(digest,);
        },),);
      },
    },),
  ],
},);
