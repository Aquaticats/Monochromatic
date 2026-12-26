/**
 Running commands in, moving files in and out of, and streaming output from one
 Linux machine on a Hyper-V host, through the PowerShell TCP relay the evidence
 page describes.

 The relay is a PowerShell `TcpClient` loop on the host's loopback, held by a
 live SSH session to the host. The guest's SSH client talks to it through
 `ProxyCommand=ssh -o BatchMode=yes <alias> -W 127.0.0.1:<port>`. While a
 command runs the relay session must stay alive: when it ends in the middle of a
 command this code says so instead of answering a wrong exit code.

 @module
 */

import { spawn as startProcess, } from 'node:child_process';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { wait, } from '@monochromatic-dev/async-time-core/ts';

import type { ExecResult, } from '../../exec.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import { parseToolCommand, } from '../../libvirt-tools.ts';
import {
  hostSshCommand,
} from '../hosts/ssh-command.ts';
import {
  readHostText,
} from '../hosts/host-files.ts';
import type { HostNoteReady, } from '../hosts/host-note.ts';
import {
  HYPER_V_GUEST_SSH_COMMAND_ENV,
  hyperVHostAlias,
  readHyperVNotes,
  runHostPowerShell,
} from './operations.ts';
import { HYPER_V_GUEST_USER, hyperVMachineKeyDir, } from './create.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Milliseconds a machine's first SSH answer is waited for after its create.
 */
export const HYPER_V_SSH_READY_MILLISECONDS = 120_000;

/**
 Milliseconds between two SSH readiness probes.
 */
const SSH_READY_POLL_MILLISECONDS = 1_000;

/**
 Milliseconds one guest command may take, unless the environment names another
 bound.
 */
const DEFAULT_EXEC_DEADLINE_MILLISECONDS = 3_600_000;

/**
 Milliseconds a relay bounds its own connection attempt to the guest: the guest
 may still be booting, and the client waiting on the relay must not hang.
 */
export const RELAY_GUEST_CONNECT_TIMEOUT_MILLISECONDS = 1_500;

/**
 Milliseconds a relay with no connection stays alive before ending itself, so a
 relay left by a died caller does not stand forever.
 */
const RELAY_IDLE_EXIT_MILLISECONDS = 30_000;

/**
 Milliseconds a relay starts within before it is taken as unready.
 */
const RELAY_START_MILLISECONDS = 20_000;

/**
 How many times a relay start is tried before giving up.
 */
const RELAY_START_ATTEMPTS = 3;

//endregion Constants

//region Finding the machine

/**
 One ready note of a machine, found by its name on the one hyper-v host.

 @param args - machine name and optional host alias

 @returns the host alias and the note
 */
export async function readyNoteOf({
  host,
  name,
}: {
  readonly name: string;
  readonly host?: string;
},): Promise<{
  readonly alias: string;
  readonly note: HostNoteReady;
}> {
  /**
   Host alias the machine stands on.
   */
  const alias = await hyperVHostAlias({
    ...(host === undefined ? {} : { host, }),
  },);
  /**
   Notes standing on that host.
   */
  const notes = await readHyperVNotes(alias,);
  /**
   Note of this machine.
   */
  const note = notes.find(function sameName(entry,) {
    return entry.name === name;
  },);
  if (note === undefined) {
    throw new Error(`no Hyper-V machine named ${name} is recorded on host ${alias}: create one with mvm --backend hyper-v create ${name}`,);
  }
  if (note.state !== 'ready') {
    throw new Error(`machine ${name} on host ${alias} has an unfinished create note, so it has no identifier to reach it by yet`,);
  }
  return {
    alias,
    note,
  };
}

/**
 Local private key path of one machine.

 @param name - machine name

 @returns private key path
 */
export function machinePrivateKeyPath(name: string,): string {
  return join(
    hyperVMachineKeyDir(name,),
    'id_ed25519',
  );
}

/**
 Asks the host for the guest's IPv4 address, from Hyper-V's own network adapter
 report or the host's neighbor table by the machine's hardware address.

 @param args - host alias, machine identifier and machine name

 @returns guest IPv4 address
 */
export async function guestAddressOf({
  alias,
  folder,
  name,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly name: string;
},): Promise<string> {
  /**
   Address the create wrote into the attempt folder from the seed it made.
   */
  const text = await readHostText({
    alias,
    os: 'windows',
    path: `${folder}\\guest-ip.txt`,
  },);
  /**
   Trimmed address.
   */
  const address = text.trim();
  if (address === '') {
    throw new Error(`machine ${name} on host ${alias} has no recorded guest address yet: its start script writes one into ${folder}`,);
  }
  return address;
}

//endregion Finding the machine

//region Relay

