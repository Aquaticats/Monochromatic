/**
 The Hyper-V relay's own program: an operating-system-chosen loopback port,
 stopping on a failed start, a bounded guest connect, concurrent connections,
 surviving a failed accept, closing a silent connection and closing one above
 its bound, and the first line that names its port and host process.

 @module
 */

import {
  spawn,
} from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  createServer,
  type Socket,
} from 'node:net';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  scratchRoot,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  guestSshOptions,
  NO_RELAY_LISTENING,
  parseRelayListening,
  relayScript,
  RELAY_GUEST_CONNECT_TIMEOUT_MILLISECONDS,
} from '../../../dist/final/node/index.mjs';

/**
 Test-only connection idle bound, far below the program's default.
 */
const TEST_CONNECTION_IDLE_MILLISECONDS = 500;

/**
 Test-only connection bound, far below the program's default.
 */
const TEST_MAX_CONNECTIONS = 2;

/**
 Open-file limit the failed-accept case gives its pwsh process.
 */
const TEST_NOFILE_LIMIT = 256;

/**
 Deadline for one pwsh case.
 */
const PWSH_CASE_TIMEOUT_MILLISECONDS = 30_000;

/**
 Text the failed-accept harness prints when the relay recovered.
 */
const FAILED_ACCEPT_OK = 'FAILED_ACCEPT_OK';

/**
 Text the silent-connection harness prints when the relay closed it.
 */
const SILENT_CLOSED = 'SILENT_CLOSED';

/**
 Text the connection-bound harness prints when the extra connection was closed.
 */
const MAX_CONNECTIONS_OK = 'MAX_CONNECTIONS_OK';

/**
 Test harness compiled beside the relay C# text.
 */
const RELAY_TEST_HARNESS = await readFile(
  new URL('./fixture.relay-test-harness.cs', import.meta.url,),
  'utf8',
);

/**
 Reads the C# relay source out of the PowerShell program.

 @param script - PowerShell relay script

 @returns C# source text
 */
function relaySource(script: string,): string {
  /**
   Marker before the base64 payload.
   */
  const marker = "FromBase64String('";
  /**
   Start of the payload.
   */
  const from = script.indexOf(marker,) + marker.length;
  /**
   End of the payload.
   */
  const to = script.indexOf("')", from,);
  return Buffer.from(
    script.slice(from, to,),
    'base64',
  )
    .toString('utf8',);
}

/**
 Quotes one word for PowerShell.

 @param word - text to quote

 @returns single-quoted PowerShell text
 */
function powerShellQuoted(word: string,): string {
  return `'${word.replaceAll("'", "''",)}'`;
}

/**
 Builds the PowerShell wrapper that compiles the relay C# text and the harness
 and calls one harness method.

 @param csharp - relay C# text

 @param call - harness call line

 @returns PowerShell script text
 */
function harnessScript(csharp: string, call: string,): string {
  /**
   C# source carried in base64 through the PowerShell command line.
   */
  const sourceBase64 = Buffer.from(csharp, 'utf8',)
    .toString('base64',);
  return [
    "$ErrorActionPreference = 'Stop'",
    `$mvmSource = [System.Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('${sourceBase64}'))`,
    'Add-Type -TypeDefinition $mvmSource',
    call,
    '',
  ]
    .join('\n',);
}

/**
 One guest listener the relay forwards to; it writes a greeting when given one.

 @param greeting - bytes written on each accepted connection, or omitted to stay silent

 @returns port and close operation
 */
async function startGuestListener({ greeting, }: {
  readonly greeting?: string;
},): Promise<{
  readonly close: () => Promise<void>;
  readonly port: number;
}> {
  /**
   Accepted sockets, closed before the listener ends.
   */
  const sockets = new Set<Socket>();
  /**
   Listener the relay connects to as its guest.
   */
  const server = createServer(function connected(socket: Socket,): void {
    sockets.add(socket,);
    socket.once('close', function closed(): void {
      sockets.delete(socket,);
    },);
    if (greeting !== undefined)
      socket.write(greeting,);
  },);
  await new Promise<void>(function listening(resolve, reject,): void {
    server.once('error', reject,);
    server.listen(
      0,
      '127.0.0.1',
      function ready(): void {
        resolve();
      },
    );
  },);
  /**
   Bound address of the listener.
   */
  const address = server.address();
  if ((address === null) || (typeof address === 'string'))
    throw new Error('guest test listener has no port',);
  return {
    close: async function close(): Promise<void> {
      for (const socket of sockets)
        socket.destroy();
      await new Promise<void>(function closed(resolve,): void {
        server.close(function done(): void {
          resolve();
        },);
      },);
    },
    port: address.port,
  };
}

