/**
 What the Hetzner backend shows and refuses when one labelled server record
 cannot be read, while its readable records stay usable.

 The unit cases answer `fetch` in this process. The command cases run the built
 `mvm` against `fixture.hetzner-api-stand-in.ts` in a disposable home and state
 directory, so no request reaches Hetzner and no machine, folder or keypair of
 the account is touched.

 @module
 */

import {
  mkdir,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  BACKENDS,
  getMvmServerByName,
  IncompleteListingError,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';

//region Fixtures

/**
 Stand-in for the Hetzner Cloud API loaded into a command child process.
 */
const HETZNER_STAND_IN: string = join(
  import.meta.dirname,
  'fixture.hetzner-api-stand-in.ts',
);

/**
 Made-up bearer token the stand-in accepts.
 */
const STAND_IN_TOKEN = 'standin-token-not-a-real-token';

/**
 Identifier of the readable server every case keeps.
 */
const READABLE_ID = 7;

/**
 Identifier of the readable server another round holds.
 */
const OTHER_ROUND_ID = 8;

/**
 Identifier of the unreadable labelled record.
 */
const UNREADABLE_ID = 9;

/**
 Full name of the readable server, and the name a destroy takes.
 */
const READABLE_FULL_NAME = 'mvm-keep';

/**
 Unprefixed name of the readable server.
 */
const READABLE_NAME = 'keep';

/**
 Full name of another round's readable server.
 */
const OTHER_ROUND_FULL_NAME = 'mvm-other-round';

/**
 Name the unreadable record carries, which no summary may disclose.
 */
const UNREADABLE_NAME = 'mvm-secret-record';

/**
 Virtual CPUs the readable server carries.
 */
const READABLE_VCPUS = 2;

/**
 Memory in gibibytes the readable server carries.
 */
const READABLE_MEMORY_GIB = 8;

/**
 Text only the provider's error body carries, which a summary must not repeat.
 */
const PROVIDER_MESSAGE = 'provider private detail for one machine';

/**
 One recorded fetch call.
 */
type Call = {
  readonly url: string;
  readonly method: string;
};

/**
 One readable Hetzner server record, in the fields the backend reads.

 @param id - numeric server identifier

 @param labels - ownership labels the record carries

 @param memoryGiB - memory in gibibytes

 @param name - full server name

 @param vcpus - virtual CPU count

 @returns the record body

 @example
 ```ts
 const record = readableServer({ id: 7, labels: { mvm: 'true' }, memoryGiB: 8, name: 'mvm-keep', vcpus: 2 });
 ```
 */
function readableServer({
  id,
  labels = { mvm: 'true', },
  memoryGiB,
  name,
  vcpus,
}: {
  readonly id: number | string;
  readonly labels?: Readonly<Record<string, string>>;
  readonly memoryGiB: number;
  readonly name: string;
  readonly vcpus: number;
},): Record<string, unknown> {
  return {
    id,
    labels,
    name,
    public_net: {
      ipv4: {
        ip: '203.0.113.7',
      },
    },
    server_type: {
      architecture: 'x86',
      cores: vcpus,
      memory: memoryGiB,
    },
    status: 'running',
  };
}

/**
 An unreadable labelled record that keeps its name and identifier while missing
 the fields a listing reads, which is the shape that made the whole listing
 fail.

 @param name - full name the record carries

 @returns the malformed record body

 @example
 ```ts
 const broken = unreadableLabeledRecord({ name: 'mvm-secret-record' });
 ```
 */
function unreadableLabelledRecord({ name, }: { readonly name: string; },): Record<string, unknown> {
  return {
    id: UNREADABLE_ID,
    labels: { mvm: 'true', },
    name,
  };
}

/**
 A labelled record missing its name, which lifecycle readers must not take for
 another machine's record.

 @returns the record body

 @example
 ```ts
 const nameless = namelessLabeledRecord();
 ```
 */
function namelessLabelledRecord(): Record<string, unknown> {
  return {
    id: UNREADABLE_ID,
    labels: { mvm: 'true', },
    status: 'running',
  };
}

/**
 Sets HCLOUD_TOKEN for a `using` scope, restoring what it held before.

 @param token - token value to set

 @returns a dispose restoring the variable
 */
function withToken(token: string = STAND_IN_TOKEN,): Disposable {
  const prior = process.env.HCLOUD_TOKEN;
  process.env.HCLOUD_TOKEN = token;
  return {
    [Symbol.dispose]() {
      if (prior === undefined) {
        Reflect.deleteProperty(process.env, 'HCLOUD_TOKEN',);
      }
      else {
        process.env.HCLOUD_TOKEN = prior;
      }
    },
  };
}

/**
 Builds one page of a servers answer.

 @param servers - rows this page carries

 @returns the JSON response

 @example
 ```ts
 const response = serversPage([record]);
 ```
 */
function serversPage(servers: readonly unknown[],): Response {
  return Response.json({
    meta: {
      pagination: {
        next_page: null,
      },
    },
    servers,
  },);
}

/**
 Replaces global fetch with a handler, recording each call, and restores it on
 dispose.

 @param handler - answer for one call

 @returns the recorded calls and a dispose restoring fetch

 @example
 ```ts
 using mock = installFetch(() => serversPage([]));
 ```
 */
function installFetch(handler: (call: Call,) => Response,): Disposable & {
  readonly calls: readonly Call[];
} {
  const calls: Call[] = [];
  const original = globalThis.fetch;
  globalThis.fetch = (async function stubFetch(input: unknown, init?: RequestInit,) {
    const call: Call = {
      method: init?.method ?? 'GET',
      url: String(input,),
    };
    calls.push(call,);
    return handler(call,);
  }) as unknown as typeof fetch;
  return {
    calls,
    [Symbol.dispose]() {
      globalThis.fetch = original;
    },
  };
}

/**
 Answers a delete and the action read that follows it, recording every call.

 @returns a response for the delete or action endpoint

 @example
 ```ts
 using mock = installFetch(answerDeleteAndAction);
 ```
 */
function answerDeleteAndAction(call: Call,): Response {
  if (call.method === 'DELETE')
    return Response.json({ action: { id: 1, status: 'running', }, },);
  if (call.url.includes('/actions/',))
    return Response.json({ action: { id: 1, status: 'success', }, },);
  return serversPage([],);
}

/**
 Runs one call and returns what it threw, failing when it answered.

 @param run - the call expected to refuse

 @returns whatever the call threw

 @example
 ```ts
 const caught = await thrownBy(() => backend.list());
 ```
 */
async function thrownBy(run: () => Promise<unknown>,): Promise<unknown> {
  try {
    await run();
  }
  catch (error: unknown) {
    return error;
  }
  throw new Error('the call answered, and this case expects it to refuse',);
}

/**
 What a caught refusal said.

 @param caught - thrown value

 @returns the message text

 @example
 ```ts
 const text = messageOf(error);
 ```
 */
function messageOf(caught: unknown,): string {
  return (caught instanceof Error) ? caught.message : String(caught,);
}

/**
 Environment the stand-in child process reads.

 @param state - state directory of this case's world

 @returns the variables the child's Hetzner commands need

 @example
 ```ts
 const env = hetznerChildEnv({ state });
 ```
 */
function hetznerChildEnv({ state, }: { readonly state: string; },): Readonly<Record<string, string>> {
  return {
    HCLOUD_TOKEN: STAND_IN_TOKEN,
    MVM_FAKE_HETZNER_DIR: state,
    NODE_OPTIONS: `--import=${HETZNER_STAND_IN}`,
  };
}

/**
 Writes the servers the stand-in answers with.

 @param sandbox - sandbox whose state receives the world

 @param servers - records the listing answers

 @returns the state directory the child reads

 @example
 ```ts
 const state = await prepareWorld({ sandbox, servers: [record] });
 ```
 */
async function prepareWorld({
  sandbox,
  servers,
}: {
  readonly sandbox: Sandbox;
  readonly servers: readonly unknown[];
},): Promise<string> {
  const state = join(
    sandbox.state,
    'hetzner',
  );
  await mkdir(
    state,
    { recursive: true, },
  );
  await writeFile(
    join(state, 'world.json',),
    JSON.stringify({ servers, },),
  );
  return state;
}

/**
 Every request the child sent the stand-in.

 @param state - state directory the child wrote calls in

 @returns recorded `METHOD path` lines, oldest first

 @example
 ```ts
 const calls = await recordedCalls({ state });
 ```
 */
async function recordedCalls({ state, }: { readonly state: string; },): Promise<readonly string[]> {
  try {
    return (await readFile(
      join(state, 'calls',),
      'utf8',
    )).split('\n',)
      .filter(function notEmpty(line,) {
        return line !== '';
      },);
  }
  catch (error) {
    if (Error.isError(error,))
      return [];
    throw error;
  }
}

//endregion Fixtures

await describe({
  name: 'hetzner labelled server listing',
  concurrency: 1,
  children: [
    //region In-process backend cases

    it({
      name: 'keeps readable machines beside an unreadable labelled record and discloses no name or identifier in the summary',
      fn: async () => {
        using _token = withToken();
        const backend = await BACKENDS.hetzner.load();
        using _mock = installFetch(() =>
          serversPage([
            readableServer({
              id: READABLE_ID,
              memoryGiB: READABLE_MEMORY_GIB,
              name: READABLE_FULL_NAME,
              vcpus: READABLE_VCPUS,
            },),
            unreadableLabelledRecord({ name: UNREADABLE_NAME, },),
            readableServer({
              id: OTHER_ROUND_ID,
              memoryGiB: READABLE_MEMORY_GIB,
              name: OTHER_ROUND_FULL_NAME,
              vcpus: READABLE_VCPUS,
            },),
          ],)
        );
        const caught = await thrownBy(() => backend.list(),);
        expect(caught,).toBeInstanceOf(IncompleteListingError,);
        if (!(caught instanceof IncompleteListingError))
          throw caught;
        expect(caught.machines,).toEqual([
          {
            memoryGiB: READABLE_MEMORY_GIB,
            name: READABLE_NAME,
            state: 'running',
            vcpus: READABLE_VCPUS,
          },
          {
            memoryGiB: READABLE_MEMORY_GIB,
            name: 'other-round',
            state: 'running',
            vcpus: READABLE_VCPUS,
          },
        ],);
        expect(caught.summary,).toContain('VM listing incomplete.',);
        expect(caught.message,).toBe(caught.summary,);
        expect(caught.summary,).not.toContain(READABLE_FULL_NAME,);
        expect(caught.summary,).not.toContain('other-round',);
        expect(caught.summary,).not.toContain(UNREADABLE_NAME,);
        expect(caught.summary,).not.toContain(String(UNREADABLE_ID,),);
        expect(caught.summary,).not.toContain(STAND_IN_TOKEN,);
      },
    },),
    it({
      name: 'returns every readable machine when every labelled record can be read',
      fn: async () => {
        using _token = withToken();
        const backend = await BACKENDS.hetzner.load();
        using _mock = installFetch(() =>
          serversPage([
            readableServer({
              id: READABLE_ID,
              memoryGiB: READABLE_MEMORY_GIB,
              name: READABLE_FULL_NAME,
              vcpus: READABLE_VCPUS,
            },),
            readableServer({
              id: OTHER_ROUND_ID,
              memoryGiB: READABLE_MEMORY_GIB,
              name: OTHER_ROUND_FULL_NAME,
              vcpus: READABLE_VCPUS,
            },),
          ],)
        );
        const rows = await backend.list();
        expect(rows,).toEqual([
          {
            memoryGiB: READABLE_MEMORY_GIB,
            name: READABLE_NAME,
            state: 'running',
            vcpus: READABLE_VCPUS,
          },
          {
            memoryGiB: READABLE_MEMORY_GIB,
            name: 'other-round',
            state: 'running',
            vcpus: READABLE_VCPUS,
          },
        ],);
      },
    },),
    it({
      name: 'leaves a server without the ownership label out of the listing',
      fn: async () => {
        using _token = withToken();
        const backend = await BACKENDS.hetzner.load();
        using _mock = installFetch(() =>
          serversPage([
            readableServer({
              id: READABLE_ID,
              memoryGiB: READABLE_MEMORY_GIB,
              name: READABLE_FULL_NAME,
              vcpus: READABLE_VCPUS,
            },),
            readableServer({
              id: OTHER_ROUND_ID,
              labels: { mvm: 'false', },
              memoryGiB: READABLE_MEMORY_GIB,
              name: OTHER_ROUND_FULL_NAME,
              vcpus: READABLE_VCPUS,
            },),
          ],)
        );
        const rows = await backend.list();
        expect(rows.map(function rowName(row,) {
          return row.name;
        },),).toEqual([READABLE_NAME,],);
      },
    },),
    it({
      name: 'keeps the provider failure when the first page cannot be read at all',
      fn: async () => {
        using _token = withToken();
        const backend = await BACKENDS.hetzner.load();
        using _mock = installFetch(() =>
          Response.json(
            { error: { code: 'service_down', message: PROVIDER_MESSAGE, }, },
            { status: 500, },
          )
        );
        const caught = await thrownBy(() => backend.list(),);
        expect(caught,).not.toBeInstanceOf(IncompleteListingError,);
        expect(messageOf(caught,),).toContain(PROVIDER_MESSAGE,);
        expect(messageOf(caught,),).not.toContain('VM listing incomplete',);
      },
    },),
    it({
      name: 'refuses a name lookup whose answer carries an unreadable labelled record',
      fn: async () => {
        using _token = withToken();
        using _mock = installFetch(() =>
          serversPage([
            readableServer({
              id: READABLE_ID,
              memoryGiB: READABLE_MEMORY_GIB,
              name: READABLE_FULL_NAME,
              vcpus: READABLE_VCPUS,
            },),
            unreadableLabelledRecord({ name: UNREADABLE_NAME, },),
          ],)
        );
        const caught = await thrownBy(() => getMvmServerByName({ name: READABLE_NAME, },),);
        expect(caught,).toBeInstanceOf(IncompleteListingError,);
        if (caught instanceof IncompleteListingError) {
          expect(caught.summary,).not.toContain(READABLE_FULL_NAME,);
          expect(caught.summary,).not.toContain(UNREADABLE_NAME,);
        }
      },
    },),
    it({
      name: 'refuses a name lookup whose matching record has no valid numeric identifier',
      fn: async () => {
        using _token = withToken();
        using _mock = installFetch(() =>
          serversPage([
            readableServer({
              id: 'not-a-numeric-id',
              memoryGiB: READABLE_MEMORY_GIB,
              name: READABLE_FULL_NAME,
              vcpus: READABLE_VCPUS,
            },),
          ],)
        );
        const caught = await thrownBy(() => getMvmServerByName({ name: READABLE_NAME, },),);
        expect(caught,).toBeInstanceOf(IncompleteListingError,);
      },
    },),
    it({
      name: 'refuses a name lookup whose matching record lacks the ownership label',
      fn: async () => {
        using _token = withToken();
        using _mock = installFetch(() =>
          serversPage([
            readableServer({
              id: READABLE_ID,
              labels: {},
              memoryGiB: READABLE_MEMORY_GIB,
              name: READABLE_FULL_NAME,
              vcpus: READABLE_VCPUS,
            },),
          ],)
        );
        const caught = await thrownBy(() => getMvmServerByName({ name: READABLE_NAME, },),);
        expect(messageOf(caught,),).toContain('no mvm-managed Hetzner server named',);
      },
    },),
    it({
      name: 'continues a name lookup the provider answered with only a readable record while the whole listing is incomplete',
      fn: async () => {
        using _token = withToken();
        const backend = await BACKENDS.hetzner.load();
        using _mock = installFetch((call,) => {
          /**
           * Whether this request named one server exactly.
           */
          const named = new URL(call.url,).searchParams.has('name',);
          return serversPage(named
            ? [
              readableServer({
                id: READABLE_ID,
                memoryGiB: READABLE_MEMORY_GIB,
                name: READABLE_FULL_NAME,
                vcpus: READABLE_VCPUS,
              },),
            ]
            : [
              readableServer({
                id: READABLE_ID,
                memoryGiB: READABLE_MEMORY_GIB,
                name: READABLE_FULL_NAME,
                vcpus: READABLE_VCPUS,
              },),
              unreadableLabelledRecord({ name: UNREADABLE_NAME, },),
            ],);
        },);
        const found = await getMvmServerByName({ name: READABLE_NAME, },);
        expect(found.id,).toBe(READABLE_ID,);
        const caught = await thrownBy(() => backend.list(),);
        expect(caught,).toBeInstanceOf(IncompleteListingError,);
      },
    },),
    it({
      name: 'refuses the sweep before any delete when the listing carries an unreadable labelled record',
      fn: async () => {
        using _token = withToken();
        const backend = await BACKENDS.hetzner.load();
        using mock = installFetch((call,) =>
          call.method === 'DELETE'
            ? answerDeleteAndAction(call,)
            : serversPage([
              readableServer({
                id: READABLE_ID,
                memoryGiB: READABLE_MEMORY_GIB,
                name: READABLE_FULL_NAME,
                vcpus: READABLE_VCPUS,
              },),
              namelessLabelledRecord(),
            ],)
        );
        const caught = await thrownBy(() => backend.destroyAll(),);
        expect(caught,).toBeInstanceOf(IncompleteListingError,);
        expect(
          mock.calls.filter(function isDelete(call,) {
            return call.method === 'DELETE';
          },),
        ).toStrictEqual([],);
      },
    },),
    it({
      name: 'refuses leftovers when the listing carries an unreadable labelled record',
      fn: async () => {
        using _token = withToken();
        const backend = await BACKENDS.hetzner.load();
        using _mock = installFetch(() =>
          serversPage([
            readableServer({
              id: READABLE_ID,
              memoryGiB: READABLE_MEMORY_GIB,
              name: READABLE_FULL_NAME,
              vcpus: READABLE_VCPUS,
            },),
            namelessLabelledRecord(),
          ],)
        );
        const caught = await thrownBy(() => backend.leftovers(),);
        expect(caught,).toBeInstanceOf(IncompleteListingError,);
      },
    },),

    //endregion In-process backend cases

    //region Real command boundary

    it({
      name: 'at the real command boundary prints no other name with a prefix and keeps the incomplete summary',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareWorld({
          sandbox,
          servers: [
            {
              ...readableServer({
                id: READABLE_ID,
                memoryGiB: READABLE_MEMORY_GIB,
                name: 'mvm-yd-keep',
                vcpus: READABLE_VCPUS,
              },),
            },
            readableServer({
              id: OTHER_ROUND_ID,
              memoryGiB: READABLE_MEMORY_GIB,
              name: 'mvm-zz-other',
              vcpus: READABLE_VCPUS,
            },),
            unreadableLabelledRecord({ name: UNREADABLE_NAME, },),
          ],
        },);
        const listed = await runCli({
          args: ['list', '--prefix', 'yd-',],
          backendWords: ['--backend', 'hetzner',],
          env: hetznerChildEnv({ state, },),
          sandbox,
        },);
        expect(listed.exitCode,).toBe(1,);
        expect(listed.stderr,).toContain('VM listing incomplete.',);
        expect(listed.stderr,).not.toContain('yd-keep',);
        expect(listed.stderr,).not.toContain('zz-other',);
        expect(listed.stderr,).not.toContain(UNREADABLE_NAME,);
        expect(listed.stderr,).not.toContain(STAND_IN_TOKEN,);
        expect((await recordedCalls({ state, },)).some(function isDelete(line,) {
          return line.startsWith('DELETE ',);
        },),).toBe(false,);
      },
    },),
    it({
      name: 'at the real command boundary refuses a named destroy whose answer carries an unreadable labelled record and deletes nothing',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareWorld({
          sandbox,
          servers: [
            readableServer({
              id: READABLE_ID,
              memoryGiB: READABLE_MEMORY_GIB,
              name: READABLE_FULL_NAME,
              vcpus: READABLE_VCPUS,
            },),
            unreadableLabelledRecord({ name: UNREADABLE_NAME, },),
          ],
        },);
        const destroyed = await runCli({
          args: ['destroy', READABLE_NAME,],
          backendWords: ['--backend', 'hetzner',],
          env: hetznerChildEnv({ state, },),
          sandbox,
        },);
        expect(destroyed.exitCode,).toBe(1,);
        expect(destroyed.stderr,).toContain('VM listing incomplete.',);
        expect(destroyed.stderr,).not.toContain(UNREADABLE_NAME,);
        expect((await recordedCalls({ state, },)).some(function isDelete(line,) {
          return line.startsWith('DELETE ',);
        },),).toBe(false,);
      },
    },),
    it({
      name: 'at the real command boundary refuses a sweep before any delete and lets no folder disappear',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareWorld({
          sandbox,
          servers: [
            readableServer({
              id: READABLE_ID,
              memoryGiB: READABLE_MEMORY_GIB,
              name: READABLE_FULL_NAME,
              vcpus: READABLE_VCPUS,
            },),
            namelessLabelledRecord(),
          ],
        },);
        const keptFolder = join(
          sandbox.vms,
          'hz-left-over',
        );
        await mkdir(
          join(keptFolder, 'shared',),
          { recursive: true, },
        );
        const destroyed = await runCli({
          args: ['destroy', '--all',],
          backendWords: ['--backend', 'hetzner',],
          env: hetznerChildEnv({ state, },),
          sandbox,
        },);
        expect(destroyed.exitCode,).toBe(1,);
        expect(destroyed.stderr,).toContain('VM listing incomplete.',);
        expect((await recordedCalls({ state, },)).some(function isDelete(line,) {
          return line.startsWith('DELETE ',);
        },),).toBe(false,);
        expect(await readdir(join(keptFolder, 'shared',),),).toStrictEqual([],);
      },
    },),
    it({
      name: 'at the real command boundary lists a healthy server and destroys it, showing the delete call is recorded',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareWorld({
          sandbox,
          servers: [
            readableServer({
              id: READABLE_ID,
              memoryGiB: READABLE_MEMORY_GIB,
              name: READABLE_FULL_NAME,
              vcpus: READABLE_VCPUS,
            },),
          ],
        },);
        const listed = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'hetzner',],
          env: hetznerChildEnv({ state, },),
          sandbox,
        },);
        expect(listed.exitCode,).toBe(0,);
        expect(listed.stdout,).toContain(READABLE_NAME,);
        const destroyed = await runCli({
          args: ['destroy', '--all',],
          backendWords: ['--backend', 'hetzner',],
          env: hetznerChildEnv({ state, },),
          sandbox,
        },);
        expect(destroyed.exitCode,).toBe(0,);
        expect(await recordedCalls({ state, },),).toContain(`DELETE /v1/servers/${String(READABLE_ID,)}`,);
      },
    },),

    //endregion Real command boundary
  ],
},);
