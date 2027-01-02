/**
 Ends the account's server through the shared first message, or refuses words that
 have no meaning for the command.

 @module
 */

import { createHash, } from 'node:crypto';
import { createConnection, } from 'node:net';
import { isAbsolute, join, } from 'node:path';

/**
 One line printed when the server accepted the end and will end.
 */
export const SHUTDOWN_ENDS_LINE: string =
  'mvm: the server ends: it takes no new command and waits for any command it is running to finish';

/**
 One line printed when no server is running and the command succeeded.
 */
export const SHUTDOWN_NO_SERVER_LINE: string = 'mvm: no server is running for this account';

/**
 The sentence refusing `--backend` beside `shutdown`.
 */
export const SHUTDOWN_BACKEND_REFUSAL: string =
  '--backend has no meaning for shutdown: shutdown ends the server of this account, which serves every backend';

/**
 The sentence refusing `--host` beside `shutdown`.
 */
export const SHUTDOWN_HOST_REFUSAL: string =
  '--host has no meaning for shutdown: shutdown ends the server of this account, which belongs to this login';

/**
 How long connecting and reading the answer may take in milliseconds.
 */
const SHUTDOWN_WAIT_MS = 10_000;

/**
 The program name folded into the account server's address.
 */
const SERVER_PROGRAM_NAME = 'mvm';

/**
 The protocol number the shared first message carries.
 */
const SERVER_PROTOCOL = 1;

/**
 The identity bytes this client sends; a server of another build answers `give-way`
 and still ends after its work.
 */
const CLIENT_IDENTITY = 'typescript-shutdown';

/**
 What one shutdown run writes on the two streams and its exit status.
 */
export type ShutdownAnswer = {
  readonly exitCode: number;
  readonly stderr: string;
  readonly stdout: string;
};

/**
 A message of fields read from a socket, or `undefined` while its bytes are short.
 */
function fieldsOf({ buffer, }: { readonly buffer: Buffer; }): readonly Buffer[] | undefined {
  if (buffer.length < 4)
    return undefined;
  const count = buffer.readUInt32LE(0,);
  const fields: Buffer[] = [];
  let at = 4;
  for (let index = 0; index < count; index += 1) {
    if (buffer.length < at + 4)
      return undefined;
    const length = buffer.readUInt32LE(at,);
    at += 4;
    if (buffer.length < at + length)
      return undefined;
    fields.push(buffer.subarray(at, at + length,),);
    at += length;
  }
  return fields;
}

/**
 One message of fields in the connection library's framing: a field count, then a
 length and bytes for each field, all little-endian 32-bit unsigned numbers.
 */
function encodeMessage({ fields, }: { readonly fields: readonly string[]; }): Buffer {
  const parts: Buffer[] = [];
  const count = Buffer.alloc(4,);
  count.writeUInt32LE(fields.length, 0,);
  parts.push(count,);
  for (const field of fields) {
    const bytes = Buffer.from(field,);
    const length = Buffer.alloc(4,);
    length.writeUInt32LE(bytes.length, 0,);
    parts.push(length, bytes,);
  }
  return Buffer.concat(parts,);
}

/**
 The socket address of the account server in one runtime folder, built as the
 connection library builds it
 (`package/connection-between-a-client-and-its-server/core-rust/src/connection_address_on_unix.rs`).
 */
function serverAddressOf({ folder, }: { readonly folder: string; }): string {
  const hash = createHash('sha256',)
    .update(SERVER_PROGRAM_NAME,)
    .update(Buffer.from([0,],),)
    .update(folder,)
    .digest('hex',);
  if (process.platform === 'linux')
    return `\u0000monochromatic-${hash}`;
  return join(folder, `m-${hash.slice(0, 32,)}.sock`,);
}

/**
 The runtime folder this login keeps its sockets in, or `undefined` when none can
 be named.
 */
function runtimeFolderOf({ env, }: { readonly env: Readonly<Record<string, string | undefined>>; }): string | undefined {
  const named = env.XDG_RUNTIME_DIR;
  if (named !== undefined && isAbsolute(named,))
    return named;
  if (process.platform === 'linux')
    return undefined;
  const home = env.HOME;
  if (home === undefined || home === '')
    return undefined;
  return join(home, 'Library', 'Caches', 'monochromatic-connection',);
}

/**
 One failed connect or answer, with whether it means no server answered at all.
 */
class NoServerError extends Error {}

