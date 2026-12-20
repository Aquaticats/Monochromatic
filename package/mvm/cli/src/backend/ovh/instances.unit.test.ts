/**
 Unit tests for reading the project's instances: only names carrying the tool's
 prefix are mvm's, an instance the project lists as deleted is nobody's while
 one it lists as deleting stays mvm's, a name is matched exactly, the public
 IPv4 is picked out of the address list, an instance that reaches a failed
 status stops the wait, a wait that reads a body carrying no image and an
 `imageId` that is the empty string says so without naming the machine, and a
 wait for accepted deletes ends only when two reads an interval apart find the
 machine gone from the project's listing and from its own record, says each
 status once, and names what still stands at its bound.

 Instance bodies here are stand-ins written by hand from OVHcloud's schema
 (`cloud.instance.Instance`, `cloud.instance.IpAddress`), never a recording, so
 nothing in this file claims what OVHcloud really answers.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  assertNameIsFree,
  findMvmInstance,
  listMvmInstances,
  mvmInstances,
  mvmNamedIn,
  nameHeldMessage,
  publicIpv4,
  runningTimeoutMessage,
  waitForSnapshotReady,
  waitUntilDeleted,
  waitUntilRunning,
  type OvhInstance,
} from '../../../dist/final/node/index.mjs';
import {
  cloudPath,
  errorFrom,
  failureAnswer,
  installEnv,
  installStandIn,
  imageAnswer,
  instanceAnswer,
  jsonAnswer,
  scriptedStandIn,
  serverErrorAnswer,
  STAND_IN_PROJECT,
  throwMessage,
} from './fixture.ovh-api-stand-in.ts';

//region Fixtures

/**
 What the project holds: two of mvm's machines and one that is somebody else's,
 whose name merely starts with the same letters.
 */
const PROJECT_INSTANCES = [
  instanceAnswer({ id: 'instance-dev', name: 'mvm-dev', },),
  instanceAnswer({ id: 'instance-build', name: 'mvm-build', },),
  instanceAnswer({ id: 'instance-foreign', name: 'mvmx-other', },),
  instanceAnswer({ id: 'instance-web', name: 'web-1', },),
] as const satisfies readonly OvhInstance[];

//endregion Fixtures

/**
 Longest one stand-in wait case may take; above the slowest measured case, so the
 former 5 s bound does not cut a loaded machine's own work.
 */
const WAIT_CASE_TIMEOUT_MS = 60_000;

//region Recording logger

/**
 A logger that keeps every message it is given, so a test can read what a wait said.
 
 @param said - list the messages are appended to, in order
 
 @returns a {@link Logger} whose level methods append and whose flush resolves
 
 @example
 ```ts
 const said: string[] = [];
 waitUntilDeleted({ instances, rl: recordingLogger(said) });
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

//region Read outcomes

/**
 Statuses whose answer is not an answer about the request, so a read may be sent
 again: the three OVHcloud's own client repeats (`github.com/ovh/sdk-python`,
 `src/ovhcloud/_core/_retry.py`, `_RETRYABLE_STATUS`) plus the request timeout, and
 every status at which the server failed to answer at all.
 */
const REPEATED_BY_THE_WAIT = [
  408,
  429,
  500,
  502,
  503,
  504,
] as const;

/**
 Statuses at which the provider says the request itself is wrong, and which the
 wait therefore stops on: the refusals the older published client names
 (`github.com/ovh/python-ovh`, `ovh/client.py`, `Client.call`).
 */
const STOPPED_BY_THE_WAIT = [
  400,
  401,
  403,
  404,
  409,
  460,
] as const;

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
 How many reads of one instance a stand-in was asked for.
 
 @param calls - every request the stand-in recorded
 
 @returns the count of reads of that instance, which the clock read is not one of
 
 @example
 ```ts
 instanceReads({ calls: standIn.calls });
 ```
 */
function instanceReads({ calls }: {
  readonly calls: readonly { readonly path: string }[];
},): number {
  return calls.filter(function instanceRead(call,) {
    return call.path === cloudPath('/instance/instance-1',);
  },).length;
}

/**
 How many reads of one image a stand-in was asked for.
 
 @param calls - every request the stand-in recorded
 
 @returns the count of reads of that image, which the clock read is not one of
 
 @example
 ```ts
 imageReads({ calls: standIn.calls });
 ```
 */
function imageReads({ calls }: {
  readonly calls: readonly { readonly path: string }[];
},): number {
  return calls.filter(function imageRead(call,) {
    return call.path === cloudPath('/image/snapshot-1',);
  },).length;
}

/**
 The sentence a wait's message writes for `count` failed reads of one resource, in
 that message's own words, so a case can hold the count without assuming how many
 reads a short bound allowed.

 A count of zero has no sentence: every wait of this backend writes this clause
 only when at least one read failed, and a case whose every read answered asserts
 that absence instead. Asking this for zero throws rather than hand back words no
 message carries, which is the shape a case takes when it reads `reads - 1` off a
 run whose first read outlasted the bound.
 
 @param count - how many reads gave no answer, at least one
 
 @param detail - the words each failed read gave
 
 @param subject - what was read, as the message names it: `the project's listing`, `the instance`, `the image`
 
 @returns the sentence the message carries for that count
 
 @throws Error when the count is zero, which no message writes a sentence for
 
 @example
 ```ts
 failedReadsSentence({ count: 1, detail: 'OVHcloud GET ... answered 500: Internal server error', subject: "the project's listing" });
 ```
 */
function failedReadsSentence({ count, detail, subject }: {
  readonly count: number;
  readonly detail: string;
  readonly subject: string;
},): string {
  if (count < 1) {
    throw new Error(
      `a wait's message writes no sentence for ${String(count,)} reads of ${subject} that failed: a case whose every read answered asserts the clause's absence instead`,
    );
  }
  return (count === 1)
    ? `one read of ${subject} failed, with ${detail}`
    : `${String(count,)} reads of ${subject} failed, each with ${detail}`;
}

//endregion Read outcomes

//region The clock and the pause a case hands a wait

/**
 The bound the cases of a wait give it, in milliseconds, which the messages they
 assert on name. It is small because the clock below is what ends the wait, never
 a real pause of this length.
 */
const BOUND_MS = 25;

/**
 A clock a case hands a wait, reading one value per read of it and then the last
 of them, so how many reads a bound holds follows from this list and never from how
 fast the machine was.
 
 @param values - milliseconds the clock reports, in order, the last one repeating
 
 @returns a clock the wait's own `now` takes
 
 @throws Error when the case listed no value
 
 @example
 ```ts
 // The bound opens at 0, two reads of the resource fit, and then 25 says it passed.
 waitUntilRunning({ instanceId: 'instance-1', name: 'dev', now: scriptedClock([0, 0, 0, BOUND_MS]) });
 ```
 */
