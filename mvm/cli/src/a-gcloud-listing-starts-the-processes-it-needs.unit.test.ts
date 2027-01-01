/**
 The number of processes a built `mvm --backend gcloud list` starts: the command
 itself and the stand-in invocations its listing asks for, counted rather than
 timed.

 @module
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  GCLOUD_GONE_RUN_SWEEP_STAMP_FILE,
  PROVIDER_RECORDS_DIR_ENV,
} from '../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
  STARTED_PROCESS_FILE_ENV,
} from './fixture.cli-harness.ts';
import {
  GCLOUD_STAND_IN_PATH,
  gcloudEnv,
  prepareGcloudWorld,
} from './backend/gcloud/fixture.gcloud-world.ts';
import { it, } from './fixture.test-limits.ts';

/**
 Node processes `mvm --backend gcloud list` starts for one zone holding no
 machine while the once-in-ten-minutes sweep is not due: the command itself and
 the project, zone and instance reads its listing asks for. Measured 2026-12-26
 on a rented machine: 4.
 */
const PROCESSES_FOR_A_GCLOUD_LISTING = 4;

/**
 Preload that records each Node process started under the environment.
 */
const PROCESS_RECORDER = new URL('fixture.count-started-node-processes.ts', import.meta.url,).href;

await describe({
  name: 'a gcloud listing starts the processes it needs',
  children: [
    it({
      name: `starts ${String(PROCESSES_FOR_A_GCLOUD_LISTING,)} processes`,
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Folder holding provider records, whose fresh sweep stamp keeps the
         detached once-in-ten-minutes sweep out of this count.
         */
        const recordsDirectory = join(sandbox.home, 'provider-records',);
        await mkdir(recordsDirectory, { recursive: true, },);
        await writeFile(
          join(
            recordsDirectory,
            GCLOUD_GONE_RUN_SWEEP_STAMP_FILE,
          ),
          '',
        );
        /**
         State directory of the stand-in world.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            disks: [],
            instances: [],
            machineTypes: [],
            project: 'stand-in-project',
            zones: [{
              name: 'us-central1-a',
              region: 'us-central1',
            },],
          },
        },);
        /**
         File every started Node process appends one line to.
         */
        const startedFile = join(
          sandbox.home,
          'started-node-processes.txt',
        );
        /**
         What the listing answered.
         */
        const result = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'gcloud',],
          env: {
            ...gcloudEnv({ state, },),
            // Only Node loads the recorder, so the stand-in has to run under Node here.
            MVM_GCLOUD_COMMAND: JSON.stringify([
              process.execPath,
              GCLOUD_STAND_IN_PATH,
            ],),
            [PROVIDER_RECORDS_DIR_ENV]: recordsDirectory,
            [STARTED_PROCESS_FILE_ENV]: startedFile,
            NODE_OPTIONS: `--import=${PROCESS_RECORDER}`,
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        /**
         Lines the started processes wrote.
         */
        const started = (await readFile(startedFile, 'utf8',))
          .split('\n',)
          .filter(function isLine(line,) {
            return line !== '';
          },);
        expect(started,).toHaveLength(PROCESSES_FOR_A_GCLOUD_LISTING,);
      },
    },),
  ],
},);
