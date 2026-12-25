/**
 A private bus with a notification service that records each call, run by the program
 `package/desktop-notification/c-library/examples/recording_notification_service.rs`.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { createInterface, } from 'node:readline';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 A bus address that leads nowhere. Every test process that could post gets an address, and never the session's:
 without one the Rust crate finds the person's real bus by itself.
 */
export const NO_BUS = 'unix:path=/nonexistent/desktop-notification-test-bus';

/**
 One `Notify` call as the service recorded it. A call without a channel has no such field.
 */
export type RecordedCall = {
  readonly appName: string;
  readonly replacesId: number;
  readonly appIcon: string;
  readonly summary: string;
  readonly body: string;
  readonly actions: readonly string[];
  readonly hintNames: readonly string[];
  readonly urgency: number;
  readonly channel?: string;
  readonly expireTimeout: number;
};

/**
 Checks a line the program printed.

 @param value - the parsed line

 @returns whether it is a list of calls
 */
function isCallList(value: unknown,): value is readonly RecordedCall[] {
  return Array.isArray(value,) && value.every(function isCall(call: unknown,): boolean {
    return ((typeof call) === 'object')
      && (call !== null)
      && ('summary' in call);
  },);
}

/**
 Checks a line the program printed.

 @param value - the parsed line

 @returns whether it is a list of ids
 */
function isIdList(value: unknown,): value is readonly number[] {
  return Array.isArray(value,) && value.every(function isId(id: unknown,): boolean {
    return Number.isSafeInteger(id,);
  },);
}

/**
 Starts the service and waits for the address of its bus.

 @param program - the built program

 @param args - how the service is to misbehave, in the words the program reads

 @returns the address, questions for the calls so far and for the ids it was asked to take away, and the end of
 the service

 @throws when the program ends without an address

 @example
 ```ts
 await using service = await startRecordingService({ program, args: ['--no-service',], },);
 ```
 */
export async function startRecordingService({
  program,
  args = [],
}: {
  readonly program: string;
  readonly args?: readonly string[];
},): Promise<{
  readonly address: string;
  readonly calls: () => Promise<readonly RecordedCall[]>;
  readonly closed: () => Promise<readonly number[]>;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   This process's environment.
   */
  const { env, } = process;
  /**
   The running program.
   */
  const child = spawn(
    program,
    args,
    {
      stdio: [
        'pipe',
        'pipe',
        'inherit',
      ],
      env: {
        PATH: env.PATH,
        // The bus makes its socket in a folder of its own under this one.
        XDG_RUNTIME_DIR: env.XDG_RUNTIME_DIR ?? scratchRoot(),
        DBUS_SESSION_BUS_ADDRESS: NO_BUS,
      },
    },
  );
  /**
   Settles when the program has ended.
   */
  const ended = once(
    child,
    'close',
  );
  /**
   Where the program is asked, and where it answers.
   */
  const {
    stdin,
    stdout,
  } = child;
  /**
   Lines the program prints.
   */
  const lines = createInterface({ input: stdout, },)[Symbol.asyncIterator]();
  /**
   Reads the next line.

   @returns the line

   @throws when the program has ended
   */
  async function nextLine(): Promise<string> {
    /**
     What the reader gave.
     */
    const line = await lines.next();
    if (line.done === true)
      throw new Error(`the recording service ended early: ${program} ${args.join(' ',)}`,);
    return line.value;
  }
  return {
    address: await nextLine(),
    calls: async function calls(): Promise<readonly RecordedCall[]> {
      stdin.write('\n',);
      /**
       The calls so far.
       */
      const recorded: unknown = JSON.parse(await nextLine(),);
      if (!isCallList(recorded,))
        throw new Error('the recording service printed no list of calls',);
      return recorded;
    },
    closed: async function closed(): Promise<readonly number[]> {
      stdin.write('closed\n',);
      /**
       The ids so far, in the order the service was asked.
       */
      const ids: unknown = JSON.parse(await nextLine(),);
      if (!isIdList(ids,))
        throw new Error('the recording service printed no list of ids',);
      return ids;
    },
    [Symbol.asyncDispose]: async function end(): Promise<void> {
      stdin.end();
      await ended;
    },
  };
}
