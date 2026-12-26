/**
 Commands and files in a ready Windows machine under Hyper-V through PowerShell
 Direct: the password stays on the Windows computer, both streams and the exit
 status come back apart with every byte, and pushes and pulls compare the
 content by its SHA-256 hash.

 @module
 */

import {
  createHash,
  randomUUID,
} from 'node:crypto';
import { readFile, } from 'node:fs/promises';

import type { ExecResult, } from '../../exec.ts';
import type { HostNoteReady, } from '../hosts/host-note-json.ts';
import { readHostText, } from '../hosts/host-files.ts';
import {
  NOT_WINDOWS_EXEC_RESULT,
  NOT_WINDOWS_GUEST_FILE_FACTS,
  NOT_WINDOWS_MACHINE_MARKER,
  parseWindowsExecResult,
  parseWindowsGuestFileFacts,
  parseWindowsMachineMarker,
  type WindowsMachineMarker,
} from './windows-machine-facts.ts';
import {
  windowsMachineChildPath,
  windowsMachineMarkerPath,
} from './windows-machine-paths.ts';
import { writeHostBinary, } from './create-local-files.ts';
import { windowsGuestHostScript, } from './windows-machine-scripts.ts';
import {
  cleanWindowsMachineHostFile,
  runWindowsMachineHostScript,
} from './windows-machine-host-script.ts';
import { windowsMachineExecScript, } from './windows-machine-guest-scripts.ts';
import {
  dataLinesText,
  windowsMachinePullScript,
  windowsMachinePushScript,
} from './windows-machine-transfer-scripts.ts';

//region Marker

/**
 Reads the marker file of a Windows machine's attempt folder.

 @param alias - SSH alias of the host

 @param folder - attempt folder on the host

 @returns the marker's computer name and credentials path

 @throws Error when the marker is missing or damaged

 @example
 ```ts
 await windowsMachineMarkerOf({ alias: 'x13-win', folder: 'C:\\ProgramData\\mvm\\windows-win-1' });
 ```
 */
export async function windowsMachineMarkerOf({
  alias,
  folder,
}: {
  readonly alias: string;
  readonly folder: string;
},): Promise<WindowsMachineMarker> {
  /**
   Marker file text.
   */
  const text = await readHostText({
    alias,
    os: 'windows',
    path: windowsMachineMarkerPath(folder,),
  },);
  if (text.trim() === '') {
    throw new Error(`Windows machine folder ${folder} on host ${alias} holds no ${windowsMachineMarkerPath(folder,)} marker`,);
  }
  /**
   Parsed marker.
   */
  const marker = parseWindowsMachineMarker(text,);
  if (marker === NOT_WINDOWS_MACHINE_MARKER) {
    throw new Error(`the marker of Windows machine folder ${folder} on host ${alias} is damaged: ${text.trim()}`,);
  }
  return marker;
}

//endregion Marker

//region Standard input

/**
 Reads this process's whole standard input as bytes and answers it base64
 encoded, empty text when no input was given.

 @returns base64 text of standard input

 @example
 ```ts
 const input = await forwardedStandardInputBase64();
 ```
 */
async function forwardedStandardInputBase64(): Promise<string> {
  /**
   Pieces read from this process's standard input.
   */
  const pieces: Buffer[] = [];
  for await (const piece of process.stdin) {
    pieces.push(
      Buffer.isBuffer(piece,)
        ? piece
        : Buffer.from(
          String(piece,),
          'utf8',
        ),
    );
  }
  return Buffer.concat(pieces,)
    .toString('base64',);
}

//endregion Standard input

//region Commands

/**
 Runs one command in a ready Windows machine through PowerShell Direct and
 answers both streams and its exit code.

 @param alias - SSH alias of the host

 @param name - machine name

 @param note - ready note of the machine

 @param standardInput - `end` gives an empty standard input, `forward` this process's own

 @param words - words the caller gave after `--`

 @returns captured stdout, stderr and exit code

 @example
 ```ts
 await windowsMachineExec({ alias: 'x13-win', name: 'win-1', note, words: ['Write-Output', 'hi'] });
 ```
 */
