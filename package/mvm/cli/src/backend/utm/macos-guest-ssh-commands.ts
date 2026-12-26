/**
 Commands in a macOS guest over SSH with a key: run a command, install the
 machine's own key through the base key, wait until a fresh guest answers,
 push and pull bytes, and shut the guest down from inside with the base's
 password on standard input. No address or secret is printed.

 @module
 */

import { readFile, } from 'node:fs/promises';

import nanoSpawn, { SubprocessError, } from 'nano-spawn';

import { setTimeout as delay, } from 'node:timers/promises';

import type { ExecResult, } from '../../exec.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import { MACOS_GUEST_USER, } from './macos-guest-secrets.ts';
import {
  utmPullFile,
  utmPushFile,
} from './utm-ssh-files.ts';
import { utmSshCommand, } from './utm-ssh-keys.ts';
import { posixQuote, } from './utmctl.ts';

//region Constants

/**
 Milliseconds between two SSH probes while a fresh guest boots.
 */
const SSH_PROBE_PAUSE_MS = 1_000;

//endregion Constants

//region Guest commands

/**
 Builds ssh's arguments for one command in a macOS guest through the Mac's
 alias, quiet on success so no address is printed.
 
 @param alias - SSH alias of the Mac
 
 @param address - guest address
 
 @param keyPath - machine's private key
 
 @param command - line the guest shell reads
 
 @returns arguments after ssh's own
 */
function macosGuestSshArgs({
  address,
  alias,
  command,
  keyPath,
}: {
  readonly alias: string;
  readonly address: string;
  readonly command: string;
  readonly keyPath: string;
},): readonly string[] {
  return [
    '-i',
    keyPath,
    '-J',
    alias,
    '-o',
    'BatchMode=yes',
    '-o',
    'StrictHostKeyChecking=no',
    '-o',
    'UserKnownHostsFile=/dev/null',
    '-o',
    'LogLevel=ERROR',
    '-o',
    'ConnectTimeout=10',
    '-l',
    MACOS_GUEST_USER,
    address,
    command,
  ];
}

/**
 Runs a command in a macOS guest by SSH with the given key, its words becoming
 the line the guest shell reads, and an optional input text on standard input.
 
 @param alias - SSH alias of the Mac
 
 @param address - guest address
 
 @param keyPath - machine's or base's private key
 
 @param input - text handed to standard input, absent for none
 
 @param standardInput - `end` gives an input already at its end, `forward` hands this process's own in
 
 @param words - words the caller gave
 
 @returns captured stdout, stderr and exit code

 @example
 ```ts
 const result = await macosGuestExec();
 ```
 */
export async function macosGuestExec({
  address,
  alias,
  input,
  keyPath,
  standardInput = 'end',
  words,
}: {
  readonly address: string;
  readonly alias: string;
  readonly input?: string;
  readonly keyPath: string;
  readonly standardInput?: 'end' | 'forward';
  readonly words: readonly string[];
},): Promise<ExecResult> {
  /**
   Program and leading words of ssh.
   */
  const [program, ...leading] = utmSshCommand();
  /**
   Arguments of ssh.
   */
  const args = macosGuestSshArgs({
    address,
    alias,
    command: shellLineFromWords({
      osFamily: 'linux',
      words,
    },),
    keyPath,
  },);
  /**
   Spawn options carrying standard input.
   */
  const options = (input !== undefined)
    ? { input, }
    : (standardInput === 'forward')
      ? { stdin: 'inherit' as const, }
      : { stdin: 'ignore' as const, };
  try {
    /**
     Successful call's streams.
     */
    const result = await nanoSpawn(
      program,
      [
        ...leading,
        ...args,
      ],
      options,
    );
    return {
      exitCode: 0,
      stderr: result.stderr,
      stdout: result.stdout,
    };
  }
  catch (error: unknown) {
    if (error instanceof SubprocessError) {
      return {
        exitCode: error.exitCode ?? 255,
        stderr: error.stderr,
        stdout: error.stdout,
      };
    }
    throw error;
  }
}

/**
 Installs the machine's own public key in the guest's authorized keys through
 SSH with the base key, so every machine reaches its guest with a key of its
 own.
 
 @param alias - SSH alias of the Mac
 
 @param address - guest address read from the Mac's leases
 
 @param baseKeyPath - the base key on this computer
 
 @param publicKey - the machine's own public key line
 
 @returns the public key line once installed

 @example
 ```ts
 const result = await installMacosMachineKey();
 ```
 */
