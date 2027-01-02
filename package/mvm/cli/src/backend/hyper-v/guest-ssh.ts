/**
 Running the local ssh client to a Hyper-V guest through the host relay.
 */

import { spawn as startProcess, } from 'node:child_process';

import { shellQuote, } from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';

import { shellLineFromWords, } from '../../exec-shell.ts';
import { parseToolCommand, } from '../../libvirt-tools.ts';
import { hostReach, } from '../hosts/host-address-that-answers.ts';
import { HostNoAnswerError, } from '../hosts/host-command-errors.ts';
import {
  hostCommandTimeoutMs,
  hostSshCommand,
} from '../hosts/ssh-command.ts';
import { HYPER_V_GUEST_SSH_COMMAND_ENV, } from './operations.ts';
import type { HyperVRelay, } from './relay-session.ts';

/**
 Exit status a shell reports for a command ended by `SIGINT`: 128 plus signal 2.
 */
const SIGINT_EXIT_STATUS = 130;

/**
 Seconds between OpenSSH's own signs of life on a guest connection, so a
 quiet live command keeps bytes flowing through the relay.
 */
const ALIVE_INTERVAL_SECONDS = 5;

/**
 Unanswered signs of life after which a guest ssh connection is taken as dead.
 */
const ALIVE_COUNT_MAX = 3;

/**
 The local command that runs `ssh` to a guest, from the environment or `ssh`.

 @returns executable followed by its leading arguments

 @example
 ```ts
 guestSshCommand(); // ['ssh']
 ```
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

 @param alias - SSH alias of the host

 @param port - loopback port the relay listens on

 @returns OpenSSH option tokens

 @example
 ```ts
 guestSshOptions({ alias: 'x13-win', port: 51234 });
 // ['-o', 'ProxyCommand=...', '-o', 'BatchMode=yes', ...]
 ```
 */
export function guestSshOptions({
  alias,
  hostOptions = [],
  port,
}: {
  readonly alias: string;
  readonly hostOptions?: readonly string[];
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
    ...hostOptions,
    '-o',
    'BatchMode=yes',
    '-o',
    'ConnectTimeout=10',
    '-W',
    `127.0.0.1:${String(port,)}`,
    alias,
  ]
    .map(function quoted(word,) {
      return shellQuote(word,);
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
    '-o',
    `ServerAliveInterval=${String(ALIVE_INTERVAL_SECONDS,)}`,
    '-o',
    `ServerAliveCountMax=${String(ALIVE_COUNT_MAX,)}`,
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
 both streams as they come. Standard output handed to a sink is not collected;
 standard error always is, because OpenSSH's own words in it tell a lost
 connection from a command's status.

 @param alias - SSH alias of the host

 @param guestTarget - guest user and address

 @param input - standard input bytes, when any

 @param keyPath - private key path

 @param onStderr - stderr chunk sink, when any

 @param onStdout - stdout chunk sink, when any; a stream it takes is not kept for the answer

 @param relay - live relay to the guest

 @param remoteCommand - remote shell command

 @param signal - abort signal that stops the guest SSH client when the run is interrupted

 @returns exit code and both streams

 @example
 ```ts
 const relay = await startRelay({ alias: 'x13-win', guestAddress: '172.24.16.42' });
 const answer = await runGuestSsh({
   alias: 'x13-win',
   guestTarget: 'mvm@172.24.16.42',
   keyPath: '/home/me/.local/share/mvm/hyper-v/web-1/id_ed25519',
   relay,
   remoteCommand: 'uname -a',
 });
 ```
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
  signal,
}: {
  readonly alias: string;
  readonly guestTarget: string;
  readonly input?: Uint8Array;
  readonly keyPath: string;
  readonly onStderr?: (chunk: Buffer,) => void;
  readonly onStdout?: (chunk: Buffer,) => void;
  readonly relay: HyperVRelay;
  readonly remoteCommand: string;
  readonly signal?: AbortSignal;
},): Promise<GuestSshRunAnswer> {
  if (signal?.aborted === true) {
    return {
      exitCode: SIGINT_EXIT_STATUS,
      stderr: Buffer.alloc(0,),
      stdout: Buffer.alloc(0,),
    };
  }
  /**
   Local ssh program and leading words.
   */
  const [program, ...leading] = guestSshCommand();
  /**
   What reaching the host's address came to.
   */
  const reach = await hostReach({
    alias,
    deadlineMs: hostCommandTimeoutMs(),
  },);
  if ((reach.kind === 'none-answered') || (reach.kind === 'aborted')) {
    throw new HostNoAnswerError({
      alias,
      timeoutMs: hostCommandTimeoutMs(),
    },);
  }
  /**
   Child running the guest's ssh client.
   */
  const child = startProcess(
    program,
    [
      ...leading,
      ...guestSshOptions({
        alias,
        hostOptions: reach.options ?? [],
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
   Standard output pieces, none when a sink takes them.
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
      if (onStdout === undefined)
        stdout.push(chunk,);
      else
        onStdout(chunk,);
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
    child.stdin
      .end(Buffer.from(input,),);
  }
  /**
   Exit code and signal.
   */
  const ended = Promise.withResolvers<number>();
  /**
   Whether the abort signal killed the client before the guest answered.
   */
  const aborted = { flag: false, };
  child.once(
    'close',
    // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Node types ChildProcess close callback code as number | null
    function closed(code: number | null,) {
      ended.resolve(code ?? 255,);
    },
  );
  /**
   Kills the local SSH client when this run is interrupted, so its wait ends at once.
   */
  function stopOnAbort(): void {
    aborted.flag = true;
    child.kill('SIGKILL',);
  }
  signal?.addEventListener(
    'abort',
    stopOnAbort,
    { once: true, },
  );
  /**
   What the child exited with.
   */
  const exitCode = await ended.promise;
  signal?.removeEventListener(
    'abort',
    stopOnAbort,
  );
  return {
    exitCode: aborted.flag ? SIGINT_EXIT_STATUS : exitCode,
    stderr: Buffer.concat(stderr,),
    stdout: Buffer.concat(stdout,),
  };
}

/**
 Tells whether OpenSSH's own messages say the connection through the relay
 failed rather than the command answering a status.

 @param stderr - the ssh client's standard error

 @returns whether the connection failed

 @example
 ```ts
 sshConnectionFailedText('Connection reset by 127.0.0.1 port 51234'); // true
 ```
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
 Builds the remote shell line one guest command runs from the caller's words.

 @param words - words the caller gave

 @returns shell line for the guest's POSIX shell

 @example
 ```ts
 guestCommandLine({ words: ['uname', '-a'] }); // 'uname -a'
 ```
 */
export function guestCommandLine({ words, }: { readonly words: readonly string[]; },): string {
  return shellLineFromWords({
    osFamily: 'linux',
    words,
  },);
}
