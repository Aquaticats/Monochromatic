/**
 Tests for the compositor control: command lines, chords, and the socket exchange against a stand-in compositor.
 
 @module
 */

import {
  mkdtempDisposable,
} from 'node:fs/promises';
import {
  createServer,
  type Server,
} from 'node:net';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  chordCommands,
  createControl,
  keyCommand,
  sendCommand,
  shotFile,
} from './control.ts';
import { ControlReplyTimeoutError, } from './errors.ts';

/**
 A stand-in compositor on a unix socket: it records each command line and answers with a fixed line.
 */
type FakeCompositor = {
  readonly close: () => Promise<void>;
  readonly commands: string[];
  readonly socket: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Marker that the stand-in compositor accepts a command and sends no answer line.
 */
const NO_ANSWER: unique symbol = Symbol('the stand-in sends no answer line');

/**
 Answer the stand-in sends back: a line, a line chosen from the commands received so far, or `NO_ANSWER` to hold the
 connection open silently.
 */
type StandInAnswer = string | typeof NO_ANSWER | ((commands: readonly string[],) => string);

/**
 Deadline a silent compositor test gives `sendCommand` to reject, short so the test stays fast.
 */
const SILENT_REPLY_TIMEOUT_MS = 50;

/**
 Guard that fails the test if the old implementation never settles, before the harness timeout.
 */
const SILENT_REPLY_GUARD_MS = 500;

/**
 Starts the stand-in compositor.
/**
 Starts the stand-in compositor.
 
 @param answer - the line it answers to every command, or a function that chooses it
 
 @returns its socket path, the commands it received and a way to close it, which
   also removes its fixture directory
 */
async function startFakeCompositor(answer: StandInAnswer,): Promise<FakeCompositor> {
  const directory = await mkdtempDisposable(join(scratchRoot(), 'e2e-control-',),);
  /**
   Socket inside the directory, so closing the compositor also removes the socket file.
   */
  const socket = join(directory.path, 'c.sock',);
  const commands: string[] = [];
  /**
   Open client connections, closed before the server closes so a silent server cannot hold the test.
   */
  const clients = new Set<{
    destroy: () => void;
  }>();
  const server: Server = createServer((client,) => {
    clients.add(client,);
    client.setEncoding('utf8',);
    let received = '';
    client.on('close', () => {
      clients.delete(client,);
    },);
    client.on('data', (chunk,) => {
      received += String(chunk,);
      if (received.includes('\n',)) {
        commands.push(received.trim(),);
        if (answer !== NO_ANSWER) {
          const line = ((typeof answer) === 'function') ? answer(commands,) : answer;
          client.end(`${line}\n`,);
        }
      }
    },);
  },);
  await new Promise<void>((resolve,) => {
    server.listen(socket, resolve,);
  },);
  /**
   Shuts the server down and removes the fixture directory, however the test ends.
   */
  const close = async (): Promise<void> => {
    for (const client of clients)
      client.destroy();
    await new Promise<void>((resolve,) => {
      server.close(() => {
        resolve();
      },);
    },);
    await directory.remove();
  };
  return {
    socket,
    commands,
    close,
    [Symbol.asyncDispose]: close,
  };
}

await describe({
  name: keyCommand.name,
  children: [
    it({
      name: 'writes the key, then the action',
      fn: async ({ expect, }) => {
        expect(keyCommand({ key: 'tab', action: 'tap', },),).toBe('key tab tap',);
        expect(keyCommand({ key: 'ctrl', action: 'press', },),).toBe('key ctrl press',);
        expect(keyCommand({ key: 'ctrl', action: 'release', },),).toBe('key ctrl release',);
      },
    },),
  ],
},);

await describe({
  name: chordCommands.name,
  children: [
    it({
      name: 'presses modifiers in order, taps the key, releases modifiers in reverse order',
      fn: async ({ expect, }) => {
        expect(chordCommands({ mods: ['ctrl', 'shift',], key: 'g', },),).toEqual([
          'key ctrl press',
          'key shift press',
          'key g tap',
          'key shift release',
          'key ctrl release',
        ],);
      },
    },),
    it({
      name: 'taps the key alone when there are no modifiers',
      fn: async ({ expect, }) => {
        expect(chordCommands({ mods: [], key: 'a', },),).toEqual(['key a tap',],);
      },
    },),
    it({
      name: 'does not change the list of modifiers it is given',
      fn: async ({ expect, }) => {
        const mods = ['alt', 'shift',];
        chordCommands({ mods, key: 'right', },);
        expect(mods,).toEqual(['alt', 'shift',],);
      },
    },),
  ],
},);

await describe({
  name: sendCommand.name,
  children: [
    it({
      name: 'sends one line and returns the trimmed answer',
      fn: async ({ expect, }) => {
        await using compositor = await startFakeCompositor('ok',);
        expect(await sendCommand({ socket: compositor.socket, line: 'move 2 2', },),).toBe('ok',);
        expect(compositor.commands,).toEqual(['move 2 2',],);
      },
    },),
    it({
      name: 'rejects a line carrying a line break without sending it',
      fn: async ({ expect, }) => {
        await using compositor = await startFakeCompositor('ok',);
        const errors = await Promise.all(
          ['type first\nsecond', 'type first\rsecond',].map(async (line) => {
            try {
              await sendCommand({ socket: compositor.socket, line, },);
            }
            catch (error: unknown) {
              return error;
            }
            return undefined;
          }),
        );
        for (const caught of errors) {
          expect(caught,).toBeInstanceOf(Error,);
          expect((caught as Error).message,).toContain('one line',);
        }
        expect(compositor.commands,).toEqual([],);
      },
    },),
    it({
      name: 'rejects when the socket cannot be reached',
      fn: async ({ expect, }) => {
        let caught: unknown;
        try {
          await sendCommand({ socket: join(scratchRoot(), 'e2e-no-such-socket',), line: 'x', },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
      },
    },),
    it({
      name: 'rejects with a timeout error when the compositor sends no answer line',
      fn: async ({ expect, }) => {
        /**
         The silent compositor accepts the connection and holds it open without answering.
         */
        await using compositor = await startFakeCompositor(NO_ANSWER,);
        /**
         The send under test, settled once by either its own error or an answer.
         */
        const outcome = await Promise.race([
          (async function trySend() {
            try {
              const answer = await sendCommand({
                socket: compositor.socket,
                line: 'ping',
                timeoutMs: SILENT_REPLY_TIMEOUT_MS,
              },);
              return { kind: 'answer' as const, answer, };
            }
            catch (error: unknown) {
              return { kind: 'error' as const, error, };
            }
          })(),
          (async function guard() {
            await wait(SILENT_REPLY_GUARD_MS,);
            return { kind: 'still-waiting' as const, };
          })(),
        ],);

        expect(outcome.kind,).toBe('error',);
        if (outcome.kind !== 'error')
          throw new Error('sendCommand did not settle before the test guard',);
        expect(outcome.error,).toBeInstanceOf(ControlReplyTimeoutError,);
        const { message, } = outcome.error as Error;
        expect(message,).toContain('"ping"');
        expect(message,).toContain(compositor.socket);
        expect(message,).toContain(`${String(SILENT_REPLY_TIMEOUT_MS,)} ms`);
        expect(compositor.commands,).toEqual(['ping',],);
      },
    },),
  ],
},);

await describe({
  name: createControl.name,
  children: [
    it({
      name: 'sends the key commands of tap, down, up and chord in order',
      fn: async ({ expect, }) => {
        await using compositor = await startFakeCompositor('ok',);
        const control = createControl({ socket: compositor.socket, shotsDir: '/shots', label: 'wide', },);
        await control.tap('tab',);
        await control.down('alt',);
        await control.up('alt',);
        await control.chord({ mods: ['ctrl',], key: 'o', },);
        await control.type('tone',);
        await control.click({ x: 3, y: 4, },);
        await control.click({ x: 5, y: 6, button: 'right', },);
        expect(compositor.commands,).toEqual([
          'key tab tap',
          'key alt press',
          'key alt release',
          'key ctrl press',
          'key o tap',
          'key ctrl release',
          'type tone',
          'windows',
          'click 3 4 left',
          'windows',
          'click 5 6 right',
        ],);
      },
    },),
    it({
      name: 'rejects text with a line break in type without sending a command',
      fn: async ({ expect, }) => {
        await using compositor = await startFakeCompositor('ok',);
        const control = createControl({ socket: compositor.socket, shotsDir: '/shots', label: 'wide', },);
        let caught: unknown;
        try {
          await control.type('first\nsecond',);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('one line',);
        expect(compositor.commands,).toEqual([],);
      },
    },),
    it({
      name: 'rejects an answer that does not start with ok and names the command',
      fn: async ({ expect, }) => {
        await using compositor = await startFakeCompositor('err unknown key: f5',);
        const control = createControl({ socket: compositor.socket, shotsDir: '/shots', label: 'wide', },);
        let caught: unknown;
        try {
          await control.tap('f5',);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect((caught as Error).message,).toBe('compositor answered "err unknown key: f5" to "key f5 tap"',);
      },
    },),
    it({
      name: 'names a screenshot file from its directory, label and shot name',
      fn: async ({ expect, }) => {
        expect(shotFile({ shotsDir: '/shots', label: 'wide', name: 'ring', },),).toBe('/shots/wide-ring.png',);
      },
    },),
    it({
      name: 'moves the pointer away, then saves a screenshot named by label and shot',
      fn: async ({ expect, }) => {
        await using compositor = await startFakeCompositor('ok',);
        const control = createControl({ socket: compositor.socket, shotsDir: '/shots', label: 'wide', },);
        expect(await control.shot('ring',),).toBe('/shots/wide-ring.png',);
        expect(compositor.commands,).toEqual(['windows', 'move 2 2', 'screenshot /shots/wide-ring.png',],);
      },
    },),
    it({
      name: 'sends a click only once the compositor lists a window',
      fn: async ({ expect, }) => {
        await using compositor = await startFakeCompositor(function listAtSecondLook(commands,): string {
          return commands.length === 1 ? 'ok 0' : 'ok';
        },);
        const control = createControl({ socket: compositor.socket, shotsDir: '/shots', label: 'wide', },);
        await control.click({ x: 3, y: 4, },);
        expect(compositor.commands,).toEqual(['windows', 'windows', 'click 3 4 left',],);
      },
    },),
    it({
      name: 'sends no pointer command when no window is ever listed, and says so',
      fn: async ({ expect, }) => {
        await using compositor = await startFakeCompositor('ok 0',);
        const control = createControl({
          socket: compositor.socket,
          shotsDir: '/shots',
          label: 'wide',
          windowTimeoutMs: SILENT_REPLY_TIMEOUT_MS,
        },);
        let caught: unknown;
        try {
          await control.shot('ring',);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect((caught as Error).message,).toContain('listed no window',);
        expect(compositor.commands.filter((command,) => command !== 'windows'),).toEqual([],);
      },
    },),
  ],
},);
