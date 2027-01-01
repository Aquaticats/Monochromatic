/**
 Unit tests for the one read a command makes of the project's instance listing
 when it resolves a machine by it: a read the provider does not answer is sent
 again, up to the bound the provider states for one request, a read refused as a
 wrong request is never sent again, and a bound every read failed at ends the
 command before it changes anything at the provider, with OVHcloud's own line,
 the count of reads, and the command to run again.

 The cases run at one at a time because each installs this backend's environment
 for the length of its own scope, and that environment is the process's.

 Every answer here is a stand-in written by hand from OVHcloud's schema of the
 cloud API, never a recording, so nothing in this file claims what OVHcloud
 really answers. No request leaves this process: `installStandIn` owns `fetch`
 for the length of each case. The `scp` a push runs is this package's stand-in
 executable, which records the argv it was given.

 @module
 */

import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  findMvmInstance,
  maskProjectId,
  ovhCreate,
  ovhDestroy,
  selectBackend,
  type OvhInstance,
} from '../../../dist/final/node/index.mjs';
import {
  cloudPath,
  errorFrom,
  failureAnswer,
  FAKE_SSH_PATH,
  installEnv,
  instanceAnswer,
  jsonAnswer,
  scriptedStandIn,
  serverErrorAnswer,
  sshCalls,
  STAND_IN_PROJECT,
  withEnv,
} from './fixture.ovh-api-stand-in.ts';
import { it, } from '../../fixture.test-limits.ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';

//region Constants

/**
 How many reads of the project's listing one command that resolves a machine by it
 may make, the first one included.

 Three is the most attempts the provider's own client allows one request
 (`github.com/ovh/sdk-python`, `src/ovhcloud/_core/_retry.py`, `MAX_RETRY_ATTEMPTS`:
 "The most attempts a request may make, the first one included", read on
 2026-12-01), and the bound this package takes for one resolving read is that one.
 Written here as the provider states it, so a case holds the count its message
 carries rather than a number read back out of the module under test.
 */
const READS_ONE_RESOLUTION_MAY_MAKE = 3;

//endregion Constants

//region Helpers

/**
 The backend's own push, which is the operation `mvm --backend ovh push` runs: the
 backend the command selects answers `pushFile` with it
 (`package/mvm/cli/src/backend/ovh/index.ts`), so a case reaches the real one
 without this package exporting it for the test's sake.

 @param args - the name, host path and guest path a push is given

 @returns the guest path the copy wrote to

 @example
 ```ts
 await pushFile({ guestPath: '/mnt/shared/a', hostPath, name: 'dev' });
 ```
 */
async function pushFile(args: {
  readonly guestPath: string;
  readonly hostPath: string;
  readonly name: string;
},): Promise<string> {
  /**
   The OVHcloud backend as the command selects it, which is what holds the push.
   */
  const backend = await selectBackend('ovh',);
  return backend.pushFile(args,);
}

//endregion Helpers

//region Fixtures

/**
 What the project holds when a read answers: mvm's own machine under the name
 every case resolves, and one instance mvm does not own.
 */
const PROJECT_INSTANCES = [
  instanceAnswer({ id: 'instance-dev', name: 'mvm-dev', },),
  instanceAnswer({ id: 'instance-web', name: 'web-1', },),
] as const satisfies readonly OvhInstance[];

/**
 The name every case resolves, without the mvm- prefix.
 */
const MACHINE_NAME = 'dev';

/**
 The project's listing as an error message names it: the path with its project
 identifier masked, which is the only form this backend prints.

 Built by the backend's own {@link maskProjectId}, so a changed fixture path or a
 changed mask breaks this file instead of hiding behind a copy.
 */
const MASKED_LISTING_PATH = maskProjectId({
  path: cloudPath('/instance',),
  projectId: STAND_IN_PROJECT,
},);

/**
 The line OVHcloud's own message makes of a `500` on the listing, in the form a
 failure prints it.
 */
