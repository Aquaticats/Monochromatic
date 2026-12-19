/**
 Ends the per-worktree file-enforcer server a check started in the checks worktree before that worktree is removed: the server
 holds the worktree open until its 120 s idle exit, so the landing asks it to shut down over its own socket first, as the server
 protocol describes.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  access,
  realpath,
  stat,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  isAbsolute,
  join,
} from 'node:path';
import { env, } from 'node:process';
import { setTimeout as wait, } from 'node:timers/promises';
import {
  openJsonLineConnection,
} from './a-json-line-connection-to-a-unix-socket.ts';
import { errorCodeOf, } from './error-code-of.ts';
import {
  NO_SUCH_PROGRAM,
  programOnAPath,
} from './program-on-a-path.ts';
import { isRecord, } from './read-pi-fields.ts';
import type { RunCommand, } from './run-command.ts';

/**
 The protocol version of the file-enforcer server, from `package/file-enforcer/core-rust/src/rpc_protocol.rs`.
 */
const PROTOCOL_VERSION = 1;

/**
 The handshake request id.
 */
const HANDSHAKE_ID = 1;

/**
 The shutdown request id.
 */
const SHUTDOWN_ID = 2;

/**
 The socket path limit in bytes, from the file-enforcer README, `MAX_SOCKET_PATH_BYTES` in its runtime_dir.rs.
 */
const SOCKET_PATH_LIMIT_BYTES = 100;

/**
 How long one handshake or shutdown response may take. The server's own loop polls its socket every 20 ms (`server.rs`), and its
 README measured an idle server using 0.00 to 0.01 s of CPU with no client, so this is a bound for a server that stopped answering
 rather than a measurement.
 */
const SOCKET_REQUEST_MILLISECONDS = 10_000;

/**
 How often the socket's disappearance is looked for after the shutdown response.
 */
const SOCKET_GONE_POLL_MILLISECONDS = 20;

/**
 The marker before the version in the CLI's `--version` line, from `package/file-enforcer/cli/src/commands.rs`.
 */
const VERSION_MARKER = 'file-enforcer ';

/**
 The characters a version string holds.
 */
const VERSION_CHARACTERS = '0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz.+-';

/**
 The folder under the runtime directory that holds the per-worktree sockets.
 */
const RUNTIME_DIRECTORY_NAME = 'file-enforcer';

/**
 The fallback folder parts under the cache directory when `XDG_RUNTIME_DIR` is unusable.
 */
const FALLBACK_RUNTIME_PARTS = [
  'file-enforcer',
  'run',
];

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 The mode bits that give group or other access, which the server's runtime_dir.rs refuses in its runtime directory.
 */
const GROUP_AND_OTHER_ACCESS_BITS = 0o077;

/**
 Says whether a folder is an owner-only directory, as the server's runtime_dir.rs accepts it.

 @param path - the folder to look at

 @returns whether it is a directory this user owns with no group or other access

 @example
 ```ts
 const usable = await ownerOnlyDirectory('/run/user/1000',);
 ```
 */
async function ownerOnlyDirectory(path: string,): Promise<boolean> {
  try {
    /**
     What the path is.
     */
    const info = await stat(path,);
    /**
     The account's own user number.
     */
    const uid = process.getuid?.();
    return (info.isDirectory())
      && (uid !== undefined)
      && (info.uid === uid)
      && ((info.mode & GROUP_AND_OTHER_ACCESS_BITS) === 0);
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return false;
    }
    throw error;
  }
}

/**
 Reads the runtime directory the file-enforcer server binds its socket in.

 @returns the directory holding the worktree's socket

 @example
 ```ts
 const directory = await fileEnforcerRuntimeDirectory();
 ```
 */
