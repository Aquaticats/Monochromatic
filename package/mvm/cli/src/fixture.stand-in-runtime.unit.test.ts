/**
 The shared choice of program that runs the TypeScript stand-ins.
 */

import { spawnSync, } from 'node:child_process';
import { join, } from 'node:path';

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

/**
 Program that prints the Node a stand-in names for the programs it writes.
 */
const PRINT_NODE_PROGRAM = `import { nodeProgram, } from ${
  JSON.stringify(join(import.meta.dirname, 'fixture.stand-in-runtime.ts',),)
}; process.stdout.write(await nodeProgram());`;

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
      name: 'names node, not itself, for the programs a stand-in writes',
      fn: async () => {
        const named = spawnSync(
          STAND_IN_RUNTIME,
          ['--eval', PRINT_NODE_PROGRAM,],
          { encoding: 'utf8', },
        );
        expect(named.stderr,).toBe('',);
        const answer = spawnSync(
          named.stdout,
          ['--eval', "process.stdout.write(process.versions.bun === undefined ? 'node' : 'bun')",],
          { encoding: 'utf8', },
        );
        expect(answer.stdout,).toBe('node',);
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