const SERVER_ERROR_LINE =
  `OVHcloud GET ${MASKED_LISTING_PATH} answered 500: Internal server error`;

/**
 A guest path a push writes to.
 */
const GUEST_PATH = '/mnt/shared/setup.sh';

//endregion Fixtures

//region Recording what a case asked

/**
 How many reads of the project's listing a stand-in was asked for.
 
 @param calls - every request the stand-in recorded
 
 @returns the count of listing reads, which the clock read is not one of
 
 @example
 ```ts
 listingReads({ calls: standIn.calls });
 ```
 */
function listingReads({ calls }: {
  readonly calls: readonly { readonly path: string }[];
},): number {
  return calls.filter(function listingRead(call,) {
    return call.path === cloudPath('/instance',);
  },).length;
}

/**
 The requests that are not reads, which a command that could not resolve its
 machine must not have sent at all.
 
 @param calls - every request the stand-in recorded
 
 @returns those requests, in the order they were made
 
 @example
 ```ts
 writes({ calls: standIn.calls });
 ```
 */
function writes({ calls }: {
  readonly calls: readonly { readonly method: string }[];
},): readonly { readonly method: string }[] {
  return calls.filter(function notARead(call,) {
    return call.method !== 'GET';
  },);
}

/**
 A file a push copies, so its host path is one that exists.
 
 @param dir - directory this case owns, which the environment fixture made
 
 @returns the host path of the file it wrote
 
 @example
 ```ts
 const hostPath = await hostFile({ dir: env.dir });
 ```
 */
async function hostFile({ dir }: { readonly dir: string; },): Promise<string> {
  /**
   The file a push copies; its contents never reach a guest, because the stand-in
   `scp` records its argv and reads nothing.
   */
  const path = join(
    dir,
    'setup.sh',
  );
  await writeFile(
    path,
    '#!/bin/sh\ntrue\n',
  );
  return path;
}

//endregion Recording what a case asked