function scriptedClock(values: readonly number[],): () => number {
  /**
   Values this clock has not reported yet, of which the last one repeats.
   */
  const pending = [...values,];
  return function nextRead(): number {
    const [next,] = pending;
    if (next === undefined) {
      throw new Error('a scripted clock was given no value to report',);
    }
    if (pending.length > 1) {
      pending.shift();
    }
    return next;
  };
}

/**
 The pause a case hands a wait, so a wait that runs on a clock of its own does not
 spend real milliseconds between two reads either.
 
 @returns a pause that resolves at once
 
 @example
 ```ts
 waitUntilRunning({ instanceId: 'instance-1', name: 'dev', waitFor: noPause });
 ```
 */
function noPause(): Promise<void> {
  return Promise.resolve();
}

//endregion The clock and the pause a case hands a wait

await describe({
  name: 'ovh instances',
  concurrency: 1,
  children: [
    //region Ownership

    it({
      name: 'mvmInstances keeps only names carrying the tool prefix, dropped from any other name',
      fn: async () => {
        expect(
          mvmInstances({ instances: PROJECT_INSTANCES, },)
            .map(function instanceName(instance,) {
              return instance.name;
            },),
        ).toEqual(['mvm-dev', 'mvm-build',],);
      },
    },),
    it({
      name: 'listMvmInstances asks the project and drops every instance it does not own',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(() => jsonAnswer(PROJECT_INSTANCES,),);
        expect(
          (await listMvmInstances()).map(function instanceName(instance,) {
            return instance.name;
          },),
        ).toEqual(['mvm-dev', 'mvm-build',],);
      },
    },),
    it({
      name: 'mvmInstances drops an owned instance the project lists as deleted',
      fn: async () => {
        expect(
          mvmInstances({
            instances: [
              ...PROJECT_INSTANCES,
              instanceAnswer({ id: 'instance-gone', name: 'mvm-gone', status: 'DELETED', },),
            ],
          },)
            .map(function instanceName(instance,) {
              return instance.name;
            },),
        ).toEqual(['mvm-dev', 'mvm-build',],);
      },
    },),
    it({
      name: 'findMvmInstance resolves the live instance when a deleted one still carries its name',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(() =>
          jsonAnswer([
            instanceAnswer({ id: 'instance-dev-gone', name: 'mvm-dev', status: 'DELETED', },),
            ...PROJECT_INSTANCES,
          ],)
        );
        expect((await findMvmInstance({ name: 'dev', },)).id,).toBe('instance-dev',);
      },
    },),

    //endregion Ownership

    //region Lookup

    it({
      name: 'findMvmInstance resolves one owned instance by its unprefixed name',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(() => jsonAnswer(PROJECT_INSTANCES,),);
        expect((await findMvmInstance({ name: 'dev', },)).id,).toBe('instance-dev',);
      },
    },),
    it({
      name: 'findMvmInstance refuses a name only an instance mvm does not own matches',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(() => jsonAnswer(PROJECT_INSTANCES,),);
        const error = await errorFrom({ run: () => findMvmInstance({ name: 'x-other', },) },);
        expect(caughtValueText(error,),).toContain('no mvm-managed',);
      },
    },),
    it({
      name: 'findMvmInstance reports a missing instance by name',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(() => jsonAnswer(PROJECT_INSTANCES,),);
        const error = await errorFrom({ run: () => findMvmInstance({ name: 'ghost', },) },);
        expect(Error.isError(error,),).toBe(true,);
        expect(caughtValueText(error,),).toContain('ghost',);
      },
    },),
    it({
      name: 'findMvmInstance reports an ambiguous name instead of picking one',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(() => jsonAnswer([
          instanceAnswer({ id: 'instance-1', name: 'mvm-dev', },),
          instanceAnswer({ id: 'instance-2', name: 'mvm-dev', },),
        ],),);
        const error = await errorFrom({ run: () => findMvmInstance({ name: 'dev', },) },);
        expect(caughtValueText(error,),).toContain('ambiguous',);
      },
    },),
    it({
      name: 'findMvmInstance names each machine of an ambiguous name by its identifier and status, and both commands that end one',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(() => jsonAnswer([
          instanceAnswer({
            id: 'instance-1',
            name: 'mvm-dev',
            status: 'ACTIVE',
          },),
          instanceAnswer({
            id: 'instance-2',
            name: 'mvm-dev',
            status: 'SHUTOFF',
          },),
        ],),);
        const error = await errorFrom({ run: () => findMvmInstance({ name: 'dev', },) },);
        expect(caughtValueText(error,),).toBe(
          'ambiguous: 2 mvm-managed OVHcloud instances named dev (instance-1 as ACTIVE, instance-2 as SHUTOFF): end one by its identifier with mvm --backend ovh destroy --by id <identifier>, or end every machine of that name with mvm --backend ovh destroy --by name dev.',
        );
      },
    },),

    //endregion Lookup

    //region A name a listed machine holds

    it({
      name: 'mvmNamedIn keeps every machine of exactly that name and no other',
      fn: async () => {
        expect(
          mvmNamedIn({
            instances: PROJECT_INSTANCES,
            name: 'dev',
          },)
            .map(function instanceId(instance,) {
              return instance.id;
            },),
        ).toEqual(['instance-dev',],);
      },
    },),
    it({
      name: 'mvmNamedIn holds nothing when the only machine of that name is one the project lists as deleted',
      fn: async () => {
        expect(
          mvmNamedIn({
            instances: [
              instanceAnswer({
                id: 'instance-gone',
                name: 'mvm-dev',
                status: 'DELETED',
              },),
            ],
            name: 'dev',
          },),
        ).toHaveLength(0,);
      },
    },),
    it({
      name: 'assertNameIsFree resolves for a name the project holds no machine under',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(() => jsonAnswer(PROJECT_INSTANCES,),);
        await assertNameIsFree({ name: 'free', },);
      },
    },),
    it({
      name: 'assertNameIsFree refuses a name a machine is running under, in one sentence naming the status and the destroy',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(() => jsonAnswer([
          instanceAnswer({
            id: 'instance-dev',
            name: 'mvm-dev',
            status: 'ACTIVE',
          },),
        ],),);
        const error = await errorFrom({ run: () => assertNameIsFree({ name: 'dev', },) },);
        expect(caughtValueText(error,),).toBe(
          'OVHcloud already lists mvm-dev as ACTIVE, and OVHcloud bills an instance until it is deleted, so a second machine called dev would leave two machines of that name, and exec, push, pull, shell and a clone\'s source would refuse that name until one of them is gone: end that machine with mvm --backend ovh destroy dev.',
        );
        // One read of the listing and the clock read every request makes, and no
        // request at all that could make a machine.
        expect(
          standIn.calls.filter(function notTheListingNorTheClock(call,) {
            return (call.path !== cloudPath('/instance',)) && (call.path !== '/1.0/auth/time');
          },),
        ).toHaveLength(0,);
      },
    },),
    it({
      name: 'assertNameIsFree refuses every status the schema names but the deleted one, naming the status it read',
      fn: async () => {
        await using _env = await installEnv();
        /**
         Statuses a listing can give a machine that is not gone.
         */
        const statuses = [
          'BUILD',
          'DELETING',
          'ERROR',
          'SHUTOFF',
          'STOPPED',
          'SUSPENDED',
        ] as const;
        for (const status of statuses) {
          using standIn = installStandIn(() => jsonAnswer([
            instanceAnswer({
              id: 'instance-dev',
              name: 'mvm-dev',
              status,
            },),
          ],),);
          // oxlint-disable-next-line no-await-in-loop -- one listing per status, each named
          const error = await errorFrom({ run: () => assertNameIsFree({ name: 'dev', },) },);
          expect(caughtValueText(error,),).toContain(`as ${status}`,);
          expect(
            standIn.calls.filter(function notTheListing(call,) {
              return call.path !== cloudPath('/instance',);
            },),
          ).toHaveLength(0,);
        }
      },
    },),
    it({
      name: 'nameHeldMessage says a deleting machine the way the destroy says it, with the wait and both commands',
      fn: async () => {
        expect(
          nameHeldMessage({
            held: [instanceAnswer({
              id: 'instance-dev',
              name: 'mvm-dev',
              status: 'DELETING',
            },),],
            name: 'dev',
          },),
        ).toBe(
          'OVHcloud is still deleting mvm-dev: the project lists it as DELETING, and OVHcloud bills an instance until it is deleted, so wait for it to leave the listing (mvm --backend ovh list) or delete it again with mvm --backend ovh destroy dev before creating another machine with that name.',
        );
      },
    },),
    it({
      name: 'nameHeldMessage says a name two machines hold with both statuses and the two commands that end them',
      fn: async () => {
        const message = nameHeldMessage({
          held: [
            instanceAnswer({
              id: 'instance-one',
              name: 'mvm-dev',
              status: 'ACTIVE',
            },),
            instanceAnswer({
              id: 'instance-two',
              name: 'mvm-dev',
              status: 'SHUTOFF',
            },),
          ],
          name: 'dev',
        },);
        expect(message,).toBe(
          'OVHcloud lists 2 instances named mvm-dev as ACTIVE, SHUTOFF, and OVHcloud bills each until it is deleted, so end every machine of that name with mvm --backend ovh destroy --by name dev, or one of them by its identifier with mvm --backend ovh destroy --by id <identifier>: every other command that finds a machine by name refuses a name more than one machine holds.',
        );
      },
    },),
    it({
      name: 'nameHeldMessage names a status two machines share once',
      fn: async () => {
        const message = nameHeldMessage({
          held: [
            instanceAnswer({
              id: 'instance-one',
              name: 'mvm-dev',
            },),
            instanceAnswer({
              id: 'instance-two',
              name: 'mvm-dev',
            },),
          ],
          name: 'dev',
        },);
        expect(message,).toContain('as ACTIVE,',);
        expect(message,).not.toContain('ACTIVE, ACTIVE',);
      },
    },),
    it({
      name: 'nameHeldMessage writes one sentence for every shape of the refusal',
      fn: async () => {
        /**
         One sentence per shape a listing can put a name in.
         */
        const sentences = [
          nameHeldMessage({
            held: [instanceAnswer({
              id: 'instance-one',
              name: 'mvm-dev',
            },),],
            name: 'dev',
          },),
          nameHeldMessage({
            held: [instanceAnswer({
              id: 'instance-one',
              name: 'mvm-dev',
              status: 'DELETING',
            },),],
            name: 'dev',
          },),
          nameHeldMessage({
            held: [
              instanceAnswer({
                id: 'instance-one',
                name: 'mvm-dev',
              },),
              instanceAnswer({
                id: 'instance-two',
                name: 'mvm-dev',
              },),
            ],
            name: 'dev',
          },),
        ];
        for (const sentence of sentences) {
          expect(sentence.endsWith('.',),).toBe(true,);
          expect(sentence.slice(
            0,
            -1,
          ),).not.toContain('.',);
        }
      },
    },),
    it({
      name: 'nameHeldMessage refuses to write a sentence for a name no machine holds',
      fn: async () => {
        const message = throwMessage({
          run: () => nameHeldMessage({
            held: [],
            name: 'dev',
          },),
        },);
        expect(message,).toContain('no machine holds this name',);
      },
    },),

    //endregion A name a listed machine holds

    //region Addresses

    it({
      name: 'publicIpv4 takes the public IPv4 and skips private and IPv6 addresses',
      fn: async () => {
        /**
         Instance whose address list holds a private IPv4 first, then an IPv6,
         then the public IPv4 to connect to.
         */
        const instance: OvhInstance = {
          ...instanceAnswer({},),
          ipAddresses: [
            {
              ip: '10.0.0.4',
              type: 'private',
              version: 4,
            },
            {
              ip: '2001:db8::1',
              type: 'public',
              version: 6,
            },
            {
              ip: '192.0.2.11',
              type: 'public',
              version: 4,
            },
          ],
        };
        expect(publicIpv4({ instance, },),).toBe('192.0.2.11',);
      },
    },),
    it({
      name: 'publicIpv4 names the addresses it did find when there is no public IPv4',
      fn: async () => {
        const message = throwMessage({
          run: () => publicIpv4({ instance: instanceAnswer({ ip: '', },), },),
        },);
        expect(message,).toContain('no public IPv4',);
      },
    },),

    //endregion Addresses

    //region Waiting

    it({
      name: 'runningTimeoutMessage names the instance and the last status it showed',
      fn: async () => {
        const message = runningTimeoutMessage({
          lastStatus: 'BUILD',
          name: 'dev-01',
          readFailures: [],
          timeoutMs: 300_000,
        },);
        expect(message,).toContain('dev-01',);
        expect(message,).toContain('its last status was BUILD',);
      },
    },),
    it({
      name: 'runningTimeoutMessage says so when no status was read',
      fn: async () => {
        expect(
          runningTimeoutMessage({
            lastStatus: '',
            name: 'dev-01',
            readFailures: [],
            timeoutMs: 300_000,
          },),
        ).toContain('no status was read',);
      },
    },),
    it({
      name: 'waitUntilRunning polls until the instance reports ACTIVE',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = scriptedStandIn([
          jsonAnswer(instanceAnswer({ status: 'BUILD', },),),
          jsonAnswer(instanceAnswer({ status: 'ACTIVE', },),),
        ],);
        const instance = await waitUntilRunning({
          instanceId: 'instance-1',
          name: 'dev',
        },);
        expect(instance.status,).toBe('ACTIVE',);
        expect(
          standIn.calls.filter(function readOne(call,) {
            return call.path === cloudPath('/instance/instance-1',);
          },).length,
        ).toBe(2,);
      },
    },),
    it({
      name: 'waitUntilRunning stops at once when the instance reaches a failed status',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(() => jsonAnswer(instanceAnswer({ status: 'ERROR', },),),);
        const error = await errorFrom({
          run: async function wait() {
            await waitUntilRunning({
              instanceId: 'instance-1',
              name: 'dev',
            },);
          },
        },);
        expect(caughtValueText(error,),).toContain('ERROR',);
      },
    },),
    it({
      name: 'waitUntilRunning reads the instance path of the project',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(() => jsonAnswer(instanceAnswer({},),),);
        await waitUntilRunning({
          instanceId: 'instance-1',
          name: 'dev',
        },);
        expect(
          standIn.calls.some(function readOne(call,) {
            return call.path === cloudPath('/instance/instance-1',);
          },),
        ).toBe(true,);
      },
    },),

    //endregion Waiting

    //region A wait over one instance records an answer that names no image

    it({
      name: 'waitUntilRunning says an answer that names no image, and says nothing for an answer that carries one',
      fn: async () => {
        await using _env = await installEnv();
        /**
         Address the stand-in answer holds, which a line this wait writes must
         not: the machine stands while the wait runs, so its address is one of
         the values the owner's rule keeps out of a round's evidence.
         */
        const ADDRESS_IN_THE_ANSWER = '192.0.2.10';
        /**
         The answer issue 6889 is about, in the shape OVHcloud's schema allows
         it: no `image` at all beside an `imageId` that is the empty string.
         */
        const namingNoImage = instanceAnswer({
          imageId: '',
          ip: ADDRESS_IN_THE_ANSWER,
          withImage: false,
        },);
        using standIn = scriptedStandIn([
          jsonAnswer(namingNoImage,),
          jsonAnswer(instanceAnswer({},),),
        ],);
        /**
         What every wait of this case said, in order.
         */
        const said: string[] = [];
        const instance = await waitUntilRunning({
          instanceId: 'instance-1',
          name: 'dev',
          pollIntervalMs: 1,
          rl: recordingLogger(said,),
        },);
        // The body as the wait read it: the line records what it saw and hands the body on untouched.
        expect(instance,).toEqual(namingNoImage,);
        expect(said,).toHaveLength(1,);
        // The one line, in its own words, which is what the page keeping this state quotes.
        expect(said[0],).toBe(
          `the instance answer carries no image and an imageId that is the empty string, in region ${namingNoImage.region}`,
        );
        /**
         Values of the answer that line must not hold: its label, its identifier,
         its address, and the project it belongs to.
         */
        const FROM_THE_ANSWER = [
          namingNoImage.name,
          namingNoImage.id,
          ADDRESS_IN_THE_ANSWER,
          STAND_IN_PROJECT,
        ] as const;
        for (const value of FROM_THE_ANSWER) {
          expect(said[0],).not.toContain(value,);
        }
        /**
         Instance the second answer reports, which carries its image.
         */
        const carryingItsImage = await waitUntilRunning({
          instanceId: 'instance-1',
          name: 'dev',
          pollIntervalMs: 1,
          rl: recordingLogger(said,),
        },);
        expect(carryingItsImage.image,).toBeDefined();
        // A wait over an answer that carries its image says nothing at all.
        expect(said,).toHaveLength(1,);
      },
    },),

    //endregion A wait over one instance records an answer that names no image

    //region A wait over one instance repeats a failed read

    ...REPEATED_BY_THE_WAIT.map(function readsAgain(status,) {
      return it({
        name: `waitUntilRunning reads the instance again after ${String(status,)} and stops when it reports ACTIVE`,
        fn: async () => {
          await using _env = await installEnv();
          using standIn = scriptedStandIn([
            failureAnswer({
              message: `the stand-in answered ${String(status,)}`,
              status,
            },),
            jsonAnswer(instanceAnswer({ status: 'ACTIVE', },),),
          ],);
          const instance = await waitUntilRunning({
            instanceId: 'instance-1',
            name: 'dev',
            pollIntervalMs: 1,
          },);
          expect(instance.status,).toBe('ACTIVE',);
          expect(instanceReads({ calls: standIn.calls, },),).toBe(2,);
        },
      },);
    },),
    ...STOPPED_BY_THE_WAIT.map(function stopsAtOnce(status,) {
      return it({
        name: `waitUntilRunning stops at once on ${String(status,)} and makes no second read`,
        fn: async () => {
          await using _env = await installEnv();
          using standIn = installStandIn(() => failureAnswer({
            message: `the stand-in answered ${String(status,)}`,
            status,
          },),);
          const error = await errorFrom({
            run: () => waitUntilRunning({
              instanceId: 'instance-1',
              name: 'dev',
            },),
          },);
          /**
           What the refusal says: the provider's own words, and the status it answered.
           */
          const message = caughtValueText(error,);
          expect(message,).toContain(`answered ${String(status,)}`,);
          expect(message,).toContain(`the stand-in answered ${String(status,)}`,);
          expect(instanceReads({ calls: standIn.calls, },),).toBe(1,);
        },
      },);
    },),
    it({
      name: 'waitUntilRunning reads the instance again when the request got no response at all',
      fn: async () => {
        await using _env = await installEnv();
        /**
         How many times the stand-in was asked for the instance: the first request
         fails the way a dropped connection fails, and the second reports it running.
         */
        let reads = 0;
        using standIn = installStandIn(function answer(call,) {
          if (call.path !== cloudPath('/instance/instance-1',)) {
            return failureAnswer({
              message: `the stand-in planned no answer for ${call.method} ${call.path}`,
              status: 500,
            },);
          }
          reads += 1;
          if (reads === 1) {
            throw new TypeError('fetch failed',);
          }
          return jsonAnswer(instanceAnswer({ status: 'ACTIVE', },),);
        },);
        /**
         What the wait said, in order.
         */
        const said: string[] = [];
        const instance = await waitUntilRunning({
          instanceId: 'instance-1',
          name: 'dev',
          pollIntervalMs: 1,
          rl: recordingLogger(said,),
        },);
        expect(instance.status,).toBe('ACTIVE',);
        expect(instanceReads({ calls: standIn.calls, },),).toBe(2,);
        expect(said,).toHaveLength(1,);
        expect(said[0],).toContain('gave no readable answer',);
        expect(said[0],).toContain('fetch failed',);
      },
    },),

    it({
      name: 'waitUntilRunning reads the instance again when the answer is not the body it reads',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = scriptedStandIn([
          jsonAnswer({ message: 'Internal server error', },),
          jsonAnswer(instanceAnswer({ status: 'ACTIVE', },),),
        ],);
        /**
         What the wait said, in order.
         */
        const said: string[] = [];
        const instance = await waitUntilRunning({
          instanceId: 'instance-1',
          name: 'dev',
          pollIntervalMs: 1,
          rl: recordingLogger(said,),
        },);
        expect(instance.status,).toBe('ACTIVE',);
        expect(instanceReads({ calls: standIn.calls, },),).toBe(2,);
        expect(said,).toHaveLength(1,);
        expect(said[0],).toContain("the instance's body is an object whose keys are message",);
      },
    },),

    it({
      name: 'waitUntilRunning ends at its bound keeping the last status an answering read gave, and saying what failed',
      fn: async () => {
        await using _env = await installEnv();
        /**
         How many times the stand-in was asked for the instance: the first answer
         is a status and every one after it is the captured `500`.
         */
        let reads = 0;
        using standIn = installStandIn(function answer() {
          reads += 1;
          return (reads === 1)
            ? jsonAnswer(instanceAnswer({ status: 'BUILD', },),)
            : serverErrorAnswer();
        },);
        /**
         What the wait said before its bound passed: one line per read that failed.
         */
        const said: string[] = [];
        const error = await errorFrom({
          run: () => waitUntilRunning({
            instanceId: 'instance-1',
            name: 'dev',
            // The bound opens at 0, the reading that answers BUILD and the reading
            // that fails both come before it, and the last value reports it passed.
            now: scriptedClock([
              0,
              0,
              0,
              BOUND_MS,
            ],),
            pollIntervalMs: 1,
            rl: recordingLogger(said,),
            timeoutMs: BOUND_MS,
            waitFor: noPause,
          },),
        },);
        /**
         The message the bound's passing throws.
         */
        const message = caughtValueText(error,);
        expect(message,).toContain(`instance dev did not reach ACTIVE within ${String(BOUND_MS,)}ms`,);
        expect(message,).toContain('its last status was BUILD',);
        expect(message,).toContain(
          failedReadsSentence({
            count: instanceReads({ calls: standIn.calls, },) - 1,
            detail: 'OVHcloud GET /v1/cloud/project/<project>/instance/instance-1 answered 500: Internal server error',
            subject: 'the instance',
          },),
        );
        expect(message,).toContain('bills an instance until it is deleted',);
        expect(message,).toContain('mvm --backend ovh list',);
        expect(
          said.filter(function gaveNoRead(line,) {
            return line.includes('gave no read');
          },),
        ).toHaveLength(instanceReads({ calls: standIn.calls, },) - 1,);
      },
    },),
    it({
      name: 'waitUntilRunning ends at its bound saying nothing about a read that failed when every read answered',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(() => jsonAnswer(instanceAnswer({ status: 'BUILD', },),),);
        /**
         What the wait said: one line for the status it read, then the bound's own.
         */
        const said: string[] = [];
        const error = await errorFrom({
          run: () => waitUntilRunning({
            instanceId: 'instance-1',
            name: 'dev',
            // The bound opens at 0, the one reading that answers comes before it, and
            // the last value reports it passed, so no read of this wait failed.
            now: scriptedClock([
              0,
              0,
              BOUND_MS,
            ],),
            pollIntervalMs: 1,
            rl: recordingLogger(said,),
            timeoutMs: BOUND_MS,
            waitFor: noPause,
          },),
        },);
        /**
         The message the bound's passing throws.
         */
        const message = caughtValueText(error,);
        // The wait said the bound and the one status it read, and then went straight to
        // what still bills: no sentence counts reads that failed, because none did. The
        // words are written here so this holds the wait even if it starts writing a
        // sentence for a count of zero.
        expect(message,).toBe(
          `instance dev did not reach ACTIVE within ${String(BOUND_MS,)}ms; its last status was BUILD. OVHcloud bills an instance until it is deleted, so this machine is still being paid for. Check the project's machines with mvm --backend ovh list.`,
        );
        expect(
          said.filter(function gaveNoRead(line,) {
            return line.includes('gave no read');
          },),
        ).toHaveLength(0,);
      },
    },),
    it({
      name: 'waitUntilRunning ends at its bound saying no status was read when no read answered',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(() => serverErrorAnswer(),);
        const error = await errorFrom({
          run: () => waitUntilRunning({
            instanceId: 'instance-1',
            name: 'dev',
            pollIntervalMs: 1,
            timeoutMs: 25,
          },),
        },);
        /**
         The message the bound's passing throws.
         */
        const message = caughtValueText(error,);
        expect(message,).toContain('no status was read from OVHcloud in that time',);
        expect(message,).toContain(
          failedReadsSentence({
            count: instanceReads({ calls: standIn.calls, },),
            detail: 'OVHcloud GET /v1/cloud/project/<project>/instance/instance-1 answered 500: Internal server error',
            subject: 'the instance',
          },),
        );
      },
    },),

    //endregion A wait over one instance repeats a failed read

    //region A wait over one image repeats a failed read

    ...REPEATED_BY_THE_WAIT.map(function readsAgain(status,) {
      return it({
        name: `waitForSnapshotReady reads the image again after ${String(status,)} and stops when it reports the usable status`,
        fn: async () => {
          await using _env = await installEnv();
          using standIn = scriptedStandIn([
            failureAnswer({
              message: `the stand-in answered ${String(status,)}`,
              status,
            },),
            jsonAnswer(imageAnswer({
              id: 'snapshot-1',
              status: 'active',
            },),),
          ],);
          await waitForSnapshotReady({
            imageId: 'snapshot-1',
            pollIntervalMs: 1,
          },);
          expect(imageReads({ calls: standIn.calls, },),).toBe(2,);
        },
      },);
    },),
    ...STOPPED_BY_THE_WAIT.map(function stopsAtOnce(status,) {
      return it({
        name: `waitForSnapshotReady stops at once on ${String(status,)} and makes no second read`,
        fn: async () => {
          await using _env = await installEnv();
          using standIn = installStandIn(() => failureAnswer({
            message: `the stand-in answered ${String(status,)}`,
            status,
          },),);
          const error = await errorFrom({ run: () => waitForSnapshotReady({ imageId: 'snapshot-1', },) },);
          /**
           What the refusal says: the provider's own words, and the status it answered.
           */
          const message = caughtValueText(error,);
          expect(message,).toContain(`answered ${String(status,)}`,);
          expect(message,).toContain(`the stand-in answered ${String(status,)}`,);
          expect(imageReads({ calls: standIn.calls, },),).toBe(1,);
        },
      },);
    },),
    it({
      name: 'waitForSnapshotReady reads the image again when the request got no response at all',
      fn: async () => {
        await using _env = await installEnv();
        /**
         How many times the stand-in was asked for the image: the first request
         fails the way a dropped connection fails, and the second reports it usable.
         */
        let reads = 0;
        using standIn = installStandIn(function answer(call,) {
          if (call.path !== cloudPath('/image/snapshot-1',)) {
            return failureAnswer({
              message: `the stand-in planned no answer for ${call.method} ${call.path}`,
              status: 500,
            },);
          }
          reads += 1;
          if (reads === 1) {
            throw new TypeError('fetch failed',);
          }
          return jsonAnswer(imageAnswer({
            id: 'snapshot-1',
            status: 'active',
          },),);
        },);
        /**
         What the wait said, in order.
         */
        const said: string[] = [];
        await waitForSnapshotReady({
          imageId: 'snapshot-1',
          pollIntervalMs: 1,
          rl: recordingLogger(said,),
        },);
        expect(imageReads({ calls: standIn.calls, },),).toBe(2,);
        expect(said,).toHaveLength(1,);
        expect(said[0],).toContain('gave no readable answer',);
        expect(said[0],).toContain('fetch failed',);
      },
    },),

    it({
      name: 'waitForSnapshotReady reads the image again when the answer is not the body it reads',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = scriptedStandIn([
          jsonAnswer({ message: 'Internal server error', },),
          jsonAnswer(imageAnswer({
            id: 'snapshot-1',
            status: 'active',
          },),),
        ],);
        /**
         What the wait said, in order.
         */
        const said: string[] = [];
        await waitForSnapshotReady({
          imageId: 'snapshot-1',
          pollIntervalMs: 1,
          rl: recordingLogger(said,),
        },);
        expect(imageReads({ calls: standIn.calls, },),).toBe(2,);
        expect(said,).toHaveLength(1,);
        expect(said[0],).toContain("the image's body is an object whose keys are message",);
      },
    },),

    it({
      name: 'waitForSnapshotReady ends at its bound keeping the last status an answering read gave, and saying what failed',
      fn: async () => {
        await using _env = await installEnv();
        /**
         How many times the stand-in was asked for the image: the first answer is
         a status and every one after it is the captured `500`.
         */
        let reads = 0;
        using standIn = installStandIn(function answer() {
          reads += 1;
          return (reads === 1)
            ? jsonAnswer(imageAnswer({
              id: 'snapshot-1',
              status: 'queued',
            },),)
            : serverErrorAnswer();
        },);
        /**
         What the wait said, which is the line a person reads when the clone boots
         the snapshot anyway.
         */
        const said: string[] = [];
        await waitForSnapshotReady({
          imageId: 'snapshot-1',
          // The bound opens at 0, the reading that answers `queued` and the reading
          // that fails both come before it, and the last value reports it passed.
          now: scriptedClock([
            0,
            0,
            0,
            BOUND_MS,
          ],),
          pollIntervalMs: 1,
          rl: recordingLogger(said,),
          timeoutMs: BOUND_MS,
          waitFor: noPause,
        },);
        // The last line is the bound's own, after one line per read that failed.
        const last = said.at(-1,) ?? '';
        expect(last,).toContain(
          `snapshot snapshot-1 did not report the status "active" within ${String(BOUND_MS,)}ms`,
        );
        expect(last,).toContain('its last status was queued',);
        expect(last,).toContain(
          failedReadsSentence({
            count: imageReads({ calls: standIn.calls, },) - 1,
            detail: 'OVHcloud GET /v1/cloud/project/<project>/image/snapshot-1 answered 500: Internal server error',
            subject: 'the image',
          },),
        );
        expect(last,).toContain('tries to boot it anyway',);
        expect(last,).toContain('bills a snapshot by its size every month until it is deleted',);
        expect(last,).toContain('mvm --backend ovh list',);
      },
    },),
    it({
      name: 'waitForSnapshotReady ends at its bound saying no status was read when no read answered',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(() => serverErrorAnswer(),);
        /**
         What the wait said at its bound.
         */
        const said: string[] = [];
        await waitForSnapshotReady({
          imageId: 'snapshot-1',
          pollIntervalMs: 1,
          rl: recordingLogger(said,),
          timeoutMs: 25,
        },);
        const last = said.at(-1,) ?? '';
        expect(last,).toContain('no status was read from OVHcloud in that time',);
        expect(last,).toContain(
          failedReadsSentence({
            count: imageReads({ calls: standIn.calls, },),
            detail: 'OVHcloud GET /v1/cloud/project/<project>/image/snapshot-1 answered 500: Internal server error',
            subject: 'the image',
          },),
        );
      },
    },),

    //endregion A wait over one image repeats a failed read

    //region Repeating a failed read

    ...REPEATED_BY_THE_WAIT.map(function readsAgain(status,) {
      return it({
        name: `waitUntilDeleted reads again after ${String(status,)} and stops when two later reads find the machine gone`,
        fn: async () => {
          await using _env = await installEnv();
          using standIn = scriptedStandIn([
            failureAnswer({
              message: `the stand-in answered ${String(status,)}`,
              status,
            },),
            jsonAnswer([],),
            jsonAnswer(instanceAnswer({
              id: 'instance-1',
              name: 'mvm-dev',
              status: 'DELETED',
            },),),
            jsonAnswer([],),
            jsonAnswer(instanceAnswer({
              id: 'instance-1',
              name: 'mvm-dev',
              status: 'DELETED',
            },),),
          ],);
          await waitUntilDeleted({
            instances: [{ id: 'instance-1', name: 'dev', },],
            pollIntervalMs: 1,
          },);
          expect(listingReads({ calls: standIn.calls, },),).toBe(3,);
          expect(instanceReads({ calls: standIn.calls, },),).toBe(2,);
        },
        timeout: WAIT_CASE_TIMEOUT_MS,
      },);
    },),
    ...STOPPED_BY_THE_WAIT.filter(function notTheNotFoundAnswer(status,) {
      // A machine's own record answering 404 is the provider saying it holds no
      // machine of that identifier, which is this wait's answer that the machine
      // is gone, and a case of its own holds that.
      return status !== 404;
    },).map(function stopsAtOnce(status,) {
      return it({
        name: `waitUntilDeleted stops at once on ${String(status,)} and makes no second read`,
        fn: async () => {
          await using _env = await installEnv();
          using standIn = installStandIn(() => failureAnswer({
            message: `the stand-in answered ${String(status,)}`,
            status,
          },),);
          const error = await errorFrom({
            run: () => waitUntilDeleted({
              instances: [{ id: 'instance-1', name: 'dev', },],
              pollIntervalMs: 1,
              timeoutMs: 5_000,
            },),
          },);
          expect(caughtValueText(error,),).toContain(`answered ${String(status,)}`,);
          expect(listingReads({ calls: standIn.calls, },),).toBe(1,);
        },
      },);
    },),

    //endregion Repeating a failed read

    //region Waiting for a delete

    it({
      name: 'waitUntilDeleted says each status once and stops when the listing and the record both call the machine deleted',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = scriptedStandIn([
          jsonAnswer([instanceAnswer({
            id: 'instance-1',
            name: 'mvm-dev',
            status: 'DELETING',
          },),],),
          jsonAnswer([instanceAnswer({
            id: 'instance-1',
            name: 'mvm-dev',
            status: 'DELETED',
          },),],),
          jsonAnswer(instanceAnswer({
            id: 'instance-1',
            name: 'mvm-dev',
            status: 'DELETED',
          },),),
          jsonAnswer([instanceAnswer({
            id: 'instance-1',
            name: 'mvm-dev',
            status: 'DELETED',
          },),],),
          jsonAnswer(instanceAnswer({
            id: 'instance-1',
            name: 'mvm-dev',
            status: 'DELETED',
          },),),
        ],);
        /**
         What the wait said, in order, through the logger it was given.
         */
        const said: string[] = [];
        await waitUntilDeleted({
          instances: [{ id: 'instance-1', name: 'dev', },],
          pollIntervalMs: 1,
          rl: recordingLogger(said,),
        },);
        expect(standIn.calls,).toHaveLength(5,);
        expect(said,).toEqual(['instance dev is DELETING',],);
      },
      timeout: WAIT_CASE_TIMEOUT_MS,
    },),
    it({
      name: 'waitUntilDeleted stops once two reads in a row find the machine gone from the listing and from its own record',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = scriptedStandIn([
          jsonAnswer([instanceAnswer({
            id: 'instance-1',
            name: 'mvm-dev',
            status: 'DELETING',
          },),],),
          jsonAnswer([],),
          jsonAnswer(instanceAnswer({
            id: 'instance-1',
            name: 'mvm-dev',
            status: 'DELETED',
          },),),
          jsonAnswer([],),
          jsonAnswer(instanceAnswer({
            id: 'instance-1',
            name: 'mvm-dev',
            status: 'DELETED',
          },),),
        ],);
        /**
         What the wait said, in order.
         */
        const said: string[] = [];
        await waitUntilDeleted({
          instances: [{ id: 'instance-1', name: 'dev', },],
          pollIntervalMs: 1,
          rl: recordingLogger(said,),
        },);
        expect(standIn.calls,).toHaveLength(5,);
        expect(listingReads({ calls: standIn.calls, },),).toBe(3,);
        expect(instanceReads({ calls: standIn.calls, },),).toBe(2,);
        expect(said,).toEqual(['instance dev is DELETING',],);
      },
    },),
    it({
      name: 'waitUntilDeleted stops after two reads when the project has already stopped listing the machine',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(function answer(call,) {
          return (call.path === cloudPath('/instance',))
            ? jsonAnswer([],)
            : jsonAnswer(instanceAnswer({
              id: 'instance-1',
              name: 'mvm-dev',
              status: 'DELETED',
            },),);
        },);
        /**
         What the wait said, in order.
         */
        const said: string[] = [];
        await waitUntilDeleted({
          instances: [{ id: 'instance-1', name: 'dev', },],
          pollIntervalMs: 1,
          rl: recordingLogger(said,),
        },);
        expect(listingReads({ calls: standIn.calls, },),).toBe(2,);
        expect(instanceReads({ calls: standIn.calls, },),).toBe(2,);
        expect(said,).toEqual([],);
      },
      timeout: WAIT_CASE_TIMEOUT_MS,
    },),
    it({
      name: 'waitUntilDeleted keeps reading when the project lists the machine again after one read called it gone',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = scriptedStandIn([
          jsonAnswer([],),
          jsonAnswer(instanceAnswer({
            id: 'instance-1',
            name: 'mvm-dev',
            status: 'DELETED',
          },),),
          jsonAnswer([instanceAnswer({
            id: 'instance-1',
            name: 'mvm-dev',
            status: 'DELETING',
          },),],),
          jsonAnswer([],),
          jsonAnswer(instanceAnswer({
            id: 'instance-1',
            name: 'mvm-dev',
            status: 'DELETED',
          },),),
          jsonAnswer([],),
          jsonAnswer(instanceAnswer({
            id: 'instance-1',
            name: 'mvm-dev',
            status: 'DELETED',
          },),),
        ],);
        /**
         What the wait said, in order: the machine came back once, and was said.
         */
        const said: string[] = [];
        await waitUntilDeleted({
          instances: [{ id: 'instance-1', name: 'dev', },],
          pollIntervalMs: 1,
          rl: recordingLogger(said,),
        },);
        expect(listingReads({ calls: standIn.calls, },),).toBe(4,);
        expect(said,).toEqual(['instance dev is DELETING',],);
      },
      timeout: WAIT_CASE_TIMEOUT_MS,
    },),
    it({
      name: 'waitUntilDeleted never calls a machine gone whose own record says it is only soft-deleted',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(function answer(call,) {
          return (call.path === cloudPath('/instance',))
            ? jsonAnswer([],)
            : jsonAnswer(instanceAnswer({
              id: 'instance-1',
              name: 'mvm-dev',
              status: 'SOFT_DELETED',
            },),);
        },);
        /**
         What the wait said before its bound passed.
         */
        const said: string[] = [];
        const error = await errorFrom({
          run: () => waitUntilDeleted({
            instances: [{ id: 'instance-1', name: 'dev', },],
            pollIntervalMs: 1,
            rl: recordingLogger(said,),
            timeoutMs: 25,
          },),
        },);
        expect(caughtValueText(error,),).toContain('dev still stands at OVHcloud as SOFT_DELETED',);
        expect(said,).toEqual(['instance dev is SOFT_DELETED',],);
      },
    },),
    it({
      name: 'waitUntilDeleted reads a machine whose own record answers 404 as gone',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(function answer(call,) {
          return (call.path === cloudPath('/instance',))
            ? jsonAnswer([],)
            : failureAnswer({
              errorCode: 'NOT_FOUND',
              message: 'The requested object (instanceId = instance-1) does not exist',
              status: 404,
            },);
        },);
        await waitUntilDeleted({
          instances: [{ id: 'instance-1', name: 'dev', },],
          pollIntervalMs: 1,
        },);
        expect(listingReads({ calls: standIn.calls, },),).toBe(2,);
        expect(instanceReads({ calls: standIn.calls, },),).toBe(2,);
      },
      timeout: WAIT_CASE_TIMEOUT_MS,
    },),
    it({
      name: 'waitUntilDeleted throws at its bound, naming the machine, its last status, the bill and both commands',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(() => jsonAnswer([instanceAnswer({
          id: 'instance-1',
          name: 'mvm-dev',
          status: 'DELETING',
        },),],),);
        /**
         What the wait said before its bound passed, which must hold the status once.
         */
        const said: string[] = [];
        const error = await errorFrom({
          run: () => waitUntilDeleted({
            instances: [{ id: 'instance-1', name: 'dev', },],
            pollIntervalMs: 1,
            rl: recordingLogger(said,),
            timeoutMs: 20,
          },),
        },);
        /**
         The message the bound's passing throws.
         */
        const message = caughtValueText(error,);
        expect(message,).toContain('dev still stands at OVHcloud as DELETING',);
        expect(message,).toContain('bills a machine until it is gone',);
        expect(message,).toContain('mvm --backend ovh list',);
        expect(message,).toContain('mvm --backend ovh destroy dev',);
        expect(said,).toEqual(['instance dev is DELETING',],);
      },
    },),

    it({
      name: 'waitUntilDeleted names one destroy command for two machines a timeout left under one name',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(() => jsonAnswer([
          instanceAnswer({
            id: 'instance-1',
            name: 'mvm-dev',
            status: 'DELETING',
          },),
          instanceAnswer({
            id: 'instance-2',
            name: 'mvm-dev',
            status: 'DELETING',
          },),
        ],),);
        const error = await errorFrom({
          run: () => waitUntilDeleted({
            instances: [
              { id: 'instance-1', name: 'dev', },
              { id: 'instance-2', name: 'dev', },
            ],
            pollIntervalMs: 1,
            timeoutMs: 20,
          },),
        },);
        /**
         The message the bound's passing throws.
         */
        const message = caughtValueText(error,);
        // One command, because a name reaches every machine the listing holds
        // under it, and two of them would be the same sentence twice.
        expect(message.split('mvm --backend ovh destroy dev',),).toHaveLength(2,);
      },
    },),
    it({
      name: 'waitUntilDeleted reads again when the provider fails a read of the listing, and stops when a later read names no machine',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = scriptedStandIn([
          jsonAnswer([instanceAnswer({
            id: 'instance-1',
            name: 'mvm-dev',
            status: 'DELETING',
          },),],),
          serverErrorAnswer(),
          jsonAnswer([],),
          jsonAnswer(instanceAnswer({
            id: 'instance-1',
            name: 'mvm-dev',
            status: 'DELETED',
          },),),
          jsonAnswer([],),
          jsonAnswer(instanceAnswer({
            id: 'instance-1',
            name: 'mvm-dev',
            status: 'DELETED',
          },),),
        ],);
        /**
         What the wait said, in order.
         */
        const said: string[] = [];
        await waitUntilDeleted({
          instances: [{ id: 'instance-1', name: 'dev', },],
          pollIntervalMs: 1,
          rl: recordingLogger(said,),
        },);
        expect(listingReads({ calls: standIn.calls, },),).toBe(4,);
        expect(said,).toHaveLength(2,);
        expect(said[0],).toBe('instance dev is DELETING',);
        expect(said[1],).toContain("the project's listing gave no read",);
        expect(said[1],).toContain('answered 500: Internal server error',);
      },
    },),
    it({
      name: 'waitUntilDeleted reads again when the request got no response at all, and stops when a later read names no machine',
      fn: async () => {
        await using _env = await installEnv();
        /**
         How many times the stand-in was asked for the listing: the first request
         fails the way a dropped connection fails, and the second is a listing.
         */
        let listingCalls = 0;
        using standIn = installStandIn(function answer(call,) {
          if (call.path !== cloudPath('/instance',)) {
            return jsonAnswer(instanceAnswer({
              id: 'instance-1',
              name: 'mvm-dev',
              status: 'DELETED',
            },),);
          }
          listingCalls += 1;
          if (listingCalls === 1) {
            throw new TypeError('fetch failed',);
          }
          return jsonAnswer([],);
        },);
        /**
         What the wait said, in order.
         */
        const said: string[] = [];
        await waitUntilDeleted({
          instances: [{ id: 'instance-1', name: 'dev', },],
          pollIntervalMs: 1,
          rl: recordingLogger(said,),
        },);
        expect(listingReads({ calls: standIn.calls, },),).toBe(3,);
        expect(said,).toHaveLength(1,);
        expect(said[0],).toContain('gave no readable answer',);
        expect(said[0],).toContain('fetch failed',);
      },
    },),
    it({
      name: 'waitUntilDeleted reads again when the answer is not the array of instances it reads, and stops when a later read names no machine',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = scriptedStandIn([
          jsonAnswer({ message: 'Internal server error', },),
          jsonAnswer([],),
          jsonAnswer(instanceAnswer({
            id: 'instance-1',
            name: 'mvm-dev',
            status: 'DELETED',
          },),),
          jsonAnswer([],),
          jsonAnswer(instanceAnswer({
            id: 'instance-1',
            name: 'mvm-dev',
            status: 'DELETED',
          },),),
        ],);
        /**
         What the wait said, in order.
         */
        const said: string[] = [];
        await waitUntilDeleted({
          instances: [{ id: 'instance-1', name: 'dev', },],
          pollIntervalMs: 1,
          rl: recordingLogger(said,),
        },);
        expect(listingReads({ calls: standIn.calls, },),).toBe(3,);
        expect(said,).toHaveLength(1,);
        expect(said[0],).toContain('an object whose keys are message',);
      },
    },),
    it({
      name: 'waitUntilDeleted ends at its bound saying where the machine stood, how many reads failed and with what, and the command that lists the project',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(() => serverErrorAnswer(),);
        /**
         What the wait said before its bound passed: one line per failed read.
         */
        const said: string[] = [];
        const error = await errorFrom({
          run: () => waitUntilDeleted({
            instances: [{ id: 'instance-1', name: 'dev', },],
            pollIntervalMs: 1,
            rl: recordingLogger(said,),
            timeoutMs: 25,
          },),
        },);
        /**
         The message the bound's passing throws.
         */
        const message = caughtValueText(error,);
        /**
         How many reads of the listing the stand-in was asked for, which is what
         the message has to count.
         */
        const failedReads = listingReads({ calls: standIn.calls, },);
        // A bound checked between reads allows one read or several, and which of the
        // two a loaded machine gives is not this case's question: each read that
        // failed is one the message has to account for.
        expect(failedReads,).toBeGreaterThan(0,);
        expect(
          said.filter(function gaveNoRead(line,) {
            return line.includes("the project's listing gave no read");
          },),
        ).toHaveLength(failedReads,);
        expect(message,).toContain('dev still stands at OVHcloud, and no read of it answered in that time',);
        expect(message,).toContain(
          failedReadsSentence({
            count: failedReads,
            detail: 'OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error',
            subject: "the machine's record or the project's listing",
          },),
        );
        expect(message,).toContain('bills a machine until it is gone',);
        expect(message,).toContain('mvm --backend ovh list',);
        expect(message,).toContain('mvm --backend ovh destroy dev',);
      },
    },),
    it({
      name: 'waitUntilDeleted ends at its bound keeping the status the last read that answered gave, and the reads that failed after it',
      fn: async () => {
        await using _env = await installEnv();
        /**
         How many times the stand-in was asked for the listing: the first answer is
         a listing and every one after it is the captured `500`.
         */
        let listingCalls = 0;
        using _standIn = installStandIn(function answer() {
          listingCalls += 1;
          return (listingCalls === 1)
            ? jsonAnswer([instanceAnswer({
              id: 'instance-1',
              name: 'mvm-dev',
              status: 'DELETING',
            },),],)
            : serverErrorAnswer();
        },);
        const error = await errorFrom({
          run: () => waitUntilDeleted({
            instances: [{ id: 'instance-1', name: 'dev', },],
            // This wait checks its bound after each read, so its clock needs one value
            // fewer: the bound opens at 0, the reading that answers and the reading
            // that fails both come before it, and the last value reports it passed.
            now: scriptedClock([
              0,
              0,
              BOUND_MS,
            ],),
            pollIntervalMs: 1,
            timeoutMs: BOUND_MS,
            waitFor: noPause,
          },),
        },);
        /**
         The message the bound's passing throws.
         */
        const message = caughtValueText(error,);
        expect(message,).toContain('dev still stands at OVHcloud as DELETING',);
        expect(message,).not.toContain('no read answered for it',);
        expect(message,).toContain(
          failedReadsSentence({
            count: listingCalls - 1,
            detail: 'OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error',
            subject: "the machine's record or the project's listing",
          },),
        );
        expect(message,).toContain('mvm --backend ovh destroy dev',);
      },
    },),

    //endregion Waiting for a delete
  ],
},);
