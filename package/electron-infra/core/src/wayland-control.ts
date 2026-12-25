/**
 Control-socket helpers for the nested Wayland compositor.
 
 @example
 ```ts
 await expectOkControlCommand({ socketPath: '/tmp/nws.sock', command: 'ping' });
 ```
 */

import { once, } from 'node:events';
import { constants, } from 'node:fs';
import { access, } from 'node:fs/promises';
import {
  createConnection,
  type Socket,
} from 'node:net';
import type { ChildProcess, } from 'node:child_process';
import { setTimeout as wait, } from 'node:timers/promises';

import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';

import { isMissingPathError, } from './stage.js';
import {
  controlResponseDeadlineMs,
  pollIntervalMs,
} from './wayland-constants.js';

//region Filesystem preconditions

/**
 Asserts that a required executable or directory is accessible before spawning.
 
 @param path - Filesystem path that must exist and be executable or searchable.
 
 @param label - Human-readable name for error messages.
 
 @throws Error when path is absent or not accessible.
 
 @example
 ```ts
 await assertPathAccessible({ path: '/tmp', label: 'temp directory' });
 ```
 */
export async function assertPathAccessible(
  {
    path,
    label,
  }: {
    readonly label: string;
    readonly path: string;
  },
): Promise<void> {
  try {
    await access(
      path,
      constants.X_OK,
    );
  }
  catch (error: unknown) {
    throw new Error(
      `${label} is missing or not accessible at ${path}`,
      { cause: error, },
    );
  }
}

/**
 Waits until a filesystem path exists.
 
 @param deadlineMs - Maximum wait before failing.
 
 @param path - Path expected to appear.
 
 @example
 ```ts
 await waitForPath({ path: '/tmp/socket', deadlineMs: 1000 });
 ```
 */
export async function waitForPath(
  {
    deadlineMs,
    path,
  }: {
    readonly deadlineMs: number;
    readonly path: string;
  },
): Promise<void> {
  /**
   Absolute timestamp when waiting must fail.
   */
  const deadline = Date.now() + deadlineMs;

  while (Date.now() < deadline) {
    try {
      // oxlint-disable-next-line eslint/no-await-in-loop -- sequential polling must probe latest filesystem state before sleeping.
      await access(path,);
      return;
    }
    catch (error: unknown) {
      if (!isMissingPathError({ error, },)) {
        throw new Error(
          `Waiting for ${path} failed before it appeared: ${String(error,)}`,
          { cause: error, },
        );
      }

      // oxlint-disable-next-line eslint/no-await-in-loop -- sequential polling must delay between filesystem probes.
      await wait(pollIntervalMs,);
    }
  }

  throw new Error(`Timed out waiting for ${path} after ${String(deadlineMs,)}ms`,
  );
}

//endregion Filesystem preconditions

//region Control socket protocol

/**
 Parses first socket response payload as a UTF-8 string.
 
 @param value - First payload emitted by the control socket.
 
 @returns Response line text.
 
 @throws Error when socket yielded an unexpected payload type.
 
 @example
 ```ts
 parseSocketResponse({ value: 'ok' });
 ```
 */
function parseSocketResponse({ value, }: { readonly value: unknown; },): string {
  if ((typeof value) !== 'string')
    throw new Error('Nested Wayland control socket returned a non-string response.',);

  return value.trim();
}

/**
 Makes a failed write leave a control socket open to be read, and keeps why writes failed.

 Node destroys a socket at its first failed write and drops what the kernel still holds unread, so a response the server
 had already sent is lost with it. With this, reading the response decides what came of the command. Only single-chunk
 writes are taken over, which is what one command written to a connected socket is.

 @param client - socket whose writes are taken over

 @returns failures of its writes, filled as they come, in their order

 @mutates client - replaces its `_write`, the step a stream writes one chunk with

 @example
 ```ts
 const writeFailures = keepReadingAfterAFailedWrite({ client: createConnection(socketPath), });
 ```
 */
function keepReadingAfterAFailedWrite({ client, }: { readonly client: Socket; },): readonly Error[] {
  /**
   Failures of writes on the socket, in the order they came.
   */
  const writeFailures: Error[] = [];
  /**
   The socket's own way of writing one chunk.
   */
  const writeAsASocketDoes = client
    ._write
    .bind(client,);
  client._write = function writeWithoutEndingTheSocket(
    chunk: unknown,
    encoding: BufferEncoding,
    // oxlint-disable-next-line promise/prefer-await-to-callbacks -- Node's stream contract: `_write` reports by calling this; see doc/lint/prefer-await-to-callbacks-stream-write.md
    callback: (failure?: Error) => void,
  ): void {
    writeAsASocketDoes(
      chunk,
      encoding,
      function keepWriteFailure(failure?: unknown,): void {
        if (Error.isError(failure,))
          writeFailures.push(failure,);
        // The stream is told the chunk was written: a failure given to it would destroy the socket.
        // oxlint-disable-next-line promise/prefer-await-to-callbacks -- Node's stream contract: `_write` reports by calling this; see doc/lint/prefer-await-to-callbacks-stream-write.md
        callback();
      },
    );
  };
  return writeFailures;
}

