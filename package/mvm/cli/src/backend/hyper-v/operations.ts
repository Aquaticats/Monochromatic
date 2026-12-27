/**
 The Hyper-V host backend's shared pieces and its assembled {@link Backend}:
 where the base disk lies, how one PowerShell script runs on the host, what
 state the noted machines stand in, and the clean-up a cut-off create uses.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type {
  Backend,
  CreatedMachine,
  DestroyTarget,
} from '../types.ts';
import type { ExecResult, } from '../../exec.ts';
import {
  hostsForBackend,
} from '../hosts/config.ts';
import {
  hostRootFolder,
} from '../hosts/host-files.ts';
import type {
  HostAskMachineStates,
  HostEndMachine,
  HostEndOutcome,
  HostMachineStateAnswer,
} from '../hosts/host-machine.ts';
import { readHostNotes, } from '../hosts/host-note.ts';
import type { HostNote, } from '../hosts/host-note-json.ts';
import {
  runOnHost,
} from '../hosts/ssh-command-run.ts';
import {
  hostBackend,
} from '../hosts/host-backend.ts';
import { hyperVBaseOf, } from './base-image.ts';
import {
  bakeHyperVDevToolsBase,
} from './base-image-bake-on-host.ts';
import {
  HYPER_V_BASE_BAKE_HOST_ENV,
} from './base-image-bake-on-host-start.ts';
import {
  cutOffCreateCleared,
  cutOffCreateCleanUpScript,
  parseCutOffCreateOutcome,
} from './cut-off-create.ts';
import { powerShellSingleQuoted, } from './maker-identity.ts';

const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Environment variable naming a base disk on the host other than the default the
 one place below picks, for a throwaway base and for tests.
 */
export const HYPER_V_BASE_DISK_ENV = 'MVM_HYPER_V_BASE_DISK';

/**
 Environment variable naming the local folder machine keys are kept in.
 */
export const HYPER_V_DATA_DIR_ENV = 'MVM_HYPER_V_DATA_DIR';

/**
 Environment variable naming the local `ssh` program, as a JSON array of
 non-empty strings, for tests.
 */
export const HYPER_V_GUEST_SSH_COMMAND_ENV = 'MVM_HYPER_V_GUEST_SSH_COMMAND';

//endregion Constants

//region Host and paths

/**
 The one host offering the hyper-v backend, or the alias the call named.

 @param host - host alias the call named, or absent

 @returns host alias

 @throws Error when several hosts offer it and none was named

 @example
 ```ts
 await hyperVHostAlias({ host: 'x13-win' }); // 'x13-win'
 ```
 */
export async function hyperVHostAlias({ host, }: { readonly host?: string; } = {},): Promise<string> {
  /**
   Hosts offering the backend.
   */
  const hosts = await hostsForBackend({
    backend: 'hyper-v',
    ...(host === undefined ? {} : { host, }),
  },);
  /**
   First host, the only one when no alias was named.
   */
  const [entry,] = hosts;
  if (entry === undefined)
    throw new Error('no host offers the hyper-v backend',);
  return entry.alias;
}

/**
 Ignores progress lines when no sink was given.
 */
function ignoreProgressLine(): void {
  // Nothing to report when no progress sink was given.
}

/**
 Path of the read-only base disk on the host, from the base image maker or the
 override the environment names for a throwaway base.

 @param alias - SSH alias of the host

 @param onLine - progress sink for lines the base maker prints

 @returns the base disk path on the host

 @example
 ```ts
 const basePath = await hyperVBaseDiskPath({
   alias: 'x13-win',
   onLine: function say(line) { console.log(line); },
 });
 ```
 */
export async function hyperVBaseDiskPath({
  alias,
  onLine = ignoreProgressLine,
}: {
  readonly alias: string;
  readonly onLine?: (line: string,) => void;
},): Promise<string> {
  /**
   Override the environment names, empty text when unset.
   */
  const override = (process.env[HYPER_V_BASE_DISK_ENV] ?? '').trim();
  if (override !== '')
    return override;
  return await hyperVBaseOf({
    host: {
      alias,
      backends: ['hyper-v',],
    },
    onLine,
  },);
}

/**
 Attempt folder on the host for one machine name. A machine's note accounts for
 it by name, and a previous attempt of the same name is ended before this one
 starts.

 @param name - machine name

 @returns folder path on the host

 @example
 ```ts
 hyperVMachineFolder({ name: 'linux-1' }); // 'C:\\ProgramData\\mvm\\linux-1'
 ```
 */