export async function windowsMachineExec({
  alias,
  name,
  note,
  standardInput = 'end',
  words,
}: {
  readonly alias: string;
  readonly name: string;
  readonly note: HostNoteReady;
  readonly standardInput?: 'end' | 'forward';
  readonly words: readonly string[];
},): Promise<ExecResult> {
  /**
   Marker of the Windows machine, holding its credentials path.
   */
  const marker = await windowsMachineMarkerOf({
    alias,
    folder: note.folder,
  },);
  /**
   Inner guest script running the command.
   */
  const inner = windowsMachineExecScript({
    machineId: note.machineId,
    words,
  },);
  /**
   Forwarded standard input, base64 when the call asked for it.
   */
  const forwarded = (standardInput === 'forward')
    ? await forwardedStandardInputBase64()
    : '';
  /**
   What the host script answered.
   */
  const answer = await runWindowsMachineHostScript({
    alias,
    folder: note.folder,
    label: 'exec',
    script: windowsGuestHostScript({
      credentialsPath: marker.credentialsPath,
      innerScript: inner,
    },),
    ...(forwarded === '' ? {} : { input: forwarded, }),
  },);
  /**
   Parsed command result, absent when the host script printed no complete lines.
   */
  const result = parseWindowsExecResult(answer.stdout,);
  if (result === NOT_WINDOWS_EXEC_RESULT) {
    throw new Error(`PowerShell Direct in Windows machine ${name} on host ${alias} printed no complete result with status ${String(answer.status,)}: ${answer.stderr
      .trim()} ${answer.stdout
        .trim()}`,);
  }
  return {
    exitCode: result.exitCode,
    stderr: result.stderr
      .toString('utf8',),
    stdout: result.stdout
      .toString('utf8',),
  };
}

//endregion Commands

//region Files

/**
 Copies one local file into a ready Windows machine through PowerShell Direct
 and compares the guest file's SHA-256 hash with the local file's.

 @param alias - SSH alias of the host

 @param guestPath - destination path in the guest

 @param hostPath - local source path

 @param name - machine name

 @param note - ready note of the machine

 @returns guest path the file was written to

 @throws Error when the transfer fails or the hashes differ

 @example
 ```ts
 await windowsMachinePushFile({ alias: 'x13-win', guestPath: 'C:\\Temp\\a.bin', hostPath: './a.bin', name: 'win-1', note });
 ```
 */
export async function windowsMachinePushFile({
  alias,
  guestPath,
  hostPath,
  name,
  note,
}: {
  readonly alias: string;
  readonly guestPath: string;
  readonly hostPath: string;
  readonly name: string;
  readonly note: HostNoteReady;
},): Promise<string> {
  /**
   Marker of the Windows machine, holding its credentials path.
   */
  const marker = await windowsMachineMarkerOf({
    alias,
    folder: note.folder,
  },);
  /**
   Local file bytes.
   */
  const bytes = await readFile(hostPath,);
  /**
   Local file SHA-256 hash in lowercase hexadecimal.
   */
  const localHash = createHash('sha256',)
    .update(bytes,)
    .digest('hex',)
    .toLowerCase();
  /**
   Uploaded copy of the file in the machine's folder on the host.
   */
  const uploadedPath = windowsMachineChildPath({
    file: `mvm-machine-push-${randomUUID()}.bin`,
    folder: note.folder,
  },);
  await writeHostBinary({
    alias,
    bytes,
    path: uploadedPath,
  },);
  /**
   Cleanup removing the uploaded file when the push ends.
   */
  await using _uploadedCleanup = cleanWindowsMachineHostFile({
    alias,
    path: uploadedPath,
  },);
  /**
   What the host script answered.
   */
  const answer = await runWindowsMachineHostScript({
    alias,
    folder: note.folder,
    label: 'push',
    script: windowsGuestHostScript({
      credentialsPath: marker.credentialsPath,
      innerScript: windowsMachinePushScript({
        guestPath,
        hostPath: uploadedPath,
        machineId: note.machineId,
      },),
    },),
  },);
  /**
   Guest file hash and size the script printed.
   */
  const facts = parseWindowsGuestFileFacts(answer.stdout,);
  if ((answer.status !== 0) || (facts === NOT_WINDOWS_GUEST_FILE_FACTS)) {
    throw new Error(`copying ${hostPath} into Windows machine ${name} at ${guestPath} failed with status ${String(answer.status,)}: ${answer.stderr
      .trim()} ${answer.stdout
        .trim()}`,);
  }
  if (facts.sha256 !== localHash) {
    throw new Error(`copying ${hostPath} into Windows machine ${name} at ${guestPath} did not match: the local file's SHA-256 is ${localHash} and the guest file's is ${facts.sha256}`,);
  }
  return guestPath;
}

