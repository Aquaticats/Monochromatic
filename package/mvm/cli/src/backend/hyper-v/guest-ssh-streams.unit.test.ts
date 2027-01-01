/**
 What one guest SSH call keeps of a Linux machine's output when a caller takes
 the output as it arrives: nothing of standard output, and standard error whole,
 because OpenSSH's own words in it tell a lost connection from a command's status.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  HOST_SSH_COMMAND_ENV,
  HYPER_V_GUEST_SSH_COMMAND_ENV,
  runGuestSsh,
} from '../../../dist/final/node/index.mjs';

/**
 Text the stand-in ssh program prints to standard output.
 */
const PRINTED = 'a line of output\n';

/**
 Text the stand-in ssh program prints to standard error.
 */
const COMPLAINED = 'a line of complaint\n';

/**
 A relay that is alive and never reached, for the stand-in opens no connection.
 */
const RELAY = {
  alias: 'a-host',
  alive: function alive(): boolean {
    return true;
  },
  pid: 1,
  port: 1,
  [Symbol.asyncDispose]: async function endNothing(): Promise<void> {},
};

/**
 Runs one guest SSH call against a stand-in program that prints both texts.

 @param sinks - sinks the caller hands in, when any

 @returns what the call answered

 @example
 ```ts
 const answer = await answered({});
 ```
 */
async function answered(sinks: {
  readonly onStderr?: (chunk: Buffer,) => void;
  readonly onStdout?: (chunk: Buffer,) => void;
},): Promise<Awaited<ReturnType<typeof runGuestSsh>>> {
  /**
   Value of the variable before this call, empty text when unset.
   */
  const prior = process.env[HYPER_V_GUEST_SSH_COMMAND_ENV] ?? '';
  process.env[HYPER_V_GUEST_SSH_COMMAND_ENV] = JSON.stringify([
    process.execPath,
    '--eval',
    `process.stdout.write(${JSON.stringify(PRINTED,)});process.stderr.write(${JSON.stringify(COMPLAINED,)});`,
    '--',
  ],);
  const priorHost = process.env[HOST_SSH_COMMAND_ENV] ?? '';
  process.env[HOST_SSH_COMMAND_ENV] = JSON.stringify([
    process.execPath,
    '--eval',
    'process.exit(1)',
    '--',
  ],);
  using _restore = {
    [Symbol.dispose](): void {
      if (prior === '')
        Reflect.deleteProperty(process.env, HYPER_V_GUEST_SSH_COMMAND_ENV,);
      else
        process.env[HYPER_V_GUEST_SSH_COMMAND_ENV] = prior;
      if (priorHost === '')
        Reflect.deleteProperty(process.env, HOST_SSH_COMMAND_ENV,);
      else
        process.env[HOST_SSH_COMMAND_ENV] = priorHost;
    },
  };
  return await runGuestSsh({
    alias: 'a-host',
    guestTarget: 'mvm@a-guest',
    keyPath: '/a/key',
    relay: RELAY,
    remoteCommand: 'true',
    ...sinks,
  },);
}

await describe({
  name: '',
  children: [
    it({
      name: 'standard output a sink takes is not kept, and standard error is',
      fn: async () => {
        const printed: Buffer[] = [];
        const complained: Buffer[] = [];
        const answer = await answered({
          onStderr: function gotErr(chunk: Buffer,): void {
            complained.push(chunk,);
          },
          onStdout: function gotOut(chunk: Buffer,): void {
            printed.push(chunk,);
          },
        },);
        expect(answer.exitCode,).toBe(0,);
        expect(Buffer.concat(printed,)
          .toString('utf8',),).toBe(PRINTED,);
        expect(Buffer.concat(complained,)
          .toString('utf8',),).toBe(COMPLAINED,);
        expect(answer.stdout.byteLength,).toBe(0,);
        expect(answer.stderr
          .toString('utf8',),).toBe(COMPLAINED,);
      },
    },),
    it({
      name: 'without a sink both streams are in the answer',
      fn: async () => {
        const answer = await answered({},);
        expect(answer.stdout
          .toString('utf8',),).toBe(PRINTED,);
        expect(answer.stderr
          .toString('utf8',),).toBe(COMPLAINED,);
      },
    },),
  ],
},);