/**
 Runs one PowerShell harness case in a disposable home under the case folder.

 @param folder - case folder

 @param nofileLimit - open-file limit for the pwsh process, when any

 @param script - PowerShell script text

 @returns exit status and both output streams
 */
async function runPowerShellCase({ folder, nofileLimit, script, }: {
  readonly folder: string;
  readonly nofileLimit?: number;
  readonly script: string;
},): Promise<{
  readonly status: number | null;
  readonly stderr: string;
  readonly stdout: string;
}> {
  /**
   File the PowerShell host runs.
   */
  const scriptPath = join(folder, 'case.ps1',);
  /**
   Disposable home folders for the PowerShell host.
   */
  const home = join(folder, 'home',);
  const config = join(folder, 'config',);
  const cache = join(folder, 'cache',);
  const data = join(folder, 'data',);
  await Promise.all([
    mkdir(home, { recursive: true, },),
    mkdir(config, { recursive: true, },),
    mkdir(cache, { recursive: true, },),
    mkdir(data, { recursive: true, },),
  ],);
  await writeFile(scriptPath, script, 'utf8',);
  /**
   Environment the host runs with, with no session bus.
   */
  const env: NodeJS.ProcessEnv = {
    ...process.env,
    HOME: home,
    XDG_CACHE_HOME: cache,
    XDG_CONFIG_HOME: config,
    XDG_DATA_HOME: data,
  };
  Reflect.deleteProperty(env, 'DBUS_SESSION_BUS_ADDRESS',);
  /**
   Program and words that start the host.
   */
  const program = (nofileLimit === undefined) ? 'pwsh' : 'prlimit';
  /**
   Arguments of the host start.
   */
  const args = (nofileLimit === undefined)
    ? ['-NoLogo', '-NoProfile', '-NonInteractive', '-File', scriptPath,]
    : [
      `--nofile=${String(nofileLimit,)}`,
      '--',
      'pwsh',
      '-NoLogo',
      '-NoProfile',
      '-NonInteractive',
      '-File',
      scriptPath,
    ];
  /**
   Started PowerShell host.
   */
  const child = spawn(program, args, {
    cwd: folder,
    env,
    stdio: ['ignore', 'pipe', 'pipe',],
  },);
  /**
   Standard output text.
   */
  let stdout = '';
  /**
   Standard error text.
   */
  let stderr = '';
  if ((child.stdout === null) || (child.stderr === null))
    throw new Error('pwsh case has no pipes for its streams',);
  child.stdout.on('data', function got(chunk: Buffer,): void {
    stdout += chunk.toString('utf8',);
  },);
  child.stderr.on('data', function got(chunk: Buffer,): void {
    stderr += chunk.toString('utf8',);
  },);
  return await new Promise(function ended(resolve, reject,): void {
    /**
     Timer that ends a host past its deadline.
     */
    const timer = setTimeout(function expired(): void {
      child.kill('SIGKILL',);
      reject(new Error(`pwsh case ran past ${String(PWSH_CASE_TIMEOUT_MILLISECONDS,)} ms`,),);
    }, PWSH_CASE_TIMEOUT_MILLISECONDS,);
    child.once('error', function failed(error: Error,): void {
      clearTimeout(timer,);
      reject(error,);
    },);
    child.once('close', function closed(status: number | null,): void {
      clearTimeout(timer,);
      resolve({
        status,
        stderr,
        stdout,
      },);
    },);
  },);
}

/**
 Formats one case answer with both streams for an assertion message.

 @param answer - case answer

 @returns text naming status and both streams
 */
function answerText(answer: {
  readonly status: number | null;
  readonly stderr: string;
  readonly stdout: string;
},): string {
  return `status ${String(answer.status)}\nstdout:\n${answer.stdout}\nstderr:\n${answer.stderr}`;
}