async function fileEnforcerRuntimeDirectory(): Promise<string> {
  /**
   The directory the session names, when it names an owner-only one.
   */
  const named = env.XDG_RUNTIME_DIR;
  /**
   The runtime directory the session named, or empty text.
   */
  const namedRuntime = named ?? '';
  /**
   Whether the session named a directory.
   */
  const namedIsSet = namedRuntime !== '';
  /**
   Whether the named directory is absolute.
   */
  const namedIsAbsolute = namedIsSet && isAbsolute(namedRuntime,);
  /**
   Whether the named directory is an owner-only directory the server can use.
   */
  const namedIsUsable = namedIsAbsolute && await ownerOnlyDirectory(namedRuntime,);
  if (namedIsUsable) {
    return join(
      namedRuntime,
      RUNTIME_DIRECTORY_NAME,
    );
  }
  /**
   The cache directory the fallback uses, as `directories::BaseDirs` reads it.
   */
  const namedCache = env.XDG_CACHE_HOME;
  /**
   Whether the session named an absolute cache directory.
   */
  const cacheIsNamed = (namedCache !== undefined) && (namedCache !== '')
    && isAbsolute(namedCache,);
  /**
   The cache base directory.
   */
  const cacheBase = cacheIsNamed
    ? namedCache
    : join(
      env.HOME ?? homedir(),
      '.cache',
    );
  return join(
    cacheBase,
    ...FALLBACK_RUNTIME_PARTS,
  );
}

/**
 Reads the socket path the file-enforcer server of a worktree listens on.

 @param worktree - the worktree root

 @returns the socket path

 @example
 ```ts
 const socket = await fileEnforcerSocketOf({ worktree: '/repo/.claude/worktrees/landing-checks-a', });
 ```
 */
async function fileEnforcerSocketOf({ worktree, }: { readonly worktree: string },): Promise<string> {
  /**
   The canonical worktree root, which the server keys its socket by.
   */
  const canonical = await realpath(worktree,);
  /**
   The first sixteen hexadecimal digits of the root's SHA-256, as `server_key` computes it.
   */
  const key = createHash('sha256',)
    .update(canonical,)
    .digest('hex',)
    .slice(
    0,
    16,
    );
  return join(
    await fileEnforcerRuntimeDirectory(),
    `${key}.sock`,
  );
}

/**
 Finds where a version string begun at one index ends.

 @param output - the text to scan

 @param start - where the version begins

 @returns the index after its last version character

 @example
 ```ts
 const end = versionEndIn({ output: 'file-enforcer 0.1.4-alpha.7"', start: 14, });
 ```
 */
function versionEndIn({
  output,
  start,
}: {
  readonly output: string;
  readonly start: number;
},): number {
  for (let index = start; index < output.length; index += 1) {
    if (!VERSION_CHARACTERS.includes(output.charAt(index,),)) {
      return index;
    }
  }
  return output.length;
}

/**
 Reads the version from the CLI's `--version` line.

 @param output - what the CLI printed

 @returns the version, when the line held one

 @example
 ```ts
 const found = versionIn({ output: '{"message":"file-enforcer 0.1.4-alpha.7"}', });
 ```
 */
function versionIn({ output, }: { readonly output: string },): { readonly version?: string } {
  /**
   Where the marker begins.
   */
  const markerAt = output.indexOf(VERSION_MARKER,);
  if (markerAt === (-1)) {
    return {};
  }
  /**
   Where the version text begins.
   */
  const start = markerAt + VERSION_MARKER.length;
  /**
   Where its characters end.
   */
  const end = versionEndIn({
    output,
    start,
  },);
  if (end === start) {
    return {};
  }
  return { version: output.slice(
    start,
    end,
  ), };
}

/**
 Reads the build identity the running server checks in the handshake.

 @param program - the file-enforcer program path, or no program found
 
 @param worktree - the worktree root the CLI runs in
 
 @param run - how a command is run

 @returns the build identity, or `unknown` when the CLI could not answer its version

 @example
 ```ts
 const buildId = await fileEnforcerBuildIdentity({ program: '/bin/file-enforcer', worktree: '/repo', run, });
 ```
 */
