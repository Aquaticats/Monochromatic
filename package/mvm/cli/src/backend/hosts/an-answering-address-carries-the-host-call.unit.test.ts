/**
 A host call reaches whichever address of the name answers, and names a host as
 possibly asleep only when none of its addresses answered. The ssh program is a
 stand-in and every listener stands on this computer's loopback addresses.

 @module
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  createServer,
  type Server,
  type Socket,
} from 'node:net';
import { once, } from 'node:events';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  HostNoAnswerError,
  runOnHost,
} from '../../../dist/final/node/index.mjs';
import {
  envOf,
  makeWorld,
  withEnv,
} from './fixture.host-note-stand-in.ts';

//region Constants

/**
 Environment variable of the built command that names the addresses a host name
 has, for the speed case whose four dead addresses no system name gives.
 */
const ADDRESSES_ENV = 'MVM_HOST_ADDRESSES';

/**
 Alias the last-address case asks.
 */
const LAST_ADDRESS_ALIAS = 'reach-last-address';

/**
 Alias the refusing-first-address case asks.
 */
const FIRST_ADDRESS_REFUSES_ALIAS = 'reach-first-address-refuses';

/**
 Alias the no-answer case asks.
 */
const NO_ANSWER_ALIAS = 'reach-no-answer';

/**
 Alias the ProxyJump case asks.
 */
const PROXY_JUMP_ALIAS = 'reach-proxy-jump';

/**
 Alias the plain alias beside the ProxyJump one asks.
 */
const PLAIN_ALIAS = 'reach-plain';

/**
 Alias the configured host key alias case asks.
 */
const HOST_KEY_ALIAS = 'reach-host-key-alias';

/**
 Host key alias the account's ssh configuration names for that alias.
 */
const CONFIGURED_KEY_ALIAS = 'kept-key-alias';

/**
 Milliseconds the no-answer case allows one host call.
 */
const NO_ANSWER_TIMEOUT_MS = 1_500;

/**
 Lower bound of the no-answer case's wait, below the millisecond noise of a
 loaded computer.
 */
const NO_ANSWER_LEAST_WAIT_MS = 1_000;

/**
 Upper bound of the no-answer case's wait: the call's bound plus room for
 process starts on a loaded computer.
 */
const NO_ANSWER_MOST_WAIT_MS = 8_000;

/**
 Milliseconds each dead address the stand-in models costs ssh that was not
 handed the answering address.
 */
const DEAD_ADDRESS_DELAY_MS = 150;

/**
 Rounds each arm of the speed case runs, taken in turns.
 */
const SPEED_ROUNDS = 5;

/**
 Largest share over the living-alone arm's middle time that the four-dead arm
 may take: a ratio above it catches ssh walking dead addresses one by one.
 */
const SPEED_RATIO_LIMIT = 1.5;

//endregion Constants

//region Helpers

/**
 One listener on a loopback address.
 */
type LoopbackListener = {
  readonly connections: () => number;
  readonly port: number;
  readonly close: () => Promise<void>;
};

/**
 Opens a loopback listener on one address and port chosen by the system.

 @param host - loopback address to listen on

 @returns the listener, its port, and its connection count

 @example
 ```ts
 const listener = await listenOn({ host: '127.0.0.1' });
 ```
 */
async function listenOn({ host, }: { readonly host: string; },): Promise<LoopbackListener> {
  /**
   Connections accepted so far.
   */
  const counted = { connections: 0, };
  /**
   The TCP server.
   */
  const server: Server = createServer(function accepted(socket: Socket,): void {
    counted.connections += 1;
    socket.destroy();
  },);
  server.listen({
    host,
    port: 0,
  },);
  await once(
    server,
    'listening',
  );
  /**
   Bound address of the server.
   */
  const address = server.address();
  if (((typeof address) !== 'object') || (address === null))
    throw new Error(`the listener on ${host} has no bound address`,);
  return {
    close: async function close(): Promise<void> {
      /**
       Promise resolved when the server closed.
       */
      const closed = once(
        server,
        'close',
      );
      server.close();
      await closed;
    },
    connections: function connections(): number {
      return counted.connections;
    },
    port: address.port,
  };
}