export function hyperVMachineFolder({ name, }: { readonly name: string; },): string {
  return `${hostRootFolder('windows',)}\\${name}`;
}

//endregion Host and paths

//region PowerShell

/**
 Encodes one PowerShell script for `powershell -EncodedCommand`.

 @param script - script text

 @returns base64 of its UTF-16LE bytes

 @example
 ```ts
 const encoded = powerShellEncodedCommand("Write-Output 'ready'");
 ```
 */
export function powerShellEncodedCommand(script: string,): string {
  return Buffer.from(
    script,
    'utf16le',
  )
    .toString('base64',);
}

/**
 Runs one PowerShell script on a host and returns its status and streams.

 @param alias - SSH alias of the host

 @param script - PowerShell text to run

 @param deadlineMs - how long the call may take

 @param input - text handed to its standard input, when any

 @returns status and both streams

 @example
 ```ts
 const answer = await runHostPowerShell({
   alias: 'x13-win',
   deadlineMs: 30_000,
   script: "Write-Output 'ready'",
 });
 ```
 */
export async function runHostPowerShell({
  alias,
  deadlineMs,
  input,
  script,
  signal,
}: {
  readonly alias: string;
  readonly script: string;
  readonly deadlineMs?: number;
  readonly input?: string;
  readonly signal?: AbortSignal;
},): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  return await runOnHost({
    alias,
    words: [
      'powershell',
      '-NoProfile',
      '-NonInteractive',
      '-EncodedCommand',
      powerShellEncodedCommand(script,),
    ],
    ...(deadlineMs === undefined ? {} : { deadlineMs, }),
    ...(input === undefined ? {} : { input, }),
    ...(signal === undefined ? {} : { signal, }),
  },);
}

//endregion PowerShell

//region States

/**
 PowerShell that prints one `STATE <attempt> <state>` line for every noted
 machine, looking a ready note's machine up by its identifier and an unfinished
 note's machine up by its attempt folder, never by a name.

 @param notes - notes standing on the host

 @returns PowerShell statements

 @example
 ```ts
 const script = machineStatesScript({ notes: await readHyperVNotes('x13-win') });
 ```
 */
export function machineStatesScript({ notes, }: { readonly notes: readonly HostNote[]; },): string {
  /**
   Lines collected for the script.
   */
  const lines: string[] = [];
  for (const note of notes) {
    /**
     Quoted attempt identifier.
     */
    const quotedAttempt = powerShellSingleQuoted(note.attempt,);
    if (note.state === 'ready') {
      lines.push(
        `$mvmVm = Get-VM -Id ${powerShellSingleQuoted(note.machineId,)} -ErrorAction SilentlyContinue`,
        `if ($null -eq $mvmVm) { Write-Output ("STATE " + ${quotedAttempt} + " ended") } else { Write-Output ("STATE " + ${quotedAttempt} + " " + $mvmVm.State) }`,
      );
    }
    else {
      lines.push(
        `$mvmVm = @(Get-VM | Where-Object { ($_.Path -eq ${powerShellSingleQuoted(note.folder,)}) -or $_.Path.StartsWith(${powerShellSingleQuoted(note.folder,)} + "\\", [StringComparison]::OrdinalIgnoreCase) } | Select-Object -First 1)`,
        `if ($mvmVm.Count -eq 0) { Write-Output ("STATE " + ${quotedAttempt} + " ended") } else { Write-Output ("STATE " + ${quotedAttempt} + " " + $mvmVm[0].State) }`,
      );
    }
  }
  return lines.join('\n',);
}

/**
 Parses what {@link machineStatesScript} printed into state answers.

 @param stdout - script output

 @returns one answer per state line

 @example
 ```ts
 parseMachineStates('STATE attempt-1 ended\n');
 // [{ attempt: 'attempt-1', state: 'ended' }]
 ```
 */
export function parseMachineStates(stdout: string,): readonly HostMachineStateAnswer[] {
  /**
   Answers collected in output order.
   */
  const answers: HostMachineStateAnswer[] = [];
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (!trimmed.startsWith('STATE ',))
      continue;
    /**
     Words after the marker.
     */
    const rest = trimmed.slice('STATE '.length,)
      .trim();
    /**
     Gap between attempt and Hyper-V state.
     */
    const gap = rest.indexOf(' ',);
    if (gap === (-1))
      continue;
    /**
     Attempt identifier.
     */
    const attempt = rest.slice(
      0,
      gap,
    );
    /**
     Hyper-V state word.
     */
    const raw = rest.slice(gap + 1,)
      .trim();
    /**
     State this backend reports.
     */
    const state = (raw.toLowerCase() === 'ended')
      ? 'ended'
      : ((raw.toLowerCase() === 'running') ? 'running' : 'stopped');
    answers.push({
      attempt,
      state,
    },);
  }
  return answers;
}