async function fileEnforcerBuildIdentity({
  program,
  worktree,
  run,
}: {
  readonly program: string | typeof NO_SUCH_PROGRAM;
  readonly worktree: string;
  readonly run: RunCommand;
},): Promise<string> {
  if (program === NO_SUCH_PROGRAM) {
    return 'unknown';
  }
  /**
   What `file-enforcer --version` answered.
   */
  const answered = await run({
    command: program,
    words: ['--version',],
    folder: worktree,
    environment: { NODE_OPTIONS: '', },
    timeoutMilliseconds: SOCKET_REQUEST_MILLISECONDS,
  },);
  /**
   The version in its answer.
   */
  const found = versionIn({ output: `${answered.stdout}${answered.stderr}`, });
  if ((answered.status !== 0) || (found.version === undefined)) {
    return 'unknown';
  }
  /**
   The binary's metadata, of the real file whose size and mtime the build identity uses.
   */
  const info = await stat(
    await realpath(program,),
    { bigint: true, },
  );
  return `${found.version}:${String(info.size,)}:${String(info.mtimeNs,)}`;
}

/**
 Waits, bounded, for a socket path to disappear after the server's shutdown response.

 @param socket - the socket path

 @example
 ```ts
 await waitForSocketGone({ socket: '/run/user/1/file-enforcer/abc.sock', });
 ```
 */
async function waitForSocketGone({ socket, }: { readonly socket: string },): Promise<void> {
  /**
   When the wait gives up.
   */
  const deadline = Date.now() + SOCKET_REQUEST_MILLISECONDS;
  /* oxlint-disable eslint/no-await-in-loop -- the socket is read again after a short pause until the server removes it or the
     bound passes. See doc/lint/sequential-awaits.md. */
  for (;;) {
    try {
      await access(socket,);
    }
    catch (error) {
      if (errorCodeOf(error,) === MISSING_PATH_CODE) {
        return;
      }
      throw error;
    }
    if (Date.now() >= deadline) {
      return;
    }
    await wait(SOCKET_GONE_POLL_MILLISECONDS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

/**
 Asks the worktree's file-enforcer server to shut down over its socket, if one is listening there.

 @param worktree - the worktree whose server is asked
 
 @param run - how a command is run

 @example
 ```ts
 await shutdownFileEnforcerServerOf({ worktree: '/repo/.claude/worktrees/landing-checks-a', run, });
 ```
 */
export async function shutdownFileEnforcerServerOf({
  worktree,
  run,
}: {
  readonly worktree: string;
  readonly run: RunCommand;
},): Promise<void> {
  /**
   The socket path the server would bind for this worktree.
   */
  const socket = await fileEnforcerSocketOf({ worktree, },);
  if (socket.length > SOCKET_PATH_LIMIT_BYTES) {
    return;
  }
  try {
    await access(socket,);
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return;
    }
    throw error;
  }
  /**
   The file-enforcer program on the session's search path.
   */
  const program = await programOnAPath({
    name: 'file-enforcer',
    path: env.PATH ?? '',
    folder: worktree,
  },);
  /**
   The build identity the server checks in the handshake.
   */
  const buildId = await fileEnforcerBuildIdentity({
    program,
    worktree,
    run,
  },);
  /**
   The canonical worktree root and its metadata, as `worktree_identity` sends them.
   */
  const canonical = await realpath(worktree,);
  /**
   The worktree root's metadata.
   */
  const info = await stat(
    canonical,
    { bigint: true, },
  );
  /**
   The connection to the server.
   */
  const connection = await openJsonLineConnection({
    path: socket,
    timeoutMilliseconds: SOCKET_REQUEST_MILLISECONDS,
  },);
  try {
    /**
     The handshake response.
     */
    const handshake = await connection.request({
      id: HANDSHAKE_ID,
      method: 'handshake',
      params: {
        protocolVersion: PROTOCOL_VERSION,
        buildId,
        worktree: {
          path: canonical,
          dev: Number(info.dev,),
          ino: Number(info.ino,),
        },
      },
    },);
    if (!isRecord(handshake.error,)) {
      await connection.request({
        id: SHUTDOWN_ID,
        method: 'shutdown',
        params: null,
      },);
    }
  }
  catch (error) {
    connection.close();
    throw error;
  }
  connection.close();
  // A handshake mismatch makes the server drain and exit itself, so no shutdown request is sent after this answer.
  await waitForSocketGone({ socket, },);
}