/**
 The relay PowerShell program: a listener on an operating-system-chosen loopback
 port that serves every client on its own task, bounds each guest connect to
 {@link RELAY_GUEST_CONNECT_TIMEOUT_MILLISECONDS}, and drops a connection when
 either side goes away.

 @param args - guest address, guest port, connect limit and idle limit

 @returns PowerShell text
 */
export function relayScript({
  connectTimeoutMilliseconds = RELAY_GUEST_CONNECT_TIMEOUT_MILLISECONDS,
  guestAddress,
  guestPort = 22,
  idleExitMilliseconds = RELAY_IDLE_EXIT_MILLISECONDS,
}: {
  readonly connectTimeoutMilliseconds?: number;
  readonly guestAddress: string;
  readonly guestPort?: number;
  readonly idleExitMilliseconds?: number;
},): string {
  /**
   C# relay class compiled into the PowerShell host once per relay.
   */
  const csharp = `public static class MvmRelay
{
    private static int activeConnections = 0;
    private static long lastActivityTicks = System.DateTime.UtcNow.Ticks;
    private static readonly int ConnectTimeoutMilliseconds = ${String(connectTimeoutMilliseconds,)};
    private static readonly long IdleExitTicks = System.TimeSpan.FromMilliseconds(${String(idleExitMilliseconds,)}).Ticks;

    public static int Run(string guestAddress, int guestPort)
    {
        System.Net.Sockets.TcpListener listener = new System.Net.Sockets.TcpListener(System.Net.IPAddress.Loopback, 0);
        listener.Start();
        int port = ((System.Net.IPEndPoint)listener.LocalEndpoint).Port;
        int pid = System.Diagnostics.Process.GetCurrentProcess().Id;
        System.Console.WriteLine("RELAY_LISTENING " + port + " " + pid);
        System.Console.Out.Flush();
        System.Threading.Interlocked.Exchange(ref lastActivityTicks, System.DateTime.UtcNow.Ticks);
        while (true)
        {
            if (listener.Pending())
            {
                System.Net.Sockets.TcpClient client = listener.AcceptTcpClient();
                System.Threading.Interlocked.Increment(ref activeConnections);
                System.Threading.Interlocked.Exchange(ref lastActivityTicks, System.DateTime.UtcNow.Ticks);
                System.Threading.Tasks.Task.Run(() => HandleAsync(client, guestAddress, guestPort));
            }
            else
            {
                long idleTicks = System.DateTime.UtcNow.Ticks - System.Threading.Interlocked.Read(ref lastActivityTicks);
                if (System.Threading.Volatile.Read(ref activeConnections) <= 0 && idleTicks > IdleExitTicks)
                {
                    break;
                }
                System.Threading.Thread.Sleep(20);
            }
        }
        listener.Stop();
        return 0;
    }

    private static async System.Threading.Tasks.Task HandleAsync(System.Net.Sockets.TcpClient client, string guestAddress, int guestPort)
    {
        System.Net.Sockets.TcpClient guest = null;
        try
        {
            guest = new System.Net.Sockets.TcpClient();
            System.Threading.Tasks.Task connectTask = guest.ConnectAsync(guestAddress, guestPort);
            System.Diagnostics.Stopwatch waited = System.Diagnostics.Stopwatch.StartNew();
            while (!connectTask.IsCompleted)
            {
                if (waited.ElapsedMilliseconds >= ConnectTimeoutMilliseconds)
                {
                    try { guest.Close(); } catch { }
                    return;
                }
                try
                {
                    if (client.Client.Poll(0, System.Net.Sockets.SelectMode.SelectRead) && client.Client.Available == 0)
                    {
                        try { guest.Close(); } catch { }
                        return;
                    }
                }
                catch
                {
                    try { guest.Close(); } catch { }
                    return;
                }
                await System.Threading.Tasks.Task.Delay(25).ConfigureAwait(false);
            }
            if (connectTask.IsFaulted || connectTask.IsCanceled || !guest.Connected)
            {
                return;
            }
            System.Net.Sockets.NetworkStream clientStream = client.GetStream();
            System.Net.Sockets.NetworkStream guestStream = guest.GetStream();
            System.Threading.Tasks.Task toGuest = CopyAsync(clientStream, guestStream);
            System.Threading.Tasks.Task toClient = CopyAsync(guestStream, clientStream);
            await System.Threading.Tasks.Task.WhenAny(toGuest, toClient).ConfigureAwait(false);
        }
        catch { }
        finally
        {
            try { client.Close(); } catch { }
            if (guest != null) { try { guest.Close(); } catch { } }
            System.Threading.Interlocked.Decrement(ref activeConnections);
            System.Threading.Interlocked.Exchange(ref lastActivityTicks, System.DateTime.UtcNow.Ticks);
        }
    }

    private static async System.Threading.Tasks.Task CopyAsync(System.Net.Sockets.NetworkStream from, System.Net.Sockets.NetworkStream to)
    {
        byte[] buffer = new byte[16384];
        while (true)
        {
            int read;
            try { read = await from.ReadAsync(buffer, 0, buffer.Length).ConfigureAwait(false); }
            catch { return; }
            if (read <= 0) { return; }
            try { await to.WriteAsync(buffer, 0, read).ConfigureAwait(false); }
            catch { return; }
        }
    }
}`;
  /**
   C# source as base64, so the PowerShell program carries no here-string and
   stays short enough to pass through the remote command.
   */
  const sourceBase64 = Buffer.from(
    csharp,
    'utf8',
  )
    .toString('base64',);
  return [
    '# mvm-relay',
    "$ErrorActionPreference = 'Stop'",
    `$mvmSource = [System.Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('${sourceBase64}'))`,
    'Add-Type -TypeDefinition $mvmSource',
    `[void][MvmRelay]::Run(${powerShellSingleQuoted(guestAddress,)}, ${String(guestPort,)})`,
  ]
    .join('\n',);
}

