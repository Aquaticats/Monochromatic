/**
 SSH to a Linux guest on the Mac by way of the Mac: this computer reaches the
 guest through the host's SSH alias (`-J`), with the key this computer keeps for
 that machine.

 @module
 */

import {
  access,
  mkdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import nanoSpawn, { SubprocessError, } from 'nano-spawn';

import type { ExecResult, } from '../../exec.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import { parseToolCommand, } from '../../libvirt-tools.ts';
import { spawn, } from '../../spawn.ts';
import { OPENSSH_REMEDY, } from '../hetzner/config.ts';
import { VM_PREFIX, } from '../../config.ts';
import {
  UTM_SSH_COMMAND_ENV,
  utmDataDir,
} from './config.ts';
import { posixQuote, } from './utmctl.ts';

//region Constants

/**
 Account the base image's cloud-init creates in every guest.
 */
export const UTM_GUEST_USER = 'mvm';

/**
 The command that runs `ssh` to a guest: the environment names it as a JSON
 array, or `ssh` on `PATH`.

 @returns executable and its leading words

 @example
 ```ts
 const [program] = utmSshCommand(); // 'ssh'
 ```
 */
export function utmSshCommand(): readonly [string, ...string[]] {
  /**
   Value of the variable, empty text when unset.
   */
  const value = (process.env[UTM_SSH_COMMAND_ENV] ?? '').trim();
  if (value === '')
    return ['ssh',];
  return parseToolCommand({
    example: JSON.stringify(['ssh',],),
    value,
    variable: UTM_SSH_COMMAND_ENV,
  },);
}

//endregion Constants

//region Keys

/** @returns folder holding the base's own keypair */
export function baseKeyDir(): string {
  return join(
    utmDataDir(),
    'base',
  );
}

/** @returns folder holding one machine's own keypair */
export function machineKeyDir({ uuid, }: { readonly uuid: string; },): string {
  return join(
    utmDataDir(),
    'keys',
    uuid,
  );
}

/**
 Makes an ed25519 keypair in a folder when none stands there yet.

 @param dir - folder to keep the keypair in

 @returns path of the private key and the public key line

 @throws Error when `ssh-keygen` is not on `PATH`
 */
export async function ensureKeypair({ dir, }: { readonly dir: string; },): Promise<{
  readonly privateKeyPath: string;
  readonly publicKey: string;
}> {
  /**
   Private key path.
   */
  const privateKeyPath = join(
    dir,
    'id_ed25519',
  );
  try {
    await access(privateKeyPath,);
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    await mkdir(
      dir,
      { recursive: true, },
    );
    await spawn({
      args: [
        '-t',
        'ed25519',
        '-f',
        privateKeyPath,
        '-N',
        '',
        '-C',
        'mvm',
        '-q',
      ],
      command: 'ssh-keygen',
      notFoundRemedy: OPENSSH_REMEDY,
    },);
  }
  return {
    privateKeyPath,
    publicKey: (await readFile(
      `${privateKeyPath}.pub`,
      'utf8',
    )).trim(),
  };
}

//endregion Keys

//region Arguments

/**
 Builds ssh's arguments for one command in a guest, through the Mac's alias.

 @param alias - SSH alias of the Mac

 @param address - guest address UTM answered

 @param keyPath - this machine's private key

 @param command - line the guest shell reads

 @returns arguments after ssh's own

 @example
 ```ts
 guestSshArgs({ alias: 'm1', address: '192.0.2.5', keyPath: '/k', command: 'true' });
 ```
 */
export function guestSshArgs({
  address,
  alias,
  command,
  keyPath,
}: {
  readonly alias: string;
  readonly address: string;
  readonly keyPath: string;
  readonly command: string;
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
    'ConnectTimeout=10',
    '-l',
    UTM_GUEST_USER,
    address,
    command,
  ];
}

//endregion Arguments

//region Running

/**
 Runs one ssh call to a guest and returns its exit status and both streams.

 @param args - arguments after ssh's own

 @param input - text handed to standard input, when any

 @returns status and streams
 */
async function runGuestSsh({
  args,
  input,
}: {
  readonly args: readonly string[];
  readonly input?: string;
},): Promise<ExecResult> {
  /**
   Command and leading words.
   */
  const [program, ...leading] = utmSshCommand();
  try {
    /**
     What a successful call printed.
     */
    const result = await nanoSpawn(
      program,
      [
        ...leading,
        ...args,
      ],
      {
        ...(input === undefined ? { stdin: 'ignore', } : { input, }),
      },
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
 Runs a command in a guest, its words becoming the line the guest shell reads.

 @param alias - SSH alias of the Mac

 @param address - guest address

 @param keyPath - machine's private key

 @param standardInput - `end` gives an input already at its end, `forward` hands this process's own in

 @param words - words the caller gave

 @returns captured stdout, stderr and exit code

 @example
 ```ts
 const result = await utmGuestExec({ alias: 'm1', address, keyPath, words: ['echo', 'hi'] });
 ```
 */
export async function utmGuestExec({
  address,
  alias,
  keyPath,
  standardInput = 'end',
  words,
}: {
  readonly alias: string;
  readonly address: string;
  readonly keyPath: string;
  readonly standardInput?: 'end' | 'forward';
  readonly words: readonly string[];
},): Promise<ExecResult> {
  if (standardInput === 'forward') {
    /**
     Command and leading words.
     */
    const [program, ...leading] = utmSshCommand();
    try {
      /**
       Successful call's streams.
       */
      const result = await nanoSpawn(
        program,
        [
          ...leading,
          ...guestSshArgs({
            address,
            alias,
            command: shellLineFromWords({
              osFamily: 'linux',
              words,
            },),
            keyPath,
          },),
        ],
        { stdin: 'inherit', },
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
  return await runGuestSsh({
    args: guestSshArgs({
      address,
      alias,
      command: shellLineFromWords({
        osFamily: 'linux',
        words,
      },),
      keyPath,
    },),
  },);
}

/**
 Pushes bytes into a guest file through SSH, base64 encoded so the stream stays
 text and binary content arrives unchanged.

 @param alias - SSH alias of the Mac

 @param address - guest address

 @param keyPath - machine's private key

 @param guestPath - file to write in the guest

 @param content - bytes to write

 @returns the guest path

 @example
 ```ts
 await utmPushFile({ alias: 'm1', address, content: Buffer.from('x'), guestPath: '/tmp/x', keyPath });
 ```
 */
export async function utmPushFile({
  address,
  alias,
  content,
  guestPath,
  keyPath,
}: {
  readonly alias: string;
  readonly address: string;
  readonly content: Buffer;
  readonly guestPath: string;
  readonly keyPath: string;
},): Promise<string> {
  /**
   Base64 text of the content.
   */
  const encoded = content.toString('base64',);
  /**
   Answer of the guest command.
   */
  const result = await runGuestSsh({
    args: guestSshArgs({
      address,
      alias,
      command: `sh -c ${posixQuote(`base64 -d > ${posixQuote(guestPath,)}`,)}`,
      keyPath,
    },),
    input: encoded,
  },);
  if (result.exitCode !== 0) {
    throw new Error(`pushing ${guestPath} into the guest failed with status ${String(result.exitCode,)}: ${result.stderr.trim()}`,);
  }
  return guestPath;
}

/**
 Pulls a guest file out through SSH, base64 decoded so binary content arrives
 unchanged.

 @param alias - SSH alias of the Mac

 @param address - guest address

 @param keyPath - machine's private key

 @param guestPath - file to read in the guest

 @returns its bytes

 @example
 ```ts
 const bytes = await utmPullFile({ alias: 'm1', address, guestPath: '/tmp/x', keyPath });
 ```
 */
export async function utmPullFile({
  address,
  alias,
  guestPath,
  keyPath,
}: {
  readonly alias: string;
  readonly address: string;
  readonly guestPath: string;
  readonly keyPath: string;
},): Promise<Buffer> {
  /**
   Answer of the guest command.
   */
  const result = await runGuestSsh({
    args: guestSshArgs({
      address,
      alias,
      command: `sh -c ${posixQuote(`base64 < ${posixQuote(guestPath,)}`,)}`,
      keyPath,
    },),
  },);
  if (result.exitCode !== 0) {
    throw new Error(`pulling ${guestPath} out of the guest failed with status ${String(result.exitCode,)}: ${result.stderr.trim()}`,);
  }
  return Buffer.from(
    result.stdout.replaceAll(/\s/gu, '',),
    'base64',
  );
}

/**
 Waits until SSH answers inside a freshly booted guest, bounded.

 @param alias - SSH alias of the Mac

 @param address - guest address

 @param keyPath - machine's private key

 @param deadlineMs - longest the wait may last

 @example
 ```ts
 await waitForGuestSsh({ alias: 'm1', address, deadlineMs: 60000, keyPath });
 ```
 */
export async function waitForGuestSsh({
  address,
  alias,
  deadlineMs,
  keyPath,
}: {
  readonly alias: string;
  readonly address: string;
  readonly deadlineMs: number;
  readonly keyPath: string;
},): Promise<void> {
  /**
   When the wait started.
   */
  const startedAt = Date.now();
  while ((Date.now() - startedAt) < deadlineMs) {
    // oxlint-disable-next-line no-await-in-loop -- one probe at a time, ending at the deadline
    const probe = await runGuestSsh({
      args: guestSshArgs({
        address,
        alias,
        command: 'true',
        keyPath,
      },),
    },);
    if (probe.exitCode === 0)
      return;
    // oxlint-disable-next-line no-await-in-loop -- wait between probes
    await new Promise(function pause(resolve,) {
      setTimeout(
        resolve,
        1_000,
      );
    },);
  }
  throw new Error(`guest at ${address} on host ${alias} did not answer by SSH within ${String(deadlineMs,)} ms`,);
}

//endregion Running
