/**
 The shared choice of program that runs the TypeScript stand-ins.
 */

import { spawnSync, } from 'node:child_process';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { awsEnv, } from './backend/aws/fixture.aws-world.ts';
import { beamEnv, } from './backend/beam/fixture.beam-world.ts';
import { gcloudEnv, } from './backend/gcloud/fixture.gcloud-world.ts';
import { STAND_IN_RUNTIME, } from './fixture.stand-in-runtime.ts';

const BUN_RUNS = spawnSync('bun', ['--version',], { stdio: 'ignore', },).status === 0;

await describe({
  name: 'the stand-in runtime',
  children: [
    it({
      name: 'names bun when bun runs and node otherwise',
      fn: async () => {
        if (BUN_RUNS)
          expect(STAND_IN_RUNTIME,).toContain('bun',);
        else
          expect(STAND_IN_RUNTIME,).toBe(process.execPath,);
      },
    },),
    it({
      name: 'is the program each backend stand-in command starts',
      fn: async () => {
        const commands = [
          awsEnv({ state: '/stand-in/aws', },).MVM_AWS_COMMAND,
          beamEnv({ state: '/stand-in/beam', },).MVM_BEAM_COMMAND,
          gcloudEnv({ state: '/stand-in/gcloud', },).MVM_GCLOUD_COMMAND,
        ];
        for (const command of commands) {
          const [program,] = JSON.parse(command ?? '[]',) as readonly unknown[];
          expect(program,).toBe(STAND_IN_RUNTIME,);
        }
      },
    },),
  ],
},);