await describe({
  name: '',
  children: [
    it({
      name: 'relayScript listens on port zero and stops on a failed start',
      fn: async () => {
        const script = relayScript({ guestAddress: '172.25.208.250', },);
        expect(script,).toContain("$ErrorActionPreference = 'Stop'",);
        const source = relaySource(script,);
        expect(source,).toContain('System.Net.IPAddress.Loopback, 0',);
        expect(source,).toContain('RELAY_LISTENING',);
      },
    },),
    it({
      name: 'relayScript bounds every guest connect and serves connections on their own task',
      fn: async () => {
        const script = relayScript({ guestAddress: '172.25.208.250', },);
        const source = relaySource(script,);
        expect(source,).toContain('ConnectAsync(',);
        expect(source,).toContain(String(RELAY_GUEST_CONNECT_TIMEOUT_MILLISECONDS,),);
        expect(source,).toContain('Task.Run(',);
        expect(source,).toContain('listener.Pending()',);
        expect(source,).toContain('Poll(0',);
      },
    },),
    it({
      name: 'relay survives an accept that fails because no descriptor is free',
      skip: process.platform !== 'linux',
      fn: async () => {
        const folder = await mkdtemp(join(scratchRoot(), 'mvm-relay-accept-',),);
        const guest = await startGuestListener({ greeting: 'guest-banner\n', },);
        try {
          const script = relayScript({
            guestAddress: '127.0.0.1',
          },);
          const csharp = `${relaySource(script,)}\n${RELAY_TEST_HARNESS}`;
          const fillerPath = join(folder, 'filler.bin',);
          const ran = await runPowerShellCase({
            folder,
            nofileLimit: TEST_NOFILE_LIMIT,
            script: harnessScript(
              csharp,
              `[MvmRelayTest]::RunFailedAccept('127.0.0.1', ${String(guest.port,)}, ${powerShellQuoted(fillerPath,)})`,
            ),
          },);
          expect(answerText(ran,),).toContain(FAILED_ACCEPT_OK,);
          expect(ran.status,).toBe(0,);
        }
        finally {
          await guest.close();
          await rm(folder, { force: true, recursive: true, },);
        }
      },
    },),
    it({
      name: 'relay closes a connection whose two ends send nothing',
      fn: async () => {
        const folder = await mkdtemp(join(scratchRoot(), 'mvm-relay-silent-',),);
        const guest = await startGuestListener({},);
        try {
          const options = {
            connectionIdleMilliseconds: TEST_CONNECTION_IDLE_MILLISECONDS,
            guestAddress: '127.0.0.1',
          };
          const script = relayScript(options,);
          const csharp = `${relaySource(script,)}\n${RELAY_TEST_HARNESS}`;
          const ran = await runPowerShellCase({
            folder,
            script: harnessScript(
              csharp,
              `[MvmRelayTest]::RunSilentConnection('127.0.0.1', ${String(guest.port,)})`,
            ),
          },);
          expect(answerText(ran,),).toContain(SILENT_CLOSED,);
          expect(ran.status,).toBe(0,);
        }
        finally {
          await guest.close();
          await rm(folder, { force: true, recursive: true, },);
        }
      },
    },),
    it({
      name: 'relay closes a connection above its connection bound at once',
      fn: async () => {
        const folder = await mkdtemp(join(scratchRoot(), 'mvm-relay-bound-',),);
        const guest = await startGuestListener({ greeting: 'g', },);
        try {
          const options = {
            guestAddress: '127.0.0.1',
            maxConnections: TEST_MAX_CONNECTIONS,
          };
          const script = relayScript(options,);
          const csharp = `${relaySource(script,)}\n${RELAY_TEST_HARNESS}`;
          const ran = await runPowerShellCase({
            folder,
            script: harnessScript(
              csharp,
              `[MvmRelayTest]::RunMaxConnections('127.0.0.1', ${String(guest.port,)}, ${String(TEST_MAX_CONNECTIONS,)})`,
            ),
          },);
          expect(answerText(ran,),).toContain(MAX_CONNECTIONS_OK,);
          expect(ran.status,).toBe(0,);
        }
        finally {
          await guest.close();
          await rm(folder, { force: true, recursive: true, },);
        }
      },
    },),
    it({
      name: 'guest ssh sends keepalives so a quiet live connection keeps bytes flowing',
      fn: async () => {
        const options = guestSshOptions({ alias: 'a-host', port: 51234, },);
        expect(options,).toContain('ServerAliveInterval=5',);
        expect(options,).toContain('ServerAliveCountMax=3',);
      },
    },),
    it({
      name: 'parseRelayListening reads the port and process among other output',
      fn: async () => {
        expect(parseRelayListening('noise\nRELAY_LISTENING 43210 9876\n',),).toEqual({
          pid: 9_876,
          port: 43_210,
        },);
        expect(parseRelayListening('RELAY_LISTENING 43210',),).toBe(NO_RELAY_LISTENING,);
        expect(parseRelayListening('',),).toBe(NO_RELAY_LISTENING,);
      },
    },),
  ],
},);
