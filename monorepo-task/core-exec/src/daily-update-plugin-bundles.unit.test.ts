/**
 Controls for the daily update taking the plugin bundles GitHub built for its own commit: finding a red run, starting one
 with only the check `plugin-bundles` when the commit has none, leaving a plugin alone when main moved past it, and never
 taking a pull request's run.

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
  OLD_B,
  ok,
  runEntry,
  runPluginNight,
  runsAnswer,
  SOURCE_A,
  TERMINAL_TITLE,
  UPDATE_COMMIT,
} from './daily-update-plugin-bundles-fixture.ts';

/**
 One red push run of the update's commit with a job whose plugin-bundles step failed and a log without a build failure.

 @param runId - the run number

 @param jobId - the job number

 @param log - the job log

 @returns the `gh api` effect

 @example
 ```ts
 redRunApi({});
 ```
 */
function redRunApi({
  runId = 3,
  jobId = 7,
  log = '::error::plugin guardrail (package/claude-code-guardrail): bundle differs\n',
}: {
  readonly runId?: number;
  readonly jobId?: number;
  readonly log?: string;
} = {},): FixtureOptions['api'] {
  return function answer(request,) {
    const path = apiPathOf(request,);
    if ((apiMethodOf(request,) === 'GET') && path.includes('head_sha=') && path.includes('/workflows/push-checks.yml/runs'))
      return runsAnswer([runEntry({ id: runId, }),],);
    if ((apiMethodOf(request,) === 'GET') && path.includes(`/actions/runs/${String(runId,)}/jobs`))
      return jobsAnswer({ jobId, });
    if ((apiMethodOf(request,) === 'GET') && path.includes(`/actions/jobs/${String(jobId,)}/logs`)) return ok(log,);
    return NOT_SCRIPTED_ANSWER;
  };
}

/**
 The commit subject the update uses for the bundle files.
 */
const BUNDLE_SUBJECT = 'chore(*): daily update of the plugin bundle files GitHub built';

