/**
 Controls for the Beam run-commit template sweep: `run-commit` removes expired
 worktree templates it made, up to one run's bound, several at once, leaving
 fresh, foreign, dev-tools and machine-used templates, and saying nothing when
 a removal is refused or its template vanished.

 Every answer comes from the Beam stand-in; nothing here is a claim about what
 Beam does beyond the stand-in's own words.

 @module
 */

import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { STORED_IMAGE_LIFETIME_MS, } from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import {
  copyGitRepository,
} from '../../fixture.git-repository.ts';
import {
  it,
  LAST_RESORT_MS,
} from '../../fixture.test-limits.ts';
import {
  beamCalls,
  beamEnv,
  prepareBeamWorld,
  readBeamWorld,
  standInMachine,
  type WorldTemplate,
} from './fixture.beam-world.ts';

//region Constants

/**
 Hidden command-line word of the detached run-commit template sweep worker,
 copied from `INTERNAL_BEAM_RUN_COMMIT_TEMPLATE_SWEEP_FLAG` in
 `package/mvm/cli/src/background-sweeps-for-a-command.ts`.
 */
const SWEEP_FLAG = '--internal-beam-run-commit-template-sweep';

/**
 Most expired worktree templates one sweep may remove, copied from
 `RUN_COMMIT_TEMPLATE_SWEEP_LIMIT` in
 `package/mvm/cli/src/backend/beam/run-commit-template-sweep.ts`.
 */
const SWEEP_LIMIT = 50;

/**
 One hour in milliseconds.
 */
const HOUR_MS = 3_600_000;

/**
 One minute in milliseconds.
 */
const MINUTE_MS = 60_000;

/**
 Pause between two looks at the stand-in world while a sweep finishes.
 */
const SWEEP_POLL_MS = 50;

/**
 Text every run-commit template description starts with, copied from
 `BEAM_RUN_COMMIT_TEMPLATE_DESCRIPTION_PREFIX` in
 `package/mvm/cli/src/backend/beam/run-commit-port.ts`.
 */
const DESCRIPTION_PREFIX = 'mvm worktree ';

//endregion Constants

//region Helpers

/**
 One expired run-commit template record a case plants.

 @param name - template name

 @param nowMs - fixed current time

 @param ageMs - how old the template is

 @returns the stand-in world record

 @example
 ```ts
 const record = worktreeTemplateRecord({ ageMs: 25 * HOUR_MS, name: 'old-one', nowMs: Date.now() });
 ```
 */
function worktreeTemplateRecord({
  ageMs,
  name,
  nowMs,
}: {
  readonly ageMs: number;
  readonly name: string;
  readonly nowMs: number;
},): WorldTemplate {
  return {
    createdAtMs: nowMs - ageMs,
    description: `${DESCRIPTION_PREFIX}${name}`,
  };
}

/**
 Runs the hidden sweep worker over one stand-in world.

 @param sandbox - sandbox holding the home and PATH

 @param state - stand-in world folder

 @returns the worker's answer

 @example
 ```ts
 const answer = await runSweep({ sandbox, state });
 ```
 */
async function runSweep({
  sandbox,
  state,
}: {
  readonly sandbox: Sandbox;
  readonly state: string;
},) {
  return await runCli({
    args: [SWEEP_FLAG,],
    backendWords: [],
    env: beamEnv({ state, },),
    sandbox: { ...sandbox, },
  },);
}

/**
 Waits until none of the named templates stands in a stand-in world.

 @param state - stand-in world folder

 @param gone - template names that must have vanished

 @throws Error when one still stands at the wait's bound
 */
async function waitForTemplatesGone({
  gone,
  state,
}: {
  readonly gone: readonly string[];
  readonly state: string;
},): Promise<void> {
  const deadline = Date.now() + LAST_RESORT_MS;
  while (Date.now() < deadline) {
    // oxlint-disable-next-line no-await-in-loop -- one bounded poll of the stand-in world per interval
    const world = await readBeamWorld({ state, },);
    const templates = world.templates ?? {};
    if (gone.every(function absent(name,) {
      return !(name in templates);
    },))
      return;
    // oxlint-disable-next-line no-await-in-loop -- deliberate poll interval between reads
    await wait(SWEEP_POLL_MS,);
  }
  throw new Error(`templates ${gone.join(', ',)} still stood after ${String(LAST_RESORT_MS,)}ms`,);
}

