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
import { STAND_IN_RUNTIME, STAND_IN_RUNTIME_ENV, } from './fixture.stand-in-runtime.ts';

const BUN_RUNS = spawnSync('bun', ['--version',], { stdio: 'ignore', },).status === 0;

/**
 Runs the runtime choice in a child process with the given wish.

 @param wish - the value of {@link STAND_IN_RUNTIME_ENV}, absent when the variable is unset

 @returns what the child printed, whether it passed and its standard error

 @example
 ```ts
 runtimeInChild({ wish: 'node' });
 ```
 */
function runtimeInChild({ wish, }: { readonly wish?: string; },): {
  readonly passed: boolean;
  readonly stdout: string;
  readonly stderr: string;
} {
  /**
   Environment the child gets, with the variable set only when the case asks for it.
   */
  const env: NodeJS.ProcessEnv = { ...process.env, MVM_STAND_IN_RUNTIME_RECORD: '', };
  Reflect.deleteProperty(env, STAND_IN_RUNTIME_ENV,);
  if (wish !== undefined) env[STAND_IN_RUNTIME_ENV] = wish;
  /**
   Module whose exported choice the child prints.
   */
  const moduleUrl = new URL('fixture.stand-in-runtime.ts', import.meta.url,).href;
  /**
   Child that imports the module and writes its choice.
   */
  const answer = spawnSync(
    process.execPath,
    [
      '--input-type=module-typescript',
      '-e',
      `const { STAND_IN_RUNTIME } = await import(${JSON.stringify(moduleUrl,)}); process.stdout.write(STAND_IN_RUNTIME);`,
    ],
    {
      cwd: import.meta.dirname,
      encoding: 'utf8',
      env,
    },
  );
  return {
    passed: answer.status === 0,
    stdout: answer.stdout,
    stderr: answer.stderr,
  };
}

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
      name: 'names bun when bun runs and node otherwise, without the variable',
      fn: async () => {
        const answer = runtimeInChild({},);
        expect(answer.passed,).toBe(true,);
        if (BUN_RUNS) expect(answer.stdout,).toContain('bun',);
        else expect(answer.stdout,).toBe(process.execPath,);
      },
    },),
    it({
      name: 'forces node when MVM_STAND_IN_RUNTIME names node, even when bun runs',
      fn: async () => {
        const answer = runtimeInChild({ wish: 'node', },);
        expect(answer.passed,).toBe(true,);
        expect(answer.stdout,).toBe(process.execPath,);
      },
    },),
    it({
      name: 'forces bun when MVM_STAND_IN_RUNTIME names bun and bun runs',
      skip: !BUN_RUNS,
      fn: async () => {
        const answer = runtimeInChild({ wish: 'bun', },);
        expect(answer.passed,).toBe(true,);
        expect(answer.stdout,).toContain('bun',);
      },
    },),
    it({
      name: 'refuses a word for the runtime that names neither node nor bun',
      fn: async () => {
        const answer = runtimeInChild({ wish: 'python', },);
        expect(answer.passed,).toBe(false,);
        expect(answer.stderr,).toContain(STAND_IN_RUNTIME_ENV,);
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