await describe({
  name: 'the daily update takes the plugin bundles GitHub built',
  children: [
    it({
      name: 'writes and commits the files of a red run of its own commit with explicit paths',
      fn: async () => {
        await using temp = await mkdtempDisposable(join(scratchRoot(), 'plugin-bundles-good-',),);
        const { world, } = await runPluginNight({
          temporaryRoot: temp.path,
          api: redRunApi(),
          gh: downloadWriter({ files: { [BUNDLE_A]: NEW_A, }, },),
        },);
        const landed = world.commits.filter(commit => commit.message.startsWith(BUNDLE_SUBJECT,),);
        expect(landed.length,).toBe(1,);
        expect(landed[0]?.paths,).toEqual([BUNDLE_A,],);
        expect(world.files.get(`/repo/${BUNDLE_A}`,),).toBe(NEW_A,);
        expect(world.files.get(`/repo/${BUNDLE_B}`,),).toBe(OLD_B,);
        expect(world.notifications,).toEqual([],);
        expect(world.apiCalls.some(call => apiPathOf(call,).includes(`/actions/runs/3/jobs`)),).toBe(true,);
      },
    },),
    it({
      name: 'starts a run with only the check plugin-bundles on a temporary branch when no run of the commit exists, and removes the branch',
      fn: async () => {
        await using temp = await mkdtempDisposable(join(scratchRoot(), 'plugin-bundles-start-',),);
        let branch = '';
        function answer(request: GhRequest,): GhResult | typeof NOT_SCRIPTED_ANSWER {
          const path = apiPathOf(request,);
          const method = apiMethodOf(request,);
          if ((method === 'GET') && path.includes('/workflows/push-checks.yml/runs'))
            return path.includes('event=workflow_dispatch')
              ? runsAnswer([runEntry({ id: 9, event: 'workflow_dispatch', branch, }),],)
              : runsAnswer([],);
          if ((method === 'POST') && path.endsWith('/git/refs',)) {
            const field = request.args.find(argument => argument.startsWith('ref=',),) ?? '';
            branch = field.replace('ref=refs/heads/', '',);
            return ok('{}',);
          }
          if ((method === 'POST') && path.endsWith('/dispatches',)) return ok('',);
          if ((method === 'DELETE') && path.includes('/git/refs/heads/')) return ok('',);
          if ((method === 'GET') && path.includes('/actions/runs/9/jobs')) return jobsAnswer({ jobId: 9, },);
          if ((method === 'GET') && path.includes('/actions/jobs/9/logs')) return ok('',);
          return NOT_SCRIPTED_ANSWER;
        }
        const { world, } = await runPluginNight({
          temporaryRoot: temp.path,
          api: answer,
          gh: downloadWriter({ files: { [BUNDLE_A]: NEW_A, }, },),
          pluginBundlesWait: { looks: 2, pauseMs: 0, },
        },);
        const dispatch = world.apiCalls.find(call => apiPathOf(call,).endsWith('/dispatches',),);
        expect(dispatch?.args,).toContain(`inputs[checks]=plugin-bundles`,);
        expect(world.apiCalls.some(call => (apiMethodOf(call,) === 'DELETE') && apiPathOf(call,).includes(`/refs/heads/${branch}`,)),)
          .toBe(true,);
        const landed = world.commits.filter(commit => commit.message.startsWith(BUNDLE_SUBJECT,),);
        expect(landed[0]?.paths,).toEqual([BUNDLE_A,],);
      },
    },),
    it({
      name: 'takes nothing when the run of its commit is green, and asks for no artifact',
      fn: async () => {
        await using temp = await mkdtempDisposable(join(scratchRoot(), 'plugin-bundles-green-',),);
        function answer(request: GhRequest,): GhResult | typeof NOT_SCRIPTED_ANSWER {
          const path = apiPathOf(request,);
          if ((apiMethodOf(request,) === 'GET') && path.includes('/workflows/push-checks.yml/runs'))
            return runsAnswer([runEntry({ conclusion: 'success', }),],);
          if (path.includes('/actions/runs/3/jobs')) return jobsAnswer({ conclusion: 'success', },);
          return NOT_SCRIPTED_ANSWER;
        }
        const { world, } = await runPluginNight({
          temporaryRoot: temp.path,
          api: answer,
          gh: downloadWriter({ files: {}, },),
        },);
        expect(world.commits.filter(commit => commit.message.startsWith(BUNDLE_SUBJECT,),),).toEqual([],);
        expect(world.ghCalls.some(call => (call.args[0] === 'run') && (call.args[1] === 'download')),).toBe(false,);
        expect(world.notifications,).toEqual([],);
      },
    },),
    it({
      name: 'leaves a plugin alone when its own files changed since the update commit, and still commits the other plugin',
      fn: async () => {
        await using temp = await mkdtempDisposable(join(scratchRoot(), 'plugin-bundles-moved-',),);
        const { world, } = await runPluginNight({
          temporaryRoot: temp.path,
          api: redRunApi(),
          gh: downloadWriter({
            files: { [BUNDLE_A]: NEW_A, [BUNDLE_B]: NEW_B, },
            afterWrite(savedWorld,) {
              const snapshot = new Map(savedWorld.history.get(UPDATE_COMMIT,),);
              snapshot.set(SOURCE_A, 'export const source = false;\n',);
              savedWorld.history.set('later', snapshot,);
              savedWorld.head = 'later';
            },
          },),
        },);
        const landed = world.commits.filter(commit => commit.message.startsWith(BUNDLE_SUBJECT,),);
        expect(landed[0]?.paths,).toEqual([BUNDLE_B,],);
        expect(world.files.get(`/repo/${BUNDLE_A}`,),).toBe(OLD_A,);
        expect(world.files.get(`/repo/${BUNDLE_B}`,),).toBe(NEW_B,);
        expect(world.notifications[0]?.body,).toContain(`Plugin bundles: left ${GUARDRAIL} as it was`,);
        expect(world.notifications[0]?.body,).toContain(`its own files changed since the update's commit ${UPDATE_COMMIT}`,);
        expect(world.notifications[0]?.body,).not.toContain(`left ${TERMINAL_TITLE} as it was`,);
      },
    },),
    it({
      name: 'leaves every plugin alone when a lock file changed since the update commit, and says so',
      fn: async () => {
        await using temp = await mkdtempDisposable(join(scratchRoot(), 'plugin-bundles-lock-',),);
        const { world, } = await runPluginNight({
          temporaryRoot: temp.path,
          api: redRunApi(),
          gh: downloadWriter({
            files: { [BUNDLE_A]: NEW_A, [BUNDLE_B]: NEW_B, },
            afterWrite(savedWorld,) {
              const snapshot = new Map(savedWorld.history.get(UPDATE_COMMIT,),);
              snapshot.set('pnpm-lock.yaml', 'newer lock\n',);
              savedWorld.history.set('later', snapshot,);
              savedWorld.head = 'later';
            },
          },),
        },);
        expect(world.commits.filter(commit => commit.message.startsWith(BUNDLE_SUBJECT,),),).toEqual([],);
        expect(world.files.get(`/repo/${BUNDLE_A}`,),).toBe(OLD_A,);
        expect(world.files.get(`/repo/${BUNDLE_B}`,),).toBe(OLD_B,);
        expect(world.notifications[0]?.body,).toContain(`Plugin bundles: left ${GUARDRAIL} as it was`,);
        expect(world.notifications[0]?.body,).toContain(`Plugin bundles: left ${TERMINAL_TITLE} as it was`,);
        expect(world.notifications[0]?.body,).toContain(
          `a lock file changed since the update's commit ${UPDATE_COMMIT}: pnpm-lock.yaml`,
        );
      },
    },),
    it({
      name: 'ignores a pull request run of the commit and takes no artifact from it',
      fn: async () => {
        await using temp = await mkdtempDisposable(join(scratchRoot(), 'plugin-bundles-pull-request-',),);
        let branch = '';
        function answer(request: GhRequest,): GhResult | typeof NOT_SCRIPTED_ANSWER {
          const path = apiPathOf(request,);
          const method = apiMethodOf(request,);
          if ((method === 'GET') && path.includes('/workflows/push-checks.yml/runs'))
            return path.includes('event=workflow_dispatch')
              ? runsAnswer([runEntry({ id: 5, event: 'workflow_dispatch', conclusion: 'success', branch, }),],)
              : runsAnswer([runEntry({ id: 4, event: 'pull_request', }),],);
          if ((method === 'POST') && path.endsWith('/git/refs',)) {
            branch = (request.args.find(argument => argument.startsWith('ref=',),) ?? '')
              .replace('ref=refs/heads/', '',);
            return ok('{}',);
          }
          if ((method === 'POST') && path.endsWith('/dispatches',)) return ok('',);
          if ((method === 'DELETE') && path.includes('/git/refs/heads/')) return ok('',);
          if (path.includes('/actions/runs/5/jobs')) return jobsAnswer({ jobId: 5, conclusion: 'success', },);
          return NOT_SCRIPTED_ANSWER;
        }
        const { world, } = await runPluginNight({
          temporaryRoot: temp.path,
          api: answer,
          gh: downloadWriter({ files: { [BUNDLE_A]: NEW_A, }, },),
          pluginBundlesWait: { looks: 2, pauseMs: 0, },
        },);
        expect(world.apiCalls.some(call => apiPathOf(call,).includes('/actions/runs/4/jobs')),).toBe(false,);
        expect(world.ghCalls.some(call => (call.args[0] === 'run') && (call.args[1] === 'download')),).toBe(false,);
        expect(world.commits.filter(commit => commit.message.startsWith(BUNDLE_SUBJECT,),),).toEqual([],);
      },
    },),
  ],
},);