export async function installMacosMachineKey({
  address,
  alias,
  baseKeyPath,
  publicKey,
}: {
  readonly address: string;
  readonly alias: string;
  readonly baseKeyPath: string;
  readonly publicKey: string;
},): Promise<string> {
  /**
   Public key line as one shell word, so no quoting crosses the guest shell.
   */
  const line = posixQuote(publicKey,);
  /**
   Guest command that writes the key into the account's authorized keys.
   */
  const command = `mkdir -p "$HOME/.ssh" && chmod 700 "$HOME/.ssh" && { grep -qxF ${line} "$HOME/.ssh/authorized_keys" 2>/dev/null || printf '%s\\n' ${line} >> "$HOME/.ssh/authorized_keys"; } && chmod 600 "$HOME/.ssh/authorized_keys" && printf KEY_INSTALLED`;
  /**
   Result of the command.
   */
  const result = await macosGuestExec({
    address,
    alias,
    keyPath: baseKeyPath,
    words: [
      'sh',
      '-c',
      command,
    ],
  },);
  if ((result.exitCode !== 0) || (!result.stdout
    .includes('KEY_INSTALLED',))) {
    throw new Error(`installing the machine's key in its macOS guest on host ${alias} failed with status ${String(result.exitCode,)}`,);
  }
  return publicKey;
}

/**
 Waits until SSH with a key answers inside a freshly booted macOS guest,
 bounded.
 
 @param alias - SSH alias of the Mac
 
 @param address - guest address
 
 @param keyPath - key to reach the guest
 
 @param deadlineMs - longest the wait may last

 @example
 ```ts
 const result = await waitForMacosGuestSsh();
 ```
 */
export async function waitForMacosGuestSsh({
  address,
  alias,
  deadlineMs,
  keyPath,
}: {
  readonly address: string;
  readonly alias: string;
  readonly deadlineMs: number;
  readonly keyPath: string;
},): Promise<void> {
  /**
   When the wait started.
   */
  const startedAt = Date.now();
  while ((Date.now() - startedAt) < deadlineMs) {
    /**
     Answer of one SSH probe.
     */
    // oxlint-disable-next-line no-await-in-loop -- one probe at a time, ending at the deadline
    const probe = await macosGuestExec({
      address,
      alias,
      keyPath,
      words: ['true',],
    },);
    if (probe.exitCode === 0)
      return;
    // oxlint-disable-next-line no-await-in-loop -- wait between probes
    await delay(SSH_PROBE_PAUSE_MS,);
  }
  throw new Error(`macOS guest on host ${alias} did not answer by SSH within ${String(deadlineMs,)} ms`,);
}

/**
 Pushes bytes into a macOS guest file with the given key.
 
 @param alias - SSH alias of the Mac
 
 @param address - guest address
 
 @param keyPath - key to reach the guest
 
 @param guestPath - file to write in the guest
 
 @param content - bytes to write
 
 @returns the guest path

 @example
 ```ts
 const result = await macosGuestPushFile();
 ```
 */
export async function macosGuestPushFile({
  address,
  alias,
  content,
  guestPath,
  keyPath,
}: {
  readonly address: string;
  readonly alias: string;
  readonly content: Buffer;
  readonly guestPath: string;
  readonly keyPath: string;
},): Promise<string> {
  return await utmPushFile({
    address,
    alias,
    content,
    guestPath,
    keyPath,
  },);
}

/**
 Pulls a macOS guest file out with the given key.
 
 @param alias - SSH alias of the Mac
 
 @param address - guest address
 
 @param keyPath - key to reach the guest
 
 @param guestPath - file to read in the guest
 
 @returns its bytes

 @example
 ```ts
 const result = await macosGuestPullFile();
 ```
 */
export async function macosGuestPullFile({
  address,
  alias,
  guestPath,
  keyPath,
}: {
  readonly address: string;
  readonly alias: string;
  readonly guestPath: string;
  readonly keyPath: string;
},): Promise<Buffer> {
  return await utmPullFile({
    address,
    alias,
    guestPath,
    keyPath,
  },);
}

/**
 Asks the macOS guest to shut down through SSH with its key and the base's
 password, as the trial did with `sudo shutdown -h now`. The password is handed
 on standard input and never printed.
 
 @param alias - SSH alias of the Mac
 
 @param address - guest address
 
 @param keyPath - key to reach the guest
 
 @param passwordPath - file holding the base's password on this computer

 @example
 ```ts
 const result = await shutdownMacosGuest();
 ```
 */
export async function shutdownMacosGuest({
  address,
  alias,
  keyPath,
  passwordPath,
}: {
  readonly address: string;
  readonly alias: string;
  readonly keyPath: string;
  readonly passwordPath: string;
},): Promise<void> {
  /**
   Password text, kept in memory only.
   */
  const password = (await readFile(
    passwordPath,
    'utf8',
  )).trim();
  await macosGuestExec({
    address,
    alias,
    input: `${password}\n`,
    keyPath,
    words: [
      'sh',
      '-c',
      'sudo -S -p "" shutdown -h now',
    ],
  },);
}

//endregion Guest commands