/**
 What one relay's first line names: its loopback port and its host process
 number.

 @param stdout - relay standard output so far

 @returns port and process number, or absent when the line has not arrived
 */
export function parseRelayListening(stdout: string,): { readonly port: number; readonly pid: number; } | undefined {
  /**
   Match of the relay listening line.
   */
  const match = /^RELAY_LISTENING (\d+) (\d+)\s*$/mu.exec(stdout,);
  if (match === null)
    return undefined;
  return {
    pid: Number(match[2],),
    port: Number(match[1],),
  };
}

/**
 One live relay SSH session to the host: the child process holding it and the
 port the guest's SSH can be reached on.

 @example
 ```ts
 await using relay = await startRelay({ alias: 'x13-win', guestAddress: '127.0.0.1' });
 ```
 */
export type HyperVRelay = AsyncDisposable & {
  /**
   Whether the SSH session holding the relay is still running.
   */
  readonly alive: () => boolean;
  /**
   Loopback port the relay listens on.
   */
  readonly port: number;
  /**
   Process number of the relay on the host.
   */
  readonly pid: number;
  /**
   Host alias.
   */
  readonly alias: string;
};

/**
 Ends one relay process on the host that this call started, by the process
 number its own first line named.

 @param args - host alias and relay process number
 */
async function stopRemoteRelay({
  alias,
  pid,
}: {
  readonly alias: string;
  readonly pid: number;
},): Promise<void> {
  try {
    await runHostPowerShell({
      alias,
      deadlineMs: 10_000,
      script: `$mvmRelay = Get-Process -Id ${String(pid,)} -ErrorAction SilentlyContinue; if ($null -ne $mvmRelay) { Stop-Process -Id ${String(pid,)} -Force -ErrorAction SilentlyContinue }`,
    },);
  }
  catch (error: unknown) {
    l.debug(`stopping relay process ${String(pid,)} on host ${alias} failed: ${error instanceof Error ? error.message : String(error,)}`,);
  }
}

/**
 Starts one relay session on the host and waits until it reports listening.

 @param args - host alias and guest address

 @returns the live relay
 */
export async function startRelay({
  alias,
  guestAddress,
}: {
  readonly alias: string;
  readonly guestAddress: string;
},): Promise<HyperVRelay> {
  /**
   Command mvm runs for ssh to the host.
   */
  const [program, ...leading] = hostSshCommand();
  /**
   Last error an attempt answered.
   */
  let lastError: Error | undefined;
  for (let attempt = 1; attempt <= RELAY_START_ATTEMPTS; attempt += 1) {
    /**
     Script this attempt runs.
     */
    const script = relayScript({ guestAddress, },);
    /**
     Child holding the relay session.
     */
    const child = startProcess(
      program,
      [
        ...leading,
        '-o',
        'BatchMode=yes',
        '-o',
        'ConnectTimeout=10',
        '-T',
        alias,
        'powershell',
        '-NoProfile',
        '-NonInteractive',
        '-Command',
        '-',
      ],
      {
        stdio: [
          'pipe',
          'pipe',
          'pipe',
        ],
      },
    );
    child.stdin.on(
      'error',
      function ignored() {},
    );
    child.stdin.end(script,);
    /**
     Whether this child still lives.
     */
    let running = true;
    child.once(
      'exit',
      function ended() {
        running = false;
      },
    );
    /**
     Text stdout has produced so far.
     */
    let stdout = '';
    /**
     Text stderr has produced so far.
     */
    let stderr = '';
    child.stdout
      .on(
      'data',
      function got(chunk: Buffer,) {
        stdout += chunk.toString('utf8',);
      },
      );
    child.stderr
      .on(
      'data',
      function got(chunk: Buffer,) {
        stderr += chunk.toString('utf8',);
      },
      );
    /**
     When this attempt's wait ends.
     */
    const startedAt = Date.now();
    /**
     Port and pid once the relay reported listening.
     */
    let listening: { readonly port: number; readonly pid: number; } | undefined;
    while ((Date.now() - startedAt) < RELAY_START_MILLISECONDS) {
      listening = parseRelayListening(stdout,);
      if (listening !== undefined)
        break;
      if (!running)
        break;
      // oxlint-disable-next-line no-await-in-loop -- bounded wait for the relay's own line
      await wait(50,);
    }
    if (listening !== undefined) {
      /**
       The relay process this call started.
       */
      const relayPid = listening.pid;
      return {
        alias,
        async [Symbol.asyncDispose](): Promise<void> {
          if (running) {
            child.kill('SIGTERM',);
            await wait(200,);
          }
          if (running) {
            child.kill('SIGKILL',);
            await wait(200,);
          }
          await stopRemoteRelay({
            alias,
            pid: relayPid,
          },);
        },
        alive: function alive() {
          return running;
        },
        pid: relayPid,
        port: listening.port,
      };
    }
    if (running) {
      child.kill('SIGKILL',);
      await wait(100,);
    }
    lastError = new Error(`relay did not listen: ${stderr.trim()}${stdout.trim()}`,);
  }
  throw new Error(`could not start a relay to the guest on host ${alias}: ${lastError?.message ?? 'no answer'}`,);
}

