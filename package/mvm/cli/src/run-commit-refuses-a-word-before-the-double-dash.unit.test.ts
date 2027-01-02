/**
 A word before `--` that belongs to no option is refused before a machine is
 made, and a second `--` inside the command is left alone.

 @module
 */

import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  beamCalls,
  beamEnv,
  prepareBeamWorld,
} from './backend/beam/fixture.beam-world.ts';
import {
  createSandbox,
  runCli,
} from './fixture.cli-harness.ts';
import { copyGitRepository, } from './fixture.git-repository.ts';
import { it, } from './fixture.test-limits.ts';

/**
 Runs `mvm --backend beam run-commit` with the words given in a pushed checkout.

 @param words - words after `run-commit`

 @returns exit status, error output and every call the stand-in `beam` got
 */
async function ranWith(words: readonly string[],): Promise<{
  readonly calls: number;
  readonly exitCode: number;
  readonly stderr: string;
}> {
  await using sandbox = await createSandbox({},);
  const fixture = await copyGitRepository({ root: join(
    sandbox.home,
    'a-pushed-checkout',
  ), },);
  const state = await prepareBeamWorld({
    machines: {},
    sandbox,
  },);
  const result = await runCli({
    args: [
      'run-commit',
      ...words,
    ],
    backendWords: [
      '--backend',
      'beam',
    ],
    cwd: fixture.work,
    env: {
      ...beamEnv({ state, },),
      GIT_CONFIG_GLOBAL: '/dev/null',
      GIT_CONFIG_NOSYSTEM: '1',
      PATH: `${sandbox.bin}:/usr/bin`,
    },
    sandbox: { ...sandbox, },
  },);
  return {
    calls: (await beamCalls({ state, },)).length,
    exitCode: result.exitCode,
    stderr: result.stderr,
  };
}

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'refuses a second need given without its option, before anything is rented',
      fn: async () => {
        const ran = await ranWith([
          '--needs',
          'rust',
          'npm',
          '--',
          'true',
        ],);
        expect(ran.exitCode,).toBe(1,);
        expect(ran.stderr,).toContain('the word npm stands before --',);
        expect(ran.stderr,).toContain('--needs rust --needs npm',);
        expect(ran.calls,).toBe(0,);
      },
    },),
    it({
      name: 'leaves a second double dash inside the command alone',
      fn: async () => {
        const ran = await ranWith([
          '--',
          'echo',
          'kept',
          '--',
          '--nocapture',
        ],);
        expect((ran.exitCode === 0) ? '' : ran.stderr,).toBe('',);
        expect(ran.calls > 0,).toBe(true,);
      },
    },),
  ],
},);
