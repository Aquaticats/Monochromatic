/**
 Controls for `mvm --backend beam run-commit` when the machine is gone after
 the command ended and before `--pull` has fetched the file: the run asks Beam
 whether the machine still exists, says it is gone, ends with status 121, and
 with `--again-when-taken-away` runs again on a new machine; a file missing on a
 machine that stands keeps its pull failure words and status.

 Every answer comes from the Beam stand-in; nothing here is a claim about what
 Beam or its guest do.

 @module
 */

import { existsSync, } from 'node:fs';
import {
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
  RUN_COMMIT_REPOSITORY_DIR,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import { copyGitRepository, } from '../../fixture.git-repository.ts';
import { it, } from '../../fixture.test-limits.ts';
import {
  beamEnv,
  prepareBeamWorld,
  readBeamWorld,
} from './fixture.beam-world.ts';

const REPORT_TEXT = 'the report\n';

const REPORT_GUEST_PATH = `${RUN_COMMIT_REPOSITORY_DIR}/report.txt`;

/**
 Runs one `run-commit --pull report.txt` case against the Beam stand-in.

 @param command - command line under test

 @param scenario - Beam stand-in scenario

 @param again - whether `--again-when-taken-away` is given

 @returns what the run printed and left behind
 */
async function runPullCase({
  again = false,
  command,
  scenario,
}: {
  readonly again?: boolean;
  readonly command: string;
  readonly scenario: NonNullable<Parameters<typeof prepareBeamWorld>[0]['scenario']>;
},) {
  await using sandbox: Sandbox = await createSandbox({},);
  const fixture = await copyGitRepository({ root: join(sandbox.home, 'git-fixture',), },);
  const state = await prepareBeamWorld({
    machines: {},
    sandbox,
    scenario,
  },);
  const result = await runCli({
    args: [
      'run-commit',
      ...(again ? ['--again-when-taken-away',] : []),
      '--pull',
      'report.txt',
      '--',
      command,
    ],
    backendWords: ['--backend', 'beam',],
    cwd: fixture.work,
    env: {
      ...beamEnv({ state, },),
      GIT_CONFIG_GLOBAL: '/dev/null',
      GIT_CONFIG_NOSYSTEM: '1',
      PATH: `/usr/bin:${process.env.PATH ?? ''}`,
    },
    sandbox: { ...sandbox, },
  },);
  const pulledPath = join(fixture.work, 'report.txt',);
  return {
    pulled: existsSync(pulledPath,) ? await readFile(pulledPath, 'utf8',) : undefined,
    result,
    world: await readBeamWorld({ state, },),
  };
}

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'says the machine is gone and ends 121 when Beam no longer names it before the pull',
      fn: async () => {
        const ran = await runPullCase({
          command: 'echo mvm-pull-gone',
          scenario: {
            fileContents: { [REPORT_GUEST_PATH]: REPORT_TEXT, },
            machineEndsAfterCommand: {
              machineAfter: { remove: true, },
              once: true,
              whenCommandIncludes: 'mvm-pull-gone',
            },
          },
        },);
        expect(ran.result.exitCode,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
        expect(ran.result.stderr,).toContain('on beam is gone',);
        expect(ran.result.stderr,).not.toContain('could not bring back',);
        expect(ran.pulled,).toBeUndefined();
        expect(Object.keys(ran.world.machines,),).toEqual([],);
      },
    },),
    it({
      name: 'says the failed command status too and ends 121 when the machine is gone before the pull',
      fn: async () => {
        const ran = await runPullCase({
          command: 'echo mvm-pull-failed-command',
          scenario: {
            execReply: {
              exit_code: 7,
              stderr: '',
              stdout: '',
            },
            fileContents: { [REPORT_GUEST_PATH]: REPORT_TEXT, },
            machineEndsAfterCommand: {
              machineAfter: { remove: true, },
              once: true,
              whenCommandIncludes: 'mvm-pull-failed-command',
            },
          },
        },);
        expect(ran.result.exitCode,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
        expect(ran.result.stderr,).toContain('the command ended with status 7',);
        expect(ran.result.stderr,).toContain('on beam is gone',);
        expect(ran.result.stderr,).not.toContain('could not bring back',);
      },
    },),
    it({
      name: 'runs again on a new machine when Beam took the first one back before the pull and --again-when-taken-away is given',
      fn: async () => {
        const ran = await runPullCase({
          again: true,
          command: 'echo mvm-pull-again',
          scenario: {
            fileContents: { [REPORT_GUEST_PATH]: REPORT_TEXT, },
            machineEndsAfterCommand: {
              machineAfter: { remove: true, },
              once: true,
              whenCommandIncludes: 'mvm-pull-again',
            },
          },
        },);
        expect(ran.result.exitCode,).toBe(0,);
        expect(ran.pulled,).toBe(REPORT_TEXT,);
        expect(ran.result.stderr,).toContain('on the beam provider was taken away after',);
        expect(ran.result.stderr,).toContain('running the command again on mvm-',);
      },
    },),
    it({
      name: 'keeps status 1 and the pull failure words when the file is missing on a machine that stands',
      fn: async () => {
        const ran = await runPullCase({
          command: 'echo mvm-pull-missing',
          scenario: {},
        },);
        expect(ran.result.exitCode,).toBe(1,);
        expect(ran.result.stderr,).toContain('could not bring back report.txt',);
        expect(ran.result.stderr,).not.toContain('mvm: the machine',);
      },
    },),
  ],
},);
