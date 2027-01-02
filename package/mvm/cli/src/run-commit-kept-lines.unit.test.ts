/**
 Controls for the two lines a `run-commit` prints about what it kept: one when
 a run starts, one when it ends. Each case runs the built `mvm` against the
 stand-ins of its backend and says what stood after the run.

 Every provider answer comes from a stand-in;
 no claim about a provider's real answers rests on them.

 @module
 */

import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import { GCLOUD_HYPERDISK_QUOTA_METRIC, } from '../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
  type Sandbox,
} from './fixture.cli-harness.ts';
import { it, } from './fixture.test-limits.ts';
import { copyGitRepository, } from './fixture.git-repository.ts';
import { appendFile, } from 'node:fs/promises';
import {
  beamEnv,
  prepareBeamWorld,
  readBeamWorld,
} from './backend/beam/fixture.beam-world.ts';
import {
  ENDED_RUN_NAME,
  endedRunOffers,
  prepareEndedRun,
  type EndedRunCase,
} from './backend/gcloud/fixture.gcloud-ended-run.ts';
import {
  readGcloudWorld,
} from './backend/gcloud/fixture.gcloud-world.ts';
import {
  awsRunCommitCase,
  awsWorldOf,
} from './backend/aws/fixture.aws-run-commit.ts';

/**
 The one zone the Google Cloud cases offer.
 */
const ZONE = 'northamerica-northeast1-a';

/**
 Runs one `mvm --backend gcloud run-commit` in a prepared case.

 @param args - words after the backend words

 @param prepared - prepared checkout and stand-in state

 @param sandbox - sandbox of the case

 @returns the exit status and both streams
 */
async function runAtGoogle({
  args = ['run-commit', '--name', ENDED_RUN_NAME, '--', 'true',],
  prepared,
  sandbox,
}: {
  readonly args?: readonly string[];
  readonly prepared: EndedRunCase;
  readonly sandbox: Sandbox;
},) {
  return await runCli({
    args,
    backendWords: ['--backend', 'gcloud',],
    cwd: prepared.work,
    env: prepared.env,
    sandbox,
  },);
}

/**
 A Google Cloud case with one zone offered and the given world beside it.

 @param sandbox - sandbox of the case

 @param world - extra stand-in world fields

 @returns the prepared case
 */
async function gcloudCase({
  sandbox,
  world = {},
}: {
  readonly sandbox: Sandbox;
  readonly world?: Parameters<typeof prepareEndedRun>[0]['world'];
},) {
  return await prepareEndedRun({
    sandbox,
    world: {
      ...endedRunOffers([ZONE,]),
      ...world,
    },
  },);
}