/**
 One question per host for the real state of every machine its notes name.

 @param alias - SSH alias of the host

 @param notes - every note standing on the host

 @returns one state answer per noted machine

 @example
 ```ts
 const states = await hyperVMachineStates({
   alias: 'x13-win',
   notes: await readHyperVNotes('x13-win'),
 });
 ```
 */
export async function hyperVMachineStates({
  alias,
  notes,
  signal,
}: Parameters<HostAskMachineStates>[0],): Promise<readonly HostMachineStateAnswer[]> {
  if (notes.length === 0)
    return [];
  /**
   What the state script answered.
   */
  const answer = await runHostPowerShell({
    alias,
    ...(signal === undefined ? {} : { signal, }),
    script: machineStatesScript({ notes, },),
  },);
  if (answer.status !== 0) {
    throw new Error(`asking the state of the machines on host ${alias} failed with status ${String(answer.status,)}: ${answer.stderr
      .trim()}`,);
  }
  return parseMachineStates(answer.stdout,);
}

//endregion States

//region Ending one noted machine

/**
 Ends what a note names on the host and proves nothing remains: ends the maker
 process or waits until it is gone, then ends every machine whose files lie in
 the attempt folder or whose identifier the note carries, then removes the
 folder.

 @param alias - SSH alias of the host

 @param note - note whose identity is ended

 @returns proof that nothing remains, or what is left

 @example
 ```ts
 const outcome = await endHyperVMachine({ alias: 'x13-win', note: readyNote });
 ```
 */
export async function endHyperVMachine({
  alias,
  note,
}: Parameters<HostEndMachine>[0],): Promise<HostEndOutcome> {
  /**
   PowerShell that ends the maker and then everything the attempt left.
   */
  const script = cutOffCreateCleanUpScript({
    folder: note.folder,
    ...(note.state === 'ready' ? { machineId: note.machineId, } : {}),
  },);
  /**
   What clean-up printed.
   */
  const answer = await runHostPowerShell({
    alias,
    deadlineMs: 120_000,
    script,
  },);
  if (answer.status !== 0) {
    throw new Error(`clean-up on host ${alias} failed with status ${String(answer.status,)}: ${answer.stderr
      .trim()}`,);
  }
  /**
   What clean-up found.
   */
  const outcome = parseCutOffCreateOutcome(answer.stdout,);
  if (cutOffCreateCleared(outcome,)) {
    return { gone: true, };
  }
  /**
   Sentences naming what is left.
   */
  const left: string[] = [];
  if (!outcome.makerGone)
    left.push('the maker process is still running',);
  if (outcome.machines
    .length
    > 0)
    left.push(`machines ${outcome.machines
      .join(', ',)} still stand`,);
  if (!outcome.folderGone)
    left.push('the attempt folder still stands',);
  if (left.length === 0)
    left.push('clean-up did not prove the attempt gone',);
  return {
    gone: false,
    left: left.join('; ',),
  };
}

//endregion Ending one noted machine

//region Backend

/**
 Makes one machine through the Hyper-V backend module.

 @param args - create request

 @returns what the create made
 */
async function createBackendMachine(args: Parameters<Backend['create']>[0],): Promise<CreatedMachine> {
  /**
   Module creating the machine, loaded only when a create runs.
   */
  const { createHyperVMachine, } = await import('./create.ts');
  return await createHyperVMachine(args,);
}

/**
 Ends one noted machine through the Hyper-V backend module.

 @param args - destroy target

 */
async function destroyBackendMachine(args: DestroyTarget,): Promise<void> {
  /**
   Module ending the machine, loaded only when a destroy runs.
   */
  const { destroyHyperVMachine, } = await import('./destroy.ts');
  await destroyHyperVMachine(args,);
}

/**
 Ends every machine this checkout made through the Hyper-V backend module.

 */
async function destroyAllBackendMachines(): Promise<void> {
  /**
   Module ending machines, loaded only when a destroy runs.
   */
  const { destroyAllHyperVMachines, } = await import('./destroy.ts');
  await destroyAllHyperVMachines();
}

