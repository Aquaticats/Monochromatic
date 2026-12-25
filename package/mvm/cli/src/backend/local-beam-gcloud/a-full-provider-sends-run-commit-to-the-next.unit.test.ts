/**
 Controls for a `run-commit` on the virtual provider when a provider refuses for
 its quota: the run goes on to another provider, the refusal names every
 provider, a run on which all are full waits for whichever has room first, and
 the owner is told once.

 Beam and Google Cloud are the package's command stand-ins behind the real
 `run-commit` ports, and `notify-send` is a stand-in that writes down each call.

 @module
 */

import {
  chmod,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import spawn from 'nano-spawn';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import type { GcloudPricedOffer, } from '../../../dist/final/node/index.mjs';
import {
  checkedSandboxEnvironment,
  createSandbox,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import {
  it,
  LAST_RESORT_MS,
  UNDECIDING_QUOTA_WAIT_SECONDS,
} from '../../fixture.test-limits.ts';
import {
  beamCalls,
  beamEnv,
  prepareBeamWorld,
} from '../beam/fixture.beam-world.ts';
import {
  endedRunOffers,
  prepareEndedRun,
} from '../gcloud/fixture.gcloud-ended-run.ts';
import {
  gcloudCalls,
  type GcloudWorld,
} from '../gcloud/fixture.gcloud-world.ts';
import type { FullProviderCase, } from './fixture.run-commit-full-provider-child.ts';
import { finishedInTime, } from '../../fixture.wait-with-an-end.ts';

//region Fixtures

/**
 The child that runs the built virtual provider.
 */
const CHILD_PATH = join(
  import.meta.dirname,
  'fixture.run-commit-full-provider-child.ts',
);

/**
 Refusals no case outlasts, so a provider given this many stays full.
 */
const ALWAYS = Number.MAX_SAFE_INTEGER;

/**
 Two zones of one region, and one of another.
 */
const ZONE_A = 'northamerica-northeast1-a';
const ZONE_B = 'northamerica-northeast1-b';
const OTHER_REGION_ZONE = 'us-east1-b';

/**
 One Google Cloud offer, cheaper than any Beam tier so it is asked first.

 @param zone - zone of the offer

 @returns the offer

 @example
 ```ts
 offerIn('us-east1-b');
 ```
 */
function offerIn(zone: string,): GcloudPricedOffer {
  return {
    custom: false,
    machineType: 'n4-highcpu-4',
    model: 'SPOT',
    priceStatus: 'current',
    priceUsdPerHour: Number.MIN_VALUE,
    region: zone.slice(
      0,
      zone.lastIndexOf('-',),
    ),
    zone,
  };
}

/**
 What one run came to.
 */
type Ran = {
  readonly beamCreates: number;
  readonly exitCode: number;
  /**
   Zones Google Cloud was asked to make a machine in, in order.
   */
  readonly gcloudZones: readonly string[];
  readonly notifications: number;
  readonly stderr: string;
};

/**
 Runs one `run-commit` over the two stand-ins.

 @param beamRefusals - creates Beam refuses for its quota before it has room

 @param gcloud - what the Google Cloud stand-in refuses

 @param offers - Google Cloud offers, or the words of a failed listing

 @param quotaWaitSeconds - the command's quota wait, or omitted for none

 @returns what the run came to

 @example
 ```ts
 const ran = await runOver({ beamRefusals: 0, gcloud: { createQuotaRefusals: ALWAYS, }, });
 ```
 */
async function runOver({
  beamRefusals,
  gcloud,
  offers = [
    offerIn(ZONE_A,),
    offerIn(ZONE_B,),
  ],
  quotaWaitSeconds,
}: {
  readonly beamRefusals: number;
  readonly gcloud: GcloudWorld;
  readonly offers?: FullProviderCase['gcloudOffers'];
  readonly quotaWaitSeconds?: number;
},): Promise<Ran> {
  await using sandbox: Sandbox = await createSandbox({},);
  /**
   Checkout with a pushed commit, and Google Cloud's side of the case.
   */
  const prepared = await prepareEndedRun({
    sandbox,
    world: {
      ...endedRunOffers([
        ZONE_A,
        ZONE_B,
        OTHER_REGION_ZONE,
      ],),
      ...gcloud,
    },
  },);
  /**
   Beam's side of the case.
   */
  const beamState = await prepareBeamWorld({
    machines: {},
    sandbox,
    scenario: { quotaRefusalsBeforeRoom: beamRefusals, },
  },);
  /**
   File the notifier writes one line in for each call.
   */
  const told = join(
    sandbox.state,
    'notifications',
  );
  await mkdir(
    sandbox.bin,
    { recursive: true, },
  );
  await writeFile(
    join(
      sandbox.bin,
      'notify-send',
    ),
    `#!/bin/sh\necho told >> '${told}'\n`,
  );
  await chmod(
    join(
      sandbox.bin,
      'notify-send',
    ),
    0o755,
  );
  /**
   The case handed to the child.
   */
  const given: FullProviderCase = {
    gcloudOffers: offers,
    ...((quotaWaitSeconds === undefined) ? {} : { quotaWaitSeconds, }),
  };
  /**
   Exit status and standard error of the child.
   */
  const ended = await (async function runChild() {
    try {
      /**
       A run that exited zero.
       */
      const ran = await finishedInTime({
        running: spawn(
          process.execPath,
          [
            CHILD_PATH,
            JSON.stringify(given,),
          ],
          {
            cwd: prepared.work,
            env: checkedSandboxEnvironment({
              env: {
                ...prepared.env,
                ...beamEnv({ state: beamState, }),
                // Every retry at once: a case counts tries, not time.
                MVM_GCLOUD_QUOTA_RETRY_MS: '1',
              },
              home: sandbox.home,
            },),
            timeout: LAST_RESORT_MS,
          },
        ),
      },);
      return {
        exitCode: 0,
        stderr: ran.stderr,
      };
    }
    catch (error: unknown) {
      if (!(Error.isError(error,) && ('stderr' in error) && ('exitCode' in error)))
        throw error;
      return {
        exitCode: Number(error.exitCode,),
        stderr: String(error.stderr,),
      };
    }
  })();
  /**
   Calls the notifier wrote down, none when it wrote no file.
   */
  const notifications = await (async function readTold(): Promise<number> {
    try {
      return (await readFile(
        told,
        'utf8',
      )).split('\n',)
        .filter(function written(line,) {
          return line !== '';
        },)
        .length;
    }
    catch (error: unknown) {
      if (Error.isError(error,) && ('code' in error) && (error.code === 'ENOENT'))
        return 0;
      throw error;
    }
  })();
  return {
    beamCreates: (await beamCalls({ state: beamState, },)).filter(function isNewMachine(call,) {
      return call.includes('vm',) && call.includes('new',);
    },)
      .length,
    exitCode: ended.exitCode,
    gcloudZones: (await gcloudCalls({ state: prepared.state, },)).flatMap(function zoneOfCreate(call,) {
      if ((call[0] !== 'compute') || (call[1] !== 'instances') || (call[2] !== 'create'))
        return [];
      return call.flatMap(function zoneWord(word,) {
        return word.startsWith('--zone=',) ? [word.slice('--zone='.length,),] : [];
      },);
    },),
    notifications,
    stderr: ended.stderr,
  };
}

//endregion Fixtures

await describe({
  name: 'a full provider and run-commit on the virtual provider',
  concurrency: 1,
  children: [
    it({
      name: 'runs on Beam when Google Cloud refuses for its quota, asking Google Cloud once',
      fn: async () => {
        const ran = await runOver({
          beamRefusals: 0,
          gcloud: { createQuotaRefusals: ALWAYS, },
        },);
        expect(ran.stderr,).toContain('on the beam provider',);
        expect(ran.exitCode,).toBe(0,);
        expect(ran.gcloudZones,).toEqual([ZONE_A,],);
        expect(ran.notifications,).toBe(0,);
      },
    },),
    it({
      name: 'takes Beam at once when a quota wait is given, not after waiting at Google Cloud',
      fn: async () => {
        const ran = await runOver({
          beamRefusals: 0,
          gcloud: { createQuotaRefusals: ALWAYS, },
          quotaWaitSeconds: Number(UNDECIDING_QUOTA_WAIT_SECONDS,),
        },);
        expect(ran.stderr,).toContain('on the beam provider',);
        expect(ran.gcloudZones,).toEqual([ZONE_A,],);
      },
    },),
    it({
      name: 'names Google Cloud, Beam and this workstation when both clouds refuse and the wait is zero',
      fn: async () => {
        const ran = await runOver({
          beamRefusals: ALWAYS,
          gcloud: { createQuotaRefusals: ALWAYS, },
          quotaWaitSeconds: 0,
        },);
        /**
         The refusal the command ended with.
         */
        const refusal = ran.stderr
          .slice(ran.stderr
            .indexOf('refused: mvm run-commit could not create',),);
        expect(refusal,).toContain('gcloud: creating',);
        expect(refusal,).toContain('beam: creating',);
        expect(refusal,).toContain('this workstation (libvirt): virsh is not installed here',);
        expect(ran.exitCode,).toBe(1,);
        // One quota covers every Beam tier and every Google Cloud offer of the project.
        expect(ran.beamCreates,).toBe(1,);
        expect(ran.gcloudZones,).toEqual([ZONE_A,],);
        expect(ran.notifications,).toBe(1,);
      },
    },),
    it({
      name: 'starts on Beam when both are full and Beam has room first',
      fn: async () => {
        const ran = await runOver({
          beamRefusals: 1,
          gcloud: { createQuotaRefusals: ALWAYS, },
        },);
        expect(ran.stderr,).toContain('waiting for room for',);
        expect(ran.stderr,).toContain('on the beam provider',);
        expect(ran.exitCode,).toBe(0,);
      },
    },),
    it({
      name: 'starts on Google Cloud when both are full and Google Cloud has room first',
      fn: async () => {
        const ran = await runOver({
          beamRefusals: ALWAYS,
          gcloud: { createQuotaRefusals: 1, },
        },);
        expect(ran.stderr,).toContain('on the gcloud provider',);
        expect(ran.exitCode,).toBe(0,);
      },
    },),
    it({
      name: 'ends at the quota wait deadline, having asked again and told the owner once',
      fn: async () => {
        const ran = await runOver({
          beamRefusals: ALWAYS,
          gcloud: { createQuotaRefusals: ALWAYS, },
          quotaWaitSeconds: 1,
        },);
        expect(ran.stderr,).toContain('It waited 1 seconds for room before the deadline passed',);
        expect(ran.beamCreates,).toBeGreaterThan(1,);
        expect(ran.notifications,).toBe(1,);
        expect(ran.exitCode,).toBe(1,);
      },
    },),
    it({
      name: 'asks Beam before another Google Cloud offer after one family quota, and keeps the other region',
      fn: async () => {
        const ran = await runOver({
          beamRefusals: ALWAYS,
          gcloud: {
            familyQuotaRefusals: [
              {
                metric: 'N4_CPUS',
                region: 'northamerica-northeast1',
              },
            ],
          },
          offers: [
            offerIn(ZONE_A,),
            offerIn(ZONE_B,),
            offerIn(OTHER_REGION_ZONE,),
          ],
        },);
        expect(ran.stderr,).toContain('on the gcloud provider',);
        // The second zone of the refused region draws on the same quota and is not asked.
        expect(ran.gcloudZones,).toEqual([
          ZONE_A,
          OTHER_REGION_ZONE,
        ],);
        expect(ran.beamCreates,).toBe(1,);
        expect(ran.notifications,).toBe(0,);
      },
    },),
    it({
      name: 'names Google Cloud with the reason when its offers cannot be listed',
      fn: async () => {
        const ran = await runOver({
          beamRefusals: ALWAYS,
          gcloud: {},
          offers: 'the stand-in listing is down',
          quotaWaitSeconds: 0,
        },);
        expect(ran.stderr,).toContain(
          'the gcloud provider: its offers could not be listed: the stand-in listing is down',
        );
        expect(ran.exitCode,).toBe(1,);
      },
    },),
  ],
},);