/**
 Pulls one file out of a ready Windows machine through PowerShell Direct and
 compares the pulled content's SHA-256 hash with the guest file's.

 @param alias - SSH alias of the host

 @param guestPath - source path in the guest

 @param name - machine name

 @param note - ready note of the machine

 @returns file bytes

 @throws Error when the transfer fails or the hashes differ

 @example
 ```ts
 await windowsMachinePullFile({ alias: 'x13-win', guestPath: 'C:\\Temp\\a.bin', name: 'win-1', note });
 ```
 */
export async function windowsMachinePullFile({
  alias,
  guestPath,
  name,
  note,
}: {
  readonly alias: string;
  readonly guestPath: string;
  readonly name: string;
  readonly note: HostNoteReady;
},): Promise<Buffer> {
  /**
   Marker of the Windows machine, holding its credentials path.
   */
  const marker = await windowsMachineMarkerOf({
    alias,
    folder: note.folder,
  },);
  /**
   Host file the guest file is copied into before reading it back.
   */
  const downloadedPath = windowsMachineChildPath({
    file: `mvm-machine-pull-${randomUUID()}.bin`,
    folder: note.folder,
  },);
  /**
   Cleanup removing the downloaded file when the pull ends.
   */
  await using _downloadedCleanup = cleanWindowsMachineHostFile({
    alias,
    path: downloadedPath,
  },);
  /**
   What the host script answered.
   */
  const answer = await runWindowsMachineHostScript({
    alias,
    folder: note.folder,
    label: 'pull',
    script: windowsGuestHostScript({
      credentialsPath: marker.credentialsPath,
      innerScript: windowsMachinePullScript({
        guestPath,
        hostPath: downloadedPath,
        machineId: note.machineId,
      },),
    },),
  },);
  if ((answer.status !== 0)
    || answer.stdout
      .includes('GUEST_MISSING',)) {
    throw new Error(`reading ${guestPath} from Windows machine ${name} failed with status ${String(answer.status,)}: ${answer.stderr
      .trim()} ${answer.stdout
        .trim()}`,);
  }
  /**
   Guest file hash and size the script printed.
   */
  const facts = parseWindowsGuestFileFacts(answer.stdout,);
  if (facts === NOT_WINDOWS_GUEST_FILE_FACTS) {
    throw new Error(`reading ${guestPath} from Windows machine ${name} printed no guest hash: ${answer.stderr
      .trim()} ${answer.stdout
        .trim()}`,);
  }
  /**
   Pulled bytes decoded from the DATA lines.
   */
  const bytes = Buffer.from(
    dataLinesText(answer.stdout,),
    'base64',
  );
  /**
   SHA-256 hash of the pulled bytes in lowercase hexadecimal.
   */
  const pulledHash = createHash('sha256',)
    .update(bytes,)
    .digest('hex',)
    .toLowerCase();
  if (pulledHash !== facts.sha256) {
    throw new Error(`reading ${guestPath} from Windows machine ${name} did not match: the guest file's SHA-256 is ${facts.sha256} and the pulled bytes' is ${pulledHash}`,);
  }
  if (bytes.length !== facts.size) {
    throw new Error(`reading ${guestPath} from Windows machine ${name} did not match: the guest file holds ${String(facts.size,)} bytes and the pulled bytes hold ${String(bytes.length,)}`,);
  }
  return bytes;
}

//endregion Files
