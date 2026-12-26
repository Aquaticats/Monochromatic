/**
 The SSH readiness probe of a Google Cloud run-commit, against the stand-in
 gcloud: the probe uses `gcloud compute ssh` when no kept connection can be
 held, and nothing here is a claim about what the real programs do.
 */

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import { waitForGcloudRunCommitSsh, } from '../../../dist/final/node/index.mjs';
import {
  checkedSandboxEnvironment,
  createSandbox,
} from '../../fixture.cli-harness.ts';
import { it, } from '../../fixture.test-limits.ts';
import {
  gcloudCalls,
  gcloudEnv,
  prepareGcloudWorld,
} from './fixture.gcloud-world.ts';

//region Constants

/**
 Zone the stand-in world offers.
 */
const ZONE = 'northamerica-northeast1-a';

/**
 Region of {@link ZONE}.
 */
const REGION = 'northamerica-northeast1';

/**
 Project id the stand-in world uses.
 */
const PROJECT = 'blue-example-project';

/**
 Machine name without mvm's prefix.
 */
const MACHINE_NAME = 'dev';

//endregion Constants

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'falls back to gcloud compute ssh when no kept connection folder can be held',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Stand-in world holding one machine.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            instances: [{
              id: '111',
              name: `mvm-${MACHINE_NAME}`,
              zone: ZONE,
            },],
            project: PROJECT,
            zones: [{
              name: ZONE,
              region: REGION,
            },],
          },
        },);
        /**
         Variables of this case, with no runtime folder so no kept connection can stand.
         */
        const env: Readonly<Record<string, string>> = {
          ...checkedSandboxEnvironment({
            env: {
              ...gcloudEnv({ state, }),
              MVM_GCLOUD_PROJECT: PROJECT,
              MVM_GCLOUD_ZONES: ZONE,
            },
            home: sandbox.home,
          },),
        };
        // This file runs one case in its own process, so the variables need no restore.
        Object.assign(process.env, env,);
        await waitForGcloudRunCommitSsh({
          name: MACHINE_NAME,
          pollMs: 1,
          rl: { info(): void {}, },
          timeoutMs: 10_000,
        },);
        /**
         What the stand-in gcloud was asked, one joined line per call.
         */
        const calls = (await gcloudCalls({ state, },))
          .map(function lineOf(words,) {
            return words.join(' ',);
          },);
        expect(calls.some(function isSshProbe(line,) {
          return line.includes('compute ssh',) && line.includes('--command=true',);
        },),).toBe(true,);
      },
      timeout: 30_000,
    },),
  ],
},);

//endregion Cases
