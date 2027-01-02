/**
 Controls for removing one Cloud Router and Cloud NAT pair earlier versions of
 mvm left at Google Cloud: the command finds the pair by router name, deletes
 its NATs then the router, confirms the router is gone, and refuses a name that
 is not mvm's or that no router carries.

 Every case runs the built `mvm` against the stand-in `gcloud` command and a
 disposable sandbox; no provider is reached.

 @module
 */

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createSandbox,
  runCli,
} from '../../fixture.cli-harness.ts';
import {
  gcloudEnv,
  gcloudHostKeyEnv,
  prepareGcloudWorld,
  readGcloudWorld,
} from './fixture.gcloud-world.ts';
import { it, } from '../../fixture.test-limits.ts';

/**
 One router name the kept-removal cases remove.
 */
const ROUTER_NAME = 'mvm-iap-router-us-east1';

/**
 NAT name the router carries.
 */
const NAT_NAME = 'mvm-iap-nat-us-east1';

await describe({
  name: 'Google Cloud remove-network',
  children: [
    it({
      name: 'finds a kept router by name, deletes its NAT and then the router, and names what it removed',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding the two kept pairs.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            instances: [],
            project: 'blue-example-project',
            routers: [
              {
                nats: [{ name: NAT_NAME, },],
                name: ROUTER_NAME,
                region: 'us-east1',
              },
              {
                nats: [{ name: 'mvm-iap-nat-us-central1', },],
                name: 'mvm-iap-router-us-central1',
                region: 'us-central1',
              },
            ],
          },
        },);
        /**
         Environment naming the stand-in gcloud and a disposable host keypair.
         */
        const env = {
          ...gcloudEnv({ state, }),
          ...await gcloudHostKeyEnv({ sandbox, }),
        };
        const removed = await runCli({
          args: ['remove-network', ROUTER_NAME,],
          backendWords: ['--backend', 'gcloud',],
          env,
          sandbox,
        },);
        expect(removed.exitCode,).toBe(0,);
        expect(removed.stdout,).toContain(`removed the kept Cloud Router ${ROUTER_NAME} and Cloud NAT ${NAT_NAME} in us-east1`);
        /**
         World after the removal.
         */
        const after = await readGcloudWorld({ state, },);
        expect(after.routers?.map(function nameOf(router,) {
          return router.name;
        },),).toEqual(['mvm-iap-router-us-central1',],);
        const again = await runCli({
          args: ['remove-network', ROUTER_NAME,],
          backendWords: ['--backend', 'gcloud',],
          env,
          sandbox,
        },);
        expect(again.exitCode,).not.toBe(0,);
        expect(again.stderr,).toContain(`no kept Cloud Router named ${ROUTER_NAME}`);
        const foreign = await runCli({
          args: ['remove-network', 'not-an-mvm-router',],
          backendWords: ['--backend', 'gcloud',],
          env,
          sandbox,
        },);
        expect(foreign.exitCode,).not.toBe(0,);
        expect(foreign.stderr,).toContain('names start mvm-');
      },
    },),
  ],
},);
