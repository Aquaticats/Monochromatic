/**
 The SSH call through the Mac's alias to reach one macOS or Windows for Arm
 guest with the machine's own key: its arguments, both streams, the exit status
 and an optional bound. No address or secret is printed.

 @module
 */

import type { ExecResult, } from '../../exec.ts';
import { isMissingExecutable, } from '../../spawn-errors.ts';
import { runCommandKeepingItsOutput, } from '../running-a-command-keeping-its-output.ts';
import type { MacGuestKind, } from './mac-guest-starter.ts';
import {
  MACOS_GUEST_USER,
  WINDOWS_GUEST_USER,
} from './mac-guest-secrets.ts';
import { utmSshCommand, } from './utm-ssh-keys.ts';

//region Types

/**
 What one guest SSH call needs to know: which host and guest to reach, with
 which key, and on which loopback port for a Windows guest.
 */
export type MacGuestSshTarget = {
  readonly address: string;
  readonly alias: string;
  readonly keyPath: string;
  readonly kind: MacGuestKind;
  readonly port?: number;
};

//endregion Types

//region Arguments

/**
 Builds ssh's arguments for one command in a Mac guest through the Mac's
 alias, quiet on success so no address is printed.

 @param target - guest kind, Mac alias, guest address, key and optional port

 @param command - line the guest shell or PowerShell reads

 @returns arguments after ssh's own

 @example
 ```ts
 macGuestSshArgs({ target: { kind: 'macos', alias: 'm1', address: '192.0.2.5', keyPath: '/k' }, command: 'true' });
 ```
 */
export function macGuestSshArgs({
  command,
  target,
}: {
  readonly command: string;
  readonly target: MacGuestSshTarget;
},): readonly string[] {
  /**
   Guest account of this kind.
   */
  const user = (target.kind === 'macos') ? MACOS_GUEST_USER : WINDOWS_GUEST_USER;
  /**
   Port words when a port is given.
   */
  const portWords = (target.port === undefined)
    ? []
    : [
      '-p',
      String(target.port,),
    ];
  return [
    '-i',
    target.keyPath,
    '-J',
    target.alias,
    ...portWords,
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
    user,
    target.address,
    command,
  ];
}

//endregion Arguments

//region Running

/**
 Runs one ssh call to a Mac guest and returns its exit status and both streams.

 @param target - guest kind, Mac alias, guest address, key and optional port

 @param command - line the guest shell or PowerShell reads

 @param input - text handed to standard input, absent for none

 @param standardInput - `end` gives an input already at its end, `forward` hands this process's own in

 @param deadlineMs - longest the call may take, or absent for none

 @returns captured stdout, stderr and exit code

 @example
 ```ts
 const result = await runMacGuestSsh({ command: 'true', target });
 ```
 */
export async function runMacGuestSsh({
  command,
  deadlineMs,
  input,
  standardInput = 'end',
  target,
}: {
  readonly command: string;
  readonly deadlineMs?: number;
  readonly input?: string;
  readonly standardInput?: 'end' | 'forward';
  readonly target: MacGuestSshTarget;
},): Promise<ExecResult> {
  /**
   Program and leading words of ssh.
   */
  const [program, ...leading] = utmSshCommand();
  /**
   Arguments of ssh.
   */
  const args = macGuestSshArgs({
    command,
    target,
  },);
  /**
   Whether the call forwards standard input.
   */
  const forwardStdin = standardInput === 'forward';
  try {
    /**
     What ssh answered, with both streams kept byte for byte.
     */
    const answer = await runCommandKeepingItsOutput({
      args: [
        ...leading,
        ...args,
      ],
      executable: program,
      ...(deadlineMs === undefined ? {} : { timeoutMs: deadlineMs, }),
      ...(forwardStdin ? { forwardStdin, } : {}),
      ...(input === undefined ? {} : { input, }),
    },);
    return {
      exitCode: answer.status ?? 255,
      stderr: answer.stderr,
      stdout: answer.stdout,
    };
  }
  catch (error: unknown) {
    if (isMissingExecutable(error,)) {
      return {
        exitCode: 255,
        stderr: '',
        stdout: '',
      };
    }
    throw error;
  }
}

//endregion Running