/**
 Sends one command to the nested compositor control socket.

 A response line the server sent counts even when writing the command then fails.
 
 @param command - Newline-free control protocol command.
 
 @param socketPath - Unix socket exposed by nested Wayland session.
 
 @returns Single response line from the compositor.
 
 @example
 ```ts
 await sendControlCommand({ socketPath: '/tmp/nws.sock', command: 'ping' });
 ```
 */
export async function sendControlCommand(
  {
    command,
    socketPath,
  }: {
    readonly command: string;
    readonly socketPath: string;
  },
): Promise<string> {
  /**
   Connected Unix socket client for one control command.
   */
  const client = createConnection(socketPath,);
  client.setEncoding('utf8',);
  /**
   Why writes of the command failed, none while they succeed.
   */
  const writeFailures = keepReadingAfterAFailedWrite({ client, },);
  client.on(
    'error',
    function handleLateSocketError(): void {
      client.destroy();
    },
  );

  /**
   Abort signal bounding connect and response waits.
   */
  const signal = AbortSignal.timeout(controlResponseDeadlineMs,);
  /**
   Destroys the client when the control response deadline elapses.
   */
  function destroyClientOnDeadline(): void {
    client.destroy(new Error('Control response deadline elapsed.',),);
  }
  signal.addEventListener(
    'abort',
    destroyClientOnDeadline,
    { once: true, },
  );
  /**
   Cleanup guard releasing the deadline listener when the request settles.
   */
  await using _deadlineGuard = {
    [Symbol.asyncDispose](): Promise<void> {
      signal.removeEventListener(
        'abort',
        destroyClientOnDeadline,
      );
      return Promise.resolve();
    },
  };

  try {
    await once(
      client,
      'connect',
      { signal, },
    );
    client.write(`${command}\n`,);

    /**
     Accumulated bytes of the line-oriented control protocol response.
     */
    const response = { text: '', };
    for await (const chunk of client.iterator({ destroyOnReturn: false, },)) {
      response.text += String(chunk,);
      if (response.text
        .includes('\n',)) {
        client.end();
        return parseSocketResponse({ value: response.text, },);
      }
    }
    /**
     The first failed write, which says why no response could come when there was one.
     */
    const [writeFailure,] = writeFailures;
    throw new Error(
      'Control socket closed before sending a response line.',
      { cause: writeFailure, },
    );
  }
  catch (error: unknown) {
    client.destroy();
    throw new Error(
      `Timed out or failed while sending control command: ${command}`,
      { cause: error, },
    );
  }
}

/**
 Sends a control command and requires an `ok` response.
 
 @param command - Control protocol command.
 
 @param socketPath - Unix socket exposed by nested Wayland session.
 
 @example
 ```ts
 await expectOkControlCommand({ socketPath: '/tmp/nws.sock', command: 'ping' });
 ```
 */
export async function expectOkControlCommand(
  {
    command,
    socketPath,
  }: {
    readonly command: string;
    readonly socketPath: string;
  },
): Promise<void> {
  /**
   Response returned by the compositor.
   */
  const response = await sendControlCommand({
    command,
    socketPath,
  },);

  if (!response.startsWith('ok',))
    throw new Error(`Control command failed: ${command}: ${response}`,
    );
}

//endregion Control socket protocol

/**
 Whether the compositor's answer to `windows` lists a window. It answers `ok 0` for none and `ok <number> <windows>`
 for some (`format_records` in `package/nested-wayland-session/cli/src/wire_text.rs`), and lists a window only once
 its client drew a picture into it.
 
 @param reply - The answer line.
 
 @returns Whether a window is listed.
 
 @example
 ```ts
 listsAWindow({ reply: 'ok 0' }); // false
 ```
 */
export function listsAWindow({ reply, }: { readonly reply: string; },): boolean {
  return reply.startsWith('ok ',) && (reply !== 'ok 0');
}

/**
 Waits until the compositor lists a window of the app it hosts. An app that no longer opens a window can still run and
 report its state, so the state alone would not say so.
 
 @param child - Nested compositor process, whose end ends the wait.
 
 @param socketPath - Compositor control socket path.
 
 @param deadlineMs - Maximum wait before failing.
 
 @throws Error when the compositor ends first or no window is listed within the deadline.
 
 @example
 ```ts
 await waitForListedWindow({ child, socketPath: '/tmp/nws.sock', deadlineMs: 60_000 });
 ```
 */
export async function waitForListedWindow(
  {
    child,
    socketPath,
    deadlineMs,
  }: {
    readonly child: ForeignBorrowed<Pick<ChildProcess, 'exitCode' | 'signalCode'>>;
    readonly socketPath: string;
    readonly deadlineMs: number;
  },
): Promise<void> {
  /**
   Absolute timestamp when waiting must fail.
   */
  const deadline = Date.now() + deadlineMs;
  while (Date.now() < deadline) {
    if ((child.exitCode !== null) || (child.signalCode !== null))
      throw new Error('The nested compositor ended before the app opened a window.',);
    // oxlint-disable-next-line eslint/no-await-in-loop -- each look waits for the compositor's answer before the next.
    if (listsAWindow({ reply: await sendControlCommand({
      command: 'windows',
      socketPath,
    },), },))
      return;
    // oxlint-disable-next-line eslint/no-await-in-loop -- the pause between two looks.
    await wait(pollIntervalMs,);
  }
  throw new Error(`The app opened no window within ${String(deadlineMs,)}ms.`,);
}
