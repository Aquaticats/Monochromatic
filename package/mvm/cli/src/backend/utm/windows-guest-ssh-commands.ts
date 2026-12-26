/**
 Commands in a Windows for Arm guest over SSH: PowerShell runs through an
 encoded command so quotes, spaces, dollar signs and umlauts cross the Mac's
 SSH and cmd.exe unchanged, both streams and the exit status come back apart,
 the machine's own key is installed through the base key, files cross as base64
 over standard input and output, and the guest shuts down from inside.

 @module
 */

import { setTimeout as delay, } from 'node:timers/promises';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { ExecResult, } from '../../exec.ts';
import { runMacGuestSsh, } from './mac-guest-ssh-transport.ts';
import { describeWindowsGuestSshFailure, } from './windows-guest-ssh-failure.ts';
import { captureWindowsGuestScreen, } from './windows-guest-screendump.ts';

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
 Logger for the Windows SSH commands.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Milliseconds a guest shutdown call may take before it is abandoned; the
 starter process bound follows.
 */
const SHUTDOWN_CALL_BOUND_MS = 30_000;

/**
 Prefix of the remote command that starts a PowerShell script encoded as
 UTF-16LE base64, safe through cmd.exe and sshd on the Windows guest.
 */
const POWERSHELL_REMOTE_PREFIX = 'powershell.exe -NoProfile -NonInteractive -EncodedCommand ';

//endregion Constants

//region Quoting and scripts

/**
 Quotes text as one PowerShell single-quoted literal.

 @param text - text to quote

 @returns the quoted literal

 @example
 ```ts
 windowsPowerShellQuoted("it's"); // "'it''s'"
 ```
 */
export function windowsPowerShellQuoted(text: string,): string {
  return `'${text.replaceAll(
    "'",
    "''",
  )}'`;
}

/**
 Encodes one PowerShell script for `powershell -EncodedCommand`.

 @param script - script text

 @returns base64 of its UTF-16LE bytes

 @example
 ```ts
 windowsPowerShellEncoded('exit 7');
 ```
 */
export function windowsPowerShellEncoded(script: string,): string {
  return Buffer.from(
    script,
    'utf16le',
  )
    .toString('base64',);
}

/**
 Builds the PowerShell script from the caller's words. One word is the whole
 line the guest's PowerShell reads; several words are quoted as single-quoted
 literals and called by the call operator, so each reaches the command as the
 one word the caller gave, with quotes, spaces, dollar signs and umlauts kept.

 The script turns off PowerShell's output encoding mismatch, exits with the
 last native command's status when there was one, and turns an uncaught error
 into status 1 with its message on standard error.

 @param words - words the caller gave after `--`

 @returns PowerShell script text

 @throws Error when the caller gave no word

 @example
 ```ts
 windowsPowerShellScriptFromWords({ words: ['Write-Output', 'a b'] });
 ```
 */
export function windowsPowerShellScriptFromWords({
  words,
}: {
  readonly words: readonly string[];
},): string {
  /**
   First word, which is the whole line when the caller gave only one.
   */
  const [only, ...rest] = words;
  if (only === undefined) {
    throw new Error('mvm exec needs a command: give one word, the whole PowerShell line, as in `mvm exec <name> -- \'Write-Output hi\'`',);
  }
  /**
   Body PowerShell runs: the whole line when one word was given, otherwise the
   words as a command with literal arguments.
   */
  const body = (rest.length === 0)
    ? only
    : `& ${
      [
        only,
        ...rest,
      ].map(function quoted(word,) {
        return windowsPowerShellQuoted(word,);
      },)
        .join(' ',)
    }`;
  return `$OutputEncoding = [System.Text.UTF8Encoding]::new($false)
[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)
$ProgressPreference = 'SilentlyContinue'
$ErrorActionPreference = 'Stop'
try {
${body}
if ($null -ne $LASTEXITCODE) { exit $LASTEXITCODE }
} catch {
[Console]::Error.WriteLine($_.Exception.Message)
exit 1
}`;
}

/**
 Builds the remote command line an ssh call gives the Windows guest's SSH
 server for one PowerShell script.

 @param script - PowerShell script text

 @returns remote command line

 @example
 ```ts
 windowsPowerShellRemoteCommand('Write-Output hi');
 ```
 */
function windowsPowerShellRemoteCommand(script: string,): string {
  return `${POWERSHELL_REMOTE_PREFIX}${windowsPowerShellEncoded(script,)}`;
}

//endregion Quoting and scripts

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
  const line = windowsPowerShellQuoted(publicKey,);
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
    throw new Error(`installing the machine's key in its Windows guest on host ${alias} failed with status ${String(result.exitCode,)}`,);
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
     Answer of one SSH probe.
     */
    // oxlint-disable-next-line no-await-in-loop -- one probe at a time, ending at the deadline
    const probe = await runWindowsGuestScript({
      address,
      alias,
      deadlineMs: Math.min(SSH_PROBE_BOUND_MS, Math.max(1_000, remaining,),),
      keyPath,
      port,
      script: "Write-Output 'MVM_READY'",
    },);
    if ((probe.exitCode === 0) && probe.stdout.includes('MVM_READY',))
      return;
    const probeText = `${probe.stderr}\n${probe.stdout}`.trim();
    if (probeText !== '')
      state.probe = probe;
    else if ((remaining <= SSH_PROBE_BOUND_MS) && (state.probe.stderr === '') && (state.probe.stdout === ''))
      state.probe = probe;
    /**
     Milliseconds remaining after the probe.
     */
    const afterProbe = deadlineMs - (Date.now() - startedAt);
    if (afterProbe > 0) {
      // oxlint-disable-next-line no-await-in-loop -- wait between probes
      await delay(Math.min(SSH_PROBE_PAUSE_MS, afterProbe,),);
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
  const script = `$encoded = [Console]::In.ReadToEnd()
$target = ${windowsPowerShellQuoted(guestPath,)}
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
    input: content.toString('base64',),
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
  const script = `[Console]::Out.Write([Convert]::ToBase64String([System.IO.File]::ReadAllBytes(${windowsPowerShellQuoted(guestPath,)})))`;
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