//endregion Relay

//region Guest SSH

/**
 The local command that runs `ssh` to a guest, from the environment or `ssh`.

 @returns executable followed by its leading arguments
 */
export function guestSshCommand(): readonly [
  string,
  ...string[],
] {
  /**
   Value of the variable, empty text when unset.
   */
  const value = process.env[HYPER_V_GUEST_SSH_COMMAND_ENV] ?? '';
  if (value === '')
    return ['ssh',];
  return parseToolCommand({
    example: JSON.stringify(['ssh',],),
    value,
    variable: HYPER_V_GUEST_SSH_COMMAND_ENV,
  },);
}

/**
 Options of one guest SSH call through the relay.

 @param args - host alias and relay port

 @returns OpenSSH option tokens
 */
export function guestSshOptions({
  alias,
  port,
}: {
  readonly alias: string;
  readonly port: number;
},): readonly string[] {
  /**
   Command mvm runs for ssh to the host, as ProxyCommand's words.
   */
  const [hostProgram, ...hostLeading] = hostSshCommand();
  /**
   Proxy command line, quoted for the local shell OpenSSH runs it with.
   */
  const proxy = [
    hostProgram,
    ...hostLeading,
    '-o',
    'BatchMode=yes',
    '-o',
    'ConnectTimeout=10',
    '-W',
    `127.0.0.1:${String(port,)}`,
    alias,
  ]
    .map(function quoted(word,) {
      return `'${word.replaceAll(
        "'",
        `'\\''`,
      )}'`;
    },)
    .join(' ',);
  return [
    '-o',
    `ProxyCommand=${proxy}`,
    '-o',
    'BatchMode=yes',
    '-o',
    'UserKnownHostsFile=/dev/null',
    '-o',
    'StrictHostKeyChecking=no',
    '-o',
    'LogLevel=ERROR',
    '-o',
    'ConnectTimeout=10',
  ];
}

/**
 Raised when the relay's live SSH session ended in the middle of a guest
 command, so the command's exit code is unknown.
 */
export class HyperVRelayEndedError extends Error {
  /**
   Machine the command ran in.
   */
  readonly machineName: string;

  /**
   @param name - machine name
   */
  constructor({ name, }: { readonly name: string; },) {
    super(`the live SSH session holding the relay to machine ${name} ended in the middle of the command; the command may still be running in the guest, and its exit code is unknown`,);
    this.machineName = name;
    this.name = 'HyperVRelayEndedError';
  }
}

/**
 What one guest SSH call's streams ended as.
 */
export type GuestSshRunAnswer = {
  readonly exitCode: number;
  readonly stdout: Buffer;
  readonly stderr: Buffer;
};

/**
 Runs one guest SSH client to completion, writing optional stdin and collecting
 both streams as they come.

 @param args - host alias, relay, key, guest user@address, remote command, input and streams

 @returns exit code and both streams
 */