/**
 Finds one loopback port with no listener on this computer.

 @returns the port number

 @example
 ```ts
 const port = await closedLoopbackPort();
 ```
 */
async function closedLoopbackPort(): Promise<number> {
  /**
   Listener whose port becomes free when it closes.
   */
  const listener = await listenOn({ host: '127.0.0.1', },);
  await listener.close();
  return listener.port;
}

/**
 One logged stand-in ssh call.
 */
type LoggedCall = {
  readonly alias: string;
  readonly hostKeyAlias?: string;
  readonly hostName?: string;
  readonly opensConnection?: boolean;
};

/**
 Reads the stand-in ssh calls logged in one state folder.

 @param state - stand-in ssh state folder

 @returns the logged calls

 @example
 ```ts
 const calls = await loggedCalls({ state });
 ```
 */
async function loggedCalls({ state, }: { readonly state: string; },): Promise<readonly LoggedCall[]> {
  try {
    return (await readFile(
      join(
        state,
        'calls.jsonl',
      ),
      'utf8',
    )).split('\n',)
      .filter(Boolean,)
      .map(function parsed(line,): LoggedCall {
        return JSON.parse(line,) as LoggedCall;
      },);
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return [];
  }
}

/**
 World fields of one stand-in ssh alias.
 */
type StandInWorld = {
  readonly deadAddressDelayMs?: number;
  readonly deadAddresses?: readonly string[];
  readonly hostKeyAlias?: string;
  readonly hostname: string;
  readonly port: number;
  readonly proxyJump?: string;
};

/**
 Writes one alias's stand-in ssh world.

 @param alias - alias the world is for

 @param state - stand-in ssh state folder

 @param world - its configuration

 @example
 ```ts
 await writeWorld({ alias: 'a-host', state, world: { hostname: 'localhost', port: 22 } });
 ```
 */
async function writeWorld({
  alias,
  state,
  world,
}: {
  readonly alias: string;
  readonly state: string;
  readonly world: StandInWorld;
},): Promise<void> {
  await writeFile(
    join(
      state,
      `${alias}.json`,
    ),
    JSON.stringify({
      mode: 'ok',
      ...world,
    },),
  );
}

/**
 Builds the environment of one host test: the stand-in ssh, an empty hosts file,
 and the given command bound.

 @param world - host world folders

 @param alias - alias the stand-in reads

 @param env - extra environment variables

 @returns the environment variables

 @example
 ```ts
 const env = testEnv({ alias: 'a-host', env: {}, world });
 ```
 */
async function testEnv({
  alias,
  env,
  state,
}: {
  readonly alias: string;
  readonly env: Readonly<Record<string, string>>;
  readonly state: string;
},): Promise<Readonly<Record<string, string>>> {
  /**
   Path of the empty hosts file, so no host of the account is read.
   */
  const emptyHosts = join(
    state,
    'empty-hosts.jsonc',
  );
  await writeFile(emptyHosts, '{ "hosts": {} }\n',);
  return {
    ...envOf({
      alias,
      root: join(
        state,
        'host-root',
      ),
      state,
    },),
    MVM_HOSTS_FILE: emptyHosts,
    ...env,
  };
}

//endregion Helpers

