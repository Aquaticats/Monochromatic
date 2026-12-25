/**
 A private bus with a notification service that records each call, run by the program
 `package/desktop-notification/c-library/examples/recording_notification_service.rs`.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { tmpdir, } from 'node:os';
import { createInterface, } from 'node:readline';

/**
 A bus address that leads nowhere. Every test process that could post gets an address, and never the session's:
 without one the Rust crate finds the person's real bus by itself.
 */
export const NO_BUS = 'unix:path=/nonexistent/desktop-notification-test-bus';

/**
 One `Notify` call as the service recorded it.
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
  readonly channel: string | null;
  readonly expireTimeout: number;
};

/**
 Starts the service and waits for the address of its bus.

 @param program - the built program

 @param args - how the service is to misbehave, in the words the program reads

 @returns the address, a question for the calls so far, and the end of the service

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
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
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
        PATH: process.env['PATH'],
        // The bus makes its socket in a folder of its own under this one.
        XDG_RUNTIME_DIR: process.env['XDG_RUNTIME_DIR'] ?? tmpdir(),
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
   Lines the program prints.
   */
  const lines = createInterface({ input: child.stdout, },)[Symbol.asyncIterator]();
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
      child.stdin.write('\n',);
      return JSON.parse(await nextLine(),) as readonly RecordedCall[];
    },
    [Symbol.asyncDispose]: async function end(): Promise<void> {
      child.stdin.end();
      await ended;
    },
  };
}
