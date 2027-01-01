/**
 The push checks' Android job installs no workspace package, and its app's `test.unit` task runs
 `root-unit-test-discovery.ts` in the app's folder. This runs it that way, with Node told to resolve nothing an install
 would provide: in the program, and in each process it starts. So neither the program nor the app's own tests can come to
 need one without this failing, however the import is written.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { dirname, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import { createStepFixture, } from './github-actions-step-fixture.ts';
import { nodeOptionsThatFindNothingInstalled, } from './node-that-finds-nothing-installed-fixture.ts';

/**
 The app's folder, which the task runs in.
 */
const APP = fileURLToPath(new URL('../../../music-player/android-app', import.meta.url,),);

/**
 The program the task runs.
 */
const DISCOVERY = fileURLToPath(new URL('root-unit-test-discovery.ts', import.meta.url,),);

await describe({
  name: 'the script tests of the Android job',
  children: [
    it({
      name: 'run where Node resolves nothing that was installed',
      fn: async () => {
        await using fixture = await createStepFixture();
        /**
         Inherited by every Node process the program starts. It starts `node` by name, and the Node that runs this need
         not be one of the fixture's folders, so its own folder leads.
         */
        const env = {
          NODE_OPTIONS: await nodeOptionsThatFindNothingInstalled(fixture.runnerTemp,),
          PATH: `${dirname(process.execPath,)}:/usr/bin:/bin`,
        };
        /**
         A package asked for by name, to show that the module refuses one.
         */
        const byName = await fixture.run({
          command: [
            process.execPath,
            '--input-type=module',
            '--eval',
            "await import('@monochromatic-dev/test-harness-core/ts')",
          ],
          cwd: APP,
          env,
        },);
        expect(byName.stderr,).toContain('nothing is installed: @monochromatic-dev/test-harness-core/ts',);
        /**
         The task's own run.
         */
        const tests = await fixture.run({
          command: [
            process.execPath,
            DISCOVERY,
          ],
          cwd: APP,
          env,
        },);
        expect(`${tests.stdout}${tests.stderr}`,).toContain('measured-time package-test-files package/music-player/android-app/bin/instrumented-runner.unit.test.ts ',);
        expect(tests.status,).toBe(0,);
      },
    },),
  ],
},);
