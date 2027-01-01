/**
 Unit tests for the ovh backend's one-shot run against the OVHcloud stand-in: a
 run that asks for two vCPUs and 4 GiB creates a size that meets both floors,
 prints that size before it creates, runs the command, and destroys the machine
 its own create made; a run that asks for a floor beside a source machine to
 clone is refused before anything is read, because a clone boots its source's
 size.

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
} from '@monochromatic-dev/test-harness-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  ovhRun,
  PROVIDER_RECORDS_DIR_ENV,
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
  sshCalls,
  sshKeyAnswer,
  type RecordedCall,
  type StandIn,
} from './fixture.ovh-api-stand-in.ts';
import { it, } from '../../fixture.test-limits.ts';

process.env[PROVIDER_RECORDS_DIR_ENV] = await mkdtemp(join(
  scratchRoot(),
  'mvm-ovh-exec-records-',
),);

//region Stand-in answers

/**
 How many vCPUs the run under test asks its machine to have.
 */
const ASKED_VCPUS = 2;

/**
 How much memory the run under test asks its machine to have, in gibibytes.
 */
const ASKED_MEMORY_GIB = 4;

/**
 Size the floors select: the smallest in stock that has both, while `d2-2` is
 the smallest in stock and has neither.
 */
const FITTING_FLAVOR = 'c3-4';

/**
 Flavor identifier the create sends for {@link FITTING_FLAVOR}.
 */
const FITTING_FLAVOR_ID = 'flavor-c3';

/**
 Flavor identifier of the smallest size in stock, which the run gets when the
 floors never reach the create.
 */
const SMALLEST_FLAVOR_ID = 'flavor-d2';

/**
 Size the default floors select for a run that writes neither number: the
 smallest in stock with at least four vCPUs and at least 8 GiB, where
 {@link SMALLEST_FLAVOR_ID} has one vCPU and 2 GiB.
 */
const DEFAULT_FLOORS_FLAVOR = 'd2-8';

/**
 Flavor identifier the create sends for {@link DEFAULT_FLOORS_FLAVOR}.
 */
const DEFAULT_FLOORS_FLAVOR_ID = 'flavor-d2-8';

/**
 Command words the run hands its guest, as one string the guest's shell reads.
 */
const GUEST_COMMAND = 'grep MemTotal /proc/meminfo; nproc';

/**
 Path of the project's price catalogue read, which this test refuses so the
 size walk falls back to the numbers and picks a size this stand-in can name.
 */
const PRICE_PATH = '/v1/order/catalog/public/cloud?ovhSubsidiary=CA';

/**
 What a destroy prints once the wait's two reads have both found the machine
 gone: the project's listing named it no more and its own record answered no
 machine. The words are `deleteAndWait`'s own
 (`src/backend/ovh/destroy-and-list.ts`), and a wait that runs to its bound
 instead prints that it gave up, never this.
 */
const DESTROYED_SENTENCE
  = 'destroyed: the project\'s listing has let it go and its own record answers no machine';

/**
 Sizes the stand-in catalogue offers in the region a run reads: the smallest size
 in stock, which meets neither floor the run asks for; the size those floors
 select; a bigger general-purpose size; and the size the default floors select.
 
 @returns the flavor bodies the stand-in answers a region's list with

 @example
 ```ts
 jsonAnswer([...catalogueFlavors()])
 ```
 */
