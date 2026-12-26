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
  powerShellEncodedCommand,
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
 Port range the relay listens on in the host's loopback, tried in order until one
 binds.
 */
const RELAY_PORT_START = 40_000;

/**
 How many ports the relay tries before giving up.
 */
const RELAY_PORT_COUNT = 50;

/**
 Milliseconds a relay starts within before it is taken as unready.
 */
const RELAY_START_MILLISECONDS = 20_000;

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
   Address the create's start script wrote into the attempt folder from the
   guest's own serial line.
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
 PowerShell that listens on one loopback port and pipes every connection to the
 guest's SSH port until it is ended.

 @param args - guest address and port the relay listens on

 @returns PowerShell text
 */
export function relayScript({
  guestAddress,
  guestPort = 22,
  relayPort,
}: {
  readonly guestAddress: string;
  readonly guestPort?: number;
  readonly relayPort: number;
},): string {
  return [
    `$mvmListener = [System.Net.Sockets.TcpListener]::new([System.Net.IPAddress]::Loopback, ${String(relayPort,)})`,
    '$mvmListener.Start()',
    'Write-Output ("RELAY_LISTENING " + ' + String(relayPort,) + ')',
    'while ($true) {',
    '  $mvmClient = $mvmListener.AcceptTcpClient()',
    '  try {',
    `    $mvmGuest = [System.Net.Sockets.TcpClient]::new(${powerShellSingleQuoted(guestAddress,)}, ${String(guestPort,)})`,
    '    $mvmClientStream = $mvmClient.GetStream()',
    '    $mvmGuestStream = $mvmGuest.GetStream()',
    '    $mvmToGuest = $mvmClientStream.CopyToAsync($mvmGuestStream)',
    '    $mvmToClient = $mvmGuestStream.CopyToAsync($mvmClientStream)',
    '    [System.Threading.Tasks.Task]::WaitAny(@($mvmToGuest, $mvmToClient)) | Out-Null',
    '  } catch { } finally { try { $mvmClient.Close() } catch { } try { if ($mvmGuest) { $mvmGuest.Close() } } catch { } }',
    '}',
  ]
    .join('\n',);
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
   Host alias.
   */
  readonly alias: string;
};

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
   Last error a port try answered.
   */
  let lastError: Error | undefined;
  for (let offset = 0; offset < RELAY_PORT_COUNT; offset += 1) {
    /**
     Port this try asks for.
     */
    const port = RELAY_PORT_START + offset;
    /**
     Script this try runs.
     */
    const script = relayScript({
      guestAddress,
      relayPort: port,
    },);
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
        '-EncodedCommand',
        powerShellEncodedCommand(script,),
      ],
      {
        stdio: [
          'ignore',
          'pipe',
          'pipe',
        ],
      },
    );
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
     When this try's wait ends.
     */
    const startedAt = Date.now();
    /**
     Whether this port reported listening.
     */
    let listening = false;
    while ((Date.now() - startedAt) < RELAY_START_MILLISECONDS) {
      if (stdout.includes('RELAY_LISTENING',)) {
        listening = true;
        break;
      }
      if (!running)
        break;
      // oxlint-disable-next-line no-await-in-loop -- bounded wait for the relay's own line
      await wait(50,);
    }
    if (listening) {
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
        },
        alive: function alive() {
          return running;
        },
        port,
      };
    }
    if (running) {
      child.kill('SIGKILL',);
      await wait(100,);
    }
    lastError = new Error(`relay on port ${String(port,)} did not listen: ${stderr.trim()}${stdout.trim()}`,);
  }
  throw new Error(`could not start a relay to the guest on host ${alias}: ${lastError?.message ?? 'no port answered'}`,);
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
  readonly name: string;

  /**
   @param name - machine name
   */
  constructor({ name, }: { readonly name: string; },) {
    super(`the live SSH session holding the relay to machine ${name} ended in the middle of the command; the command may still be running in the guest, and its exit code is unknown`,);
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

//region Readiness

/**
 Waits until a machine answers SSH through the relay, polling inside the bound.

 @param args - host alias, machine identifier and machine name

 @throws Error when no SSH answer came within the bound
 */
export async function waitForHyperVSshReady({
  alias,
  folder,
  name,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly machineId: string;
  readonly name: string;
},): Promise<void> {
  /**
   Logger scoped to this wait.
   */
  const rl = tagged({
    tag: waitForHyperVSshReady.name,
    l,
  },);
  /**
   When the wait began.
   */
  const startedAt = Date.now();
  /**
   Last reason a probe failed, named when the bound runs out.
   */
  let lastReason = 'no probe ran';
  /**
   Local private key of the machine.
   */
  const keyPath = machinePrivateKeyPath(name,);
  while ((Date.now() - startedAt) < HYPER_V_SSH_READY_MILLISECONDS) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- serial readiness polling
      const guestAddress = await guestAddressOf({
        alias,
        folder,
        name,
      },);
      // oxlint-disable-next-line no-await-in-loop -- one relay per probe
      await using relay = await startRelay({
        alias,
        guestAddress,
      },);
      // oxlint-disable-next-line no-await-in-loop -- serial readiness polling
      const probe = await runGuestSsh({
        alias,
        guestTarget: `${HYPER_V_GUEST_USER}@${guestAddress}`,
        keyPath,
        relay,
        remoteCommand: 'true',
      },);
      if (probe.exitCode === 0) {
        rl.debug(`machine ${name} answered SSH after ${String(Date.now() - startedAt,)} ms`,);
        return;
      }
      lastReason = probe.stderr.toString('utf8',)
        .trim()
        || `ssh exited with status ${String(probe.exitCode,)}`;
    }
    catch (error: unknown) {
      lastReason = (error instanceof Error) ? error.message : String(error,);
    }
    // oxlint-disable-next-line no-await-in-loop -- serial readiness polling
    await wait(SSH_READY_POLL_MILLISECONDS,);
  }
  throw new Error(`machine ${name} on host ${alias} did not answer SSH within ${String(HYPER_V_SSH_READY_MILLISECONDS,)} ms: ${lastReason}`,);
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
