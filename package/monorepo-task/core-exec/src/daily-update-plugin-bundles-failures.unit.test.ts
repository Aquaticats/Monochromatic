/**
 Controls for every way the daily update's plugin-bundle step can fail: no run, no artifact, a build that failed, a
 refused commit and GitHub not answering. Each is a failed step whose reason reaches the night's report and notice, and
 no failure holds up the rest of the update.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { mkdtempDisposable, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  type FixtureOptions,
  NOT_SCRIPTED_ANSWER,
} from './daily-update-checks-fixture.ts';
import type { GhRequest, GhResult, } from '../dist/final/node/testing.mjs';
import {
  apiMethodOf,
  apiPathOf,
  BUNDLE_A,
  BUNDLE_B,
  downloadWriter,
  GUARDRAIL,
  jobsAnswer,
  NEW_A,
  NEW_B,
  OLD_A,
  ok,
  runEntry,
  runPluginNight,
  runsAnswer,
  SOURCE_A,
  UPDATE_COMMIT,
} from './daily-update-plugin-bundles-fixture.ts';

/**
 The commit subject the update uses for the bundle files.
 */
const BUNDLE_SUBJECT = 'chore(*): daily update of the plugin bundle files GitHub built';

/**
 The failure text of a bundle build that failed, as the plugin-bundles check prints it.
 */
const BUILD_FAILURE_LINE = '::error::plugin guardrail (package/claude-code-plugin/guardrail): its build failed with exit '
  + 'status 1; run `pants --no-pantsd export-codegen //package/claude-code-plugin/guardrail:build` to reproduce it and fix '
  + 'the build.';

/**
 One red push run of the update's commit with a plugin-bundles step that failed and a log.

 @param log - the job log

 @returns the `gh api` effect

 @example
 ```ts
 redApiWithLog('');
 ```
 */
function redApiWithLog(log: string,): FixtureOptions['api'] {
  return function answer(request,) {
    const path = apiPathOf(request,);
    if ((apiMethodOf(request,) === 'GET') && path.includes('/workflows/push-checks.yml/runs'))
      return runsAnswer([runEntry({ id: 3, }),],);
    if ((apiMethodOf(request,) === 'GET') && path.includes('/actions/runs/3/jobs')) return jobsAnswer({ jobId: 7, },);
    if ((apiMethodOf(request,) === 'GET') && path.includes('/actions/jobs/7/logs')) return ok(log,);
    return NOT_SCRIPTED_ANSWER;
  };
}