await describe({
  name: 'ovh resolving reads of the listing',
  concurrency: 1,
  children: [
    //region A read the provider did not answer is sent again

    it({
      name: `a push whose listing answers 500 and then answers copies the file once, from the second answer`,
      fn: async () => {
        await using env = await installEnv();
        using _scp = withEnv({
          name: 'MVM_OVH_SCP_COMMAND',
          value: JSON.stringify([STAND_IN_RUNTIME, FAKE_SSH_PATH,],),
        },);
        using standIn = scriptedStandIn([
          serverErrorAnswer(),
          jsonAnswer(PROJECT_INSTANCES,),
        ],);
        const written = await pushFile({
          guestPath: GUEST_PATH,
          hostPath: await hostFile({ dir: env.dir, },),
          name: MACHINE_NAME,
        },);
        expect(written,).toBe(GUEST_PATH,);
        expect(listingReads({ calls: standIn.calls, },),).toBe(2,);
        expect(await sshCalls({ dir: env.dir, },),).toHaveLength(1,);
      },
    },),
    it({
      name: 'a listing whose answer is not the array of instances is read again, and the second answer resolves the machine',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = scriptedStandIn([
          jsonAnswer({ message: 'Internal server error', },),
          jsonAnswer(PROJECT_INSTANCES,),
        ],);
        expect((await findMvmInstance({ name: MACHINE_NAME, },)).id,).toBe('instance-dev',);
        expect(listingReads({ calls: standIn.calls, },),).toBe(2,);
      },
    },),

    //endregion A read the provider did not answer is sent again

    //region The bound, and what it says

    it({
      name: `a push whose listing answers 500 to every read copies nothing and ends with OVHcloud's line and the count of reads`,
      fn: async () => {
        await using env = await installEnv();
        using _scp = withEnv({
          name: 'MVM_OVH_SCP_COMMAND',
          value: JSON.stringify([STAND_IN_RUNTIME, FAKE_SSH_PATH,],),
        },);
        using standIn = scriptedStandIn(
          Array.from(
            { length: READS_ONE_RESOLUTION_MAY_MAKE, },
            function failing() {
              return serverErrorAnswer();
            },
          ),
        );
        /**
         A file for the push to copy, so the path it is given is one that exists.
         */
        const hostPath = await hostFile({ dir: env.dir, },);
        const error = await errorFrom({
          run: () => pushFile({
            guestPath: GUEST_PATH,
            hostPath,
            name: MACHINE_NAME,
          },),
        },);
        /**
         What the push printed instead of copying anything.
         */
        const message = caughtValueText(error,);
        expect(message,).toContain(SERVER_ERROR_LINE,);
        expect(message,).toContain(
          `${String(READS_ONE_RESOLUTION_MAY_MAKE,)} reads of the project's listing failed`,
        );
        expect(message,).toContain('no machine was touched',);
        expect(message,).toContain('the same command can be run again',);
        expect(listingReads({ calls: standIn.calls, },),).toBe(READS_ONE_RESOLUTION_MAY_MAKE,);
        expect(await sshCalls({ dir: env.dir, },),).toHaveLength(0,);
      },
    },),
    it({
      name: 'a destroy whose listing answers 500 to every read sends no delete and says no machine was touched',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = scriptedStandIn(
          Array.from(
            { length: READS_ONE_RESOLUTION_MAY_MAKE, },
            function failing() {
              return serverErrorAnswer();
            },
          ),
        );
        const error = await errorFrom({
          run: () => ovhDestroy({ word: MACHINE_NAME, },),
        },);
        expect(caughtValueText(error,),).toContain('no machine was touched',);
        expect(listingReads({ calls: standIn.calls, },),).toBe(READS_ONE_RESOLUTION_MAY_MAKE,);
        expect(writes({ calls: standIn.calls, },),).toHaveLength(0,);
      },
    },),
    it({
      name: 'a create whose listing answers 500 to every read posts no instance and says no machine was touched',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = scriptedStandIn(
          Array.from(
            { length: READS_ONE_RESOLUTION_MAY_MAKE, },
            function failing() {
              return serverErrorAnswer();
            },
          ),
        );
        const error = await errorFrom({
          run: () => ovhCreate({ name: MACHINE_NAME, },),
        },);
        expect(caughtValueText(error,),).toContain(SERVER_ERROR_LINE,);
        expect(listingReads({ calls: standIn.calls, },),).toBe(READS_ONE_RESOLUTION_MAY_MAKE,);
        expect(writes({ calls: standIn.calls, },),).toHaveLength(0,);
      },
    },),

    //endregion The bound, and what it says

    //region A refusal is never sent again

    it({
      name: 'a listing OVHcloud refuses with 403 is read once, and the refusal is passed on with no second read',
      fn: async () => {
        await using env = await installEnv();
        using _scp = withEnv({
          name: 'MVM_OVH_SCP_COMMAND',
          value: JSON.stringify([STAND_IN_RUNTIME, FAKE_SSH_PATH,],),
        },);
        using standIn = scriptedStandIn([
          failureAnswer({
            errorCode: 'FORBIDDEN',
            message: "You're not allowed to access this resource",
            status: 403,
          },),
        ],);
        /**
         A file for the push to copy, so the path it is given is one that exists.
         */
        const hostPath = await hostFile({ dir: env.dir, },);
        const error = await errorFrom({
          run: () => pushFile({
            guestPath: GUEST_PATH,
            hostPath,
            name: MACHINE_NAME,
          },),
        },);
        expect(caughtValueText(error,),).toContain('answered 403',);
        expect(caughtValueText(error,),).not.toContain('no machine was touched',);
        expect(listingReads({ calls: standIn.calls, },),).toBe(1,);
        expect(await sshCalls({ dir: env.dir, },),).toHaveLength(0,);
      },
    },),

    //endregion A refusal is never sent again
  ],
},);
