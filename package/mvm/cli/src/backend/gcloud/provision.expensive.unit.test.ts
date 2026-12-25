/**
 Live, billed Google Cloud provisioning check.

 Marked `.expensive.` so `test:unit` skips it unless run with `--all` or by
 explicit path. It provisions a real, billed Compute Engine machine, so the
 owner has not authorized a billed run through this file and it only runs when
 `MVM_GCLOUD_LIVE_TEST` is `1`; otherwise it fails and names the variable (see
 `../fixture.fail-or-skip-a-live-billed-run-whose-need-is-absent.ts`). Run it deliberately, for example:

 ```sh
 MVM_GCLOUD_LIVE_TEST=1 pants --no-pantsd export-codegen //package/mvm/cli:test.gcloud
 ```

 What it calls, in order, so a reader can see the whole bill before running it:

 1. `gcloud compute zones list` and `gcloud compute machine-types list` in the
    selected zones, to choose the machine type;
 2. `gcloud compute instances create` for one spot `n4-highcpu-4` machine in
    one zone, with `--no-service-account --no-scopes`, no external address and
    the host's public key in metadata;
 3. `gcloud compute instances list` to see the machine the backend lists;
 4. `gcloud compute instances delete`, then two listing reads an interval
    apart, to destroy the machine and confirm it gone.

 A disposable guard destroys that one machine on scope exit, so a failed
 assertion still deletes what the run made. Nothing here runs `destroyAll` or
 asks for an empty project listing: other runs test against the one project at
 once, and their machines are theirs.

 @module
 */

import { randomBytes, } from 'node:crypto';

import {
  describe,
  expect,
  it,
  type NeedProbe,
  testWithItsNeeds,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  selectBackend,
  type Backend,
} from '../../../dist/final/node/index.mjs';
import {
  GCLOUD_PERMISSION_ABSENT_VARIABLE,
  howToGoOnWithoutAnAbsentNeed,
} from '../fixture.fail-or-skip-a-live-billed-run-whose-need-is-absent.ts';

//region Names

/**
 Environment variable a person sets to authorize this billed test explicitly.
 */
const LIVE_TEST_ENV = 'MVM_GCLOUD_LIVE_TEST';

/**
 Machine type this live check asks for, the cheapest measured spot type of the
 probe record.
 */
const LIVE_MACHINE_TYPE = 'n4-highcpu-4';

/**
 Zone the live check asks for, the probe record's measured Montreal zone.
 */
const LIVE_ZONE = 'northamerica-northeast1-a';

//endregion Names

/**
 What the live run needs: a person's explicit permission for a billed machine.

 @returns the lack of the permission, or nothing when it was given

 @example
 ```ts
 const { lack, } = probeThePermission();
 ```
 */
function probeThePermission(): NeedProbe {
  return (process.env[LIVE_TEST_ENV] === '1')
    ? {}
    : {
      lack: {
        reason: `${LIVE_TEST_ENV} is not 1, so nobody has permitted a billed Google Cloud machine`,
        variable: GCLOUD_PERMISSION_ABSENT_VARIABLE,
      },
    };
}

await describe({
  name: 'gcloud live provisioning (expensive, billed)',
  concurrency: 1,
  children: [
    it({
      name: 'creates one spot machine, lists it, destroys it and confirms it gone',
      ...testWithItsNeeds({ ...probeThePermission(), howToGoOn: howToGoOnWithoutAnAbsentNeed, fn: async () => {
        /**
         Machine name generated at run time; no label is written in this file.
         */
        const name = `live-${randomBytes(3,)
          .toString('hex',)}`;
        /**
         The Google Cloud backend selected through the registry.
         */
        const backend: Backend = await selectBackend('gcloud',);
        // Safety net: destroy this run's own machine on scope exit, even on a
        // thrown assertion, so a failed run does not leave a billed instance.
        await using _teardown = {
          async [Symbol.asyncDispose](): Promise<void> {
            try {
              await backend.destroy({ word: name, },);
            }
            catch (error: unknown) {
              // Exact terminal output this run reports; nothing is logged here.
              console.error(`live gcloud cleanup of ${name} failed: ${String(error,)}`,);
            }
          },
        };
        await backend.create({
          location: LIVE_ZONE,
          name,
          quotaWaitSeconds: 0,
          serverType: LIVE_MACHINE_TYPE,
        },);
        /**
         The machine as the backend lists it.
         */
        const listed = (await backend.list())
          .find(function ours(vm,) {
            return vm.name === name;
          },);
        expect(listed,).toBeDefined();
        expect(listed?.state,).toBe('running',);
        expect(listed?.region,).toBe('northamerica-northeast1',);
        expect(listed?.vcpus,).toBe(4,);
        expect(listed?.memoryGiB,).toBe(8,);
        await backend.destroy({ word: name, },);
        /**
         Whether the listing still names this run's machine.
         */
        const stillListed = (await backend.list())
          .some(function ours(vm,) {
            return vm.name === name;
          },);
        expect(stillListed,).toBe(false,);
      }, },),
      timeout: 900_000,
    },),
  ],
},);
