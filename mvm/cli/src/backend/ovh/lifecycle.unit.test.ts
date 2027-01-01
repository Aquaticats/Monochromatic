/**
 Unit tests for the ovh backend's lifecycle against a stand-in HTTP layer: a
 create never asks for monthly billing, waits for SSH as the account the image
 names, and deletes what it made when it cannot finish; a create or a clone
 refuses a name the project is still deleting; exec refuses a machine that is
 being deleted; a destroy returns only once the project's listing has let its
 machine go, and a sweep waits for every machine it deleted; and a clone deletes
 its snapshot once the new machine runs.

 Every body here is a stand-in written by hand from OVHcloud's schema of the
 cloud API, never a recording, so nothing in this file claims what OVHcloud
 really answers. No request leaves this process: `installStandIn` owns `fetch`
 for the length of each test. The `ssh` the backend runs is this package's
 stand-in executable, which records the argv it was given.

 @module
 */

import {
  mkdtemp,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  ovhClone,
  ovhCreate,
  ovhDestroy,
  ovhDestroyAll,
  ovhExec,
  ovhList,
  ovhRun,
  PROVIDER_RECORDS_DIR_ENV,
  SERVER_TYPE_FLAG,
  walkCreateRegions,
  type OvhRegionStep,
} from '../../../dist/final/node/index.mjs';
import {
  cloudPath,
  errorFrom,
  failureAnswer,
  flavorAnswer,
  imageAnswer,
  installEnv,
  installStandIn,
  instanceAnswer,
  jsonAnswer,
  matching,
  quotaAnswer,
  regionAnswer,
  routedAnswers as routed,
  serverErrorAnswer,
  sshCalls,
  sshKeyAnswer,
  withEnv,
} from './fixture.ovh-api-stand-in.ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts';

process.env[PROVIDER_RECORDS_DIR_ENV] = await mkdtemp(join(
  scratchRoot(),
  'mvm-ovh-lifecycle-records-',
),);

//region Stand-in answers

/**
 Answers a test plans, keyed by `METHOD path`, each path holding its answers in
 the order they are handed out.
 */
type Routes = Readonly<Record<string, readonly Response[]>>;

/**
 Sizes the stand-in catalogue offers in every region: the smallest size in stock,
 which has one vCPU and 2 GiB, and a size that meets the default floors.
 
 @returns the flavor bodies the stand-in answers a region's list with

 @example
 ```ts
 jsonAnswer([...catalogueFlavors()])
 ```
 */
function catalogueFlavors() {
  return [
    flavorAnswer(),
    flavorAnswer({
      disk: 50,
      id: 'd2-8',
      ram: 8,
      vcpus: 4,
    },),
  ];
}

/**
 More virtual CPUs than any size the stand-in catalogue has, so the sized walk has
 nothing to take and refuses.
 */
const ASKED_VCPUS_BEYOND_EVERY_SIZE = Math.max(
  ...catalogueFlavors()
    .map(function flavorVcpus(flavor,) {
      return flavor.vcpus;
    },),
) + 1;

/**
 The answers a successful create needs, from the key upload to the instance
 reporting itself running.
 */
function createRoutes(): Routes {
  return {
    [`GET ${cloudPath('/instance',)}`]: [jsonAnswer([],),],
    [`GET ${cloudPath('/sshkey',)}`]: [jsonAnswer([],),],
    [`POST ${cloudPath('/sshkey',)}`]: [jsonAnswer(sshKeyAnswer(),),],
    [`GET ${cloudPath('/region',)}`]: [jsonAnswer(['bhs5',],),],
    [`GET ${cloudPath('/region/bhs5',)}`]: [jsonAnswer(regionAnswer(),),],
    [`GET ${cloudPath('/flavor',)}?region=bhs5`]: [jsonAnswer([...catalogueFlavors(),],),],
    [`GET ${cloudPath('/image',)}?region=bhs5`]: [jsonAnswer([imageAnswer(),],),],
    [`POST ${cloudPath('/instance',)}`]: [jsonAnswer(instanceAnswer({ status: 'BUILD', },),),],
    [`GET ${cloudPath('/instance/instance-1',)}`]: [
      jsonAnswer(instanceAnswer({ status: 'ACTIVE', },),),
    ],
    [`DELETE ${cloudPath('/instance/instance-1',)}`]: [new Response(null, { status: 204, },),],
  };
}

/**
 The answers a create needs when the instance it makes answers with no image and
 an empty image identifier: the shape issue 6889 records, four times over, of a
 create that ends reading the project's whole image list.

 The address an empty identifier builds carries the list the provider answers
 there, so a create that asks it reads a list rather than this stand-in's planned
 silence. The catalogue image names `rocky`, which no other body here names, so a
 create that connects as it can only have read the image it asked for.

 @returns the routes

 @example
 ```ts
 installStandIn(routed(createRoutesForAnInstanceNamingNoImage()));
 ```
 */
function createRoutesForAnInstanceNamingNoImage(): Routes {
  return {
    ...createRoutes(),
    [`GET ${cloudPath('/image',)}?region=bhs5`]: [jsonAnswer([imageAnswer({ user: 'rocky', },),],),],
    [`POST ${cloudPath('/instance',)}`]: [
      jsonAnswer(instanceAnswer({
        imageId: '',
        status: 'BUILD',
        withImage: false,
      },),),
    ],
    [`GET ${cloudPath('/instance/instance-1',)}`]: [
      jsonAnswer(instanceAnswer({
        imageId: '',
        status: 'ACTIVE',
        withImage: false,
      },),),
    ],
    [`GET ${cloudPath('/image/',)}`]: [
      jsonAnswer([
        imageAnswer(),
        imageAnswer({
          id: 'image-debian',
          name: 'Debian 12',
          user: 'debian',
        },),
      ],),
    ],
  };
}

/**
 The answers a clone needs, from the source instance to the clone reporting
 itself running.
 */
function cloneRoutes(): Routes {
  return {
    [`GET ${cloudPath('/instance',)}`]: [
      jsonAnswer([
        instanceAnswer({
          id: 'instance-dev',
          name: 'mvm-dev',
        },),
      ],),
      jsonAnswer([
        instanceAnswer({
          id: 'instance-dev',
          name: 'mvm-dev',
        },),
      ],),
    ],
    [`POST ${cloudPath('/instance/instance-dev/snapshot',)}`]: [jsonAnswer({ snapshotId: 'snapshot-1', },),],
    [`GET ${cloudPath('/image/snapshot-1',)}`]: [jsonAnswer(imageAnswer({
      id: 'snapshot-1',
      name: 'mvm-clone-dev-dev-2',
      visibility: 'private',
    },),),],
    [`GET ${cloudPath('/flavor',)}?region=bhs5`]: [jsonAnswer([...catalogueFlavors(),],),],
    [`GET ${cloudPath('/sshkey',)}`]: [jsonAnswer([],),],
    [`POST ${cloudPath('/sshkey',)}`]: [jsonAnswer(sshKeyAnswer(),),],
    [`POST ${cloudPath('/instance',)}`]: [jsonAnswer(instanceAnswer({
      id: 'instance-clone',
      name: 'mvm-dev-2',
    },),),],
    [`GET ${cloudPath('/instance/instance-clone',)}`]: [jsonAnswer(instanceAnswer({
      id: 'instance-clone',
      name: 'mvm-dev-2',
      status: 'ACTIVE',
    },),),],
    [`DELETE ${cloudPath('/snapshot/snapshot-1',)}`]: [new Response(null, { status: 204, },),],
    [`DELETE ${cloudPath('/instance/instance-clone',)}`]: [new Response(null, { status: 204, },),],
  };
}

//endregion Routes

//region Recording logger

/**
 A logger that keeps every message it is given, so a test can read what a walk
 said about the regions it passed.

 @param said - list the messages are appended to, in order

 @returns a {@link Logger} whose level methods append and whose flush resolves

 @example
 ```ts
 const said: string[] = [];
 await ovhCreate({ name: 'dev', rl: recordingLogger(said) });
 ```
 */
function recordingLogger(said: string[],): Logger {
  return {
    debug: function record(message: string,): void {
      said.push(message,);
    },
    error: function record(message: string,): void {
      said.push(message,);
    },
    fatal: function record(message: string,): void {
      said.push(message,);
    },
    flush: function flushed(): Promise<void> {
      return Promise.resolve();
    },
    info: function record(message: string,): void {
      said.push(message,);
    },
    trace: function record(message: string,): void {
      said.push(message,);
    },
    warn: function record(message: string,): void {
      said.push(message,);
    },
  };
}

//endregion Recording logger

//region Priced catalogue stand-ins

/**
 The address line every machine carries, as the live CA answer of 2026-11-28
 states it: one metered entry whose `intervalUnit` is `none`, and its hour in
 the commercial blob.
 */
const ADDRESS_ADDON = {
  blobs: { commercial: { price: { interval: 'PT1H', }, }, },
  planCode: 'publicip.ip.hour.consumption',
  pricings: [{ interval: 0, intervalUnit: 'none', price: 432_000, type: 'consumption', },],
  product: 'publiccloud-publicip-ip',
};

/**
 The Gen 3 storage line, as that answer states it: 23330 per GB-hour, whose GB
 the instance plan states separately.
 */
const GEN3_STORAGE_ADDON = {
  planCode: 'instance.local-storage-gen3-gb.hour.consumption',
  pricings: [{ interval: 1, intervalUnit: 'hour', price: 23_330, type: 'consumption', },],
  product: 'publiccloud-local-storage-gen3-gb',
};

/**
 The storage line the earlier ranges name, which that answer prices at zero
 because their local storage is included in the row.
 */
const FREE_STORAGE_ADDON = {
  planCode: 'instance.local-storage-free-gb.hour.consumption',
  pricings: [{ interval: 1, intervalUnit: 'hour', price: 0, type: 'consumption', },],
  product: 'publiccloud-local-storage-free-gb',
};

/**
 One instance plan as that answer states an instance plan: its own row, the
 family naming the addon that bills its storage, and the disks its technical
 blob lists.
 
 This is a stand-in: its numbers are the ones each call passes, not live ones.
 */
function planAddon({
  diskGb,
  planCode,
  rowPrice,
  storagePlanCode,
}: {
  readonly diskGb: number;
  readonly planCode: string;
  readonly rowPrice: number;
  readonly storagePlanCode: string;
},) {
  return {
    addonFamilies: [{ addons: [storagePlanCode,], name: 'local-storage', },],
    blobs: { technical: { storage: { disks: [{ capacity: diskGb, number: 1, },], }, }, },
    planCode,
    pricings: [{ interval: 1, intervalUnit: 'hour', price: rowPrice, type: 'consumption', },],
    product: 'publiccloud-instance',
  };
}

/**
 A catalogue answer holding the answer's own three side lines and the plans a
 test prices.
 
 @param addons - the plans and side lines this answer carries
 
 @returns the body the price read parses
 
 @example
 ```ts
 priceCatalog([ADDRESS_ADDON, FREE_STORAGE_ADDON, planAddon({ ... })]);
 ```
 */
function priceCatalog(addons: readonly unknown[],) {
  return {
    addons,
    locale: { currencyCode: 'CAD', },
  };
}

//endregion Priced catalogue stand-ins