await describe({
  name: 'run-commit kept lines',
  children: [
    it({
      name: 'a first Google run starts from nothing and keeps its disk, and the next run starts from it',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const prepared = await gcloudCase({ sandbox, });
        const first = await runAtGoogle({ prepared, sandbox, });
        expect(first.exitCode,).toBe(0,);
        expect(first.stderr,).toContain(
          'starts from nothing on the gcloud provider, because no template for this name is kept there yet',
        );
        expect(first.stderr,).toContain(
          `kept the template ${ENDED_RUN_NAME} on the gcloud provider for the next run of this name; it holds the machine as this command left it, and the next run resets the checkout to the pushed commit; the disk expires 24 hours after it was made`,
        );
        expect((await readGcloudWorld({ state: prepared.state, })).disks ?? [],).toHaveLength(1,);
        const second = await runAtGoogle({ prepared, sandbox, });
        expect(second.exitCode,).toBe(0,);
        expect(second.stderr,).toContain(
          `starts from the prepared machine kept for ${ENDED_RUN_NAME} on the gcloud provider`,
        );
        expect(second.stderr,).toContain(
          `kept the template ${ENDED_RUN_NAME} on the gcloud provider for the next run of this name`,
        );
        expect((await readGcloudWorld({ state: prepared.state, })).disks ?? [],).toHaveLength(1,);
      },
    },),
    it({
      name: 'a failed Google command still keeps its disk, and a red second run starts from it',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const prepared = await gcloudCase({
          sandbox,
          world: { sshExitCode: 7, },
        });
        const failed = await runAtGoogle({
          args: ['run-commit', '--name', ENDED_RUN_NAME, '--', 'false',],
          prepared,
          sandbox,
        },);
        expect(failed.exitCode,).toBe(7,);
        expect(failed.stderr,).toContain(
          `kept the template ${ENDED_RUN_NAME} on the gcloud provider for the next run of this name`,
        );
        expect((await readGcloudWorld({ state: prepared.state, })).disks ?? [],).toHaveLength(1,);
        const second = await runAtGoogle({ prepared, sandbox, });
        expect(second.stderr,).toContain(
          `starts from the prepared machine kept for ${ENDED_RUN_NAME} on the gcloud provider`,
        );
      },
    },),
    it({
      name: 'Google with --keep-no-disk starts from nothing for that reason and keeps nothing',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const prepared = await gcloudCase({ sandbox, });
        const result = await runAtGoogle({
          args: ['run-commit', '--name', ENDED_RUN_NAME, '--keep-no-disk', '--', 'true',],
          prepared,
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain(
          'starts from nothing on the gcloud provider, because --keep-no-disk was asked for',
        );
        expect(result.stderr,).toContain(
          'kept nothing from this run on the gcloud provider, because --keep-no-disk was asked for',
        );
        expect((await readGcloudWorld({ state: prepared.state, })).disks ?? [],).toEqual([]);
      },
    },),
    it({
      name: 'Google when setup fails keeps nothing because setup failed before the command started',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const prepared = await gcloudCase({
          sandbox,
          world: {
            sshContainsReplies: [{
              contains: 'mvm-run-commit-setup-phase',
              exit_code: 125,
              stderr: 'apt failed\n',
              stdout: '',
            },],
          },
        });
        const result = await runAtGoogle({ prepared, sandbox, });
        expect(result.exitCode,).toBe(125,);
        expect(result.stderr,).toContain(
          'kept nothing from this run on the gcloud provider, because setup failed before the command started',
        );
        expect((await readGcloudWorld({ state: prepared.state, })).disks ?? [],).toEqual([]);
      },
    },),
    it({
      name: 'Google keeps nothing when its region disk limit is near',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const prepared = await gcloudCase({
          sandbox,
          world: {
            regionDiskQuotas: {
              'northamerica-northeast1': {
                [GCLOUD_HYPERDISK_QUOTA_METRIC]: { limit: 500, usage: 490, },
              },
            },
          },
        });
        const result = await runAtGoogle({
          args: ['run-commit', '--name', ENDED_RUN_NAME, '--quota-wait-seconds', '0', '--', 'true',],
          prepared,
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain(
          'kept nothing from this run on the gcloud provider, because this region has less disk quota left than one disk of this size needs',
        );
        expect((await readGcloudWorld({ state: prepared.state, })).disks ?? [],).toEqual([]);
      },
    },),
    it({
      name: 'a Beam first run keeps its template until it is removed and the next run starts from it',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareBeamWorld({ machines: {}, sandbox, });
        const copied = await copyGitRepository({ root: join(sandbox.home, 'fixture',), });
        await appendFile(
          join(sandbox.home, 'global-gitconfig',),
          `[url "${copied.bare}"]\n\tinsteadOf = https://example.invalid/owner/repo.git\n`,
        );
        const env = {
          ...beamEnv({ state, }),
          GIT_CONFIG_GLOBAL: join(sandbox.home, 'global-gitconfig',),
          GIT_CONFIG_NOSYSTEM: '1',
          PATH: `${sandbox.bin}:/usr/bin`,
        };
        async function runAtBeam() {
          return await runCli({
            args: ['run-commit', '--', 'true',],
            backendWords: ['--backend', 'beam',],
            cwd: copied.work,
            env,
            sandbox: { ...sandbox, },
          },);
        }
        const first = await runAtBeam();
        expect(first.exitCode,).toBe(0,);
        expect(first.stderr,).toContain('starts from nothing on the beam provider, because no template for this name is kept there yet',);
        expect(first.stderr,).toContain('kept the template',);
        expect(first.stderr,).toContain('on the beam provider for the next run of this name; it holds the machine as this command left it, and the next run resets the checkout to the pushed commit; the template expires 24 hours after it was made, or remove it sooner with `mvm --backend beam remove-template ');
        expect(Object.keys((await readBeamWorld({ state, })).templates ?? {},),).toHaveLength(1,);
        const second = await runAtBeam();
        expect(second.exitCode,).toBe(0,);
        expect(second.stderr,).toContain('starts from the prepared machine kept for',);
      },
    },),
    it({
      name: 'a Beam run whose template cannot be saved says why in its end line',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: { templateCreateFails: 'template store is full', },
        },);
        const copied = await copyGitRepository({ root: join(sandbox.home, 'fixture',), });
        await appendFile(
          join(sandbox.home, 'global-gitconfig',),
          `[url "${copied.bare}"]\n\tinsteadOf = https://example.invalid/owner/repo.git\n`,
        );
        const env = {
          ...beamEnv({ state, }),
          GIT_CONFIG_GLOBAL: join(sandbox.home, 'global-gitconfig',),
          GIT_CONFIG_NOSYSTEM: '1',
          PATH: `${sandbox.bin}:/usr/bin`,
        };
        const result = await runCli({
          args: ['run-commit', '--', 'true',],
          backendWords: ['--backend', 'beam',],
          cwd: copied.work,
          env,
          sandbox: { ...sandbox, },
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain(
          'kept nothing from this run on the beam provider, because the template could not be saved: the beam command for saving template',
        );
        expect(result.stderr,).toContain('template store is full',);
        expect(Object.keys((await readBeamWorld({ state, })).templates ?? {},),).toEqual([],);
      },
    },),
    it({
      name: 'an Amazon run starts from nothing and keeps nothing because Amazon keeps no new template',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf(),
        },);
        const result = await made.mvm([
          'run-commit',
          '--location',
          'us-east-1',
          '--no-run-report',
          '--',
          'true',
        ],);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain(
          'starts from nothing on the aws provider, because it keeps no template between runs',
        );
        expect(result.stderr,).toContain(
          'kept nothing from this run on the aws provider, because it keeps no template between runs',
        );
      },
    },),
  ],
},);
