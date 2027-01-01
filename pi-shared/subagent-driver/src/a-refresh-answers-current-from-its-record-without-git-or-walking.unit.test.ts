/**
 The refresh answers current from the commit in the checkout's Git files and the record's built-file stamps, without starting Git or
 walking the package folders, when nothing changed.

 @module
 */

import {
  mkdir,
  stat,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { bringTheBuiltFilesOfThePiPluginsUpToDate, } from '../dist/final/node/index.mjs';

/**
 A commit the fixture stands at.
 */
const HEAD = 'a'.repeat(40,);

await describe({
  name: 'a refresh whose record names the checkout commit and whose built-file stamps match',
  children: [
    it({
      name: 'asks neither Git nor the package folders and answers current',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'pi-plugin-cheap-question-', },);
        await mkdir(
          join(folder.path, '.git', 'refs', 'heads',),
          { recursive: true, },
        );
        await mkdir(
          join(folder.path, '.cache',),
          { recursive: true, },
        );
        await writeFile(
          join(folder.path, '.git', 'HEAD',),
          'ref: refs/heads/main\n',
          'utf8',
        );
        await writeFile(
          join(folder.path, '.git', 'refs', 'heads', 'main',),
          `${HEAD}\n`,
          'utf8',
        );
        /**
         The built file the record stamps.
         */
        const builtFile = join(
          folder.path,
          'package',
          'pi-plugin',
          'x',
          'dist',
          'final',
          'node',
          'index.mjs',
        );
        await mkdir(
          join(builtFile, '..',),
          { recursive: true, },
        );
        await writeFile(
          builtFile,
          'built\n',
          'utf8',
        );
        /**
         The built file's metadata.
         */
        const found = await stat(
          builtFile,
          { bigint: true, },
        );
        /**
         The plugin folder name the record keys on.
         */
        const plugin = 'package/pi-plugin/x';
        await writeFile(
          join(folder.path, '.cache', 'pi-plugin-built-files.json',),
          JSON.stringify({
            head: HEAD,
            refreshedAt: new Date().toISOString(),
            files: { [plugin]: 'b'.repeat(64,), },
            stamps: {
              [plugin]: `package/pi-plugin/x/dist/final/node/index.mjs\t${String(found.size,)}\t${String(found.mtimeNs,)}\t${String(found.ino,)}`,
            },
          },),
          'utf8',
        );
        /**
         How many machine commands the refresh asked for.
         */
        let commands = 0;
        /**
         What the refresh answered.
         */
        const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
          mainCheckout: folder.path,
          run: async function neverAsked() {
            commands += 1;
            throw new Error('the cheap question asked the machine',);
          },
        },);
        expect(commands,).toBe(0,);
        expect(refresh.current,).toBe(true,);
        expect(refresh.lines,).toStrictEqual([],);
        expect(refresh.head,).toBe(HEAD,);
      },
    },),
  ],
},);