/**
 Connect to `path`, send the shared request to end, and answer the server's fields.
 */
async function askToEnd({ path, }: { readonly path: string; }): Promise<readonly Buffer[]> {
  return await new Promise<readonly Buffer[]>((resolve, reject,) => {
    const socket = createConnection({ path, },);
    let buffer = Buffer.alloc(0,);
    let settled = false;
    const finish = ({
      failure,
      fields,
    }: {
      readonly failure?: Error;
      readonly fields?: readonly Buffer[];
    },): void => {
      if (settled)
        return;
      settled = true;
      socket.destroy();
      if (failure !== undefined)
        reject(failure,);
      else
        resolve(fields ?? [],);
    };
    socket.setTimeout(SHUTDOWN_WAIT_MS, () => {
      finish({ failure: new Error(`the server gave no answer within ${SHUTDOWN_WAIT_MS} ms`,), },);
    },);
    socket.on('connect', () => {
      socket.write(encodeMessage({
        fields: ['ask-to-end', String(SERVER_PROTOCOL,), CLIENT_IDENTITY,],
      },),);
    },);
    socket.on('data', (chunk: Buffer) => {
      buffer = Buffer.concat([buffer, chunk,],);
      const fields = fieldsOf({ buffer, },);
      if (fields !== undefined)
        finish({ fields, },);
    },);
    socket.on('error', (error: NodeJS.ErrnoException) => {
      if (error.code === 'ECONNREFUSED' || error.code === 'ENOENT' || error.code === 'ENOTSOCK')
        reject(new NoServerError(error.message,),);
      else
        reject(error,);
    },);
    socket.on('close', () => {
      if (!settled)
        finish({ failure: new NoServerError('the connection closed before an answer',), },);
    },);
  },);
}

/**
 Check the raw words before the `--` boundary for a backend or host word that has
 no meaning for `shutdown`.

 @param rawArgs - the caller's words after the program name
 @param boundary - index where `--` starts, or the end of the words

 @returns the refusal sentence, or `undefined` when none applies

 @example
 ```ts
 refusalOfGlobalWords({ rawArgs: ['--backend', 'gcloud', 'shutdown'], boundary: 3 });
 ```
 */
export function refusalOfGlobalWords({
  rawArgs,
  boundary,
}: {
  readonly rawArgs: readonly string[];
  readonly boundary: number;
},): string | undefined {
  for (const word of rawArgs.slice(0, boundary,)) {
    if (word === '--backend' || word.startsWith('--backend=',))
      return SHUTDOWN_BACKEND_REFUSAL;
    if (word === '--host' || word.startsWith('--host=',))
      return SHUTDOWN_HOST_REFUSAL;
  }
  return undefined;
}

/**
 Ask the account's server to end, and say in one line that it ends or that none runs.

 @param env - the caller's environment, where this login's runtime folder is read

 @returns the lines for both streams and the exit status

 @example
 ```ts
 const answer = await runShutdown({ env: process.env });
 ```
 */
export async function runShutdown({
  env,
}: {
  readonly env: Readonly<Record<string, string | undefined>>;
},): Promise<ShutdownAnswer> {
  const folder = runtimeFolderOf({ env, },);
  if (folder === undefined) {
    return {
      exitCode: 0,
      stderr: '',
      stdout: `${SHUTDOWN_NO_SERVER_LINE}\n`,
    };
  }
  const path = serverAddressOf({ folder, },);
  let fields: readonly Buffer[];
  try {
    fields = await askToEnd({ path, },);
  }
  catch (error: unknown) {
    if (error instanceof NoServerError) {
      return {
        exitCode: 0,
        stderr: '',
        stdout: `${SHUTDOWN_NO_SERVER_LINE}\n`,
      };
    }
    const message = error instanceof Error ? error.message : String(error,);
    return {
      exitCode: 1,
      stderr: `mvm: could not ask the server to end: ${message}\n`,
      stdout: '',
    };
  }
  const word = fields[1]?.toString('utf8',);
  if (fields[0]?.toString('utf8',) === 'answer' && (word === 'same' || word === 'give-way')) {
    return {
      exitCode: 0,
      stderr: '',
      stdout: `${SHUTDOWN_ENDS_LINE}\n`,
    };
  }
  const reason = word === 'full' ? 'the server is full' : 'the server did not accept the request';
  return {
    exitCode: 1,
    stderr: `mvm: could not ask the server to end: ${reason}\n`,
    stdout: '',
  };
}
