/**
 Controls for a failed daily update step opening one issue, or adding to its open issue, with the step, command, exit
 status and last lines of its output.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  runUpdateWithChecks,
  type UpdateGroup,
} from '../dist/final/node/testing.mjs';
import {
  fixture,
  FIXTURE_REPOSITORY,
} from './daily-update-checks-fixture.ts';
import { answerLikeAnEmptyTracker, } from './daily-update-checks-fixture-replies.ts';

/**
 The failed command's label.
 */
const COMMAND = 'pants --no-pantsd export-codegen //:deps.update';

/**
 The failed command's output tail.
 */
const OUTPUT_TAIL = 'ERR_PNPM_UNUSED_PATCH\nThe following patches were not used: @bytecodealliance/weval@0.5.1';

/**
 The label of the command that lands a change after the failed step.
 */
const LANDING_COMMAND = 'land-after-the-failed-step';

/**
 The file the online group lands.
 */
const LANDED_FILE = 'landed.txt';

/**
 A later group that still lands what it can.
 */
const LANDING_GROUP: UpdateGroup = {
  name: 'repository toolchain',
  commitSubject: 'chore(toolchain): land after the failed step',
  owns: {
    exact: [LANDED_FILE,],
    suffixes: [],
  },
  externalFiles: [],
  steps: [{
    name: 'land what can be landed',
    commands: [{
      label: LANDING_COMMAND,
      argv: ['node', '-e', '',],
      timeoutMs: 1_000,
    },],
    soft: false,
    touches: {
      exact: [LANDED_FILE,],
      suffixes: [],
    },
  },],
};

/**
 The group whose step fails in these controls.
 */
const GROUP: UpdateGroup = {
  name: 'dependency locks',
  commitSubject: 'chore(*): daily update of the pnpm and Cargo dependency locks',
  owns: {
    exact: ['pnpm-lock.yaml',],
    suffixes: [],
  },
  externalFiles: [],
  steps: [{
    name: 'update the pnpm lock',
    commands: [{
      label: COMMAND,
      argv: ['pants', '--no-pantsd', 'export-codegen', '//:deps.update',],
      timeoutMs: 1_000,
    },],
    soft: true,
    touches: {
      exact: ['pnpm-lock.yaml',],
      suffixes: [],
    },
  },],
};

/**
 Builds the effects of one night with a failing dependency step over a check fixture.

 @param options - stand-in `gh` answer

 @returns the effects, check effects and world
 */
function failedNight(options: {
  readonly gh?: Parameters<typeof fixture>[0]['gh'];
},): ReturnType<typeof fixture> {
  const built = fixture({
    tracked: {
      'pnpm-lock.yaml': "lockfileVersion: '9.0'\n",
      [LANDED_FILE]: 'before',
    },
    checks: {},
    ...options.gh === undefined ? {} : { gh: options.gh, },
  },);
  return {
    ...built,
    effects: {
      ...built.effects,
      runCommand: (command,) => {
        if (command.label === LANDING_COMMAND)
          built.world.files.set(`${FIXTURE_REPOSITORY}/${LANDED_FILE}`, 'after',);
        return Promise.resolve({
          exitCode: command.label === COMMAND ? 1 : 0,
          timedOut: false,
          outputTail: command.label === COMMAND ? OUTPUT_TAIL : '',
          outputScan: '',
          outputScanStandardOutput: '',
        },);
      },
    },
  };
}

await describe({
  name: '',
  children: [
    it({
      name: 'opens one issue naming the failed step, command, exit status and last output lines, lands the rest and exits 1',
      fn: async () => {
        const { effects, checkEffects, world, } = failedNight({},);
        const result = await runUpdateWithChecks({
          effects,
          checkEffects,
          groups: [GROUP, LANDING_GROUP,],
        },);
        /**
         The issue creation call the stand-in `gh` received.
         */
        const create = world.ghCalls
          .find(function isCreate(call,) {
            return call.args[1] === 'create';
          },);
        expect(create,).toBeDefined();
        expect(create?.args,).toContain('daily update failed step: dependency locks: update the pnpm lock',);
        expect(create?.stdin,).toContain('update the pnpm lock');
        expect(create?.stdin,).toContain('dependency locks');
        expect(create?.stdin,).toContain(COMMAND);
        expect(create?.stdin,).toContain('exited with status 1');
        expect(create?.stdin,).toContain('The following patches were not used: @bytecodealliance/weval@0.5.1');
        expect(create?.stdin,).toContain('<!-- toolchain-daily-update failed-step group=dependency locks step=update the pnpm lock -->');
        expect(world.ghCalls
          .filter(function isCreateCall(call,) {
            return call.args[1] === 'create';
          },),).toHaveLength(1,);
        expect(world.commits
          .some(function landed(commit,) {
            return commit.paths.includes(LANDED_FILE,);
          },),).toBe(true,);
        expect(result.exitCode,).toBe(1,);
      },
    },),
    it({
      name: 'comments on the open issue for the same step instead of opening a second one',
      fn: async () => {
        const first = failedNight({},);
        await runUpdateWithChecks({
          effects: first.effects,
          checkEffects: first.checkEffects,
          groups: [GROUP, LANDING_GROUP,],
        },);
        /**
         The body of the issue the first night opened.
         */
        const firstBody = first.world.ghCalls
          .find(function isCreate(call,) {
            return call.args[1] === 'create';
          },)
          ?.stdin ?? '';
        const second = failedNight({
          gh: function openIssue(request,) {
            if (request.args[1] === 'list') {
              return {
                exitCode: 0,
                stdout: JSON.stringify([{
                  number: 501,
                  body: firstBody,
                },],),
                stderr: '',
              };
            }
            if (request.args[1] === 'comment')
              return {
                exitCode: 0,
                stdout: '',
                stderr: '',
              };
            return answerLikeAnEmptyTracker(request,);
          },
        },);
        await runUpdateWithChecks({
          effects: second.effects,
          checkEffects: second.checkEffects,
          groups: [GROUP, LANDING_GROUP,],
        },);
        /**
         The comment call the second night made.
         */
        const comment = second.world.ghCalls
          .find(function isComment(call,) {
            return call.args[1] === 'comment';
          },);
        expect(comment,).toBeDefined();
        expect(comment?.args,).toContain('501',);
        expect(comment?.stdin,).toContain('update the pnpm lock');
        expect(comment?.stdin,).toContain(COMMAND);
        expect(comment?.stdin,).toContain('exited with status 1');
        expect(comment?.stdin,).toContain(OUTPUT_TAIL);
        expect(second.world.ghCalls
          .filter(function isCreateCall(call,) {
            return call.args[1] === 'create';
          },),).toEqual([],);
      },
    },),
    it({
      name: 'names the missing target when the failed command ran in the fixture repository',
      fn: async () => {
        const { effects, checkEffects, world, } = failedNight({},);
        await runUpdateWithChecks({
          effects,
          checkEffects,
          groups: [GROUP, LANDING_GROUP,],
        },);
        expect(FIXTURE_REPOSITORY,).toBe('/repo',);
        expect(world.notifications.at(-1,)?.body,).toContain('update the pnpm lock');
      },
    },),
  ],
},);