/**
 Runs one command in a ready machine through the Hyper-V backend module.

 @param args - exec request

 @returns captured exit code and both streams
 */
async function execBackendCommand(args: Parameters<Backend['exec']>[0],): Promise<ExecResult> {
  /**
   Module running commands, loaded only when an exec runs.
   */
  const { hyperVExec, } = await import('./run-command.ts');
  return await hyperVExec(args,);
}

/**
 Pulls one file out of a ready machine through the Hyper-V backend module.

 @param args - pull request

 @returns file bytes
 */
async function pullBackendFile(args: Parameters<Backend['pullFile']>[0],): Promise<Buffer> {
  /**
   Module moving files, loaded only when a pull runs.
   */
  const { hyperVPullFile, } = await import('./run-command.ts');
  return await hyperVPullFile(args,);
}

/**
 Copies one local file into a ready machine through the Hyper-V backend module.

 @param args - push request

 @returns guest path the file was written to
 */
async function pushBackendFile(args: Parameters<Backend['pushFile']>[0],): Promise<string> {
  /**
   Module moving files, loaded only when a push runs.
   */
  const { hyperVPushFile, } = await import('./run-command.ts');
  return await hyperVPushFile(args,);
}

/**
 Saves one Hyper-V machine's screen picture through the Hyper-V backend module.

 @param args - screenshot request

 @returns the picture's local absolute path
 */
async function screenshotBackendMachine(args: Parameters<NonNullable<Backend['screenshot']>>[0],): Promise<string> {
  /**
   Module taking the picture, loaded only when a screenshot runs.
   */
  const { hyperVScreenshot, } = await import('./screenshot.ts');
  return await hyperVScreenshot(args,);
}

/**
 Streams one guest command through the Hyper-V backend module.

 @param args - stream exec request

 @returns guest exit code
 */
async function streamBackendCommand(args: Parameters<NonNullable<Backend['streamExec']>>[0],): Promise<number> {
  /**
   Module running commands, loaded only when a stream runs.
   */
  const { hyperVStreamExec, } = await import('./run-command.ts');
  return await hyperVStreamExec(args,);
}

/**
 Runs one `run-commit` on a Hyper-V host through the backend module.

 @param args - run-commit arguments

 @returns the command's exit status and whether its machine is gone
 */
async function runCommitBackendCommand(args: Parameters<NonNullable<Backend['runCommit']>>[0],): Promise<Awaited<ReturnType<NonNullable<Backend['runCommit']>>>> {
  /**
   Module running one command on an ephemeral machine, loaded only when a run-commit runs.
   */
  const { hyperVRunCommit, } = await import('./run-commit.ts');
  return await hyperVRunCommit(args,);
}

/**
 The Hyper-V host backend.
 */
export const hyperVBackend: Backend = (function assembled(): Backend {
  /**
   Shared host backend with list, leftovers and refusals in place.
   */
  const shared = hostBackend({
    backend: 'hyper-v',
    operations: {
      machineStates: hyperVMachineStates,
      endMachine: endHyperVMachine,
    },
  },);
  return {
    ...shared,
    bakeDevToolsTemplate: async function bakeBase(): Promise<void> {
      /**
       Host alias the starting command named, when any.
       */
      const host = (process.env[HYPER_V_BASE_BAKE_HOST_ENV] ?? '').trim();
      await bakeHyperVDevToolsBase({
        ...((host === '') ? {} : { alias: host, }),
        onLine: function say(line,) {
          tagged({
            l,
            tag: 'bakeHyperVDevToolsBase',
          },)
            .info(line,);
        },
      },);
    },
    create: createBackendMachine,
    destroy: destroyBackendMachine,
    destroyAll: destroyAllBackendMachines,
    exec: execBackendCommand,
    pullFile: pullBackendFile,
    pushFile: pushBackendFile,
    runCommit: runCommitBackendCommand,
    screenshot: screenshotBackendMachine,
    streamExec: streamBackendCommand,
  };
})();

//endregion Backend

/**
 Reads every note on one host, naming the host on failure.

 @param alias - host alias

 @returns notes standing there

 @example
 ```ts
 const notes = await readHyperVNotes('x13-win');
 ```
 */
export async function readHyperVNotes(alias: string,): Promise<readonly HostNote[]> {
  try {
    return await readHostNotes({
      alias,
      os: 'windows',
    },);
  }
  catch (error: unknown) {
    throw new Error(
      `reading the notes on host ${alias} failed: ${caughtValueText(error,)}`,
      { cause: error, },
    );
  }
}
