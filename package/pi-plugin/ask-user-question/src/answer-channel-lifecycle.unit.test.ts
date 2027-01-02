import { once, } from 'node:events';
import { createConnection, type Socket, } from 'node:net';
import { setTimeout as wait, } from 'node:timers/promises';

import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';

import { createAnswerChannel, } from '../dist/final/node/index.mjs';

//region Constants

/**
 Pending silent candidates allowed before the oldest is closed; matches the package bound.
 */
const WAITING_CANDIDATE_BOUND = 16;

/**
 A real helper behind silent candidates must finish within this part of one candidate timeout.
 */
const AT_ONCE_MS = 1_000;

/**
 The oldest silent candidate must close promptly when the waiting bound is exceeded.
 */
const EVICTION_MS = 1_000;

//endregion Constants

//region Startup cancellation

await describe({
  name: 'answer channel cancellation',
  children: [
    it({
      name: 'preserves caller cancellation while no helper has started',
      fn: async () => {
        await using channel = await createAnswerChannel();
        const controller = new AbortController();
        controller.abort();
        let caught: unknown;
        try {
          await channel.wait({ signal: controller.signal, },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect(caught,).toHaveProperty('cause', controller.signal.reason,);
      },
    },),
    ...['idle', 'reset',].map(kind => it({
      name: `a ${kind} authentication candidate cannot expire the question`,
      timeout: 9_000,
      fn: async () => {
        await using channel = await createAnswerChannel();
        const controller = new AbortController();
        const state: { error?: unknown; } = {};
        const completion = (async function observe() {
          try {
            return await channel.wait({ signal: controller.signal, },);
          }
          catch (error: unknown) {
            state.error = error;
            throw error;
          }
        })();
        const settled = Promise.allSettled([completion,],);
        await using cleanup = { async [Symbol.asyncDispose](): Promise<void> {
          controller.abort();
          await settled;
        }, };
        const idle = createConnection({ host: channel.host, port: channel.port, },);
        using idleCleanup = { [Symbol.dispose](): void {
          idle.destroy();
        }, };
        idle.resume();
        await once(idle, 'connect',);
        const closed = once(idle, 'close',);
        if (kind === 'reset')
          idle.resetAndDestroy();
        await closed;
        await wait(0,);
        expect(state.error,).toBeUndefined();
        const helper = createConnection({ host: channel.host, port: channel.port, },);
        using helperCleanup = { [Symbol.dispose](): void {
          helper.destroy();
        }, };
        helper.resume();
        await once(helper, 'connect',);
        helper.end(`${channel.token}\n{"status":"cancelled"}`,);
        expect(await completion,).toEqual({ status: 'cancelled', },);
      },
    },),),
    it({
      name: 'takes the real helper at once behind many silent candidates',
      timeout: 9_000,
      fn: async () => {
        await using channel = await createAnswerChannel();
        const controller = new AbortController();
        const completion = channel.wait({ signal: controller.signal, },);
        const settled = Promise.allSettled([completion,],);
        const sockets: Socket[] = [];
        await using cleanup = {
          async [Symbol.asyncDispose](): Promise<void> {
            controller.abort();
            for (const socket of sockets)
              socket.destroy();
            await settled;
          },
        };
        const silentSockets = Array.from({ length: WAITING_CANDIDATE_BOUND, }, function openSilent(): Socket {
          const silent = createConnection({ host: channel.host, port: channel.port, },);
          sockets.push(silent,);
          silent.resume();
          return silent;
        },);
        await Promise.all(silentSockets.map(function connectSilent(silent,): Promise<unknown[]> {
          return once(silent, 'connect',);
        },),);
        const wrong = createConnection({ host: channel.host, port: channel.port, },);
        sockets.push(wrong,);
        const wrongReceived = { text: '', };
        wrong.setEncoding('utf8',);
        wrong.on('data', function captureWrongData(chunk: string,): void {
          wrongReceived.text += chunk;
        },);
        const wrongClosed = once(wrong, 'close',);
        await once(wrong, 'connect',);
        wrong.end('wrong-token\n',);
        const helper = createConnection({ host: channel.host, port: channel.port, },);
        sockets.push(helper,);
        helper.resume();
        await once(helper, 'connect',);
        helper.end(`${channel.token}\n{"status":"cancelled"}`,);
        const outcome = await Promise.race([
          completion.then(function completed(): string {
            return 'completed';
          },),
          wait(AT_ONCE_MS,).then(function timedOut(): string {
            return 'timed out';
          },),
        ],);
        expect(outcome,).toBe('completed',);
        expect(await completion,).toEqual({ status: 'cancelled', },);
        await wrongClosed;
        expect(wrongReceived.text,).toBe('',);
      },
    },),
    it({
      name: 'closes the oldest silent candidate when the waiting bound is full',
      timeout: 9_000,
      fn: async () => {
        await using channel = await createAnswerChannel();
        const controller = new AbortController();
        const completion = channel.wait({ signal: controller.signal, },);
        const settled = Promise.allSettled([completion,],);
        const sockets: Socket[] = [];
        await using cleanup = {
          async [Symbol.asyncDispose](): Promise<void> {
            controller.abort();
            for (const socket of sockets)
              socket.destroy();
            await settled;
          },
        };
        const first = createConnection({ host: channel.host, port: channel.port, },);
        sockets.push(first,);
        first.resume();
        await once(first, 'connect',);
        const firstClosed = once(first, 'close',);
        const silentSockets = Array.from({ length: WAITING_CANDIDATE_BOUND - 1, }, function openSilent(): Socket {
          const silent = createConnection({ host: channel.host, port: channel.port, },);
          sockets.push(silent,);
          silent.resume();
          return silent;
        },);
        await Promise.all(silentSockets.map(function connectSilent(silent,): Promise<unknown[]> {
          return once(silent, 'connect',);
        },),);
        expect(first.destroyed,).toBe(false,);
        const overflow = createConnection({ host: channel.host, port: channel.port, },);
        sockets.push(overflow,);
        overflow.resume();
        await once(overflow, 'connect',);
        const evicted = await Promise.race([
          firstClosed.then(function closed(): string {
            return 'closed';
          },),
          wait(EVICTION_MS,).then(function stillOpen(): string {
            return 'still open';
          },),
        ],);
        expect(evicted,).toBe('closed',);
        expect(overflow.destroyed,).toBe(false,);
        const helper = createConnection({ host: channel.host, port: channel.port, },);
        sockets.push(helper,);
        helper.resume();
        await once(helper, 'connect',);
        helper.end(`${channel.token}\n{"status":"cancelled"}`,);
        const outcome = await Promise.race([
          completion.then(function completed(): string {
            return 'completed';
          },),
          wait(AT_ONCE_MS,).then(function timedOut(): string {
            return 'timed out';
          },),
        ],);
        expect(outcome,).toBe('completed',);
        expect(await completion,).toEqual({ status: 'cancelled' },);
      },
    },),
    it({
      name: 'disposes unauthenticated sockets without hanging shutdown',
      fn: async () => {
        await using channel = await createAnswerChannel();
        const socket = createConnection({ host: channel.host, port: channel.port, },);
        using cleanup = { [Symbol.dispose](): void {
          socket.destroy();
        }, };
        await once(socket, 'connect',);
        const closed = once(socket, 'close',);
        socket.resume();
        await channel[Symbol.asyncDispose]();
        await closed;
        expect(socket.destroyed,).toBe(true,);
      },
    },),
  ],
},);

//endregion Startup cancellation
