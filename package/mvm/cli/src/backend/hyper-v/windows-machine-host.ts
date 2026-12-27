/**
 Files and the marker of a ready Windows machine under Hyper-V through
 PowerShell Direct: pushes and pulls compare the content by its SHA-256 hash,
 so every byte arrives unchanged.

 @module
 */

import {
  createHash,
  randomUUID,
} from 'node:crypto';
import { readFile, } from 'node:fs/promises';
import { setTimeout as delay, } from 'node:timers/promises';

import type { HostNoteReady, } from '../hosts/host-note-json.ts';
import { readHostText, } from '../hosts/host-files.ts';
import {
  NOT_WINDOWS_GUEST_FILE_FACTS,
  NOT_WINDOWS_MACHINE_MARKER,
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
import {
  dataLinesText,
  windowsMachinePullScript,
  windowsMachinePushScript,
} from './windows-machine-transfer-scripts.ts';
import { windowsMachineExecRetryDelayMs, } from './windows-machine-exec-bounds.ts';

/**
 Message PowerShell Direct's host reports when the Hyper-V socket target process
 ended before the pull's session opened; the pull changed nothing yet.
 */
const TRANSIENT_PULL_SESSION_FAILURE_TEXT = 'The Hyper-V socket target process has ended';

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
   Runs the pull host script once.

   @returns what the host script answered
   */
  async function pullOnce(): Promise<Awaited<ReturnType<typeof runWindowsMachineHostScript>>> {
    return await runWindowsMachineHostScript({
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
  }
  /**
   What the host script answered, trying once more after a transient session end.
   */
  const answer = await (async function pulledAnswer(): Promise<Awaited<ReturnType<typeof runWindowsMachineHostScript>>> {
    /**
     First answer.
     */
    const first = await pullOnce();
    if ((first.status !== 0)
      && `${first.stderr} ${first.stdout}`.includes(TRANSIENT_PULL_SESSION_FAILURE_TEXT,)) {
      await delay(windowsMachineExecRetryDelayMs(),);
      return await pullOnce();
    }
    return first;
  })();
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