await describe({
  name: 'an answering address carries the host call',
  concurrency: 1,
  children: [
    it({
      name: 'reaches a host over the last address whose listener answers and hands ssh the address and host key alias',
      fn: async () => {
        const { state, } = await makeWorld();
        const listener = await listenOn({ host: '127.0.0.1', },);
        try {
          await writeWorld({
            alias: LAST_ADDRESS_ALIAS,
            state,
            world: {
              hostname: 'localhost',
              port: listener.port,
            },
          },);
          await withEnv({
            env: await testEnv({
              alias: LAST_ADDRESS_ALIAS,
              env: { MVM_HOST_COMMAND_TIMEOUT_MS: '8000', },
              state,
            },),
            fn: async () => {
              /**
               What the host call answered.
               */
              const answer = await runOnHost({
                alias: LAST_ADDRESS_ALIAS,
                words: ['echo',],
              },);
              expect(answer.status,).toBe(0,);
            },
          },);
          /**
           Calls the stand-in ssh logged.
           */
          const calls = await loggedCalls({ state, },);
          /**
           Opener of the kept connection, the call that connects.
           */
          const opener = calls.find(function opensConnection(call,) {
            return call.opensConnection === true;
          },);
          expect(opener?.hostName,).toBe('127.0.0.1',);
          expect(opener?.hostKeyAlias,).toBe(LAST_ADDRESS_ALIAS,);
          expect(listener.connections(),).toBeGreaterThan(0,);
        }
        finally {
          await listener.close();
        }
      },
      timeout: 30_000,
    },),
    it({
      name: 'answers over ::1 when 127.0.0.1 refuses',
      fn: async () => {
        const { state, } = await makeWorld();
        const listener = await listenOn({ host: '::1', },);
        try {
          await writeWorld({
            alias: FIRST_ADDRESS_REFUSES_ALIAS,
            state,
            world: {
              hostname: 'localhost',
              port: listener.port,
            },
          },);
          await withEnv({
            env: await testEnv({
              alias: FIRST_ADDRESS_REFUSES_ALIAS,
              env: { MVM_HOST_COMMAND_TIMEOUT_MS: '8000', },
              state,
            },),
            fn: async () => {
              /**
               What the host call answered.
               */
              const answer = await runOnHost({
                alias: FIRST_ADDRESS_REFUSES_ALIAS,
                words: ['echo',],
              },);
              expect(answer.status,).toBe(0,);
            },
          },);
          /**
           Calls the stand-in ssh logged.
           */
          const calls = await loggedCalls({ state, },);
          /**
           Opener that connected over the address that answered.
           */
          const opener = calls.find(function opensConnection(call,) {
            return call.opensConnection === true;
          },);
          expect(opener?.hostName,).toBe('::1',);
          expect(opener?.hostKeyAlias,).toBe(FIRST_ADDRESS_REFUSES_ALIAS,);
          expect(listener.connections(),).toBeGreaterThan(0,);
        }
        finally {
          await listener.close();
        }
      },
      timeout: 30_000,
    },),
    it({
      name: 'names a host as possibly asleep within its bound only when no address answered and starts no ssh',
      fn: async () => {
        const { state, } = await makeWorld();
        /**
         Port on which no listener stands.
         */
        const port = await closedLoopbackPort();
        await writeWorld({
          alias: NO_ANSWER_ALIAS,
          state,
          world: {
            hostname: 'localhost',
            port,
          },
        },);
        /**
         What the host call raised.
         */
        let caught: unknown;
        /**
         When the host call started.
         */
        let elapsed = 0;
        await withEnv({
          env: await testEnv({
            alias: NO_ANSWER_ALIAS,
            env: { MVM_HOST_COMMAND_TIMEOUT_MS: String(NO_ANSWER_TIMEOUT_MS,), },
            state,
          },),
          fn: async () => {
            /**
             When the call started.
             */
            const startedAt = Date.now();
            try {
              await runOnHost({
                alias: NO_ANSWER_ALIAS,
                words: ['echo',],
              },);
            }
            catch (error: unknown) {
              caught = error;
            }
            elapsed = Date.now() - startedAt;
          },
        },);
        expect(caught,).toBeInstanceOf(HostNoAnswerError,);
        expect(String(caught,),).toContain(`did not answer within ${String(NO_ANSWER_TIMEOUT_MS,)} ms`,);
        expect(String(caught,),).toContain('may be asleep',);
        expect(elapsed,).toBeGreaterThanOrEqual(NO_ANSWER_LEAST_WAIT_MS,);
        expect(elapsed,).toBeLessThanOrEqual(NO_ANSWER_MOST_WAIT_MS,);
        expect((await loggedCalls({ state, },)).length,).toBe(0,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'probes a plain alias and leaves a ProxyJump alias as it is today',
      fn: async () => {
        const { state, } = await makeWorld();
        const listener = await listenOn({ host: '127.0.0.1', },);
        try {
          await writeWorld({
            alias: PROXY_JUMP_ALIAS,
            state,
            world: {
              hostname: 'localhost',
              port: listener.port,
              proxyJump: 'some-jump-host',
            },
          },);
          await writeWorld({
            alias: PLAIN_ALIAS,
            state,
            world: {
              hostname: 'localhost',
              port: listener.port,
            },
          },);
          /**
           Environment of both calls.
           */
          const env = await testEnv({
            alias: PLAIN_ALIAS,
            env: { MVM_HOST_COMMAND_TIMEOUT_MS: '8000', },
            state,
          },);
          await withEnv({
            env,
            fn: async () => {
              /**
               What the ProxyJump alias's call answered.
               */
              const proxied = await runOnHost({
                alias: PROXY_JUMP_ALIAS,
                words: ['echo',],
              },);
              expect(proxied.status,).toBe(0,);
              expect(listener.connections(),).toBe(0,);
              /**
               What the plain alias's call answered.
               */
              const plain = await runOnHost({
                alias: PLAIN_ALIAS,
                words: ['echo',],
              },);
              expect(plain.status,).toBe(0,);
              expect(listener.connections(),).toBeGreaterThan(0,);
            },
          },);
          /**
           Calls the stand-in ssh logged.
           */
          const calls = await loggedCalls({ state, },);
          /**
           Calls of the ProxyJump alias that connected.
           */
          const proxiedConnections = calls.filter(function proxied(call,) {
            return call.alias === PROXY_JUMP_ALIAS;
          },);
          for (const call of proxiedConnections) {
            expect(call.hostName,).toBeUndefined();
            expect(call.hostKeyAlias,).toBeUndefined();
          }
          expect(proxiedConnections.length,).toBeGreaterThan(0,);
          /**
           Opener of the plain alias.
           */
          const plainOpener = calls.find(function opensConnection(call,) {
            return (call.alias === PLAIN_ALIAS) && (call.opensConnection === true);
          },);
          expect(plainOpener?.hostName,).toBe('127.0.0.1',);
        }
        finally {
          await listener.close();
        }
      },
      timeout: 30_000,
    },),
    it({
      name: 'keeps a HostKeyAlias the account ssh configuration names',
      fn: async () => {
        const { state, } = await makeWorld();
        const listener = await listenOn({ host: '127.0.0.1', },);
        try {
          await writeWorld({
            alias: HOST_KEY_ALIAS,
            state,
            world: {
              hostKeyAlias: CONFIGURED_KEY_ALIAS,
              hostname: 'localhost',
              port: listener.port,
            },
          },);
          await withEnv({
            env: await testEnv({
              alias: HOST_KEY_ALIAS,
              env: { MVM_HOST_COMMAND_TIMEOUT_MS: '8000', },
              state,
            },),
            fn: async () => {
              /**
               What the host call answered.
               */
              const answer = await runOnHost({
                alias: HOST_KEY_ALIAS,
                words: ['echo',],
              },);
              expect(answer.status,).toBe(0,);
            },
          },);
          /**
           Calls the stand-in ssh logged.
           */
          const calls = await loggedCalls({ state, },);
          /**
           Opener that connected for this alias.
           */
          const opener = calls.find(function opensConnection(call,) {
            return (call.alias === HOST_KEY_ALIAS) && (call.opensConnection === true);
          },);
          expect(opener?.hostName,).toBe('127.0.0.1',);
          expect(opener?.hostKeyAlias,).toBe(CONFIGURED_KEY_ALIAS,);
        }
        finally {
          await listener.close();
        }
      },
      timeout: 30_000,
    },),
    it({
      name: `takes no longer with four dead addresses before the living one than with the living one alone`,
      fn: async () => {
        const { state, } = await makeWorld();
        const listener = await listenOn({ host: '127.0.0.1', },);
        try {
          /**
           Durations of the arm whose name has four dead addresses before the
           living one.
           */
          const deadArm: number[] = [];
          /**
           Durations of the arm whose name has the living address alone.
           */
          const livingArm: number[] = [];
          for (let round = 1; round <= SPEED_ROUNDS; round += 1) {
            /**
             Alias of this round's four-dead-address arm.
             */
            const deadAlias = `reach-speed-dead-${String(round,)}`;
            /**
             Alias of this round's living-alone arm.
             */
            const livingAlias = `reach-speed-living-${String(round,)}`;
            await writeWorld({
              alias: deadAlias,
              state,
              world: {
                deadAddressDelayMs: DEAD_ADDRESS_DELAY_MS,
                deadAddresses: [
                  '127.0.0.2',
                  '127.0.0.3',
                  '127.0.0.4',
                  '127.0.0.5',
                ],
                hostname: 'localhost',
                port: listener.port,
              },
            },);
            await writeWorld({
              alias: livingAlias,
              state,
              world: {
                hostname: '127.0.0.1',
                port: listener.port,
              },
            },);
            /**
             Environment of both arms, naming the four dead addresses
             `localhost` has in this case.
             */
            const env = await testEnv({
              alias: deadAlias,
              env: {
                MVM_HOST_COMMAND_TIMEOUT_MS: '8000',
                [ADDRESSES_ENV]: JSON.stringify({
                  localhost: [
                    '127.0.0.2',
                    '127.0.0.3',
                    '127.0.0.4',
                    '127.0.0.5',
                    '127.0.0.1',
                  ],
                },),
              },
              state,
            },);
            await withEnv({
              env,
              fn: async () => {
                /**
                 When the four-dead arm started.
                 */
                const deadStartedAt = Date.now();
                // oxlint-disable-next-line no-await-in-loop -- the two arms of one round run in turns
                const deadAnswer = await runOnHost({
                  alias: deadAlias,
                  words: ['echo',],
                },);
                deadArm.push(Date.now() - deadStartedAt,);
                expect(deadAnswer.status,).toBe(0,);
                /**
                 When the living-alone arm started.
                 */
                const livingStartedAt = Date.now();
                // oxlint-disable-next-line no-await-in-loop -- the two arms of one round run in turns
                const livingAnswer = await runOnHost({
                  alias: livingAlias,
                  words: ['echo',],
                },);
                livingArm.push(Date.now() - livingStartedAt,);
                expect(livingAnswer.status,).toBe(0,);
              },
            },);
          }
          /**
           Middle duration of one arm.
           */
          const middleOf = function middleOf(durations: readonly number[],): number {
            /**
             Sorted durations.
             */
            const sorted = [...durations,].sort(function amountOrder(left, right,) {
              return left - right;
            },);
            return sorted[Math.floor(sorted.length / 2)] ?? 0;
          };
          /**
           Middle duration of the four-dead arm.
           */
          const deadMiddle = middleOf(deadArm,);
          /**
           Middle duration of the living-alone arm.
           */
          const livingMiddle = middleOf(livingArm,);
          expect(deadMiddle,).toBeLessThanOrEqual(livingMiddle * SPEED_RATIO_LIMIT,);
        }
        finally {
          await listener.close();
        }
      },
      timeout: 120_000,
    },),
  ],
},);
