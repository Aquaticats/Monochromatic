/**
 The SSH call through the Mac's alias to reach one macOS or Windows for Arm
 guest with the machine's own key: its arguments, both streams, the exit status
 and an optional bound. No address or secret is printed.

 @module
 */

import nanoSpawn, { SubprocessError, } from 'nano-spawn';

import type { ExecResult, } from '../../exec.ts';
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
  return [
    '-i',
    target.keyPath,
    '-J',
    target.alias,
    ...((target.port === undefined) ? [] : ['-p', String(target.port,),]),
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
   Spawn options carrying standard input and any deadline.
   */
  const options = {
    ...((input !== undefined)
      ? { input, }
      : (standardInput === 'forward')
        ? { stdin: 'inherit' as const, }
        : { stdin: 'ignore' as const, }),
    ...((deadlineMs === undefined) ? {} : { timeout: deadlineMs, }),
  };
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

//endregion Running
