/**
 Running and streaming commands in a ready Hyper-V machine.
 */

import type { ExecResult, } from '../../exec.ts';
import type { HostNoteReady, } from '../hosts/host-note-json.ts';
import { HYPER_V_GUEST_USER, } from './guest-user.ts';
import {
  guestCommandLine,
  HyperVRelayEndedError,
  runGuestSsh,
  sshConnectionFailedText,
  type GuestSshRunAnswer,
} from './guest-ssh.ts';
import {
  guestAddressOf,
  machinePrivateKeyPath,
  readyNoteOf,
} from './machine-lookup.ts';
import { startRelay, } from './relay-session.ts';

/**
 Runs one command in a ready machine and answers both streams and its exit
 code.

 @param alias - SSH alias of the host

 @param name - machine name

 @param note - ready note of the machine

 @param onStderr - stderr chunk sink, when any

 @param onStdout - stdout chunk sink, when any

 @param remoteCommand - remote shell command

 @returns exit code and raw streams

 @example
 ```ts
 const answer = await runInMachine({
   alias: 'x13-win',
   name: 'web-1',
   note: readyNote,
   remoteCommand: 'uname -a',
 });
 ```
 */
export async function runInMachine({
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
  /**
   Live relay to the guest.
   */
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
  if ((!relay.alive()) || ((answer.exitCode === 255) && sshConnectionFailedText(answer.stderr
    .toString('utf8',)))) {
    throw new HyperVRelayEndedError({ name, },);
  }
  return answer;
}

/**
 Runs one command in a ready machine and captures both streams apart.

 @param name - machine name

 @param standardInput - standard input mode

 @param words - words the caller gave

 @returns captured stdout, stderr and exit code

 @example
 ```ts
 const run = await hyperVExec({ name: 'web-1', words: ['uname', '-a'] });
 ```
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
  const {
    alias,
    note,
  } = await readyNoteOf({ name, },);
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
    stderr: answer.stderr
      .toString('utf8',),
    stdout: answer.stdout
      .toString('utf8',),
  };
}

/**
 Writes one chunk of standard error to this process's standard error.

 @param chunk - bytes received
 */
function writeStderrChunk(chunk: Buffer,): void {
  process.stderr
    .write(chunk,);
}

/**
 Writes one chunk of standard output to this process's standard output.

 @param chunk - bytes received
 */
function writeStdoutChunk(chunk: Buffer,): void {
  process.stdout
    .write(chunk,);
}

/**
 Runs one command line in a ready machine, passing its streams onward as they
 arrive, and returns its exit code.

 @param name - machine name

 @param signal - abort signal, when any

 @param words - words the caller gave

 @returns the guest command's exit code

 @example
 ```ts
 const code = await hyperVStreamExec({ name: 'web-1', words: ['journalctl', '-f'] });
 ```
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
  const {
    alias,
    note,
  } = await readyNoteOf({ name, },);
  if (signal !== undefined)
    signal.throwIfAborted();
  /**
   What the streamed command exited with.
   */
  const answer = await runInMachine({
    alias,
    name,
    note,
    onStderr: writeStderrChunk,
    onStdout: writeStdoutChunk,
    remoteCommand: guestCommandLine({ words, },),
  },);
  return answer.exitCode;
}