//endregion Helpers

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'removes expired run-commit templates up to the bound and leaves fresh, foreign, dev-tools and used ones',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const nowMs = Date.now();
        const oldAgeMs = STORED_IMAGE_LIFETIME_MS + HOUR_MS;
        const templates: Record<string, boolean | WorldTemplate> = {};
        const oldNames: string[] = [];
        for (let index = 0; index < (SWEEP_LIMIT + 5); index += 1) {
          const name = `old-${String(index,).padStart(
            2,
            '0',
          )}`;
          oldNames.push(name,);
          templates[name] = worktreeTemplateRecord({
            ageMs: oldAgeMs + (((SWEEP_LIMIT + 5) - index) * MINUTE_MS),
            name,
            nowMs,
          },);
        }
        templates.fresh = worktreeTemplateRecord({
          ageMs: HOUR_MS,
          name: 'fresh',
          nowMs,
        },);
        templates.foreign = {
          createdAtMs: nowMs - oldAgeMs,
          description: 'another program made this',
        };
        templates.unnamed = {
          createdAtMs: nowMs - oldAgeMs,
        };
        templates['mvm-dt-00000001-01234567'] = {
          createdAtMs: nowMs - oldAgeMs,
          description: `${DESCRIPTION_PREFIX}fake`,
        };
        templates['in-use'] = worktreeTemplateRecord({
          ageMs: oldAgeMs,
          name: 'in-use',
          nowMs,
        },);
        const holder = standInMachine({
          memoryGiB: 4,
          name: 'mvm-holder',
          tier: 'spot',
          vcpus: 2,
        },);
        const state = await prepareBeamWorld({
          machines: {
            'mvm-holder': {
              ...holder,
              template: 'in-use',
            },
          },
          sandbox,
          scenario: { templates, },
        },);
        const answer = await runSweep({ sandbox, state, },);
        expect(answer.exitCode,).toBe(0,);
        expect(answer.stderr,).toBe('',);
        const world = await readBeamWorld({ state, },);
        const left = Object.keys(world.templates ?? {},);
        const gone = oldNames.filter(function removed(name,) {
          return !left.includes(name,);
        },);
        expect(gone,).toEqual(oldNames.slice(
          0,
          SWEEP_LIMIT,
        ),);
        expect(left,).toContain('fresh',);
        expect(left,).toContain('foreign',);
        expect(left,).toContain('unnamed',);
        expect(left,).toContain('mvm-dt-00000001-01234567',);
        expect(left,).toContain('in-use',);
      },
    },),
    it({
      name: 'two sweeps at once both end cleanly and remove the expired template once',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const nowMs = Date.now();
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            templates: {
              'old-one': worktreeTemplateRecord({
                ageMs: STORED_IMAGE_LIFETIME_MS + HOUR_MS,
                name: 'old-one',
                nowMs,
              },),
            },
          },
        },);
        const [first, second,] = await Promise.all([
          runSweep({ sandbox, state, }),
          runSweep({ sandbox, state, }),
        ],);
        expect(first.exitCode,).toBe(0,);
        expect(second.exitCode,).toBe(0,);
        expect(first.stderr,).toBe('',);
        expect(second.stderr,).toBe('',);
        await waitForTemplatesGone({
          gone: ['old-one',],
          state,
        },);
        const removals = (await beamCalls({ state, },)).filter(function isRemoval(call,) {
          return (call[0] === 'vm') && (call[1] === 'template') && (call[2] === 'rm');
        },);
        expect(removals.filter(function namesOldOne(call,) {
          return call[3] === 'old-one';
        },).length,).toBeLessThanOrEqual(1,);
      },
    },),
    it({
      name: 'removes the other expired templates when one vanished meanwhile and says nothing',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const nowMs = Date.now();
        const oldAgeMs = STORED_IMAGE_LIFETIME_MS + HOUR_MS;
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            templateRmFailsFor: {
              vanished: 'template not found',
            },
            templates: {
              vanished: worktreeTemplateRecord({
                ageMs: oldAgeMs,
                name: 'vanished',
                nowMs,
              },),
              kept: worktreeTemplateRecord({
                ageMs: oldAgeMs,
                name: 'kept',
                nowMs,
              },),
            },
          },
        },);
        const answer = await runSweep({ sandbox, state, },);
        expect(answer.exitCode,).toBe(0,);
        expect(answer.stderr,).toBe('',);
        const world = await readBeamWorld({ state, },);
        expect(Object.keys(world.templates ?? {},),).toContain('vanished',);
        expect(Object.keys(world.templates ?? {},),).not.toContain('kept',);
      },
    },),
    it({
      name: 'says nothing and keeps every template when Beam refuses a removal',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const nowMs = Date.now();
        const oldAgeMs = STORED_IMAGE_LIFETIME_MS + HOUR_MS;
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            templateRmFails: 'permission denied',
            templates: {
              'old-one': worktreeTemplateRecord({
                ageMs: oldAgeMs,
                name: 'old-one',
                nowMs,
              },),
            },
          },
        },);
        const answer = await runSweep({ sandbox, state, },);
        expect(answer.exitCode,).toBe(0,);
        expect(answer.stderr,).toBe('',);
        const world = await readBeamWorld({ state, },);
        expect(Object.keys(world.templates ?? {},),).toEqual(['old-one',],);
      },
    },),
    it({
      name: 'a real run-commit at Beam removes another old template in the background and never fails for it',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await copyGitRepository({
          root: join(sandbox.home, 'git-fixture',),
        },);
        const nowMs = Date.now();
        const oldAgeMs = STORED_IMAGE_LIFETIME_MS + HOUR_MS;
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            templates: {
              'old-one': worktreeTemplateRecord({
                ageMs: oldAgeMs,
                name: 'old-one',
                nowMs,
              },),
              'fresh-one': worktreeTemplateRecord({
                ageMs: HOUR_MS,
                name: 'fresh-one',
                nowMs,
              },),
            },
          },
        },);
        const result = await runCli({
          args: [
            'run-commit',
            '--name',
            'te-real',
            '--',
            'true',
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
        expect(result.exitCode,).toBe(0,);
        await waitForTemplatesGone({
          gone: ['old-one',],
          state,
        },);
        const world = await readBeamWorld({ state, },);
        expect(Object.keys(world.templates ?? {},),).toContain('fresh-one',);
        expect(Object.keys(world.templates ?? {},),).toContain('te-real',);
        expect(Object.keys(world.templates ?? {},),).not.toContain('old-one',);
      },
    },),
  ],
},);
