import { once, } from 'node:events';
import net, {
  createConnection,
  type Server,
} from 'node:net';
import { syncBuiltinESMExports, } from 'node:module';

import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';

import {
  createAnswerChannel,
  type HelperCompletion,
} from '../dist/final/node/index.mjs';

//region Server stand-in

/**
 Replaces createServer for one test so the test can emit errors on the created server.
 
 @param options - optional change applied to each created server
 
 @returns captured server and cleanup disposing the replacement
 */
function replaceCreateServer(
  { afterCreate, }: { readonly afterCreate?: (server: Server) => void; } = {},
): {
  readonly state: { server?: Server; };
  readonly [Symbol.dispose]: () => void;
} {
  const state: { server?: Server; } = {};
  const original = net.createServer;
  Object.defineProperty(
    net,
    'createServer',
    {
      value: function createObservedServer(): Server {
        const server = Reflect.apply(original, net, [],) as Server;
        state.server = server;
        afterCreate?.(server,);
        return server;
      },
      configurable: true,
      writable: true,
    },
  );
  syncBuiltinESMExports();
  return {
    state,
    [Symbol.dispose](): void {
      Object.defineProperty(
        net,
        'createServer',
        {
          value: original,
          configurable: true,
          writable: true,
        },
      );
      syncBuiltinESMExports();
    },
  };
}

/**
 Connects a real helper after a listener error and returns its completion.
 
 @param channel - open answer channel
 
 @returns helper completion after sending the token
 
 @throws when the test cannot connect or receive completion
 */
async function completeChannel(
  { channel, }: { readonly channel: Awaited<ReturnType<typeof createAnswerChannel>>; },
): Promise<HelperCompletion> {
  const controller = new AbortController();
  const completion = channel.wait({ signal: controller.signal, },);
  const settled = Promise.allSettled([completion,],);
  const helper = createConnection({ host: channel.host, port: channel.port, },);
  await using cleanup = { async [Symbol.asyncDispose](): Promise<void> {
    controller.abort();
    helper.destroy();
    await settled;
  }, };
  helper.resume();
  await once(helper, 'connect',);
  helper.end(`${channel.token}\n{"status":"cancelled"}`,);
  return await completion;
}

//endregion Server stand-in

await describe({
  name: 'answer channel listener errors',
  concurrency: 1,
  children: [
    it({
      name: 'reports a failed listen as a plain failure with its cause',
      fn: async () => {
        /**
         Stand-in listen error; this is not a capture from another program.
         */
        const listenFailure = new Error('listen EADDRINUSE: stand-in failure',);
        using patched = replaceCreateServer({
          afterCreate(server,) {
            Object.defineProperty(
              server,
              'listen',
              {
                value: function refuseListen(): Server {
                  process.nextTick(function reportListenFailure(): void {
                    server.emit('error', listenFailure,);
                  },);
                  return server;
                },
                configurable: true,
                writable: true,
              },
            );
          },
        },);
        let caught: unknown;
        try {
          await createAnswerChannel();
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        if (!Error.isError(caught,))
          throw new Error('Expected a plain listen failure.',);
        expect(caught.message,).toContain('could not open',);
        expect(caught.message,).not.toContain('EADDRINUSE',);
        expect(caught.cause,).toBe(listenFailure,);
        expect(patched.state.server,).toBeDefined();
      },
    },),
    it({
      name: 'keeps listening after a listener error before the wait starts',
      fn: async () => {
        using patched = replaceCreateServer();
        await using channel = await createAnswerChannel();
        const { server, } = patched.state;
        if (server === undefined)
          throw new Error('Expected the channel listener to be captured.',);
        server.emit('error', new Error('stand-in accept failure',),);
        expect(await completeChannel({ channel, },),).toEqual({ status: 'cancelled', },);
      },
    },),
    it({
      name: 'keeps waiting after a transient listener error while the wait is pending',
      fn: async () => {
        using patched = replaceCreateServer();
        await using channel = await createAnswerChannel();
        const { server, } = patched.state;
        if (server === undefined)
          throw new Error('Expected the channel listener to be captured.',);
        const controller = new AbortController();
        const completion = channel.wait({ signal: controller.signal, },);
        const settled = Promise.allSettled([completion,],);
        await using cleanup = { async [Symbol.asyncDispose](): Promise<void> {
          controller.abort();
          await settled;
        }, };
        server.emit('error', new Error('stand-in transient accept failure',),);
        const helper = createConnection({ host: channel.host, port: channel.port, },);
        using helperCleanup = { [Symbol.dispose](): void {
          helper.destroy();
        }, };
        helper.resume();
        await once(helper, 'connect',);
        helper.end(`${channel.token}\n{"status":"cancelled"}`,);
        expect(await completion,).toEqual({ status: 'cancelled', },);
      },
    },),
  ],
},);
