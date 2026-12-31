/**
 Live, billed OVHcloud provisioning check.

 Marked `.expensive.` so `test:unit` skips it unless run with `--all` or by
 explicit path. It provisions a real, billed instance, so it only runs when the
 five names are in the environment or the repository's encrypted `.env.local.json`;
 otherwise it fails and names what is missing (see
 `../fixture.fail-or-skip-a-live-billed-run-whose-need-is-absent.ts`). Run it deliberately, for
 example:

 ```sh
 pants --no-pantsd export-codegen //package/mvm/cli:test.ovh
 ```

 What it calls, in order, so a reader can see the whole bill before running it:

 1. `GET /1.0/auth/time`, once, for the clock correction every request signs with.
 2. `GET /v1/cloud/project/<project>/region`, then one `GET .../region/<name>`
    per region, to find the regions a create may use.
 3. `GET .../quota`, once, for the instance, core and memory room of every region.
 4. `GET .../region/<name>/flavor` and `GET .../image?region=<name>` in the first
    region whose quota can hold the machine and which has a flavor in stock, to
    pick the smallest one and the image.
 5. `GET .../sshkey`, and `POST .../sshkey` when this key is not there yet.
 6. `POST .../instance` with `monthlyBilling: false`, after the backend chose the
    smallest general-purpose size with at least two vCPUs and 4 GiB of memory,
    then `GET .../instance/<id>` every three seconds until the instance reports
    `ACTIVE`.
 7. `GET .../instance/<id>`, once, for the standing instance's answer exactly as
    OVHcloud sent it, which is written to the file
    `MVM_LIVE_ANSWER_PATH` names so a round can keep it as evidence.
 8. `ssh` probes until the login account the image names answers, then one
    `uname -a`, then one `scp` in and one `scp` out of `/tmp/mvm-live.txt`.
 9. `DELETE .../instance/<id>`, which is what stops the meter.
10. `GET .../instance`, and the test fails if the listing still names the
    machine this run made.

 A disposable guard destroys that one machine on scope exit, so a failed
 assertion still deletes what the run made. Nothing here runs `destroyAll` or
 asks for an empty listing: several runs test against the one project at once,
 and the other machines in it are theirs.

 @module
 */

import { randomBytes, } from 'node:crypto';
import {
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
  type NeedProbe,
  testWithItsNeeds,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  credentialStoreFailureText,
  credentialValueOf,
  loadBackendCredentials,
  NO_CREDENTIAL_STORE_FAILURE,
  NO_CREDENTIAL_VALUE,
  readInstanceAnswer,
  selectBackend,
} from '../../../dist/final/node/index.mjs';
import {
  OVH_KEYS_ABSENT_VARIABLE,
  OVH_PERMISSION_ABSENT_VARIABLE,
  howToGoOnWithoutAnAbsentNeed,
} from '../fixture.fail-or-skip-a-live-billed-run-whose-need-is-absent.ts';

//region Names

/**
 Environment variable a person sets to authorize this billed test explicitly.
 */
const LIVE_TEST_ENV = 'MVM_OVH_LIVE_TEST';

/**
 The five names this test needs, in the order the backend requires them.
 */
const REQUIRED_NAMES = [
  'OVH_ENDPOINT',
  'OVH_APPLICATION_KEY',
  'OVH_APPLICATION_SECRET',
  'OVH_CONSUMER_KEY',
  'MVM_OVH_PROJECT_ID',
];

/**
 Path the file round trip uses inside the instance. Any login account can write
 it, so the test does not assume a home directory.
 */
const GUEST_PATH = '/tmp/mvm-live.txt';

/**
 Name of the environment variable a round sets to keep the standing instance's
 answer outside this file's disposable scratch root, which expiry removes.
 */
const ANSWER_PATH_VARIABLE = 'MVM_LIVE_ANSWER_PATH';

/**
 Fewest virtual CPUs this run asks for, which is what a guest building this
 repository's Rust code needs.
 */
const ASKED_VCPUS = 2;

/**
 Least memory this run asks for, in gibibytes.
 */
const ASKED_MEMORY_GIB = 4;

//endregion Names

/**
 What the live run needs: a person's explicit permission for a billed instance, then every one of the five names, from
 the environment or the encrypted store. The names alone permit nothing: every run on this computer finds them.

 @returns the lack of the permission or of each name not found, or nothing when all are there

 @example
 ```ts
 const { lack, } = await probeTheKeys();
 ```
 */
async function probeTheKeys(): Promise<NeedProbe> {
  if (process.env[LIVE_TEST_ENV] !== '1') {
    return {
      lack: {
        reason: `${LIVE_TEST_ENV} is not 1, so nobody has permitted a billed OVHcloud instance`,
        variable: OVH_PERMISSION_ABSENT_VARIABLE,
      },
    };
  }
  await loadBackendCredentials({ kind: 'ovh', },);
  /**
   The names neither the environment nor the store holds.
   */
  const absent = REQUIRED_NAMES.filter(function isAbsent(name,) {
    return credentialValueOf({ name, },) === NO_CREDENTIAL_VALUE;
  },);
  if (absent.length === 0) {
    return {};
  }
  /**
   Why the encrypted store could not supply them, when reading it failed.
   */
  const failure = credentialStoreFailureText({ kind: 'ovh', },);
  return {
    lack: {
      reason: `${absent.join(', ',)} ${(absent.length === 1) ? 'is' : 'are'} in neither the environment nor the repository's encrypted .env.local.json${
        (failure === NO_CREDENTIAL_STORE_FAILURE) ? '' : ` (reading that store failed: ${failure})`
      }`,
      variable: OVH_KEYS_ABSENT_VARIABLE,
    },
  };
}

