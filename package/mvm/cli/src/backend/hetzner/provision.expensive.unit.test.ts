/**
 Live, billed Hetzner provisioning check.
 
 Marked `.expensive.` so `test:unit` skips it unless run with `--all` or by
 explicit path. It provisions real, billed servers, so it only runs when
 a person set `MVM_HETZNER_LIVE_TEST` to `1` and
 `HCLOUD_TOKEN` is in the environment or the repository's encrypted
 `.env.local.json`; otherwise it fails and names what is missing (see
 `../fixture.fail-or-skip-a-live-billed-run-whose-need-is-absent.ts`). Run it deliberately, for
 example:
 
 ```sh
 MVM_HETZNER_LIVE_TEST=1 node package/mvm/cli/src/backend/hetzner/provision.expensive.unit.test.ts
 ```
 
 It provisions a throwaway server, execs a command, round-trips a file,
 clones, lists, then destroys these two servers and confirms them gone (a
 safety-net disposable also tears them down on failure). Every other server of
 the account stays.
 
 @module
 */

import { randomBytes, } from 'node:crypto';
import {
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  describe,
  expect,
  it,
  type NeedProbe,
  testWithItsNeeds,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { join, } from 'node:path';


import {
  credentialStoreFailureText,
  credentialValueOf,
  loadBackendCredentials,
  NO_CREDENTIAL_STORE_FAILURE,
  NO_CREDENTIAL_VALUE,
  selectBackend,
} from '../../../dist/final/node/index.mjs';
import {
  HCLOUD_TOKEN_ABSENT_VARIABLE,
  HETZNER_PERMISSION_ABSENT_VARIABLE,
  howToGoOnWithoutAnAbsentNeed,
} from '../fixture.fail-or-skip-a-live-billed-run-whose-need-is-absent.ts';

/**
 Environment variable a person sets to authorize this billed test explicitly.
 */
const LIVE_TEST_ENV = 'MVM_HETZNER_LIVE_TEST';

/**
 What the live run needs: a person's explicit permission for billed servers, then a token, from the environment or the
 encrypted store. The token alone permits nothing: every run on this computer finds it.

 @returns the lack of the permission or the token, or nothing when both are there

 @example
 ```ts
 const { lack, } = await probeTheToken();
 ```
 */
async function probeTheToken(): Promise<NeedProbe> {
  if (process.env[LIVE_TEST_ENV] !== '1') {
    return {
      lack: {
        reason: `${LIVE_TEST_ENV} is not 1, so nobody has permitted a billed Hetzner server`,
        variable: HETZNER_PERMISSION_ABSENT_VARIABLE,
      },
    };
  }
  await loadBackendCredentials({ kind: 'hetzner', },);
  if (credentialValueOf({ name: 'HCLOUD_TOKEN', },) !== NO_CREDENTIAL_VALUE) {
    return {};
  }
  /**
   Why the encrypted store could not supply the token, when reading it failed.
   */
  const failure = credentialStoreFailureText({ kind: 'hetzner', },);
  return {
    lack: {
      reason: `HCLOUD_TOKEN is in neither the environment nor the repository's encrypted .env.local.json${
        (failure === NO_CREDENTIAL_STORE_FAILURE) ? '' : ` (reading that store failed: ${failure})`
      }`,
      variable: HCLOUD_TOKEN_ABSENT_VARIABLE,
    },
  };
}

/**
 Whether the run has the permission and a token, asked before the test is named.
 */
const TOKEN = await probeTheToken();

await describe({
  name: 'hetzner live provisioning (expensive, billed)',
  concurrency: 1,
  children: [
    it({
      name: 'provisions, execs, transfers, clones, lists, and tears down',
      ...testWithItsNeeds({ ...TOKEN, howToGoOn: howToGoOnWithoutAnAbsentNeed, fn: async () => {
        const backend = await selectBackend('hetzner',);
        const suffix = randomBytes(3,)
          .toString('hex',);
        const name = `live-${suffix}`;
        const cloneName = `live-${suffix}-c`;

        // Safety net: destroy this run's own two servers on scope exit, even on a
        // thrown assertion, so a failed run does not leak billed servers. Never
        // `destroyAll`: the account also holds the servers of other runs.
        await using _teardown = {
          async [Symbol.asyncDispose](): Promise<void> {
            const standing = new Set((await backend.list()).map(function vmName(vm,) {
              return vm.name;
            },),);
            for (const own of [
              name,
              cloneName,
            ]) {
              if (!standing.has(own,))
                continue;
              try {
                // oxlint-disable-next-line no-await-in-loop -- one server at a time, so a failure names its server
                await backend.destroy({ word: own, },);
              }
              catch (error: unknown) {
                // Exact terminal output this run reports; nothing is logged here.
                console.error(`live hetzner cleanup of ${own} failed: ${String(error,)}`,);
              }
            }
          },
        };

        await backend.create({ name, },);

        const execResult = await backend.exec({
          name,
          words: ['uname -a',],
        },);
        expect(execResult.exitCode,).toBe(0,);
        expect(execResult.stdout,).toContain('Linux',);

        const dir = await mkdtemp(join(
          scratchRoot(),
          'mvm-live-',
        ),);
        const localPath = join(
          dir,
          'in.txt',
        );
        const payload = `payload-${suffix}`;
        await writeFile(
          localPath,
          payload,
        );
        await backend.pushFile({
          name,
          hostPath: localPath,
          guestPath: '/root/mvm-live.txt',
        },);
        const pulled = await backend.pullFile({
          name,
          guestPath: '/root/mvm-live.txt',
        },);
        expect(pulled.toString('utf8',),).toContain(payload,);
        await rm(
          dir,
          {
            force: true,
            recursive: true,
          },
        );

        await backend.clone({
          destination: cloneName,
          source: name,
        },);
        const names = (await backend.list()).map(function vmName(vm,) {
          return vm.name;
        },);
        expect(names,).toContain(name,);
        expect(names,).toContain(cloneName,);

        await backend.destroy({ word: cloneName, },);
        await backend.destroy({ word: name, },);
        const left = (await backend.list()).map(function vmName(vm,) {
          return vm.name;
        },);
        expect(left,).not.toContain(name,);
        expect(left,).not.toContain(cloneName,);
      }, },),
    },),
  ],
},);
