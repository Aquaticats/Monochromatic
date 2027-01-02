/**
 Commands in a Windows for Arm guest over SSH: PowerShell runs through an
 encoded command so quotes, spaces, dollar signs and umlauts cross the Mac's
 SSH and cmd.exe unchanged, both streams and the exit status come back apart,
 the machine's own key is installed through the base key, files cross as base64
 over standard input and output, and the guest shuts down from inside.

 @module
 */

import { setTimeout as delay, } from 'node:timers/promises';

import {
  powerShellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { ExecResult, } from '../../exec.ts';
import { hostCommandFailureDetail, } from '../hosts/host-command-failure-detail.ts';
import { runMacGuestSsh, } from './mac-guest-ssh-transport.ts';
import { describeWindowsGuestSshFailure, } from './windows-guest-ssh-failure.ts';
import { captureWindowsGuestScreen, } from './windows-guest-screendump.ts';
import {
  windowsPowerShellRemoteCommand,
  windowsPowerShellScriptFromWords,
} from './windows-guest-ssh-script.ts';

//region Constants

/**
 Milliseconds between two SSH probes while a fresh guest boots.
 */
const SSH_PROBE_PAUSE_MS = 1_000;

/**
 Milliseconds one SSH probe may take, so the last probe still reports the
 OpenSSH timeout's own words instead of being cut off with no output.
 */
const SSH_PROBE_BOUND_MS = 12_000;

/**
 Milliseconds a probe bound never shrinks below.
 */
const MIN_PROBE_BOUND_MS = 1_000;

/**
 Logger for the Windows SSH commands.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Milliseconds a guest shutdown call may take before it is abandoned; the
 starter process bound follows.
 */
const SHUTDOWN_CALL_BOUND_MS = 30_000;

//endregion Constants



//region Guest commands

/**
 Runs one PowerShell script in a Windows for Arm guest over SSH with the given
 key, returning both streams and the exit status.

 @param alias - SSH alias of the Mac

 @param address - guest loopback address

 @param deadlineMs - longest the call may take, or absent for none

 @param input - text handed to standard input, absent for none

 @param keyPath - machine's or base's private key

 @param port - loopback port QEMU forwards to the guest's SSH

 @param script - PowerShell script text

 @returns captured stdout, stderr and exit code

 @example
 ```ts
 const result = await runWindowsGuestScript({ alias: 'm1', address: '127.0.0.1', keyPath, port, script: 'exit 7' });
 ```
 */
export async function runWindowsGuestScript({
  address,
  alias,
  deadlineMs,
  input,
  keyPath,
  port,
  script,
}: {
  readonly address: string;
  readonly alias: string;
  readonly deadlineMs?: number;
  readonly input?: string;
  readonly keyPath: string;
  readonly port: number;
  readonly script: string;
},): Promise<ExecResult> {
  return await runMacGuestSsh({
    command: windowsPowerShellRemoteCommand(script,),
    ...(deadlineMs === undefined ? {} : { deadlineMs, }),
    ...(input === undefined ? {} : { input, }),
    target: {
      address,
      alias,
      keyPath,
      kind: 'windows',
      port,
    },
  },);
}

/**
 Runs a command in a Windows for Arm guest over SSH, its words becoming a
 PowerShell script whose words stay unchanged.

 @param alias - SSH alias of the Mac

 @param address - guest loopback address

 @param keyPath - machine's own private key

 @param port - loopback port QEMU forwards to the guest's SSH

 @param standardInput - `end` gives an input already at its end, `forward` hands this process's own in

 @param words - words the caller gave

 @returns captured stdout, stderr and exit code

 @example
 ```ts
 const result = await windowsGuestExec({ alias: 'm1', address: '127.0.0.1', keyPath, port, words: ['Write-Output', 'hi'] });
 ```
 */
export async function windowsGuestExec({
  address,
  alias,
  keyPath,
  port,
  standardInput = 'end',
  words,
}: {
  readonly address: string;
  readonly alias: string;
  readonly keyPath: string;
  readonly port: number;
  readonly standardInput?: 'end' | 'forward';
  readonly words: readonly string[];
},): Promise<ExecResult> {
  return await runMacGuestSsh({
    command: windowsPowerShellRemoteCommand(windowsPowerShellScriptFromWords({ words, },),),
    standardInput,
    target: {
      address,
      alias,
      keyPath,
      kind: 'windows',
      port,
    },
  },);
}

/**
 Installs the machine's own public key in the Windows guest's authorized keys
 through SSH with the base key, so every machine reaches its guest with a key
 of its own.

 @param alias - SSH alias of the Mac

 @param address - guest loopback address

 @param baseKeyPath - the base key on this computer

 @param port - loopback port QEMU forwards to the guest's SSH

 @param publicKey - the machine's own public key line

 @returns the public key line once installed

 @example
 ```ts
 const result = await installWindowsMachineKey();
 ```
 */
export async function installWindowsMachineKey({
  address,
  alias,
  baseKeyPath,
  port,
  publicKey,
}: {
  readonly address: string;
  readonly alias: string;
  readonly baseKeyPath: string;
  readonly port: number;
  readonly publicKey: string;
},): Promise<string> {
  /**
   Public key line as a PowerShell single-quoted literal.
   */
  const line = powerShellQuote(publicKey,);
  /**
   PowerShell script that adds the key to whichever authorized-keys file the
   guest's OpenSSH server uses: the Administrators file when it stands, and the
   account's own file otherwise, each written without a byte-order mark.
   */
  const script = `$line = ${line}
$admin = Join-Path $env:ProgramData 'ssh\\administrators_authorized_keys'
$user = Join-Path $env:USERPROFILE '.ssh\\authorized_keys'
if (Test-Path -LiteralPath $admin) {
  try {
    $present = Select-String -LiteralPath $admin -SimpleMatch -Pattern $line -Quiet
    if (-not $present) { [System.IO.File]::AppendAllText($admin, ($line + "\`n"), (New-Object System.Text.UTF8Encoding($false))) }
  } catch { }
}
New-Item -ItemType Directory -Force -Path (Split-Path $user) | Out-Null
if (-not (Test-Path -LiteralPath $user) -or -not (Select-String -LiteralPath $user -SimpleMatch -Pattern $line -Quiet)) {
  [System.IO.File]::AppendAllText($user, ($line + "\`n"), (New-Object System.Text.UTF8Encoding($false)))
}
Write-Output 'KEY_INSTALLED'`;
  /**
   Result of the command.
   */
  const result = await runWindowsGuestScript({
    address,
    alias,
    keyPath: baseKeyPath,
    port,
    script,
  },);
  if ((result.exitCode !== 0) || (!result.stdout
    .includes('KEY_INSTALLED',))) {
    throw new Error(`installing the machine's key in its Windows guest on host ${alias} failed with status ${String(result.exitCode,)}${hostCommandFailureDetail(result,)}`,);
  }
  return publicKey;
}

/**
 Takes the timeout picture when the attempt folder is known, logging a failed
 picture call instead of replacing the SSH failure.

 @param args - Mac alias and optional attempt folder

 @returns picture path on the Mac, or empty when no picture could be taken
 */
async function timeoutScreenshotPath(args: {
  readonly alias: string;
  readonly folder?: string;
},): Promise<string> {
  if (args.folder === undefined)
    return '';
  try {
    return await captureWindowsGuestScreen({
      alias: args.alias,
      folder: args.folder,
    },);
  }
  catch (error: unknown) {
    tagged({
      tag: waitForWindowsGuestSsh.name,
      l,
    },)
      .debug(`taking the timeout picture failed: ${caughtValueText(error,)}`,);
    return '';
  }
}

/**
 Waits until SSH with a key answers inside a freshly booted Windows guest,
 bounded.

 @param alias - SSH alias of the Mac

 @param address - guest loopback address

 @param deadlineMs - longest the wait may last

 @param folder - attempt folder for a timeout picture, when known

 @param keyPath - key to reach the guest

 @param port - loopback port QEMU forwards to the guest's SSH

 @example
 ```ts
 await waitForWindowsGuestSsh();
 ```
 */
export async function waitForWindowsGuestSsh({
  address,
  alias,
  deadlineMs,
  folder,
  keyPath,
  port,
}: {
  readonly address: string;
  readonly alias: string;
  readonly deadlineMs: number;
  readonly folder?: string;
  readonly keyPath: string;
  readonly port: number;
},): Promise<void> {
  /**
   When the wait started.
   */
  const startedAt = Date.now();
  /**
   Last informative answer of one SSH probe, for the timeout's error.
   */
  const state: { probe: ExecResult } = {
    probe: {
      exitCode: 0,
      stderr: '',
      stdout: '',
    },
  };
  while ((Date.now() - startedAt) < deadlineMs) {
    /**
     Milliseconds remaining before the deadline.
     */
    const remaining = deadlineMs - (Date.now() - startedAt);
    /**
     Bound of this probe, never below the minimum or the deadline.
     */
    const probeBound = Math.max(
      MIN_PROBE_BOUND_MS,
      remaining,
    );
    /**
     Bound of this probe capped at the probe bound.
     */
    const probeLimit = Math.min(
      SSH_PROBE_BOUND_MS,
      probeBound,
    );
    /**
     Answer of one SSH probe.
     */
    // oxlint-disable-next-line no-await-in-loop -- one probe at a time, ending at the deadline
    const probe = await runWindowsGuestScript({
      address,
      alias,
      deadlineMs: probeLimit,
      keyPath,
      port,
      script: "Write-Output 'MVM_READY'",
    },);
    /**
     Whether the probe answered ready.
     */
    const ready = probe.stdout
      .includes('MVM_READY',);
    if ((probe.exitCode === 0) && ready)
      return;
    /**
     Probe streams joined and trimmed, to know whether it said anything.
     */
    const probeText = `${probe.stderr}\n${probe.stdout}`.trim();
    if (probeText !== '') {
      state.probe = probe;
    }
    else if (remaining <= SSH_PROBE_BOUND_MS) {
      /**
       Previous probe answer.
       */
      const last = state.probe;
      /**
       Whether the previous probe was quiet.
       */
      const lastStderrEmpty = last.stderr === '';
      /**
       Whether the previous probe printed nothing.
       */
      const lastStdoutEmpty = last.stdout === '';
      if (lastStderrEmpty && lastStdoutEmpty)
        state.probe = probe;
    }
    /**
     Milliseconds remaining after the probe.
     */
    const afterProbe = deadlineMs - (Date.now() - startedAt);
    if (afterProbe > 0) {
      // oxlint-disable-next-line no-await-in-loop -- wait between probes
      await delay(
        Math.min(
          SSH_PROBE_PAUSE_MS,
          afterProbe,
        ),
      );
    }
  }
  /**
   Picture path taken at the moment of the timeout, when the attempt folder is known.
   */
  const screenshotPath = await timeoutScreenshotPath({
    alias,
    ...(folder === undefined ? {} : { folder, }),
  },);
  throw new Error(`Windows guest on host ${alias} did not answer by SSH within ${String(deadlineMs,)} ms: ${describeWindowsGuestSshFailure({
    result: state.probe,
    ...(screenshotPath === '' ? {} : { screenshotPath, }),
  },)}`,);
}

/**
 Pushes bytes into a Windows guest file through SSH, base64 over standard
 input so binary content arrives unchanged.

 @param alias - SSH alias of the Mac

 @param address - guest loopback address

 @param content - bytes to write

 @param guestPath - file to write in the guest

 @param keyPath - key to reach the guest

 @param port - loopback port QEMU forwards to the guest's SSH

 @returns the guest path

 @example
 ```ts
 await windowsGuestPushFile();
 ```
 */
export async function windowsGuestPushFile({
  address,
  alias,
  content,
  guestPath,
  keyPath,
  port,
}: {
  readonly address: string;
  readonly alias: string;
  readonly content: Buffer;
  readonly guestPath: string;
  readonly keyPath: string;
  readonly port: number;
},): Promise<string> {
  /**
   PowerShell script decoding the standard input's base64 into the file.
   */
  const script = `$encoded = [Console]::In.ReadLine()
$target = ${powerShellQuote(guestPath,)}
$parent = Split-Path -Parent $target
if ($parent) { New-Item -ItemType Directory -Force -Path $parent | Out-Null }
[System.IO.File]::WriteAllBytes($target, [Convert]::FromBase64String($encoded))
Write-Output 'PUSHED'`;
  /**
   Answer of the guest command.
   */
  const result = await runWindowsGuestScript({
    address,
    alias,
    // One line: the SSH server of Windows sometimes never says that the input ended.
    input: `${content.toString('base64',)}\n`,
    keyPath,
    port,
    script,
  },);
  if (result.exitCode !== 0) {
    throw new Error(`pushing ${guestPath} into the Windows guest failed with status ${String(result.exitCode,)}: ${result.stderr
      .trim()}`,);
  }
  return guestPath;
}

/**
 Pulls a Windows guest file out through SSH, base64 decoded from standard
 output so binary content arrives unchanged.

 @param alias - SSH alias of the Mac

 @param address - guest loopback address

 @param guestPath - file to read in the guest

 @param keyPath - key to reach the guest

 @param port - loopback port QEMU forwards to the guest's SSH

 @returns its bytes

 @example
 ```ts
 const bytes = await windowsGuestPullFile();
 ```
 */
export async function windowsGuestPullFile({
  address,
  alias,
  guestPath,
  keyPath,
  port,
}: {
  readonly address: string;
  readonly alias: string;
  readonly guestPath: string;
  readonly keyPath: string;
  readonly port: number;
},): Promise<Buffer> {
  /**
   PowerShell script writing the file's bytes as base64 text, without a line
   ending.
   */
  const script = `[Console]::Out.Write([Convert]::ToBase64String([System.IO.File]::ReadAllBytes(${powerShellQuote(guestPath,)})))`;
  /**
   Answer of the guest command.
   */
  const result = await runWindowsGuestScript({
    address,
    alias,
    keyPath,
    port,
    script,
  },);
  if (result.exitCode !== 0) {
    throw new Error(`pulling ${guestPath} out of the Windows guest failed with status ${String(result.exitCode,)}: ${result.stderr
      .trim()}`,);
  }
  return Buffer.from(
    result.stdout
      .trim(),
    'base64',
  );
}

/**
 Asks the Windows guest to shut down from inside through SSH, bounded; the
 starter process then ends and its folder is removed by the caller.

 @param alias - SSH alias of the Mac

 @param address - guest loopback address

 @param keyPath - key to reach the guest

 @param port - loopback port QEMU forwards to the guest's SSH

 @example
 ```ts
 await shutdownWindowsGuest();
 ```
 */
export async function shutdownWindowsGuest({
  address,
  alias,
  keyPath,
  port,
}: {
  readonly address: string;
  readonly alias: string;
  readonly keyPath: string;
  readonly port: number;
},): Promise<void> {
  await runWindowsGuestScript({
    address,
    alias,
    deadlineMs: SHUTDOWN_CALL_BOUND_MS,
    keyPath,
    port,
    script: 'shutdown.exe /s /t 0',
  },);
}

//endregion Guest commands