export async function runGuestSsh({
  alias,
  guestTarget,
  input,
  keyPath,
  onStderr,
  onStdout,
  relay,
  remoteCommand,
}: {
  readonly alias: string;
  readonly guestTarget: string;
  readonly input?: Uint8Array;
  readonly keyPath: string;
  readonly onStderr?: (chunk: Buffer,) => void;
  readonly onStdout?: (chunk: Buffer,) => void;
  readonly relay: HyperVRelay;
  readonly remoteCommand: string;
},): Promise<GuestSshRunAnswer> {
  /**
   Local ssh program and leading words.
   */
  const [program, ...leading] = guestSshCommand();
  /**
   Child running the guest's ssh client.
   */
  const child = startProcess(
    program,
    [
      ...leading,
      ...guestSshOptions({
        alias,
        port: relay.port,
      },),
      '-i',
      keyPath,
      '-T',
      guestTarget,
      remoteCommand,
    ],
    {
      stdio: [
        input === undefined ? 'ignore' : 'pipe',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Standard output pieces.
   */
  const stdout: Buffer[] = [];
  /**
   Standard error pieces.
   */
  const stderr: Buffer[] = [];
  if ((child.stdout === null) || (child.stderr === null))
    throw new Error('the guest ssh process has no pipes for its streams',);
  child.stdout
    .on(
    'data',
    function got(chunk: Buffer,) {
      stdout.push(chunk,);
      onStdout?.(chunk,);
    },
    );
  child.stderr
    .on(
    'data',
    function got(chunk: Buffer,) {
      stderr.push(chunk,);
      onStderr?.(chunk,);
    },
    );
  if ((input !== undefined) && (child.stdin !== null)) {
    child.stdin.end(Buffer.from(input,),);
  }
  /**
   Exit code and signal.
   */
  const ended = Promise.withResolvers<number>();
  child.once(
    'close',
    function closed(code: number | null,) {
      ended.resolve(code ?? 255,);
    },
  );
  /**
   What the child exited with.
   */
  const exitCode = await ended.promise;
  return {
    exitCode,
    stderr: Buffer.concat(stderr,),
    stdout: Buffer.concat(stdout,),
  };
}

/**
 Tells whether OpenSSH's own messages say the connection through the relay
 failed rather than the command answering a status.

 @param stderr - the ssh client's standard error

 @returns whether the connection failed
 */
export function sshConnectionFailedText(stderr: string,): boolean {
  /**
   Markers OpenSSH prints when the transport, not the command, ended.
   */
  const markers: readonly string[] = [
    'Connection closed by UNKNOWN',
    'Connection closed by remote host',
    'Connection reset by',
    'Broken pipe',
    'Connection timed out during banner exchange',
    'stdio forwarding failed',
    'channel 0: open failed',
    'client_loop: send disconnect',
    'kex_exchange_identification',
  ];
  return markers.some(function said(marker,) {
    return stderr.includes(marker,);
  },);
}

/**
 Runs one command in a ready machine and answers both streams and its exit
 code.

 @param args - host alias, machine name, note, remote command and optional input and streaming callbacks

 @returns exit code and raw streams
 */
async function runInMachine({
  alias,
  name,
  note,
  onStderr,
  onStdout,
  remoteCommand,
}: {
  readonly alias: string;
  readonly name: string;
  readonly note: HostNoteReady;
  readonly onStderr?: (chunk: Buffer,) => void;
  readonly onStdout?: (chunk: Buffer,) => void;
  readonly remoteCommand: string;
},): Promise<GuestSshRunAnswer> {
  /**
   Guest IPv4 address, asked of the host.
   */
  const guestAddress = await guestAddressOf({
    alias,
    folder: note.folder,
    name,
  },);
  await using relay = await startRelay({
    alias,
    guestAddress,
  },);
  /**
   What one guest SSH call answered.
   */
  const answer = await runGuestSsh({
    alias,
    guestTarget: `${HYPER_V_GUEST_USER}@${guestAddress}`,
    keyPath: machinePrivateKeyPath(name,),
    ...(onStderr === undefined ? {} : { onStderr, }),
    ...(onStdout === undefined ? {} : { onStdout, }),
    relay,
    remoteCommand,
  },);
  if ((!relay.alive()) || ((answer.exitCode === 255) && sshConnectionFailedText(answer.stderr.toString('utf8',)))) {
    throw new HyperVRelayEndedError({ name, },);
  }
  return answer;
}

/**
 Builds the remote shell line one guest command runs from the caller's words.

 @param words - words the caller gave

 @returns shell line for the guest's POSIX shell
 */
export function guestCommandLine({ words, }: { readonly words: readonly string[]; },): string {
  return shellLineFromWords({
    osFamily: 'linux',
    words,
  },);
}

//endregion Guest SSH

//region Address lookup

/**
 PowerShell that asks whether one machine still stands and, when it does, reads
 the address its own hardware address holds in the Default Switch neighbour
 table, writing it into the attempt folder's guest-ip.txt once known.

 @param args - attempt folder, machine identifier and hardware address

 @returns PowerShell statements
 */
export function guestAddressLookupScript({
  folder,
  machineId,
  machineMac,
}: {
  readonly folder: string;
  readonly machineId: string;
  readonly machineMac: string;
},): string {
  return [
    '$ErrorActionPreference = \'SilentlyContinue\'',
    '# mvm-guest-address',
    `$mvmVm = Get-VM -Id ${powerShellSingleQuoted(machineId,)} -ErrorAction SilentlyContinue`,
    'if ($null -eq $mvmVm) {',
    `  if (Test-Path -LiteralPath ${powerShellSingleQuoted(folder,)}) { Write-Output \'WAITING\'; exit 0 }`,
    '  Write-Output \'MACHINE_GONE\'; exit 0',
    '}',
    `$mvmRawMac = (${powerShellSingleQuoted(machineMac,)} -replace '[^0-9A-Fa-f]', '')`,
    '$mvmParts = @()',
    'for ($mvmIndex = 0; $mvmIndex -lt $mvmRawMac.Length; $mvmIndex += 2) {',
    '  if ($mvmIndex + 1 -lt $mvmRawMac.Length) { $mvmParts += $mvmRawMac.Substring($mvmIndex, 2) }',
    '}',
    '$mvmMac = ($mvmParts -join \'-\').ToUpper()',
    "$mvmNeighbor = Get-NetNeighbor -InterfaceAlias 'vEthernet (Default Switch)' -AddressFamily IPv4 | Where-Object { $_.LinkLayerAddress -eq $mvmMac -and $_.State -ne 'Unreachable' } | Select-Object -First 1",
    'if ($null -ne $mvmNeighbor) {',
    '  $mvmIp = [string]$mvmNeighbor.IPAddress',
    `  $mvmDir = ${powerShellSingleQuoted(folder,)}`,
    '  if (Test-Path -LiteralPath $mvmDir) { [System.IO.File]::WriteAllText(($mvmDir + \'\\guest-ip.txt\'), $mvmIp) }',
    '  Write-Output ("ADDRESS " + $mvmIp)',
    '} else {',
    '  Write-Output \'WAITING\'',
    '}',
  ]
    .join('\n',);
}

/**
 What one address lookup answered.
 */
export type GuestAddressLookup =
  | { readonly state: 'gone'; }
  | { readonly state: 'waiting'; }
  | { readonly state: 'address'; readonly address: string; };

/**
 Parses what {@link guestAddressLookupScript} printed.

 @param stdout - script output

 @returns gone, waiting, or the address
 */
export function parseGuestAddressLookup(stdout: string,): GuestAddressLookup {
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (trimmed === 'MACHINE_GONE')
      return { state: 'gone', };
    if (trimmed === 'WAITING')
      return { state: 'waiting', };
    if (trimmed.startsWith('ADDRESS ',)) {
      /**
       Address after the marker.
       */
      const address = trimmed.slice('ADDRESS '.length,)
        .trim();
      if (address !== '')
        return {
          address,
          state: 'address',
        };
    }
  }
  return { state: 'waiting', };
}

/**
 Asks the host for one machine's status and address.

 @param args - host alias, attempt folder, machine identifier and hardware address

 @returns gone, waiting, or the address

 @throws Error when the host lookup failed
 */
export async function findGuestAddress({
  alias,
  folder,
  machineId,
  machineMac,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly machineId: string;
  readonly machineMac: string;
},): Promise<GuestAddressLookup> {
  /**
   What the lookup script answered.
   */
  const answer = await runHostPowerShell({
    alias,
    script: guestAddressLookupScript({
      folder,
      machineId,
      machineMac,
    },),
  },);
  if (answer.status !== 0) {
    throw new Error(`looking up the guest address on host ${alias} failed with status ${String(answer.status,)}: ${answer.stderr.trim()}`,);
  }
  return parseGuestAddressLookup(answer.stdout,);
}

//endregion Address lookup

//region Readiness

/**
 Waits until a machine answers SSH through the relay, polling inside the bound.
 A create whose deadline has passed ends with the time ran out sentence; a
 machine gone on the host ends at once with the same facts.

 @param args - host alias, attempt folder, machine identifier, hardware address, machine name, optional deadline and start moment

 @throws Error when no SSH answer came, the deadline passed, or the machine is gone
 */
export async function waitForHyperVSshReady({
  alias,
  deadlineMs,
  folder,
  machineId,
  machineMac,
  name,
  startedAt = Date.now(),
}: {
  readonly alias: string;
  readonly deadlineMs?: number;
  readonly folder: string;
  readonly machineId: string;
  readonly machineMac: string;
  readonly name: string;
  readonly startedAt?: number;
},): Promise<void> {
  /**
   Logger scoped to this wait.
   */
  const rl = tagged({
    tag: waitForHyperVSshReady.name,
    l,
  },);
  /**
   When the wait loop began, for the readiness bound.
   */
  const waitStartedAt = Date.now();
  /**
   Last reason a probe failed, named when the bound runs out.
   */
  let lastReason = 'no probe ran';
  /**
   Local private key of the machine.
   */
  const keyPath = machinePrivateKeyPath(name,);
  /**
   One relay reused for every probe of this wait, started once an address stands.
   */
  let relay: HyperVRelay | undefined;
  /**
   Address the host neighbour table gave for this machine's hardware address.
   */
  let address: string | undefined;
  /**
   Seconds the start has taken so far, one decimal place.
   */
  function startSeconds(): string {
    return ((Date.now() - startedAt) / 1_000).toFixed(1,);
  }
  /**
   Waits briefly for the deadline task to remove the machine and proves it gone.
   */
  async function waitUntilGone(): Promise<void> {
    /**
     When the brief wait began.
     */
    const begun = Date.now();
    while ((Date.now() - begun) < 30_000) {
      try {
        // oxlint-disable-next-line no-await-in-loop -- bounded wait for the host task
        const found = await findGuestAddress({
          alias,
          folder,
          machineId,
          machineMac,
        },);
        if (found.state === 'gone')
          return;
      }
      catch (error: unknown) {
        rl.debug(`looking for machine ${name} gone failed: ${error instanceof Error ? error.message : String(error,)}`,);
      }
      // oxlint-disable-next-line no-await-in-loop -- bounded wait for the host task
      await wait(250,);
    }
  }
  try {
    while ((Date.now() - waitStartedAt) < HYPER_V_SSH_READY_MILLISECONDS) {
      if ((deadlineMs !== undefined) && (Date.now() >= deadlineMs)) {
        await waitUntilGone();
        throw new Error(`the time given ran out before machine ${name} on host ${alias} answered SSH: the start had taken ${startSeconds()} s so far, and nothing is left`,);
      }
      /**
       What the host address lookup answered.
       */
      let lookup: GuestAddressLookup | undefined;
      try {
        // oxlint-disable-next-line no-await-in-loop -- serial readiness polling
        lookup = await findGuestAddress({
          alias,
          folder,
          machineId,
          machineMac,
        },);
      }
      catch (error: unknown) {
        lastReason = (error instanceof Error) ? error.message : String(error,);
      }
      if (lookup?.state === 'gone') {
        throw new Error(`machine ${name} on host ${alias} is gone before it answered SSH: the start had taken ${startSeconds()} s so far, and nothing is left`,);
      }
      if (lookup?.state === 'address') {
        if ((address !== undefined) && (lookup.address !== address)) {
          if (relay !== undefined) {
            await relay[Symbol.asyncDispose]();
            relay = undefined;
          }
        }
        address = lookup.address;
      }
      else if (lookup?.state === 'waiting')
        lastReason = 'waiting for the guest address on the host';
      if (address !== undefined) {
        try {
          if (relay === undefined) {
            // oxlint-disable-next-line no-await-in-loop -- one relay per wait
            relay = await startRelay({
              alias,
              guestAddress: address,
            },);
          }
          // oxlint-disable-next-line no-await-in-loop -- serial readiness polling
          const probe = await runGuestSsh({
            alias,
            guestTarget: `${HYPER_V_GUEST_USER}@${address}`,
            keyPath,
            relay,
            remoteCommand: 'true',
          },);
          if (probe.exitCode === 0) {
            if ((deadlineMs !== undefined) && (Date.now() >= deadlineMs)) {
              await waitUntilGone();
              throw new Error(`the time given ran out before machine ${name} on host ${alias} answered SSH: the start had taken ${startSeconds()} s so far, and nothing is left`,);
            }
            rl.debug(`machine ${name} answered SSH after ${String(Date.now() - waitStartedAt,)} ms`,);
            return;
          }
          lastReason = probe.stderr.toString('utf8',)
            .trim()
            || `ssh exited with status ${String(probe.exitCode,)}`;
        }
        catch (error: unknown) {
          lastReason = (error instanceof Error) ? error.message : String(error,);
        }
      }
      // oxlint-disable-next-line no-await-in-loop -- serial readiness polling
      await wait(SSH_READY_POLL_MILLISECONDS,);
    }
    throw new Error(`machine ${name} on host ${alias} did not answer SSH within ${String(HYPER_V_SSH_READY_MILLISECONDS,)} ms: ${lastReason}`,);
  }
  finally {
    if (relay !== undefined)
      await relay[Symbol.asyncDispose]();
  }
}

//endregion Readiness

//region Exec, stream, push and pull

/**
 Runs one command in a ready machine and captures both streams apart.

 @param args - machine name, optional host, standard input mode and words

 @returns captured stdout, stderr and exit code
 */
export async function hyperVExec({
  name,
  standardInput = 'end',
  words,
}: {
  readonly name: string;
  readonly standardInput?: 'end' | 'forward';
  readonly words: readonly string[];
},): Promise<ExecResult> {
  if (standardInput === 'forward') {
    throw new Error('the hyper-v backend cannot hand a guest command this process\'s standard input: the guest is reached over SSH with no terminal, so write what it reads with mvm push or a shell redirection',);
  }
  /**
   Host alias and ready note.
   */
  const { alias, note, } = await readyNoteOf({ name, },);
  /**
   What the guest command answered.
   */
  const answer = await runInMachine({
    alias,
    name,
    note,
    remoteCommand: guestCommandLine({ words, },),
  },);
  return {
    exitCode: answer.exitCode,
    stderr: answer.stderr.toString('utf8',),
    stdout: answer.stdout.toString('utf8',),
  };
}

/**
 Runs one command line in a ready machine, passing its streams onward as they
 arrive, and returns its exit code.

 @param args - machine name, words and optional abort signal

 @returns the guest command's exit code
 */
export async function hyperVStreamExec({
  name,
  signal,
  words,
}: {
  readonly name: string;
  readonly signal?: AbortSignal;
  readonly words: readonly string[];
},): Promise<number> {
  /**
   Host alias and ready note.
   */
  const { alias, note, } = await readyNoteOf({ name, },);
  if (signal !== undefined)
    signal.throwIfAborted();
  /**
   What the streamed command exited with.
   */
  const answer = await runInMachine({
    alias,
    name,
    note,
    onStderr: function write(chunk,) {
      process.stderr.write(chunk,);
    },
    onStdout: function write(chunk,) {
      process.stdout.write(chunk,);
    },
    remoteCommand: guestCommandLine({ words, },),
  },);
  return answer.exitCode;
}

/**
 Copies one local file into a ready machine through the relay.

 @param args - machine name, local path and guest path

 @returns guest path the file was written to
 */
export async function hyperVPushFile({
  guestPath,
  hostPath,
  name,
}: {
  readonly name: string;
  readonly hostPath: string;
  readonly guestPath: string;
},): Promise<string> {
  /**
   Host alias and ready note.
   */
  const { alias, note, } = await readyNoteOf({ name, },);
  /**
   Local file bytes.
   */
  const bytes = await readFile(hostPath,);
  /**
   Parent folder of the guest path, when it has one.
   */
  const parent = guestPath.slice(
    0,
    guestPath.lastIndexOf('/',),
  );
  /**
   Shell line creating the parent folder and writing stdin to the file.
   */
  const quoted = `'${guestPath.replaceAll(
    "'",
    `'\\''`,
  )}'`;
  /**
   Shell line the guest reads.
   */
  const remoteCommand = (parent === '')
    ? `cat > ${quoted}`
    : `mkdir -p '${parent.replaceAll(
      "'",
      `'\\''`,
    )}' && cat > ${quoted}`;
  /**
   Guest address and location of the relay.
   */
  const guestAddress = await guestAddressOf({
    alias,
    folder: note.folder,
    name,
  },);
  await using relay = await startRelay({
    alias,
    guestAddress,
  },);
  /**
   What the guest SSH call answered.
   */
  const answer = await runGuestSsh({
    alias,
    guestTarget: `${HYPER_V_GUEST_USER}@${guestAddress}`,
    input: bytes,
    keyPath: machinePrivateKeyPath(name,),
    relay,
    remoteCommand,
  },);
  if ((!relay.alive()) || ((answer.exitCode === 255) && sshConnectionFailedText(answer.stderr.toString('utf8',)))) {
    throw new HyperVRelayEndedError({ name, },);
  }
  if (answer.exitCode !== 0) {
    throw new Error(`copying ${hostPath} into machine ${name} at ${guestPath} failed with status ${String(answer.exitCode,)}: ${answer.stderr.toString('utf8',).trim()}`,);
  }
  return guestPath;
}

/**
 Pulls one file out of a ready machine through the relay.

 @param args - machine name and guest path

 @returns file bytes
 */
export async function hyperVPullFile({
  guestPath,
  name,
}: {
  readonly name: string;
  readonly guestPath: string;
},): Promise<Buffer> {
  /**
   Host alias and ready note.
   */
  const { alias, note, } = await readyNoteOf({ name, },);
  /**
   Quoted guest path.
   */
  const quoted = `'${guestPath.replaceAll(
    "'",
    `'\\''`,
  )}'`;
  /**
   What the guest SSH call answered.
   */
  const answer = await runInMachine({
    alias,
    name,
    note,
    remoteCommand: `cat < ${quoted}`,
  },);
  if (answer.exitCode !== 0) {
    throw new Error(`reading ${guestPath} from machine ${name} failed with status ${String(answer.exitCode,)}: ${answer.stderr.toString('utf8',).trim()}`,);
  }
  return answer.stdout;
}

//endregion Exec, stream, push and pull

/**
 Quotes text as one PowerShell single-quoted literal.

 @param text - text to quote

 @returns the quoted literal
 */
function powerShellSingleQuoted(text: string,): string {
  return `'${text.replaceAll(
    "'",
    "''",
  )}'`;
}