/**
 Whether the run has the permission and the keys, asked before the test is named.
 */
const KEYS = await probeTheKeys();

await describe({
  name: 'ovh live provisioning (expensive, billed)',
  concurrency: 1,
  children: [
    it({
      name: 'provisions, execs, transfers, destroys, and leaves no machine behind',
      ...testWithItsNeeds({ ...KEYS, howToGoOn: howToGoOnWithoutAnAbsentNeed, fn: async () => {
        const backend = await selectBackend('ovh',);
        const suffix = randomBytes(3,)
          .toString('hex',);
        const name = `live-${suffix}`;

        // Safety net: destroy this run's own machine on scope exit, even on a thrown
        // assertion, so a failed run does not leave a billed instance. Machines of
        // other runs in the same project are left alone.
        await using _teardown = {
          async [Symbol.asyncDispose](): Promise<void> {
            /**
             Whether the project still lists the machine this run made.
             */
            const listed = (await backend.list()).some(function ownMachine(vm,) {
              return vm.name === name;
            },);
            if (listed) {
              await backend.destroy({ word: name, },);
            }
          },
        };

        // Create asks for a floor of two vCPUs and 4 GiB, so the cheapest size
        // that meets both wins rather than the smallest in stock. The backend
        // prints the size it picked and its hourly price before it creates.
        await backend.create({
          memoryGiB: ASKED_MEMORY_GIB,
          name,
          vcpus: ASKED_VCPUS,
        },);

        /**
         The machine as the backend lists it, which is where the size it was
         actually given can be read back.
         */
        const sized = (await backend.list())
          .find(function ours(vm,) {
            return vm.name === name;
          },);
        // Exact terminal output this run reports; no logger is configured here.
        console.log(
          `live: asked at least ${String(ASKED_VCPUS,)} vCPUs and ${String(ASKED_MEMORY_GIB,)} GiB; the backend lists ${String(sized?.vcpus,)} vCPUs and ${String(sized?.memoryGiB,)} GiB`,
        );
        expect(sized?.vcpus,).toBeGreaterThanOrEqual(ASKED_VCPUS,);
        expect(sized?.memoryGiB,).toBeGreaterThanOrEqual(ASKED_MEMORY_GIB,);

        /**
         Provider's own identifier for the machine this run made, which the same
         listing read back for its size carries.
         */
        if (sized?.identifier === undefined) {
          throw new Error(
            `the listing names no instance identifier for ${name}, so its answer as OVHcloud sent it cannot be read`,
          );
        }
        /**
         The standing machine's answer exactly as OVHcloud sent it, read once and
         before any narrowing, so a round can see which image fields the provider
         answered with and which it left out.
         */
        const answer = await readInstanceAnswer({ instanceId: sized.identifier, },);
        /**
         Where this read's answer is kept: the round's own path when it named one,
         else this file's disposable scratch root.
         */
        const answerPath = process.env[ANSWER_PATH_VARIABLE] ?? join(
          scratchRoot(),
          'instance-answer.json',
        );
        await writeFile(
          answerPath,
          `${JSON.stringify(answer, null, 2,) ?? 'null'}\n`,
        );
        // Exact terminal output this run reports: the path alone, because the
        // answer holds this project's identifiers and the machine's address.
        console.log(`live: the standing instance's answer as OVHcloud sent it is kept in ${answerPath}`);

        /**
         Result of one command run inside the instance.
         */
        const execResult = await backend.exec({
          name,
          words: ['uname -a',],
        },);
        expect(execResult.exitCode,).toBe(0,);
        expect(execResult.stdout,).toContain('Linux',);

        /**
         Throwaway host directory holding the file that is pushed.
         */
        const dir = await mkdtemp(join(
          scratchRoot(),
          'mvm-live-',
        ),);
        /**
         Host path of the file that is pushed and pulled back.
         */
        const localPath = join(
          dir,
          'in.txt',
        );
        /**
         Payload the round trip must return unchanged.
         */
        const payload = `payload-${suffix}`;
        await writeFile(
          localPath,
          payload,
        );
        await backend.pushFile({
          name,
          guestPath: GUEST_PATH,
          hostPath: localPath,
        },);
        /**
         Bytes read back out of the instance.
         */
        const pulled = await backend.pullFile({
          guestPath: GUEST_PATH,
          name,
        },);
        expect(pulled.toString('utf8',),).toContain(payload,);
        await rm(
          dir,
          {
            force: true,
            recursive: true,
          },
        );

        await backend.destroy({ word: name, },);
        /**
         What the listing still holds of this run's machine, which must be nothing.
         Machines of other runs in the project are not looked at.
         */
        const remaining = (await backend.list())
          .map(function vmName(vm,) {
            return vm.name;
          },)
          .filter(function ownMachine(listedName,) {
            return listedName === name;
          },);
        expect(remaining,).toEqual([],);
      }, },),
      timeout: 900_000,
    },),
  ],
},);