function catalogueFlavors() {
  return [
    flavorAnswer({
      disk: 25,
      id: SMALLEST_FLAVOR_ID,
      name: 'd2-2',
      ram: 2,
      vcpus: 1,
    },),
    flavorAnswer({
      disk: 50,
      id: FITTING_FLAVOR_ID,
      name: FITTING_FLAVOR,
      ram: ASKED_MEMORY_GIB,
      vcpus: ASKED_VCPUS,
    },),
    flavorAnswer({
      disk: 50,
      id: 'flavor-b3',
      name: 'b3-8',
      ram: 8,
      vcpus: ASKED_VCPUS,
    },),
    flavorAnswer({
      disk: 50,
      id: DEFAULT_FLOORS_FLAVOR_ID,
      name: DEFAULT_FLOORS_FLAVOR,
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
 Stand-in for one run: it holds the machine its create made, so the listing a
 lookup reads carries that machine's own name, drops it once deleted, and answers
 its own record as the provider does once its delete was accepted.
 
 The name an ephemeral run picks carries a random suffix, so a table of fixed
 answers cannot answer a lookup by name. This stand-in reads the created
 machine out of the create's body and answers with it.
 
 @returns the stand-in fetch plus the machine it recorded

 @example
 ```ts
 using standIn = installStandIn(runStandIn());
 ```
 */
function runStandIn(): StandIn {
  /**
   What the stand-in's project holds: the machine this run created, while it
   exists, and whether its delete was accepted.
   */
  const held: {
    created?: ReturnType<typeof instanceAnswer>;
    deleted: boolean;
  } = { deleted: false };
  return installStandIn(function answer(call: RecordedCall,): Response {
    /**
     This request, as a method and a path the stand-in routes on.
     */
    const route = `${call.method} ${call.path}`;
    if (route === `GET ${cloudPath('/instance',)}`) {
      return jsonAnswer(
        ((held.created === undefined) || held.deleted) ? [] : [held.created,],
      );
    }
    if (route === `GET ${cloudPath('/sshkey',)}`) {
      return jsonAnswer([],);
    }
    if (route === `POST ${cloudPath('/sshkey',)}`) {
      return jsonAnswer(sshKeyAnswer(),);
    }
    if (route === `GET ${cloudPath('/region',)}`) {
      return jsonAnswer(['bhs5',],);
    }
    if (route === `GET ${cloudPath('/quota',)}`) {
      return jsonAnswer([quotaAnswer({ region: 'bhs5', },),],);
    }
    if (route === `GET ${cloudPath('/region/bhs5',)}`) {
      return jsonAnswer(regionAnswer(),);
    }
    if (route === `GET ${cloudPath('/flavor',)}?region=bhs5`) {
      return jsonAnswer([...catalogueFlavors(),],);
    }
    if (route === `GET ${cloudPath('/image',)}?region=bhs5`) {
      return jsonAnswer([imageAnswer({},),],);
    }
    if (route === `POST ${cloudPath('/instance',)}`) {
      held.created = instanceAnswer({
        flavorId: (call.body as { readonly flavorId: string; }).flavorId,
        id: 'instance-run',
        name: (call.body as { readonly name: string; }).name,
        status: 'BUILD',
      },);
      return jsonAnswer(held.created,);
    }
    if (route === `GET ${cloudPath('/instance/instance-run',)}`) {
      // A machine whose delete the provider accepted does not stand, and its own
      // record is what says so: OVHcloud's delete documentation says to poll this
      // record "until it returns InstanceDoesNotExist (404) to confirm removal",
      // which is the answer `waitUntilDeleted` reads as gone
      // (`src/backend/ovh/delete-wait.ts`). Answering `ACTIVE` here keeps that
      // wait reading to its own 900 s bound instead, which is what made this
      // suite take half an hour (issue 6897). Only the status is what the wait
      // reads; the message is this stand-in's own words.
      if (held.deleted) {
        return failureAnswer({
          errorCode: 'NOT_FOUND',
          message: 'this stand-in holds no instance of that identifier after its delete',
          status: 404,
        },);
      }
      return jsonAnswer(instanceAnswer({
        flavorId: (held.created?.flavorId ?? ''),
        id: 'instance-run',
        name: (held.created?.name ?? ''),
        status: 'ACTIVE',
      },),);
    }
    if (route === `DELETE ${cloudPath('/instance/instance-run',)}`) {
      held.deleted = true;
      return new Response(null, { status: 204, },);
    }
    if (route === `GET ${PRICE_PATH}`) {
      return failureAnswer({
        errorCode: 'REFUSED',
        message: 'the price catalogue is not readable with these rights',
        status: 403,
      },);
    }
    return failureAnswer({
      message: `the stand-in planned no answer for ${call.method} ${call.path}`,
      status: 500,
    },);
  },);
}

/**
 Everything a console or stream write carried while a run was in flight, in the
 order it was written.
 
 @param stubs - the recording stubs a case installed
 
 @returns one text per write, joined with newlines

 @example
 ```ts
 const printed = printedText(stubs);
 ```
 */
function printedText(
  stubs: readonly { readonly args: readonly unknown[][]; }[],
): string {
  return stubs
    .flatMap(function argLists(stub,) {
      return stub.args;
    },)
    .map(function asText(args,) {
      return args.map(String,)
        .join(' ',);
    },)
    .join('\n',);
}

//endregion Stand-in answers

await describe({
  name: 'ovh one-shot run',
  concurrency: 1,
  children: [
    it({
      name: `a run asking for ${String(ASKED_VCPUS,)} vCPUs and ${String(ASKED_MEMORY_GIB,)} GiB creates ${FITTING_FLAVOR} and prints that size before it creates`,
      fn: async ctx => {
        await using env = await installEnv();
        using standIn = runStandIn();
        /**
         Everything written to a console method or to standard error while the run
         is in flight, which is where a size line reaches a person.
         */
        const info = ctx.sinon.stub(console, 'info',);
        const log = ctx.sinon.stub(console, 'log',);
        const warn = ctx.sinon.stub(console, 'warn',);
        const error = ctx.sinon.stub(console, 'error',);
        const stderr = ctx.sinon.stub(process.stderr, 'write',);
        stderr.returns(true,);

        await ovhRun({
          words: [GUEST_COMMAND,],
          memoryGiB: ASKED_MEMORY_GIB,
          vcpus: ASKED_VCPUS,
        },);

        /**
         The create request the run made, which carries the size it took.
         */
        const [created,] = matching({
          calls: standIn.calls,
          method: 'POST',
          path: cloudPath('/instance',),
        },);
        if (created === undefined) {
          throw new Error('expected one create call',);
        }
        // The floors reached the create: the machine is the smallest size that
        // meets both, not the smallest size in stock.
        expect((created.body as { readonly flavorId: string; }).flavorId,).toBe(FITTING_FLAVOR_ID,);

        /**
         Everything the run printed.
         */
        const printed = printedText([
          info,
          log,
          warn,
          error,
          stderr,
        ],);
        /**
         Index of the line naming the size the walk settled on.
         */
        const sizeLine = printed.indexOf(`fits ${FITTING_FLAVOR} (`);
        /**
         Index of the line naming the create, which names the machine as `mvm-` plus its
         ephemeral name.
         */
        const createLine = printed.indexOf('creating mvm-ephemeral-',);
        expect(sizeLine,).toBeGreaterThan(-1,);
        expect(createLine,).toBeGreaterThan(-1,);
        // The size reaches a person before the create it justifies does.
        expect(sizeLine,).toBeLessThan(createLine,);

        // The one command ran in the machine, as the single string the guest's
        // shell reads.
        const calls = await sshCalls({ dir: env.dir, },);
        const [execCall,] = calls.filter(function carriesCommand(call,) {
          return call.at(-1,) === GUEST_COMMAND;
        },);
        expect(execCall?.at(-2,),).toBe('ubuntu@192.0.2.10',);

        // The machine its own create made was destroyed, so the run leaves nothing billed.
        expect(
          matching({
            calls: standIn.calls,
            method: 'DELETE',
            path: cloudPath('/instance/instance-run',),
          },).length,
        ).toBe(1,);
        // The destroy's wait settled on two reads that found the machine gone, so
        // the run printed the sentence only a settled wait prints. A stand-in that
        // keeps answering the instance record as standing holds the wait to its
        // whole bound, which prints that it gave up instead.
        expect(printed,).toContain(DESTROYED_SENTENCE,);
      },
    },),
    it({
      name: `a run that writes neither number makes ${DEFAULT_FLOORS_FLAVOR} and says the floors are the default's`,
      fn: async ctx => {
        await using env = await installEnv();
        using standIn = runStandIn();
        /**
         Everything written to a console method or to standard error while the run
         is in flight, which is where a size line reaches a person.
         */
        const info = ctx.sinon.stub(console, 'info',);
        const log = ctx.sinon.stub(console, 'log',);
        const warn = ctx.sinon.stub(console, 'warn',);
        const error = ctx.sinon.stub(console, 'error',);
        const stderr = ctx.sinon.stub(process.stderr, 'write',);
        stderr.returns(true,);

        await ovhRun({ words: [GUEST_COMMAND,], },);

        /**
         The create request the run made, which carries the size it took.
         */
        const [created,] = matching({
          calls: standIn.calls,
          method: 'POST',
          path: cloudPath('/instance',),
        },);
        if (created === undefined) {
          throw new Error('expected one create call',);
        }
        // A run that writes neither number is given the default floors, so the
        // one-vCPU size is not what it makes.
        expect((created.body as { readonly flavorId: string; }).flavorId,).toBe(DEFAULT_FLOORS_FLAVOR_ID,);

        /**
         Everything the run printed.
         */
        const printed = printedText([
          info,
          log,
          warn,
          error,
          stderr,
        ],);
        expect(printed,).toContain('so taking the default 4 vCPUs and 8 GiB; pass --vcpus and --memory to name another size',);
        // The machine the run made is the only one the guest's command ran in.
        const calls = await sshCalls({ dir: env.dir, },);
        const [execCall,] = calls.filter(function carriesCommand(call,) {
          return call.at(-1,) === GUEST_COMMAND;
        },);
        expect(execCall?.at(-2,),).toBe('ubuntu@192.0.2.10',);
        // This run's destroy answered the same way: a settled wait and not a bound
        // that passed.
        expect(printed,).toContain(DESTROYED_SENTENCE,);
      },
    },),
    it({
      name: 'a run naming a source machine and a floor is refused before anything is read',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(function refuseEverything(call: RecordedCall,) {
          return failureAnswer({
            message: `a refused run read ${call.method} ${call.path}`,
            status: 500,
          },);
        },);
        const error = await errorFrom({
          run: () => ovhRun({
            words: [GUEST_COMMAND,],
            from: 'dev-01',
            vcpus: ASKED_VCPUS,
          },),
        },);
        /**
         What the refusal says: the clone keeps the source's size, and which floors
         could not be honoured.
         */
        const message = caughtValueText(error,);
        expect(message,).toContain('at least 2 vCPUs',);
        expect(message,).toContain('keeps');
        expect(standIn.calls,).toHaveLength(0,);
      },
    },),
    it({
      name: 'a run asking for no network device is refused before anything is read',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = runStandIn();
        const caught = await errorFrom({
          run: () => ovhRun({
            words: [GUEST_COMMAND,],
            network: 'none',
          },),
        },);
        /**
         What the refusal says: the backend whose machine always has an interface,
         and the backend whose domain is written here.
         */
        const message = caughtValueText(caught,);
        expect(message,).toContain('machine on the ovh backend is an instance the provider starts with a network interface',);
        expect(message,).toContain('--backend libvirt',);
        // Refused before a key was used, so nothing was created or billed.
        expect(standIn.calls,).toHaveLength(0,);
      },
    },),
    it({
      name: 'a run that no size fits refuses with the one way a run can name a size',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = runStandIn();
        const caught = await errorFrom({
          run: () => ovhRun({
            words: [GUEST_COMMAND,],
            vcpus: ASKED_VCPUS_BEYOND_EVERY_SIZE,
          },),
        },);
        /**
         What the refusal says: `run` parses no option that names a size, so the
         variable is the only way it offers.
         */
        const message = caughtValueText(caught,);
        expect(message,).toContain('MVM_OVH_FLAVOR',);
        expect(message,).not.toContain('--server-type',);
        // The refusal comes from the size walk, so no machine was ever created.
        expect(
          matching({
            calls: standIn.calls,
            method: 'POST',
            path: cloudPath('/instance',),
          },).length,
        ).toBe(0,);
      },
    },),
  ],
},);
