/**
 The long-lived start commands are started with `mise exec -- node <entry>`, so mise exec becomes the program and no mise process
 stays as a parent while a run waits (issue 6991). `mise run` keeps its mise process for the whole life of the command it started,
 which is the 124 MB the issue measured beside each run.

 The check reads the package's own README, where the command line a unit runs is written, so the documented start cannot go back to
 a `mise run` that holds the run.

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
  name: 'long-lived start commands leave no mise process holding them',
  children: [
    it({
      name: 'the unit command line of the held-batches pass starts its command through mise exec, not mise run',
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
        expect(block,).toContain('mise exec -- node /home/user/Monochromatic/package/pi-shared/subagent-driver/dist/final/node/start-held-batches-at-the-writers-pace.mjs --',);
        expect(block,).not.toContain('mise run //package/pi-shared/subagent-driver:start-held-batches-at-the-writers-pace',);
      },
    },),
    it({
      name: 'the README says a long-lived start is started with mise exec, not mise run',
      fn: async () => {
        /**
         The README's text.
         */
        const shown = await readFile(README, 'utf8',);
        expect(shown,).toContain('A start that runs for the whole life of a run is started with `mise exec -- node <entry>` rather than through its task:',);
        expect(shown,).toContain('`mise run` stays as a parent for the whole life of the command it started (issue 6991),',);
      },
    },),
  ],
},);
