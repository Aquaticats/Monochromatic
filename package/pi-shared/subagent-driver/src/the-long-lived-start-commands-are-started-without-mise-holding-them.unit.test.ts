/**
 The long-lived start commands are started with `node <entry>` directly, with the `PATH` the environment launcher computed, rather
 than through a task runner that stays as a parent for the whole life of the command it started (issue 6991).

 The check reads the package's own README, where the command line a unit runs is written, so the documented start cannot go back to
 a task runner that holds the run.

 @module
 */

import { readFile, } from 'node:fs/promises';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 The package's README, whose unit command line is read.
 */
const README = new URL('../README.md', import.meta.url,);

await describe({
  name: 'long-lived start commands leave no task runner holding them',
  children: [
    it({
      name: 'the unit command line of the held-batches pass starts its command through node directly, not through a task runner',
      fn: async () => {
        /**
         The README's text.
         */
        const shown = await readFile(README, 'utf8',);
        /**
         The systemd-run block that starts the pass unit.
         */
        const block = shown.split('```sh\n',)
          .find(function holdsThePass(text,) {
            return text.includes('--unit=start-held-batches-at-the-writers-pace',);
          },);
        expect(block,).toBeDefined();
        expect(block,).toContain('node /home/user/Monochromatic/package/pi-shared/subagent-driver/dist/final/node/start-held-batches-at-the-writers-pace.mjs --',);
        expect(block,).not.toContain('pants --no-pantsd export-codegen //package/pi-shared/subagent-driver:start-held-batches-at-the-writers-pace',);
      },
    },),
    it({
      name: 'the README says a long-lived start is started with node directly, not through its Pants target',
      fn: async () => {
        /**
         The README's prose on one line, so a sentence matches wherever the repository's line-break rule wraps it.
         */
        const shown = (await readFile(README, 'utf8',)).replaceAll('\n', ' ',);
        expect(shown,).toContain('A start that runs for the whole life of a run is started with `node <entry>` directly, with the `PATH` the environment',);
        expect(shown,).toContain('a task runner that waits for its child stays as a parent for the whole life of the command it started (issue 6991),',);
      },
    },),
  ],
},);