await describe({
  name: 'the daily update\'s plugin bundle failures',
  children: [
    it({
      name: 'reports no run when the commit has none and no dispatched run appears',
      fn: async () => {
        await using temp = await mkdtempDisposable(join(scratchRoot(), 'plugin-bundles-no-run-',),);
        function answer(request: GhRequest,): GhResult | typeof NOT_SCRIPTED_ANSWER {
          const path = apiPathOf(request,);
          const method = apiMethodOf(request,);
          if ((method === 'GET') && path.includes('/workflows/push-checks.yml/runs')) return runsAnswer([],);
          if ((method === 'POST') && path.endsWith('/git/refs',)) return ok('{}',);
          if ((method === 'POST') && path.endsWith('/dispatches',)) return ok('',);
          if ((method === 'DELETE') && path.includes('/git/refs/heads/')) return ok('',);
          return NOT_SCRIPTED_ANSWER;
        }
        const { world, } = await runPluginNight({
          temporaryRoot: temp.path,
          api: answer,
          pluginBundlesWait: { looks: 2, pauseMs: 0, },
        },);
        expect(world.commits.filter(commit => commit.message.startsWith(BUNDLE_SUBJECT,),),).toEqual([],);
        expect(world.notifications[0]?.body,).toContain('Taking the plugin bundles GitHub built failed',);
        expect(world.notifications[0]?.body,).toContain(`no run of commit ${UPDATE_COMMIT} appeared`,);
      },
    },),
    it({
      name: 'reports no artifact when the red run has none and leaves the checkout as it was',
      fn: async () => {
        await using temp = await mkdtempDisposable(join(scratchRoot(), 'plugin-bundles-no-artifact-',),);
        function answer(request: GhRequest,): GhResult {
          if ((request.args[0] === 'run') && (request.args[1] === 'download'))
            return {
              exitCode: 1,
              stdout: '',
              stderr: 'no artifact named plugin-bundles-built',
            };
          return ok('',);
        }
        const { world, } = await runPluginNight({
          temporaryRoot: temp.path,
          api: redApiWithLog('::error::plugin guardrail differs\n',),
          gh: answer,
        },);
        expect(world.files.get(`/repo/${BUNDLE_A}`,),).toBe(OLD_A,);
        expect(world.commits.filter(commit => commit.message.startsWith(BUNDLE_SUBJECT,),),).toEqual([],);
        expect(world.notifications[0]?.body,).toContain('plugin-bundles-built artifact',);
        expect(world.notifications[0]?.body,).toContain('no artifact named plugin-bundles-built',);
      },
    },),
    it({
      name: 'reports a build that failed from the run log and writes nothing',
      fn: async () => {
        await using temp = await mkdtempDisposable(join(scratchRoot(), 'plugin-bundles-build-failure-',),);
        const { world, } = await runPluginNight({
          temporaryRoot: temp.path,
          api: redApiWithLog(`${BUILD_FAILURE_LINE}\n`,),
          gh: downloadWriter({ files: { [BUNDLE_A]: NEW_A, }, },),
        },);
        expect(world.files.get(`/repo/${BUNDLE_A}`,),).toBe(OLD_A,);
        expect(world.commits.filter(commit => commit.message.startsWith(BUNDLE_SUBJECT,),),).toEqual([],);
        expect(world.notifications[0]?.body,).toContain('could not build a bundle',);
        expect(world.notifications[0]?.body,).toContain('its build failed with exit status 1',);
      },
    },),
    it({
      name: 'reports a refused commit and keeps the rest of the update running',
      fn: async () => {
        await using temp = await mkdtempDisposable(join(scratchRoot(), 'plugin-bundles-refused-commit-',),);
        const { world, result, } = await runPluginNight({
          temporaryRoot: temp.path,
          api: redApiWithLog('::error::plugin guardrail differs\n',),
          gh: downloadWriter({ files: { [BUNDLE_A]: NEW_A, }, },),
          wrapEffects(effects,) {
            return {
              ...effects,
              commit: async function refusedCommit(request,) {
                if (request.paths.includes(BUNDLE_A,))
                  throw new Error('pre-commit hook refused the commit: policy check failed',);
                return await effects.commit(request,);
              },
            };
          },
        },);
        expect(result.exitCode,).toBe(0,);
        expect(world.commits.filter(commit => commit.message.startsWith(BUNDLE_SUBJECT,),),).toEqual([],);
        expect(world.notifications[0]?.body,).toContain('the plugin bundle files could not be committed',);
        expect(world.notifications[0]?.body,).toContain('pre-commit hook refused the commit',);
        // A file left written would be somebody else's uncommitted change the next morning.
        expect(world.files.get(`/repo/${BUNDLE_A}`,),).toBe(OLD_A,);
      },
    },),
    it({
      name: 'leaves a plugin with uncommitted changes as it was, says so, and takes the others',
      fn: async () => {
        await using temp = await mkdtempDisposable(join(scratchRoot(), 'plugin-bundles-uncommitted-',),);
        const { world, } = await runPluginNight({
          temporaryRoot: temp.path,
          api: redApiWithLog('::error::plugin guardrail differs\n',),
          gh: downloadWriter({ files: { [BUNDLE_A]: NEW_A, [BUNDLE_B]: NEW_B, }, },),
          wrapEffects(effects,) {
            return {
              ...effects,
              dirtyPaths: async function withSomebodysWork() {
                return [...await effects.dirtyPaths(), SOURCE_A,];
              },
            };
          },
        },);
        expect(world.files.get(`/repo/${BUNDLE_A}`,),).toBe(OLD_A,);
        expect(world.files.get(`/repo/${BUNDLE_B}`,),).toBe(NEW_B,);
        const made = world.commits.filter(commit => commit.message.startsWith(BUNDLE_SUBJECT,),);
        expect(made.map(commit => commit.paths,),).toEqual([[BUNDLE_B,],],);
        expect(world.notifications[0]?.body,).toContain(`left ${GUARDRAIL} as it was, because it holds uncommitted changes: ${SOURCE_A}`,);
      },
    },),
    it({
      name: 'reports GitHub not answering and commits nothing',
      fn: async () => {
        await using temp = await mkdtempDisposable(join(scratchRoot(), 'plugin-bundles-github-error-',),);
        function answer(request: GhRequest,): GhResult | typeof NOT_SCRIPTED_ANSWER {
          if (apiPathOf(request,).includes('/workflows/push-checks.yml/runs'))
            return {
              exitCode: 1,
              stdout: '',
              stderr: 'error connecting to api.github.com',
            };
          return NOT_SCRIPTED_ANSWER;
        }
        const { world, } = await runPluginNight({
          temporaryRoot: temp.path,
          api: answer,
        },);
        expect(world.commits.filter(commit => commit.message.startsWith(BUNDLE_SUBJECT,),),).toEqual([],);
        expect(world.notifications[0]?.body,).toContain('error connecting to api.github.com',);
      },
    },),
  ],
},);
