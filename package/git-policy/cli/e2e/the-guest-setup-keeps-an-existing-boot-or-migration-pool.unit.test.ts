/**
 The boot pool shares its image folder with the migration backup.
 Check that a setup command never clears either fixture to make room for a new run.
 The live check also repeats both steps and compares pool, snapshot, worktree and configuration identities.
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region Pool creation must leave an occupied guest intact

/**
 Both drivers send their own creation commands to the guest.
 */
const creators = [
  'layout.ts',
  'migration.ts',
] as const;

await describe({
  name: 'a new guest fixture leaves existing pools and files alone',
  children: creators.map(function checkCreator(file,) {
    return it({
      name: `${file} creates its pool without destroying a pool or recursively clearing a path`,
      fn: async () => {
        /**
         Read the driver itself so removing a command from just one arm still fails.
         */
        const source: string = await readFile(
          join(
            import.meta.dirname,
            'step-19-guest-arms',
            file,
          ),
          'utf8',
        );
        expect(source,).toContain('zpool create ',);
        expect(source,).not.toContain('zpool destroy ',);
        expect(source,).not.toContain('rm --recursive',);
      },
    },);
  },),
},);

//endregion Pool creation must leave an occupied guest intact