await describe({
  name: 'ovh lifecycle',
  concurrency: 1,
  children: [
    //region Create

    it({
      name: 'a create asks for hourly billing, never monthly, and builds the body the schema names',
      fn: async () => {
        await using env = await installEnv();
        using standIn = installStandIn(
          routed(createRoutes(),),
        );
        await ovhCreate({ name: 'dev', },);
        const created = matching({
          calls: standIn.calls,
          method: 'POST',
          path: cloudPath('/instance',),
        },);
        expect(created.length,).toBe(1,);
        const body = created[0]?.body;
        expect(body,).toEqual({
          flavorId: 'd2-8',
          imageId: 'image-ubuntu',
          monthlyBilling: false,
          name: 'mvm-dev',
          region: 'bhs5',
          sshKeyId: 'key-1',
        },);
        expect(JSON.stringify(body,),).not.toContain('"monthlyBilling":true',);
        expect(await sshCalls({ dir: env.dir, },),).toHaveLength(1,);
      },
    },),
    it({
      name: 'a create connects as the account the image names, at the public IPv4',
      fn: async () => {
        await using env = await installEnv();
        using _standIn = installStandIn(
          routed(createRoutes(),),
        );
        await ovhCreate({ name: 'dev', },);
        const [probe,] = await sshCalls({ dir: env.dir, },);
        expect(probe?.at(-2,),).toBe('ubuntu@192.0.2.10',);
        expect(probe?.at(-1,),).toBe('true',);
      },
    },),
    it({
      name: 'a create whose job needs KVM opens /dev/kvm to the login account once SSH answers, and one without the need runs nothing more',
      fn: async () => {
        await using env = await installEnv();
        {
          using _standIn = installStandIn(
            routed(createRoutes(),),
          );
          await ovhCreate({ name: 'dev', },);
        }
        /**
         Every line the first create ran on its machine.
         */
        const linesWithoutTheNeed = (await sshCalls({ dir: env.dir, },))
          .map(function lineOf(call,) {
            return call.at(-1,);
          },);
        expect(linesWithoutTheNeed,).toEqual(['true',],);
        using _standIn = installStandIn(
          routed(createRoutes(),),
        );
        await ovhCreate({ name: 'dev', needs: ['kvm',], },);
        /**
         The command after the second create's own readiness probe.
         */
        const opening = (await sshCalls({ dir: env.dir, },))
          .at(-1,);
        expect(opening?.at(-2,),).toBe('ubuntu@192.0.2.10',);
        expect(opening?.at(-1,),).toContain('test -e /dev/kvm',);
        expect(opening?.at(-1,),).toContain('test -w /dev/kvm',);
      },
    },),
    it({
      name: 'a run whose job needs KVM deletes an instance without the device, runs no command on it and says so',
      fn: async () => {
        await using env = await installEnv();
        using _noKvm = withEnv({ name: 'MVM_FAKE_OVH_SSH_NO_KVM', value: 'true', },);
        using standIn = installStandIn(
          routed(createRoutes(),),
        );
        const error = await errorFrom({ run: () => ovhRun({ needs: ['kvm',], words: ['echo ran',], },) },);
        expect(caughtValueText(error,),).toContain('no /dev/kvm',);
        expect(caughtValueText(error,),).toContain('nothing is left billed',);
        expect(
          matching({
            calls: standIn.calls,
            method: 'DELETE',
            path: cloudPath('/instance/instance-1',),
          },).length,
        ).toBe(1,);
        /**
         Whether the job's own command reached the machine.
         */
        const ranTheJob = (await sshCalls({ dir: env.dir, },))
          .some(function isTheJob(call,) {
            return (call.at(-1,) ?? '').includes('echo ran',);
          },);
        expect(ranTheJob,).toBe(false,);
      },
    },),
    it({
      name: 'a create whose instance names no image logs in as the account the image it asked for names',
      fn: async () => {
        await using env = await installEnv();
        using standIn = installStandIn(
          routed(createRoutesForAnInstanceNamingNoImage(),),
        );
        await ovhCreate({ name: 'dev', },);
        const [probe,] = await sshCalls({ dir: env.dir, },);
        expect(probe?.at(-2,),).toBe('rocky@192.0.2.10',);
        /**
         The catalogue read that resolved the shorthand, which is where the account
         came from: one read of the region's images.
         */
        const catalogueReads = matching({
          calls: standIn.calls,
          method: 'GET',
          path: `${cloudPath('/image',)}?region=bhs5`,
        },);
        expect(catalogueReads.length,).toBe(1,);
        /**
         Every request that names no image, which is the collection issue 6889 read
         as one image: a create sends none.
         */
        const collectionReads = standIn.calls.filter(function asksForTheCollection(call,) {
          return call.path === cloudPath('/image/',);
        },);
        expect(collectionReads,).toHaveLength(0,);
      },
    },),
    it({
      name: 'a create whose image names no login account refuses before it waits for SSH, names the image and the machine, and deletes the instance',
      fn: async () => {
        await using env = await installEnv();
        using standIn = installStandIn(routed({
          ...createRoutes(),
          [`GET ${cloudPath('/image',)}?region=bhs5`]: [jsonAnswer([imageAnswer({ user: '', },),],),],
        },),);
        const error = await errorFrom({ run: () => ovhCreate({ name: 'dev', },) },);
        /**
         What the refusal says: the image the create asked for, the machine it stands on, and that nothing is left billed.
         */
        const message = caughtValueText(error,);
        expect(message,).toContain('Ubuntu 24.04',);
        expect(message,).toContain('mvm-dev',);
        expect(message,).toContain('names no login account',);
        expect(message,).toContain('nothing is left billed',);
        expect(await sshCalls({ dir: env.dir, },),).toHaveLength(0,);
        expect(
          matching({
            calls: standIn.calls,
            method: 'DELETE',
            path: cloudPath('/instance/instance-1',),
          },).length,
        ).toBe(1,);
      },
    },),
    it({
      name: 'a create deletes the instance when it never becomes reachable, and says nothing is billed',
      fn: async () => {
        await using _env = await installEnv({ sshCommand: ['/no/such/ssh-program',], },);
        using standIn = installStandIn(
          routed(createRoutes(),),
        );
        const error = await errorFrom({ run: () => ovhCreate({ name: 'dev', },) },);
        expect(caughtValueText(error,),).toContain('nothing is left billed',);
        expect(
          matching({
            calls: standIn.calls,
            method: 'DELETE',
            path: cloudPath('/instance/instance-1',),
          },).length,
        ).toBe(1,);
      },
    },),
    it({
      name: 'a create whose instance reaches a failed status deletes it before reporting',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...createRoutes(),
          [`GET ${cloudPath('/instance/instance-1',)}`]: [jsonAnswer(instanceAnswer({ status: 'ERROR', },),),],
        },),);
        const error = await errorFrom({ run: () => ovhCreate({ name: 'dev', },) },);
        expect(caughtValueText(error,),).toContain('ERROR',);
        expect(
          matching({
            calls: standIn.calls,
            method: 'DELETE',
            path: cloudPath('/instance/instance-1',),
          },).length,
        ).toBe(1,);
      },
    },),
    it({
      name: 'a create whose delete fails names the one command that removes the instance',
      fn: async () => {
        await using _env = await installEnv({ sshCommand: ['/no/such/ssh-program',], },);
        using _standIn = installStandIn(routed({
          ...createRoutes(),
          [`DELETE ${cloudPath('/instance/instance-1',)}`]: [failureAnswer({
            message: 'the instance is locked by a pending operation',
            status: 409,
          },),],
        },),);
        const error = await errorFrom({ run: () => ovhCreate({ name: 'dev', },) },);
        const message = caughtValueText(error,);
        expect(message,).toContain('keeps being billed',);
        expect(message,).toContain('mvm --backend ovh destroy dev',);
        expect(message,).toContain('the instance is locked by a pending operation',);
      },
    },),
    it({
      name: 'a create refuses a name the project is still deleting',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...createRoutes(),
          [`GET ${cloudPath('/instance',)}`]: [jsonAnswer([
            instanceAnswer({
              id: 'instance-dev',
              name: 'mvm-dev',
              status: 'DELETING',
            },),
          ],),],
        },),);
        const error = await errorFrom({ run: () => ovhCreate({ name: 'dev', },) },);
        /**
         What the refusal says, which has to name the status, the bill and the command that finishes the delete.
         */
        const message = caughtValueText(error,);
        expect(message,).toContain('DELETING',);
        expect(message,).toContain('bills an instance until it is deleted',);
        expect(message,).toContain('mvm --backend ovh destroy dev',);
        expect(
          matching({
            calls: standIn.calls,
            method: 'POST',
            path: cloudPath('/instance',),
          },).length,
        ).toBe(0,);
      },
    },),
    it({
      name: 'a create refuses a name a listed machine holds, in one sentence naming its status and the command that ends it',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...createRoutes(),
          [`GET ${cloudPath('/instance',)}`]: [jsonAnswer([
            instanceAnswer({
              id: 'instance-dev',
              name: 'mvm-dev',
              status: 'ACTIVE',
            },),
          ],),],
        },),);
        const error = await errorFrom({ run: () => ovhCreate({ name: 'dev', },) },);
        expect(caughtValueText(error,),).toBe(
          'OVHcloud already lists mvm-dev as ACTIVE, and OVHcloud bills an instance until it is deleted, so a second machine called dev would leave two machines of that name, and exec, push, pull, shell and a clone\'s source would refuse that name until one of them is gone: end that machine with mvm --backend ovh destroy dev.',
        );
        // The listing is the only read a refused create makes, so the walk never
        // starts and no request that would make a machine is sent.
        expect(
          standIn.calls.filter(function notTheListing(call,) {
            return call.path !== cloudPath('/instance',);
          },),
        ).toHaveLength(0,);
      },
    },),
    it({
      name: 'a create under a name the listing calls DELETED goes ahead, because that machine is gone and its name is free again',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...createRoutes(),
          [`GET ${cloudPath('/instance',)}`]: [jsonAnswer([
            instanceAnswer({
              id: 'instance-dev-gone',
              name: 'mvm-dev',
              status: 'DELETED',
            },),
          ],),],
        },),);
        await ovhCreate({ name: 'dev', },);
        expect(
          matching({
            calls: standIn.calls,
            method: 'POST',
            path: cloudPath('/instance',),
          },).length,
        ).toBe(1,);
      },
    },),
    it({
      name: 'a create under a free name goes ahead, sending one create request',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(
          routed(createRoutes(),),
        );
        await ovhCreate({ name: 'dev', },);
        expect(
          matching({
            calls: standIn.calls,
            method: 'POST',
            path: cloudPath('/instance',),
          },).length,
        ).toBe(1,);
      },
    },),
    it({
      name: 'a create walks past a region with nothing in stock and creates in the next one',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...createRoutes(),
          [`GET ${cloudPath('/region',)}`]: [jsonAnswer(['bhs5', 'gra9',],),],
          [`GET ${cloudPath('/region/gra9',)}`]: [jsonAnswer(regionAnswer({ name: 'gra9', },),),],
          [`GET ${cloudPath('/flavor',)}?region=bhs5`]: [jsonAnswer([flavorAnswer({ available: false, },),],),],
          [`GET ${cloudPath('/flavor',)}?region=gra9`]: [jsonAnswer([flavorAnswer({
            disk: 50,
            id: 'd2-8',
            ram: 8,
            region: 'gra9',
            vcpus: 4,
          },),],),],
          [`GET ${cloudPath('/image',)}?region=gra9`]: [jsonAnswer([imageAnswer({},),],),],
          [`POST ${cloudPath('/instance',)}`]: [jsonAnswer(instanceAnswer({
            region: 'gra9',
            status: 'BUILD',
          },),),],
        },),);
        await ovhCreate({ name: 'dev', },);
        const [created,] = matching({
          calls: standIn.calls,
          method: 'POST',
          path: cloudPath('/instance',),
        },);
        if (created === undefined) {
          throw new Error('expected one create call',);
        }
        /**
         Body the create sent, as the schema names its fields.
         */
        const body = created.body as { readonly region: string; };
        expect(body.region,).toBe('gra9',);
      },
    },),
    it({
      name: 'a create that names a size walks past a region that does not have it in stock and creates in the next one',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...createRoutes(),
          [`GET ${cloudPath('/region',)}`]: [jsonAnswer(['bhs5', 'gra9',],),],
          [`GET ${cloudPath('/region/gra9',)}`]: [jsonAnswer(regionAnswer({ name: 'gra9', },),),],
          [`GET ${cloudPath('/flavor',)}?region=bhs5`]: [jsonAnswer([
            flavorAnswer({},),
            flavorAnswer({
              available: false,
              disk: 50,
              id: 'd2-8',
              ram: 8,
              vcpus: 4,
            },),
          ],),],
          [`GET ${cloudPath('/flavor',)}?region=gra9`]: [jsonAnswer([flavorAnswer({
            disk: 50,
            id: 'd2-8',
            ram: 8,
            region: 'gra9',
            vcpus: 4,
          },),],),],
          [`GET ${cloudPath('/image',)}?region=gra9`]: [jsonAnswer([imageAnswer({},),],),],
          [`POST ${cloudPath('/instance',)}`]: [jsonAnswer(instanceAnswer({
            region: 'gra9',
            status: 'BUILD',
          },),),],
        },),);
        await ovhCreate({
          name: 'dev',
          serverType: 'd2-8',
        },);
        const [created,] = matching({
          calls: standIn.calls,
          method: 'POST',
          path: cloudPath('/instance',),
        },);
        if (created === undefined) {
          throw new Error('expected one create call',);
        }
        /**
         Body the create sent, as the schema names its fields.
         */
        const body = created.body as {
          readonly flavorId: string;
          readonly region: string;
        };
        expect(body.region,).toBe('gra9',);
        expect(body.flavorId,).toBe('d2-8',);
      },
    },),
    it({
      name: 'a size named outright that no region has in stock is one refusal naming each region and what it has',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...createRoutes(),
          [`GET ${cloudPath('/region',)}`]: [jsonAnswer(['bhs5', 'gra9',],),],
          [`GET ${cloudPath('/region/gra9',)}`]: [jsonAnswer(regionAnswer({ name: 'gra9', },),),],
          [`GET ${cloudPath('/flavor',)}?region=bhs5`]: [jsonAnswer([flavorAnswer({},),],),],
          [`GET ${cloudPath('/flavor',)}?region=gra9`]: [jsonAnswer([flavorAnswer({
            id: 'b3-8',
            region: 'gra9',
          },),],),],
        },),);
        const error = await errorFrom({
          run: () => ovhCreate({
            name: 'dev',
            serverType: 'd2-8',
          },),
        },);
        /**
         Sentence the create refused with.
         */
        const { message, } = error as Error;
        expect(message,).toContain('no flavor named "d2-8" is in stock in region bhs5',);
        expect(message,).toContain('no flavor named "d2-8" is in stock in region gra9',);
        expect(message,).toContain('d2-2',);
        expect(message,).toContain('b3-8',);
        expect(
          matching({
            calls: standIn.calls,
            method: 'POST',
            path: cloudPath('/instance',),
          },),
        ).toHaveLength(0,);
      },
    },),
    it({
      name: 'a create without numbers walks past a region whose in-stock sizes all belong to other families',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...createRoutes(),
          [`GET ${cloudPath('/region',)}`]: [jsonAnswer(['bhs5', 'gra9',],),],
          [`GET ${cloudPath('/region/gra9',)}`]: [jsonAnswer(regionAnswer({ name: 'gra9', },),),],
          [`GET ${cloudPath('/flavor',)}?region=bhs5`]: [jsonAnswer([
            flavorAnswer({
              disk: 25,
              id: 't1-45',
              ram: 45,
              vcpus: 8,
            },),
          ],),],
          [`GET ${cloudPath('/flavor',)}?region=gra9`]: [jsonAnswer([
            flavorAnswer({
              disk: 50,
              id: 'd2-8',
              ram: 8,
              region: 'gra9',
              vcpus: 4,
            },),
          ],),],
          [`GET ${cloudPath('/image',)}?region=gra9`]: [jsonAnswer([imageAnswer({},),],),],
          [`POST ${cloudPath('/instance',)}`]: [jsonAnswer(instanceAnswer({
            region: 'gra9',
            status: 'BUILD',
          },),),],
        },),);
        await ovhCreate({ name: 'dev', },);
        const [created,] = matching({
          calls: standIn.calls,
          method: 'POST',
          path: cloudPath('/instance',),
        },);
        if (created === undefined) {
          throw new Error('expected one create call',);
        }
        /**
         Body the create sent, as the schema names its fields.
         */
        const body = created.body as {
          readonly flavorId: string;
          readonly region: string;
        };
        expect(body.region,).toBe('gra9',);
        expect(body.flavorId,).toBe('d2-8',);
      },
    },),

    //region The size a create asks for

    it({
      name: 'a create with two floors sends the smallest general-purpose size that meets both',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...createRoutes(),
          [`GET ${cloudPath('/flavor',)}?region=bhs5`]: [jsonAnswer([
            flavorAnswer({
              disk: 25,
              id: 'd2-2',
              ram: 2,
              vcpus: 1,
            },),
            flavorAnswer({
              disk: 50,
              id: 'c3-4',
              ram: 4,
              vcpus: 2,
            },),
            flavorAnswer({
              disk: 50,
              id: 'b3-8',
              ram: 8,
              vcpus: 2,
            },),
          ],),],
        },),);
        await ovhCreate({
          memoryGiB: 4,
          name: 'dev',
          vcpus: 2,
        },);
        const [created,] = matching({
          calls: standIn.calls,
          method: 'POST',
          path: cloudPath('/instance',),
        },);
        if (created === undefined) {
          throw new Error('expected one create call',);
        }
        /**
         Body the create sent, as the schema names its fields.
         */
        const body = created.body as { readonly flavorId: string; };
        expect(body.flavorId,).toBe('c3-4',);
      },
    },),
    it({
      name: 'a create that writes neither number takes the size the default floors select and says whose floors they are',
      fn: async ctx => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...createRoutes(),
          [`GET ${cloudPath('/flavor',)}?region=bhs5`]: [jsonAnswer([
            flavorAnswer({
              disk: 25,
              id: 'd2-2',
              ram: 2,
              vcpus: 1,
            },),
            flavorAnswer({
              disk: 50,
              id: 'c3-4',
              ram: 4,
              vcpus: 2,
            },),
            flavorAnswer({
              disk: 50,
              id: 'd2-8',
              ram: 8,
              vcpus: 4,
            },),
          ],),],
        },),);
        /**
         Everything the create printed while it chose and made the machine.
         */
        const info = ctx.sinon.stub(console, 'info',);
        info.returns(undefined,);
        await ovhCreate({ name: 'dev', },);
        const [created,] = matching({
          calls: standIn.calls,
          method: 'POST',
          path: cloudPath('/instance',),
        },);
        if (created === undefined) {
          throw new Error('expected one create call',);
        }
        // The default floors reached the walk: four vCPUs and 8 GiB are what a
        // caller who wrote neither number is now given, so d2-2 and c3-4 are
        // too small.
        expect((created.body as { readonly flavorId: string; }).flavorId,).toBe('d2-8',);
        /**
         Every line the create printed, as one text.
         */
        const printed = info.args
          .map(function asText(args,) {
            return args.map(String,)
              .join(' ',);
          },)
          .join('\n',);
        expect(printed,).toContain(
          'the default\'s floors of at least 4 vCPUs and at least 8 GiB of memory (the caller wrote no number) fit d2-8 (',
        );
      },
    },),
    it({
      name: 'a create that writes processors alone asks for 2 GiB of memory for each named processor',
      fn: async ctx => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...createRoutes(),
          [`GET ${cloudPath('/flavor',)}?region=bhs5`]: [jsonAnswer([
            flavorAnswer({
              disk: 25,
              id: 'd2-2',
              ram: 2,
              vcpus: 1,
            },),
            flavorAnswer({
              disk: 25,
              id: 'd2-4',
              ram: 4,
              vcpus: 2,
            },),
            flavorAnswer({
              disk: 50,
              id: 'd2-8',
              ram: 8,
              vcpus: 4,
            },),
          ],),],
        },),);
        /**
         Everything the create printed while it chose and made the machine.
         */
        const info = ctx.sinon.stub(console, 'info',);
        info.returns(undefined,);
        await ovhCreate({
          name: 'dev',
          vcpus: 1,
        },);
        const [created,] = matching({
          calls: standIn.calls,
          method: 'POST',
          path: cloudPath('/instance',),
        },);
        if (created === undefined) {
          throw new Error('expected one create call',);
        }
        // Processors alone ask for the memory that fits them: 2 GiB for each
        // named vCPU, so one vCPU asks for 2 GiB and the smallest size that
        // meets both floors is taken.
        expect((created.body as { readonly flavorId: string; }).flavorId,).toBe('d2-2',);
        /**
         Every line the create printed, as one text.
         */
        const printed = info.args
          .map(function asText(args,) {
            return args.map(String,)
              .join(' ',);
          },)
          .join('\n',);
        expect(printed,).toContain('size at least 1 vCPUs and at least 2 GiB of memory fits d2-2',);
        expect(printed,).not.toContain('the default\'s floors',);
      },
    },),
    it({
      name: 'a create whose floors only a GPU size meets refuses and creates nothing',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...createRoutes(),
          [`GET ${cloudPath('/flavor',)}?region=bhs5`]: [jsonAnswer([
            flavorAnswer({
              disk: 25,
              id: 'd2-2',
              ram: 2,
              vcpus: 1,
            },),
            flavorAnswer({
              disk: 25,
              id: 't1-45',
              ram: 45,
              vcpus: 8,
            },),
          ],),],
        },),);
        const error = await errorFrom({
          run: () => ovhCreate({
            memoryGiB: 40,
            name: 'dev',
            overrideFlag: SERVER_TYPE_FLAG,
            vcpus: 8,
          },),
        },);
        expect((error as Error).message,).toContain('t1-45',);
        expect((error as Error).message,).toContain('left out as a family mvm does not pick without being told',);
        expect((error as Error).message,).toContain('--server-type',);
        expect(
          matching({
            calls: standIn.calls,
            method: 'POST',
            path: cloudPath('/instance',),
          },),
        ).toHaveLength(0,);
      },
    },),
    it({
      name: 'a create that names a flavor outright and also sets a floor refuses before reading anything',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(
          routed(createRoutes(),),
        );
        const error = await errorFrom({
          run: () => ovhCreate({
            name: 'dev',
            serverType: 'b3-8',
            vcpus: 2,
          },),
        },);
        expect((error as Error).message,).toContain('b3-8',);
        expect((error as Error).message,).toContain('at least 2 vCPUs',);
        expect(standIn.calls,).toHaveLength(0,);
      },
    },),
    it({
      name: 'a create walks past a region with no size that fits and asks the next region for the same floors',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...createRoutes(),
          [`GET ${cloudPath('/region',)}`]: [jsonAnswer(['bhs5', 'gra9',],),],
          [`GET ${cloudPath('/region/gra9',)}`]: [jsonAnswer(regionAnswer({ name: 'gra9', },),),],
          [`GET ${cloudPath('/flavor',)}?region=bhs5`]: [jsonAnswer([
            flavorAnswer({
              disk: 25,
              id: 'd2-2',
              ram: 2,
              vcpus: 1,
            },),
          ],),],
          [`GET ${cloudPath('/flavor',)}?region=gra9`]: [jsonAnswer([
            flavorAnswer({
              disk: 50,
              id: 'b3-8',
              ram: 8,
              region: 'gra9',
              vcpus: 2,
            },),
          ],),],
          [`GET ${cloudPath('/image',)}?region=gra9`]: [jsonAnswer([imageAnswer({},),],),],
          [`POST ${cloudPath('/instance',)}`]: [jsonAnswer(instanceAnswer({
            region: 'gra9',
            status: 'BUILD',
          },),),],
        },),);
        await ovhCreate({
          memoryGiB: 4,
          name: 'dev',
          vcpus: 2,
        },);
        const [created,] = matching({
          calls: standIn.calls,
          method: 'POST',
          path: cloudPath('/instance',),
        },);
        const body = created?.body as {
          readonly flavorId: string;
          readonly region: string;
        };
        expect(body.region,).toBe('gra9',);
        expect(body.flavorId,).toBe('b3-8',);
      },
    },),

    it({
      name: 'a create with the prices in hand sends the cheapest size that fits, not the smallest numbers',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...createRoutes(),
          [`GET ${cloudPath('/flavor',)}?region=bhs5`]: [jsonAnswer([
            flavorAnswer({
              disk: 50,
              hourlyPlanCode: 'b2-7.consumption',
              id: 'b2-7',
              ram: 7,
              vcpus: 2,
            },),
            flavorAnswer({
              disk: 50,
              hourlyPlanCode: 'd2-8.consumption',
              id: 'd2-8',
              ram: 8,
              vcpus: 4,
            },),
          ],),],
          'GET /v1/order/catalog/public/cloud?ovhSubsidiary=CA': [jsonAnswer(priceCatalog([
            ADDRESS_ADDON,
            FREE_STORAGE_ADDON,
            planAddon({
              diskGb: 50,
              planCode: 'b2-7.consumption',
              rowPrice: 11_350_000,
              storagePlanCode: 'instance.local-storage-free-gb.hour.consumption',
            },),
            planAddon({
              diskGb: 50,
              planCode: 'd2-8.consumption',
              rowPrice: 5_960_000,
              storagePlanCode: 'instance.local-storage-free-gb.hour.consumption',
            },),
          ],),),],
        },),);
        await ovhCreate({
          memoryGiB: 6,
          name: 'dev',
          vcpus: 2,
        },);
        const [created,] = matching({
          calls: standIn.calls,
          method: 'POST',
          path: cloudPath('/instance',),
        },);
        if (created === undefined) {
          throw new Error('expected one create call',);
        }
        /**
         Body the create sent, as the schema names its fields.
         */
        const body = created.body as { readonly flavorId: string; };
        expect(body.flavorId,).toBe('d2-8',);
        expect(
          matching({
            calls: standIn.calls,
            method: 'GET',
            path: '/v1/order/catalog/public/cloud?ovhSubsidiary=CA',
          },).length,
        ).toBe(1,);
      },
    },),
    it({
      name: 'a create ranks and prints the whole hour, so a Gen 3 size cheaper by its row loses once its storage is counted',
      fn: async ctx => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...createRoutes(),
          [`GET ${cloudPath('/flavor',)}?region=bhs5`]: [jsonAnswer([
            flavorAnswer({
              disk: 50,
              hourlyPlanCode: 'b2-7.consumption',
              id: 'b2-7',
              ram: 7,
              vcpus: 2,
            },),
            flavorAnswer({
              disk: 400,
              hourlyPlanCode: 'b3-8.consumption',
              id: 'b3-8',
              ram: 8,
              vcpus: 2,
            },),
          ],),],
          // The rows turn the other way: b3-8's row is 0.09 against b2-7's
          // 0.1135, and its 400 GB of local storage add 0.09332, which puts its
          // whole hour at 0.18764. The rows are stand-ins chosen to make the
          // order turn; the live grid changes no pick (issue 6666).
          'GET /v1/order/catalog/public/cloud?ovhSubsidiary=CA': [jsonAnswer(priceCatalog([
            ADDRESS_ADDON,
            GEN3_STORAGE_ADDON,
            FREE_STORAGE_ADDON,
            planAddon({
              diskGb: 50,
              planCode: 'b2-7.consumption',
              rowPrice: 11_350_000,
              storagePlanCode: 'instance.local-storage-free-gb.hour.consumption',
            },),
            planAddon({
              diskGb: 400,
              planCode: 'b3-8.consumption',
              rowPrice: 9_000_000,
              storagePlanCode: 'instance.local-storage-gen3-gb.hour.consumption',
            },),
          ],),),],
        },),);
        /**
         Everything the create printed while it chose.
         */
        const info = ctx.sinon.stub(console, 'info',);
        info.returns(undefined,);
        await ovhCreate({
          memoryGiB: 6,
          name: 'dev',
          vcpus: 2,
        },);
        const [created,] = matching({
          calls: standIn.calls,
          method: 'POST',
          path: cloudPath('/instance',),
        },);
        if (created === undefined) {
          throw new Error('expected one create call',);
        }
        expect((created.body as { readonly flavorId: string; }).flavorId,).toBe('b2-7',);
        // Positive control: the capture can show a line, so a missing figure
        // below means the create did not print it, not a blind probe.
        console.info('capture-probe',);
        /**
         Every line the create printed, as one text.
         */
        const printed = info.args
          .map(function asText(args,) {
            return args.map(String,)
              .join(' ',);
          },)
          .join('\n',);
        expect(printed,).toContain('capture-probe',);
        // The figure is b2-7's whole hour, not its 0.1135 row.
        expect(printed,).toContain('0.11782 CAD per hour',);
        expect(printed,).toContain('public IPv4 address',);
        expect(printed,).toContain('local storage',);
        expect(printed,).toContain('excluding tax',);
      },
    },),
    it({
      name: 'a create never takes a Gen 3 size whose storage line the answer does not price, even when its row is cheapest',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...createRoutes(),
          [`GET ${cloudPath('/flavor',)}?region=bhs5`]: [jsonAnswer([
            flavorAnswer({
              disk: 100,
              hourlyPlanCode: 'c3-8.consumption',
              id: 'c3-8',
              ram: 8,
              vcpus: 4,
            },),
            flavorAnswer({
              disk: 50,
              hourlyPlanCode: 'd2-8.consumption',
              id: 'd2-8',
              ram: 8,
              vcpus: 4,
            },),
          ],),],
          // c3-8's row is 0.03 and d2-8's whole hour is 0.06392, so a read that
          // priced a size by its row alone would take c3-8. Its storage family
          // names a line this answer does not carry, which is a size with no
          // published price at all.
          'GET /v1/order/catalog/public/cloud?ovhSubsidiary=CA': [jsonAnswer(priceCatalog([
            ADDRESS_ADDON,
            FREE_STORAGE_ADDON,
            planAddon({
              diskGb: 100,
              planCode: 'c3-8.consumption',
              rowPrice: 3_000_000,
              storagePlanCode: 'instance.local-storage-gen3-gb.hour.consumption',
            },),
            planAddon({
              diskGb: 50,
              planCode: 'd2-8.consumption',
              rowPrice: 5_960_000,
              storagePlanCode: 'instance.local-storage-free-gb.hour.consumption',
            },),
          ],),),],
        },),);
        await ovhCreate({
          memoryGiB: 8,
          name: 'dev',
          vcpus: 4,
        },);
        const [created,] = matching({
          calls: standIn.calls,
          method: 'POST',
          path: cloudPath('/instance',),
        },);
        if (created === undefined) {
          throw new Error('expected one create call',);
        }
        expect((created.body as { readonly flavorId: string; }).flavorId,).toBe('d2-8',);
      },
    },),
    it({
      name: 'a create whose price read is refused falls back to the smallest numbers and says so',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...createRoutes(),
          [`GET ${cloudPath('/flavor',)}?region=bhs5`]: [jsonAnswer([
            flavorAnswer({
              disk: 50,
              hourlyPlanCode: 'b2-7.consumption',
              id: 'b2-7',
              ram: 7,
              vcpus: 2,
            },),
            flavorAnswer({
              disk: 50,
              hourlyPlanCode: 'd2-8.consumption',
              id: 'd2-8',
              ram: 8,
              vcpus: 4,
            },),
          ],),],
          'GET /v1/order/catalog/public/cloud?ovhSubsidiary=CA': [failureAnswer({
            errorCode: 'REFUSED',
            message: 'the price catalogue is not readable with these rights',
            status: 403,
          },),],
        },),);
        await ovhCreate({
          memoryGiB: 6,
          name: 'dev',
          vcpus: 2,
        },);
        const [created,] = matching({
          calls: standIn.calls,
          method: 'POST',
          path: cloudPath('/instance',),
        },);
        if (created === undefined) {
          throw new Error('expected one create call',);
        }
        expect((created.body as { readonly flavorId: string; }).flavorId,).toBe('b2-7',);
      },
    },),

    //endregion The size a create asks for

    //region The ways a refusal names a size

    it({
      name: 'a create whose command parses a size option refuses with both ways it can name a size',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(
          routed(createRoutes(),),
        );
        const error = await errorFrom({
          run: () => ovhCreate({
            name: 'dev',
            overrideFlag: '--server-type',
            vcpus: ASKED_VCPUS_BEYOND_EVERY_SIZE,
          },),
        },);
        /**
         What the refusal says: the walk found nothing, and names both ways a
         command that parses `--server-type` has.
         */
        const message = caughtValueText(error,);
        expect(message,).toContain('--server-type or MVM_OVH_FLAVOR',);
        // The walk read the region and its sizes, and made no machine.
        expect(standIn.calls.length,).toBeGreaterThan(0,);
        expect(
          matching({
            calls: standIn.calls,
            method: 'POST',
            path: cloudPath('/instance',),
          },).length,
        ).toBe(0,);
      },
    },),
    it({
      name: 'a create whose command parses no size option refuses with the variable alone',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(
          routed(createRoutes(),),
        );
        const error = await errorFrom({
          run: () => ovhCreate({
            name: 'dev',
            vcpus: ASKED_VCPUS_BEYOND_EVERY_SIZE,
          },),
        },);
        /**
         What the refusal says: a command that parses no size option has only the
         variable, and naming an option it rejects costs a person a second try.
         */
        const message = caughtValueText(error,);
        expect(message,).toContain('MVM_OVH_FLAVOR',);
        expect(message,).not.toContain('--server-type',);
        expect(
          matching({
            calls: standIn.calls,
            method: 'POST',
            path: cloudPath('/instance',),
          },).length,
        ).toBe(0,);
      },
    },),

    //endregion The ways a refusal names a size

    //region A guest with no network device, which a rented machine cannot be

    it({
      name: 'a create asking for no network device is refused before anything is read',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(
          routed(createRoutes(),),
        );
        const error = await errorFrom({
          run: () => ovhCreate({
            name: 'quiet',
            network: 'none',
          },),
        },);
        /**
         What the refusal says: the backend, why its machine cannot lack an
         interface, and the backend that can.
         */
        const message = caughtValueText(error,);
        expect(message,).toContain('machine on the ovh backend is an instance the provider starts with a network interface',);
        expect(message,).toContain('--backend libvirt',);
        // Refused before a key was used or a region read, so nothing was created or billed.
        expect(standIn.calls,).toHaveLength(0,);
      },
    },),
    it({
      name: 'a clone asking for no network device is refused before anything is read',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(
          routed(cloneRoutes(),),
        );
        const error = await errorFrom({
          run: () => ovhClone({
            destination: 'dev-2',
            network: 'none',
            source: 'dev',
          },),
        },);
        /**
         What the refusal says: the same limit, before the source is snapshotted.
         */
        const message = caughtValueText(error,);
        expect(message,).toContain('machine on the ovh backend is an instance the provider starts with a network interface',);
        expect(standIn.calls,).toHaveLength(0,);
      },
    },),

    //endregion A guest with no network device, which a rented machine cannot be

    //endregion Create

    //region Clone

    it({
      name: 'a clone given a size named outright is refused before anything is read, naming the variable that names a clone\'s size',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(
          routed(cloneRoutes(),),
        );
        const error = await errorFrom({
          run: () => ovhClone({
            destination: 'dev-2',
            serverType: 'b3-16',
            source: 'dev',
          },),
        },);
        /**
         What the refusal says: the size named for the clone, and the one way a
         clone's size can be named on OVHcloud.
         */
        const message = caughtValueText(error,);
        expect(message,).toContain('b3-16',);
        expect(message,).toContain('MVM_OVH_FLAVOR',);
        // A refused clone reads nothing, so it snapshots nothing that would bill.
        expect(standIn.calls,).toHaveLength(0,);
      },
    },),

    it({
      name: 'an invalid clone source is rejected before the provider or the destination is queried',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(
          routed(cloneRoutes(),),
        );
        const error = await errorFrom({
          run: () => ovhClone({
            destination: 'dev-2',
            source: 'dev_01',
          },),
        },);
        expect(caughtValueText(error,),).toContain('invalid VM name "dev_01"',);
        expect(standIn.calls,).toHaveLength(0,);
      },
    },),
    it({
      name: 'a clone refuses a destination name a listed machine holds, and snapshots nothing',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...cloneRoutes(),
          // Two answers, so the case that follows this one on a build that reads the
          // listing twice still reads a listing rather than the stand-in's own
          // refusal: this case is about the destination's name, not the source's read.
          [`GET ${cloudPath('/instance',)}`]: [
            jsonAnswer([
              instanceAnswer({
                id: 'instance-dev',
                name: 'mvm-dev',
              },),
              instanceAnswer({
                id: 'instance-dev-2',
                name: 'mvm-dev-2',
              },),
            ],),
            jsonAnswer([
              instanceAnswer({
                id: 'instance-dev',
                name: 'mvm-dev',
              },),
              instanceAnswer({
                id: 'instance-dev-2',
                name: 'mvm-dev-2',
              },),
            ],),
          ],
        },),);
        const error = await errorFrom({
          run: () => ovhClone({
            destination: 'dev-2',
            source: 'dev',
          },),
        },);
        expect(caughtValueText(error,),).toBe(
          'OVHcloud already lists mvm-dev-2 as ACTIVE, and OVHcloud bills an instance until it is deleted, so a second machine called dev-2 would leave two machines of that name, and exec, push, pull, shell and a clone\'s source would refuse that name until one of them is gone: end that machine with mvm --backend ovh destroy dev-2.',
        );
        // Nothing that would bill was made: no snapshot of the source and no
        // second machine under the destination's name.
        expect(
          standIn.calls.filter(function notTheListing(call,) {
            return call.path !== cloudPath('/instance',);
          },),
        ).toHaveLength(0,);
      },
    },),
    it({
      name: 'a clone boots the snapshot in the source region and deletes the snapshot once the clone runs',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(
          routed(cloneRoutes(),),
        );
        await ovhClone({
          destination: 'dev-2',
          source: 'dev',
        },);
        const [created,] = matching({
          calls: standIn.calls,
          method: 'POST',
          path: cloudPath('/instance',),
        },);
        if (created === undefined) {
          throw new Error('expected one create call',);
        }
        /**
         Body the clone's create sent, as the schema names its fields.
         */
        const body = created.body as {
          readonly imageId: string;
          readonly name: string;
          readonly region: string;
        };
        expect(body.imageId,).toBe('snapshot-1',);
        expect(body.name,).toBe('mvm-dev-2',);
        expect(body.region,).toBe('bhs5',);
        const deletes = matching({
          calls: standIn.calls,
          method: 'DELETE',
          path: cloudPath('/snapshot/snapshot-1',),
        },);
        expect(deletes.length,).toBe(1,);
        /**
         Position of the snapshot's creation and of its deletion in the call log.
         */
        const order = standIn.calls.map(function method(call,) {
          return `${call.method} ${call.path}`;
        },);
        expect(
          order.indexOf(`DELETE ${cloudPath('/snapshot/snapshot-1',)}`,),
        ).toBeGreaterThan(
          order.indexOf(`POST ${cloudPath('/instance',)}`,),
        );
      },
    },),
    it({
      name: 'a clone whose source region has no room refuses plainly and snapshots nothing',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...cloneRoutes(),
          [`GET ${cloudPath('/quota',)}`]: [jsonAnswer([
            quotaAnswer({
              maxInstances: 3,
              region: 'bhs5',
              usedInstances: 3,
            },),
          ],),],
        },),);
        /**
         What the clone threw.
         */
        const thrown = await errorFrom({
          run: () => ovhClone({
            destination: 'dev-2',
            source: 'dev',
          },),
        },);
        /**
         The refusal's message, which a person reads.
         */
        const message = caughtValueText(thrown,);
        expect(message,).toContain('region bhs5 has no room for d2-8 (4 vCPUs, 8 GiB): instances: 3 of 3 used');
        expect(message,).toContain('A clone is made in the region its own snapshot lives in');
        // A clone that cannot stand beside its source never snapshots it.
        expect(matching({
          calls: standIn.calls,
          method: 'POST',
          path: cloudPath('/instance/instance-dev/snapshot',),
        },),).toHaveLength(0,);
      },
    },),
    it({
      name: 'a clone whose instance is refused deletes the snapshot and leaves no instance behind',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...cloneRoutes(),
          [`POST ${cloudPath('/instance',)}`]: [failureAnswer({
            message: 'the flavor is not available in this region',
            status: 400,
          },),],
        },),);
        const error = await errorFrom({
          run: () => ovhClone({
            destination: 'dev-2',
            source: 'dev',
          },),
        },);
        expect(caughtValueText(error,),).toContain(
          'the flavor is not available in this region',
        );
        expect(
          matching({
            calls: standIn.calls,
            method: 'DELETE',
            path: cloudPath('/snapshot/snapshot-1',),
          },).length,
        ).toBe(1,);
        expect(
          matching({
            calls: standIn.calls,
            method: 'DELETE',
            path: cloudPath('/instance/instance-clone',),
          },).length,
        ).toBe(0,);
      },
    },),
    it({
      name: 'a clone that never becomes reachable deletes the clone and its snapshot',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...cloneRoutes(),
          [`GET ${cloudPath('/instance/instance-clone',)}`]: [jsonAnswer(instanceAnswer({
            id: 'instance-clone',
            name: 'mvm-dev-2',
            status: 'ERROR',
          },),),],
        },),);
        const error = await errorFrom({
          run: () => ovhClone({
            destination: 'dev-2',
            source: 'dev',
          },),
        },);
        expect(caughtValueText(error,),).toContain('ERROR',);
        expect(
          matching({
            calls: standIn.calls,
            method: 'DELETE',
            path: cloudPath('/instance/instance-clone',),
          },).length,
        ).toBe(1,);
        expect(
          matching({
            calls: standIn.calls,
            method: 'DELETE',
            path: cloudPath('/snapshot/snapshot-1',),
          },).length,
        ).toBe(1,);
      },
    },),

    //endregion Clone

    //region Lookups by name

    it({
      name: 'exec refuses a machine the project is listing as deleting',
      fn: async () => {
        await using env = await installEnv();
        using _standIn = installStandIn(routed({
          [`GET ${cloudPath('/instance',)}`]: [jsonAnswer([
            instanceAnswer({
              id: 'instance-dev',
              name: 'mvm-dev',
              status: 'DELETING',
            },),
          ],),],
        },),);
        const error = await errorFrom({
          run: () => ovhExec({
            name: 'dev',
            words: ['true',],
          },),
        },);
        /**
         What the refusal says, which has to name the status and the state it stands for.
         */
        const message = caughtValueText(error,);
        expect(message,).toContain('DELETING',);
        expect(message,).toContain('being deleted',);
        expect(await sshCalls({ dir: env.dir, },),).toHaveLength(0,);
      },
    },),

    //endregion Lookups by name

    //region Destroy

    it({
      name: 'destroy returns only once the project stops listing the machine and its own record answers no machine twice',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          [`GET ${cloudPath('/instance',)}`]: [
            jsonAnswer([instanceAnswer({
              id: 'instance-dev',
              name: 'mvm-dev',
            },),],),
            jsonAnswer([],),
            jsonAnswer([],),
            jsonAnswer([],),
          ],
          [`GET ${cloudPath('/instance/instance-dev',)}`]: [jsonAnswer(instanceAnswer({
            id: 'instance-dev',
            name: 'mvm-dev',
            status: 'DELETED',
          },),), jsonAnswer(instanceAnswer({
            id: 'instance-dev',
            name: 'mvm-dev',
            status: 'DELETED',
          },),),],
          [`DELETE ${cloudPath('/instance/instance-dev',)}`]: [new Response(null, { status: 204, },),],
        },),);
        await ovhDestroy({ word: 'dev', },);
        /**
         Requests in the order they were made, by method and path.
         */
        const order = standIn.calls.map(function methodAndPath(call,) {
          return `${call.method} ${call.path}`;
        },);
        /**
         Where the delete sits, after which the listing has to be read again before destroy may return.
         */
        const deletedAt = order.indexOf(`DELETE ${cloudPath('/instance/instance-dev',)}`,);
        expect(deletedAt,).toBeGreaterThan(-1,);
        expect(
          order.filter(function readAfterDelete(entry, index,) {
            return (index > deletedAt) && (entry === `GET ${cloudPath('/instance',)}`);
          },).length,
        ).toBe(2,);
        expect(
          order.filter(function recordReadAfterDelete(entry, index,) {
            return (index > deletedAt) && (entry === `GET ${cloudPath('/instance/instance-dev',)}`);
          },).length,
        ).toBe(2,);
      },
    },),

    it({
      name: 'destroy returns when a read of the listing fails in the wait, once two later reads name no machine',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          [`GET ${cloudPath('/instance',)}`]: [
            jsonAnswer([instanceAnswer({
              id: 'instance-dev',
              name: 'mvm-dev',
            },),],),
            serverErrorAnswer(),
            jsonAnswer([],),
            jsonAnswer([],),
            jsonAnswer([],),
          ],
          [`GET ${cloudPath('/instance/instance-dev',)}`]: [jsonAnswer(instanceAnswer({
            id: 'instance-dev',
            name: 'mvm-dev',
            status: 'DELETED',
          },),), jsonAnswer(instanceAnswer({
            id: 'instance-dev',
            name: 'mvm-dev',
            status: 'DELETED',
          },),),],
          [`DELETE ${cloudPath('/instance/instance-dev',)}`]: [new Response(null, { status: 204, },),],
        },),);
        await ovhDestroy({ word: 'dev', },);
        expect(matching({
          calls: standIn.calls,
          method: 'DELETE',
          path: cloudPath('/instance/instance-dev',),
        },),).toHaveLength(1,);
        expect(matching({
          calls: standIn.calls,
          method: 'GET',
          path: cloudPath('/instance',),
        },),).toHaveLength(4,);
      },
    },),
    it({
      name: 'a destroy finds a machine standing in a region outside the one the project is searched from first',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          [`GET ${cloudPath('/instance',)}`]: [
            jsonAnswer([instanceAnswer({
              id: 'instance-dev',
              name: 'mvm-dev',
              region: 'eu-west-par',
            },),],),
            jsonAnswer([],),
            jsonAnswer([],),
            jsonAnswer([],),
          ],
          [`GET ${cloudPath('/instance/instance-dev',)}`]: [jsonAnswer(instanceAnswer({
            id: 'instance-dev',
            name: 'mvm-dev',
            status: 'DELETED',
          },),), jsonAnswer(instanceAnswer({
            id: 'instance-dev',
            name: 'mvm-dev',
            status: 'DELETED',
          },),),],
          [`DELETE ${cloudPath('/instance/instance-dev',)}`]: [new Response(null, { status: 204, },),],
        },),);
        await ovhDestroy({ word: 'dev', },);
        expect(matching({
          calls: standIn.calls,
          method: 'DELETE',
          path: cloudPath('/instance/instance-dev',),
        },),).toHaveLength(1,);
        // The listing that let the machine go is the project's own, read without a
        // region named, so a machine in any region is found by its recorded name,
        // and the wait reads it twice before it calls the machine gone.
        expect(standIn.calls.filter(function listingReads(call,) {
          return (call.method === 'GET') && (call.path === cloudPath('/instance',));
        },),).toHaveLength(3,);
      },
    },),
    it({
      name: 'destroy --all reaches every region of the project and deletes only the names that begin mvm-',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          [`GET ${cloudPath('/instance',)}`]: [
            jsonAnswer([
              instanceAnswer({
                id: 'instance-dev',
                name: 'mvm-dev',
                region: 'bhs5',
              },),
              instanceAnswer({
                id: 'instance-build',
                name: 'mvm-build',
                region: 'eu-west-par',
              },),
              instanceAnswer({
                id: 'instance-web',
                name: 'web-1',
                region: 'gra11',
              },),
            ],),
            jsonAnswer([],),
            jsonAnswer([],),
          ],
          [`GET ${cloudPath('/instance/instance-dev',)}`]: [jsonAnswer(instanceAnswer({
            id: 'instance-dev',
            name: 'mvm-dev',
            region: 'bhs5',
            status: 'DELETED',
          },),), jsonAnswer(instanceAnswer({
            id: 'instance-dev',
            name: 'mvm-dev',
            region: 'bhs5',
            status: 'DELETED',
          },),),],
          [`GET ${cloudPath('/instance/instance-build',)}`]: [jsonAnswer(instanceAnswer({
            id: 'instance-build',
            name: 'mvm-build',
            region: 'eu-west-par',
            status: 'DELETED',
          },),), jsonAnswer(instanceAnswer({
            id: 'instance-build',
            name: 'mvm-build',
            region: 'eu-west-par',
            status: 'DELETED',
          },),),],
          [`DELETE ${cloudPath('/instance/instance-dev',)}`]: [new Response(null, { status: 204, },),],
          [`DELETE ${cloudPath('/instance/instance-build',)}`]: [new Response(null, { status: 204, },),],
          [`DELETE ${cloudPath('/instance/instance-web',)}`]: [new Response(null, { status: 204, },),],
          [`GET ${cloudPath('/snapshot',)}`]: [jsonAnswer([
            imageAnswer({
              id: 'snapshot-mvm',
              name: 'mvm-clone-dev-dev-2',
            },),
            imageAnswer({
              id: 'snapshot-foreign',
              name: 'nightly-backup',
            },),
          ],),],
          [`DELETE ${cloudPath('/snapshot/snapshot-mvm',)}`]: [new Response(null, { status: 204, },),],
          [`DELETE ${cloudPath('/snapshot/snapshot-foreign',)}`]: [new Response(null, { status: 204, },),],
        },),);
        await ovhDestroyAll();
        /**
         Every instance the sweep deleted, by identifier.
         */
        const deletedInstances = matching({
          calls: standIn.calls,
          method: 'DELETE',
          path: cloudPath('/instance/instance-dev',),
        },).length + matching({
          calls: standIn.calls,
          method: 'DELETE',
          path: cloudPath('/instance/instance-build',),
        },).length;
        expect(deletedInstances,).toBe(2,);
        // The machine of the second region was deleted by the same sweep, so the
        // sweep is not scoped to one region.
        expect(matching({
          calls: standIn.calls,
          method: 'DELETE',
          path: cloudPath('/instance/instance-build',),
        },),).toHaveLength(1,);
        expect(matching({
          calls: standIn.calls,
          method: 'DELETE',
          path: cloudPath('/instance/instance-web',),
        },),).toHaveLength(0,);
        expect(matching({
          calls: standIn.calls,
          method: 'DELETE',
          path: cloudPath('/snapshot/snapshot-mvm',),
        },),).toHaveLength(1,);
        expect(matching({
          calls: standIn.calls,
          method: 'DELETE',
          path: cloudPath('/snapshot/snapshot-foreign',),
        },),).toHaveLength(0,);
      },
    },),

    //endregion Destroy

    //region Destroy all

    it({
      name: 'destroy --all deletes only the instances and snapshots whose names carry the tool prefix',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          [`GET ${cloudPath('/instance',)}`]: [
            jsonAnswer([
              instanceAnswer({
                id: 'instance-dev',
                name: 'mvm-dev',
              },),
              instanceAnswer({
                id: 'instance-web',
                name: 'web-1',
              },),
            ],),
            jsonAnswer([],),
            jsonAnswer([],),
          ],
          [`GET ${cloudPath('/instance/instance-dev',)}`]: [jsonAnswer(instanceAnswer({
            id: 'instance-dev',
            name: 'mvm-dev',
            status: 'DELETED',
          },),), jsonAnswer(instanceAnswer({
            id: 'instance-dev',
            name: 'mvm-dev',
            status: 'DELETED',
          },),),],
          [`DELETE ${cloudPath('/instance/instance-dev',)}`]: [new Response(null, { status: 204, },),],
          [`DELETE ${cloudPath('/instance/instance-web',)}`]: [new Response(null, { status: 204, },),],
          [`GET ${cloudPath('/snapshot',)}`]: [jsonAnswer([
            imageAnswer({
              id: 'snapshot-mvm',
              name: 'mvm-clone-dev-dev-2',
            },),
            imageAnswer({
              id: 'snapshot-foreign',
              name: 'nightly-backup',
            },),
          ],),],
          [`DELETE ${cloudPath('/snapshot/snapshot-mvm',)}`]: [new Response(null, { status: 204, },),],
          [`DELETE ${cloudPath('/snapshot/snapshot-foreign',)}`]: [new Response(null, { status: 204, },),],
        },),);
        await ovhDestroyAll();
        expect(
          matching({
            calls: standIn.calls,
            method: 'DELETE',
            path: cloudPath('/instance/instance-dev',),
          },).length,
        ).toBe(1,);
        expect(
          matching({
            calls: standIn.calls,
            method: 'DELETE',
            path: cloudPath('/instance/instance-web',),
          },).length,
        ).toBe(0,);
        expect(
          matching({
            calls: standIn.calls,
            method: 'DELETE',
            path: cloudPath('/snapshot/snapshot-mvm',),
          },).length,
        ).toBe(1,);
        expect(
          matching({
            calls: standIn.calls,
            method: 'DELETE',
            path: cloudPath('/snapshot/snapshot-foreign',),
          },).length,
        ).toBe(0,);
      },
    },),
    it({
      name: 'destroy --all sends every delete before it waits, and waits for every machine',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          [`GET ${cloudPath('/instance',)}`]: [
            jsonAnswer([
              instanceAnswer({
                id: 'instance-dev',
                name: 'mvm-dev',
              },),
              instanceAnswer({
                id: 'instance-dev-2',
                name: 'mvm-dev-2',
              },),
            ],),
            jsonAnswer([],),
            jsonAnswer([],),
          ],
          [`GET ${cloudPath('/instance/instance-dev',)}`]: [jsonAnswer(instanceAnswer({
            id: 'instance-dev',
            name: 'mvm-dev',
            status: 'DELETED',
          },),), jsonAnswer(instanceAnswer({
            id: 'instance-dev',
            name: 'mvm-dev',
            status: 'DELETED',
          },),),],
          [`GET ${cloudPath('/instance/instance-dev-2',)}`]: [jsonAnswer(instanceAnswer({
            id: 'instance-dev-2',
            name: 'mvm-dev-2',
            status: 'DELETED',
          },),), jsonAnswer(instanceAnswer({
            id: 'instance-dev-2',
            name: 'mvm-dev-2',
            status: 'DELETED',
          },),),],
          [`DELETE ${cloudPath('/instance/instance-dev',)}`]: [new Response(null, { status: 204, },),],
          [`DELETE ${cloudPath('/instance/instance-dev-2',)}`]: [new Response(null, { status: 204, },),],
          [`GET ${cloudPath('/snapshot',)}`]: [jsonAnswer([],),],
        },),);
        await ovhDestroyAll();
        /**
         Requests in the order they were made, by method and path.
         */
        const order = standIn.calls.map(function methodAndPath(call,) {
          return `${call.method} ${call.path}`;
        },);
        /**
         Where each machine's delete sits.
         */
        const deletedAt = [
          order.indexOf(`DELETE ${cloudPath('/instance/instance-dev',)}`,),
          order.indexOf(`DELETE ${cloudPath('/instance/instance-dev-2',)}`,),
        ];
        expect(deletedAt.at(0,),).toBeGreaterThan(-1,);
        expect(deletedAt.at(1,),).toBeGreaterThan(-1,);
        /**
         Where the second read of the listing sits, the first one after the deletes being the wait's own.
         */
        const waitedAt = order.indexOf(
          `GET ${cloudPath('/instance',)}`,
          1,
        );
        expect(waitedAt,).toBeGreaterThan(Math.max(...deletedAt,),);
      },
    },),

    //endregion Destroy all
    //region Every region, and the room each one has

    it({
      name: 'a region whose quota is full is walked past with a line naming the number it lacked, before its flavor list is read',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...createRoutes(),
          [`GET ${cloudPath('/quota',)}`]: [jsonAnswer([
            quotaAnswer({
              maxInstances: 3,
              region: 'bhs5',
              usedInstances: 3,
            },),
            quotaAnswer({ region: 'gra9', },),
          ],),],
          [`GET ${cloudPath('/flavor',)}?region=gra9`]: [jsonAnswer([...catalogueFlavors(),],),],
          [`GET ${cloudPath('/image',)}?region=gra9`]: [jsonAnswer([imageAnswer({
            region: 'gra9',
          },),],),],
          [`POST ${cloudPath('/instance',)}`]: [jsonAnswer(instanceAnswer({
            region: 'gra9',
            status: 'BUILD',
          },),),],
        },),);
        /**
         Every message the walk said, so the line about the full region can be read.
         */
        const said: string[] = [];
        /**
         The steps of a walk over the two regions, in order.
         */
        const steps: OvhRegionStep[] = [];
        for await (const step of walkCreateRegions({
          location: 'bhs5,gra9',
          request: { memoryGiB: 8, vcpus: 4, },
          rl: recordingLogger(said,),
        },)) {
          steps.push(step,);
        }
        expect(steps,).toHaveLength(2,);
        expect(steps[0],).toMatchObject({
          kind: 'refused',
          region: 'bhs5',
          why: 'room',
        },);
        /**
         The line the full region was walked past with.
         */
        const [firstStep,] = steps;
        expect((firstStep !== undefined) && (firstStep.kind === 'refused') ? firstStep.line : '',)
          .toBe('region bhs5 has no room for another instance: instances: 3 of 3 used',);
        expect(steps[1],).toMatchObject({
          kind: 'plan',
          region: 'gra9',
        },);
        expect(said.join('\n',),).toContain('region bhs5 has no room for another instance: instances: 3 of 3 used');
        // A full region costs no flavor or image read: the count alone says no.
        expect(matching({
          calls: standIn.calls,
          method: 'GET',
          path: `${cloudPath('/flavor',)}?region=bhs5`,
        },),).toHaveLength(0,);
        expect(matching({
          calls: standIn.calls,
          method: 'GET',
          path: `${cloudPath('/image',)}?region=bhs5`,
        },),).toHaveLength(0,);
      },
    },),
    it({
      name: 'a create makes its machine in the first region whose quota holds it and nothing at all in a full one',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...createRoutes(),
          [`GET ${cloudPath('/quota',)}`]: [jsonAnswer([
            quotaAnswer({
              maxInstances: 3,
              region: 'bhs5',
              usedInstances: 3,
            },),
            quotaAnswer({ region: 'gra9', },),
          ],),],
          [`GET ${cloudPath('/flavor',)}?region=gra9`]: [jsonAnswer([...catalogueFlavors(),],),],
          [`GET ${cloudPath('/image',)}?region=gra9`]: [jsonAnswer([imageAnswer({
            region: 'gra9',
          },),],),],
          [`POST ${cloudPath('/instance',)}`]: [jsonAnswer(instanceAnswer({
            region: 'gra9',
            status: 'BUILD',
          },),),],
        },),);
        await ovhCreate({
          location: 'bhs5,gra9',
          memoryGiB: 8,
          name: 'dev',
          vcpus: 4,
        },);
        /**
         Every instance the create asked for, in the order it asked.
         */
        const created = matching({
          calls: standIn.calls,
          method: 'POST',
          path: cloudPath('/instance',),
        },);
        expect(created,).toHaveLength(1,);
        /**
         The body the create sent, which is an object this fixture can read the
         region off.
         */
        const body = created[0]?.body;
        expect((typeof body) === 'object' ? body : {},).toMatchObject({ region: 'gra9', },);
        // The full region's own lists were never read, so nothing was resolved to
        // make there and nothing was made there.
        expect(matching({
          calls: standIn.calls,
          method: 'GET',
          path: `${cloudPath('/flavor',)}?region=bhs5`,
        },),).toHaveLength(0,);
      },
    },),
    it({
      name: 'every region full is one refusal naming each region and what each lacked, and says whose quota it is and which command shows it',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...createRoutes(),
          [`GET ${cloudPath('/quota',)}`]: [jsonAnswer([
            quotaAnswer({
              maxInstances: 3,
              region: 'bhs5',
              usedInstances: 3,
            },),
            quotaAnswer({
              maxCores: 6,
              region: 'gra9',
              usedCores: 6,
            },),
          ],),],
          [`GET ${cloudPath('/flavor',)}?region=gra9`]: [jsonAnswer([...catalogueFlavors(),],),],
          [`GET ${cloudPath('/image',)}?region=gra9`]: [jsonAnswer([imageAnswer({
            region: 'gra9',
          },),],),],
        },),);
        /**
         What the create threw.
         */
        const thrown = await errorFrom({
          run: () => ovhCreate({
            location: 'bhs5,gra9',
            memoryGiB: 8,
            name: 'dev',
            vcpus: 4,
          },),
        },);
        /**
         The refusal's message, which a person reads.
         */
        const message = caughtValueText(thrown,);
        expect(message,).toContain('no region among bhs5, gra9 can give at least 4 vCPUs and at least 8 GiB of memory');
        expect(message,).toContain('region bhs5 has no room for another instance: instances: 3 of 3 used');
        expect(message,).toContain('region gra9 has no room for d2-8 (4 vCPUs, 8 GiB): cores: 6 of 6 used');
        expect(message,).toContain('The quota is OVHcloud\'s, per region; `mvm --backend ovh update` reports it for every region of the list.');
        // Nothing was created and no key was uploaded: the quota said no first.
        expect(matching({
          calls: standIn.calls,
          method: 'POST',
          path: cloudPath('/instance',),
        },),).toHaveLength(0,);
        expect(matching({
          calls: standIn.calls,
          method: 'POST',
          path: cloudPath('/sshkey',),
        },),).toHaveLength(0,);
      },
    },),
    it({
      name: 'a create OVHcloud refuses for quota after the room read moves to the next region and leaves no instance in the refused one',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...createRoutes(),
          [`GET ${cloudPath('/quota',)}`]: [jsonAnswer([
            quotaAnswer({ region: 'bhs5', },),
            quotaAnswer({ region: 'gra9', },),
          ],),],
          [`GET ${cloudPath('/image',)}?region=bhs5`]: [jsonAnswer([imageAnswer({},),],),],
          [`GET ${cloudPath('/flavor',)}?region=gra9`]: [jsonAnswer([...catalogueFlavors(),],),],
          [`GET ${cloudPath('/image',)}?region=gra9`]: [jsonAnswer([imageAnswer({
            region: 'gra9',
          },),],),],
          [`POST ${cloudPath('/instance',)}`]: [
            failureAnswer({
              errorCode: 'QUOTA_EXCEEDED',
              message: 'You have reached your quota for this region',
              status: 403,
            },),
            jsonAnswer(instanceAnswer({
              region: 'gra9',
              status: 'BUILD',
            },),),
          ],
        },),);
        await ovhCreate({
          location: 'bhs5,gra9',
          memoryGiB: 8,
          name: 'dev',
          vcpus: 4,
        },);
        /**
         Every instance request the create made, in order.
         */
        const created = matching({
          calls: standIn.calls,
          method: 'POST',
          path: cloudPath('/instance',),
        },);
        expect(created.map(function regionOfCall(call,) {
          return (call.body as { readonly region: string; }).region;
        },),).toEqual(['bhs5', 'gra9',],);
        // The refused region has no machine to delete: nothing was created there,
        // so nothing is sent to delete anything.
        expect(matching({
          calls: standIn.calls,
          method: 'DELETE',
          path: cloudPath('/instance/instance-1',),
        },),).toHaveLength(0,);
        // One key serves both regions: it is uploaded once, not once per region.
        expect(matching({
          calls: standIn.calls,
          method: 'POST',
          path: cloudPath('/sshkey',),
        },),).toHaveLength(1,);
      },
    },),
    it({
      name: 'a create refused for quota in every region deletes the key it uploaded and reports every region',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...createRoutes(),
          [`GET ${cloudPath('/quota',)}`]: [jsonAnswer([
            quotaAnswer({ region: 'bhs5', },),
            quotaAnswer({ region: 'gra9', },),
          ],),],
          [`GET ${cloudPath('/image',)}?region=bhs5`]: [jsonAnswer([imageAnswer({},),],),],
          [`GET ${cloudPath('/flavor',)}?region=gra9`]: [jsonAnswer([...catalogueFlavors(),],),],
          [`GET ${cloudPath('/image',)}?region=gra9`]: [jsonAnswer([imageAnswer({
            region: 'gra9',
          },),],),],
          [`POST ${cloudPath('/instance',)}`]: [
            failureAnswer({
              errorCode: 'QUOTA_EXCEEDED',
              message: 'You have reached your quota for this region',
              status: 403,
            },),
            failureAnswer({
              errorCode: 'QUOTA_EXCEEDED',
              message: 'You have reached your quota for this region',
              status: 403,
            },),
          ],
          [`DELETE ${cloudPath('/sshkey/key-1',)}`]: [new Response(null, { status: 204, },),],
        },),);
        /**
         What the create threw.
         */
        const thrown = await errorFrom({
          run: () => ovhCreate({
            location: 'bhs5,gra9',
            memoryGiB: 8,
            name: 'dev',
            vcpus: 4,
          },),
        },);
        /**
         The refusal's message, which a person reads.
         */
        const message = caughtValueText(thrown,);
        expect(message,).toContain('region bhs5: OVHcloud POST /v1/cloud/project/<project>/instance answered 403');
        expect(message,).toContain('region gra9: OVHcloud POST /v1/cloud/project/<project>/instance answered 403');
        expect(message,).toContain('You have reached your quota for this region');
        // The key this create uploaded is deleted, so a create that made no
        // machine leaves the project as it found it.
        expect(matching({
          calls: standIn.calls,
          method: 'DELETE',
          path: cloudPath('/sshkey/key-1',),
        },),).toHaveLength(1,);
      },
    },),

    //endregion Every region, and the room each one has

    //region Listing

    it({
      name: 'a listing reports each machine size from its own region flavor list, read once per region',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          [`GET ${cloudPath('/instance',)}`]: [jsonAnswer([
            instanceAnswer({
              flavorId: 'flavor-c3',
              id: 'instance-1',
              name: 'mvm-dev',
            },),
            instanceAnswer({
              flavorId: 'flavor-b3',
              id: 'instance-2',
              ip: '192.0.2.11',
              name: 'mvm-build',
            },),
          ],),],
          [`GET ${cloudPath('/flavor',)}?region=bhs5`]: [jsonAnswer([
            flavorAnswer({
              disk: 50,
              id: 'flavor-c3',
              name: 'c3-4',
              ram: 4,
              vcpus: 2,
            },),
            flavorAnswer({
              disk: 50,
              id: 'flavor-b3',
              name: 'b3-8',
              ram: 8,
              vcpus: 2,
            },),
          ],),],
        },),);
        const vms = await ovhList();
        expect(vms,).toEqual([
          {
            identifier: 'instance-1',
            memoryGiB: 4,
            name: 'dev',
            region: 'bhs5',
            state: 'active',
            vcpus: 2,
          },
          {
            identifier: 'instance-2',
            memoryGiB: 8,
            name: 'build',
            region: 'bhs5',
            state: 'active',
            vcpus: 2,
          },
        ],);
        expect(
          matching({
            calls: standIn.calls,
            method: 'GET',
            path: `${cloudPath('/flavor',)}?region=bhs5`,
          },).length,
        ).toBe(1,);
      },
    },),
    it({
      name: 'one listing shows the machines of two regions, each with its region',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          [`GET ${cloudPath('/instance',)}`]: [jsonAnswer([
            instanceAnswer({
              flavorId: 'flavor-bhs',
              id: 'instance-dev',
              name: 'mvm-dev',
              region: 'bhs5',
            },),
            instanceAnswer({
              flavorId: 'flavor-par',
              id: 'instance-build',
              name: 'mvm-build',
              region: 'eu-west-par',
            },),
          ],),],
          [`GET ${cloudPath('/flavor',)}?region=bhs5`]: [jsonAnswer([
            flavorAnswer({
              id: 'flavor-bhs',
              name: 'b3-8-flex',
              ram: 8,
              vcpus: 2,
            },),
          ],),],
          [`GET ${cloudPath('/flavor',)}?region=eu-west-par`]: [jsonAnswer([
            flavorAnswer({
              id: 'flavor-par',
              name: 'c3-8-flex',
              ram: 8,
              region: 'eu-west-par',
              vcpus: 4,
            },),
          ],),],
        },),);
        expect(await ovhList(),).toEqual([
          {
            identifier: 'instance-dev',
            memoryGiB: 8,
            name: 'dev',
            region: 'bhs5',
            state: 'active',
            vcpus: 2,
          },
          {
            identifier: 'instance-build',
            memoryGiB: 8,
            name: 'build',
            region: 'eu-west-par',
            state: 'active',
            vcpus: 4,
          },
        ],);
        // One read of the project's listing answers for both regions, and each
        // region's own flavor list is read once.
        expect(standIn.calls.filter(function listingReads(call,) {
          return (call.method === 'GET') && (call.path === cloudPath('/instance',));
        },),).toHaveLength(1,);
        expect(matching({
          calls: standIn.calls,
          method: 'GET',
          path: `${cloudPath('/flavor',)}?region=bhs5`,
        },),).toHaveLength(1,);
        expect(matching({
          calls: standIn.calls,
          method: 'GET',
          path: `${cloudPath('/flavor',)}?region=eu-west-par`,
        },),).toHaveLength(1,);
      },
    },),
    it({
      name: 'a listing says nothing about a size whose flavor the region no longer lists',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(routed({
          [`GET ${cloudPath('/instance',)}`]: [jsonAnswer([
            instanceAnswer({
              flavorId: 'flavor-gone',
              id: 'instance-1',
              name: 'mvm-dev',
            },),
          ],),],
          [`GET ${cloudPath('/flavor',)}?region=bhs5`]: [jsonAnswer([flavorAnswer(),],),],
        },),);
        expect(await ovhList(),).toEqual([{
          identifier: 'instance-1',
          name: 'dev',
          region: 'bhs5',
          state: 'active',
        },],);
      },
    },),

    //region The line a create prints

    it({
      name: 'a sized create prints the flexible twin it made, what that size holds, and the hour the twin is billed',
      fn: async ctx => {
        await using _env = await installEnv();
        using standIn = installStandIn(routed({
          ...createRoutes(),
          [`GET ${cloudPath('/flavor',)}?region=bhs5`]: [jsonAnswer([
            flavorAnswer({
              disk: 100,
              hourlyPlanCode: 'b3-16.consumption',
              id: 'b3-16',
              ram: 16,
              vcpus: 4,
            },),
            flavorAnswer({
              disk: 50,
              hourlyPlanCode: 'b3-16.consumption',
              id: 'b3-16-flex',
              ram: 16,
              vcpus: 4,
            },),
          ],),],
          // The live CA rows of 2026-11-28, so the plain size's hour is 0.191353
          // and its twin's, on 50 GB, is 0.179685.
          'GET /v1/order/catalog/public/cloud?ovhSubsidiary=CA': [jsonAnswer(priceCatalog([
            ADDRESS_ADDON,
            GEN3_STORAGE_ADDON,
            planAddon({
              diskGb: 100,
              planCode: 'b3-16.consumption',
              rowPrice: 16_370_000,
              storagePlanCode: 'instance.local-storage-gen3-gb.hour.consumption',
            },),
          ],),),],
        },),);
        /**
         Everything the create printed while it chose and made the machine.
         */
        const info = ctx.sinon.stub(console, 'info',);
        info.returns(undefined,);
        await ovhCreate({
          memoryGiB: 16,
          name: 'dev',
          vcpus: 4,
        },);
        /**
         The body the create sent, whose flavor is the machine actually made.
         */
        const [created,] = matching({
          calls: standIn.calls,
          method: 'POST',
          path: cloudPath('/instance',),
        },);
        if (created === undefined) {
          throw new Error('expected one create call',);
        }
        expect((created.body as { readonly flavorId: string; }).flavorId,).toBe('b3-16-flex',);
        // Positive control: the capture can show a line, so a missing figure
        // below means the create did not print it, not a blind probe.
        console.info('capture-probe',);
        /**
         Every line the create printed, as one text.
         */
        const printed = info.args
          .map(function asText(args,) {
            return args.map(String,)
              .join(' ',);
          },)
          .join('\n',);
        expect(printed,).toContain('capture-probe',);
        expect(printed,).toContain(', the flexible twin of b3-16',);
        expect(printed,).toContain(
          'b3-16-flex (4 vCPUs, 16000 MiB (15.63 GiB) of memory, which OVHcloud lists as 16 GiB, 50 GB of disk)',
        );
        // The twin's own hour, which counts its 50 GB rather than the plain
        // size's 100: the plain size's 0.191353 is never printed.
        expect(printed,).toContain('0.179685 CAD per hour',);
        expect(printed,).not.toContain('0.19135',);
      },
    },),
    it({
      name: 'a create that names no number says on its line that the size OVHcloud lists no twin for is taken as it is',
      fn: async ctx => {
        await using _env = await installEnv();
        using _standIn = installStandIn(
          routed(createRoutes(),),
        );
        /**
         Everything the create printed while it chose and made the machine.
         */
        const info = ctx.sinon.stub(console, 'info',);
        info.returns(undefined,);
        await ovhCreate({ name: 'dev', },);
        console.info('capture-probe',);
        /**
         Every line the create printed, as one text.
         */
        const printed = info.args
          .map(function asText(args,) {
            return args.map(String,)
              .join(' ',);
          },)
          .join('\n',);
        expect(printed,).toContain('capture-probe',);
        expect(printed,).toContain(
          'the default\'s floors of at least 4 vCPUs and at least 8 GiB of memory (the caller wrote no number) fit d2-8 (4 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk)',
        );
        expect(printed,).toContain(
          ', and OVHcloud lists no flexible twin for it, so it is taken as it is',
        );
        expect(printed,).not.toContain(', the flexible twin of',);
      },
    },),
    it({
      name: 'a create that names a plain size makes it as typed and says nothing about a twin',
      fn: async ctx => {
        await using _env = await installEnv();
        using _env2 = withEnv({
          name: 'MVM_OVH_FLAVOR',
          value: 'b3-16',
        },);
        using standIn = installStandIn(routed({
          ...createRoutes(),
          [`GET ${cloudPath('/flavor',)}?region=bhs5`]: [jsonAnswer([
            flavorAnswer({
              disk: 100,
              hourlyPlanCode: 'b3-16.consumption',
              id: 'b3-16',
              ram: 16,
              vcpus: 4,
            },),
            flavorAnswer({
              disk: 50,
              hourlyPlanCode: 'b3-16.consumption',
              id: 'b3-16-flex',
              ram: 16,
              vcpus: 4,
            },),
          ],),],
        },),);
        /**
         Everything the create printed while it chose and made the machine.
         */
        const info = ctx.sinon.stub(console, 'info',);
        info.returns(undefined,);
        await ovhCreate({ name: 'dev', },);
        /**
         The body the create sent, whose flavor is the machine actually made.
         */
        const [created,] = matching({
          calls: standIn.calls,
          method: 'POST',
          path: cloudPath('/instance',),
        },);
        if (created === undefined) {
          throw new Error('expected one create call',);
        }
        expect((created.body as { readonly flavorId: string; }).flavorId,).toBe('b3-16',);
        /**
         Every line the create printed, as one text.
         */
        const printed = info.args
          .map(function asText(args,) {
            return args.map(String,)
              .join(' ',);
          },)
          .join('\n',);
        expect(printed,).toContain('the size named outright, made as typed, is b3-16 (4 vCPUs, 16000 MiB (15.63 GiB) of memory',);
        expect(printed,).not.toContain('the flexible twin of');
        expect(printed,).not.toContain('lists no flexible twin');
      },
    },),
    it({
      name: 'a create that names a twin makes that twin',
      fn: async ctx => {
        await using _env = await installEnv();
        using _env2 = withEnv({
          name: 'MVM_OVH_FLAVOR',
          value: 'b3-16-flex',
        },);
        using standIn = installStandIn(routed({
          ...createRoutes(),
          [`GET ${cloudPath('/flavor',)}?region=bhs5`]: [jsonAnswer([
            flavorAnswer({
              disk: 100,
              hourlyPlanCode: 'b3-16.consumption',
              id: 'b3-16',
              ram: 16,
              vcpus: 4,
            },),
            flavorAnswer({
              disk: 50,
              hourlyPlanCode: 'b3-16.consumption',
              id: 'b3-16-flex',
              ram: 16,
              vcpus: 4,
            },),
          ],),],
        },),);
        /**
         Everything the create printed while it chose and made the machine.
         */
        const info = ctx.sinon.stub(console, 'info',);
        info.returns(undefined,);
        await ovhCreate({ name: 'dev', },);
        /**
         The body the create sent, whose flavor is the machine actually made.
         */
        const [created,] = matching({
          calls: standIn.calls,
          method: 'POST',
          path: cloudPath('/instance',),
        },);
        if (created === undefined) {
          throw new Error('expected one create call',);
        }
        expect((created.body as { readonly flavorId: string; }).flavorId,).toBe('b3-16-flex',);
        /**
         Every line the create printed, as one text.
         */
        const printed = info.args
          .map(function asText(args,) {
            return args.map(String,)
              .join(' ',);
          },)
          .join('\n',);
        expect(printed,).toContain('the size named outright, made as typed, is b3-16-flex (4 vCPUs, 16000 MiB (15.63 GiB) of memory',);
      },
    },),
    it({
      name: 'a clone names the size it made and says whether that size is a twin',
      fn: async ctx => {
        await using _env = await installEnv();
        using _standIn = installStandIn(
          routed(cloneRoutes(),),
        );
        /**
         Everything the clone printed while it made the machine.
         */
        const info = ctx.sinon.stub(console, 'info',);
        info.returns(undefined,);
        await ovhClone({
          destination: 'dev-2',
          source: 'dev',
        },);
        console.info('capture-probe',);
        /**
         Every line the clone printed, as one text.
         */
        const printed = info.args
          .map(function asText(args,) {
            return args.map(String,)
              .join(' ',);
          },)
          .join('\n',);
        expect(printed,).toContain('capture-probe',);
        expect(printed,).toContain('cloning into dev-2 on d2-8 (');
        expect(printed,).toContain(
          ', and OVHcloud lists no flexible twin for it, so it is taken as it is',
        );
        expect(printed,).toContain(
          ', chosen by the default\'s floors of at least 4 vCPUs and at least 8 GiB of memory (the caller wrote no number)',
        );
      },
    },),

    //endregion The line a create prints

    //endregion Listing
  ],
},);
