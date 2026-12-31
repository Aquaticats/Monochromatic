/**
 Ending exactly the sandbox one note names, and cleaning up what a create cut off
 in the middle left: its temporary task, its maker task's process, the sandbox
 whose identifier it wrote into the attempt folder, and the folder itself.

 @module
 */

import {
  hostRootFolder,
  readHostText,
  removeHostFile,
  writeHostText,
} from '../hosts/host-files.ts';
import type {
  HostEndOutcome,
  HostMachineStateAnswer,
} from '../hosts/host-machine.ts';
import type {
  HostNote,
  HostNoteReady
} from '../hosts/host-note-json.ts';
import { runHostPowerShell, } from '../hosts/host-powershell.ts';
import {
  sandboxIdPath,
  sandboxTaskName,
} from './power-shell.ts';
import {
  endMakerScript,
  removeFolderScript,
} from './sandbox-maker-scripts.ts';
import {
  endSandboxTasks,
} from './sandbox-task-stopping.ts';
import { runSandboxTask, } from './sandbox-task.ts';
import { shortRandomId, } from './short-random-id.ts';

//region Constants

//endregion Constants

//region Parsing list output

/**
 Whether a parsed value is a plain object, narrowed without a type assertion.

 @param value - parsed value

 @returns whether it is a non-array object
 */
function isRecordValue(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Extracts sandbox identifiers from `wsb list --raw` output.

 @param stdout - command output

 @returns sandbox identifiers

 @throws Error when the output is not the list JSON

 @example
 ```ts
 parseWindowsSandboxIds('{"WindowsSandboxEnvironments":[{"Id":"a"}]}'); // ['a']
 ```
 */
export function parseWindowsSandboxIds(stdout: string,): readonly string[] {
  /**
   Parsed output value.
   */
  const parsed: unknown = (function parse(): unknown {
    try {
      return JSON.parse(stdout,);
    }
    catch (error: unknown) {
      throw new Error(
        `wsb list answered something else than JSON: ${String(error)}`,
        { cause: error, },
      );
    }
  })();
  if (((typeof parsed) !== 'object') || (parsed === null)
    || (!('WindowsSandboxEnvironments' in parsed))
    || (!Array.isArray(parsed.WindowsSandboxEnvironments,))) {
    throw new Error('wsb list answered no WindowsSandboxEnvironments array',);
  }
  /**
   Identifiers collected so far.
   */
  const ids: string[] = [];
  for (const entry of parsed.WindowsSandboxEnvironments) {
    if (((typeof entry) === 'string') && (entry !== '')) {
      ids.push(entry,);
      continue;
    }
    if (isRecordValue(entry,)) {
      for (const key of [
        'Id',
        'id',
        'Guid',
        'guid',
        'SandboxId',
        'sandboxId',
      ]) {
        if (key in entry) {
          /**
           Candidate identifier value.
           */
          const value = entry[key];
          if (((typeof value) === 'string') && (value !== '')) {
            ids.push(value,);
            break;
          }
        }
      }
    }
  }
  return ids;
}

//endregion Parsing list output

//region Listing sandboxes

/**
 Asks the host for the identifiers of every Windows Sandbox that is open.

 @param alias - SSH alias of the host

 @param folder - folder the probe task's files stand in

 @param taskName - temporary task name for the list call

 @param winapp - winapp executable path on the host

 @returns open sandbox identifiers

 @example
 ```ts
 const ids = await listOpenSandboxes({
   alias: 'a-host',
   folder: String.raw`C:\ProgramData\mvm`,
   taskName: 'mvm-sbx-list',
   winapp: String.raw`C:\ProgramData\mvm\winapp\winapp.exe`,
 });
 ```
 */
export async function listOpenSandboxes({
  alias,
  folder,
  taskName,
  winapp,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly taskName: string;
  readonly winapp: string;
},): Promise<readonly string[]> {
  /**
   What the list task answered.
   */
  const result = await runSandboxTask({
    alias,
    folder,
    operation: { kind: 'list', },
    taskName,
    winapp,
  },);
  if (result.timedOut || (result.status !== 0)) {
    throw new Error(`listing the Windows Sandbox sandboxes on host ${alias} failed with status ${String(result.status,)}: ${result.stderr
      .trim()
      || result.stdout
        .trim()}`,);
  }
  return parseWindowsSandboxIds(result.stdout,);
}

//endregion Listing sandboxes

//region Ending one noted sandbox

/**
/**
 Unique sentinel the identity lookup answers when the attempt folder names no
 sandbox identity.
 */
const NO_SANDBOX_ID: unique symbol = Symbol('the attempt folder names no sandbox identity',);

/**
 Reads the sandbox identity a note names: the machine identifier of a ready
 note, or the identity file an unfinished create wrote into its folder.

 @param alias - SSH alias of the host

 @param note - note whose sandbox identity is wanted

 @returns the identity, or {@link NO_SANDBOX_ID} when none was written

 @example
 ```ts
 const id = await sandboxIdOfNote({ alias: 'a-host', note });
 ```
 */
async function sandboxIdOfNote({
  alias,
  note,
}: {
  readonly alias: string;
  readonly note: HostNote;
},): Promise<string | typeof NO_SANDBOX_ID> {
  if (note.state === 'ready')
    return note.machineId;
  /**
   Identity text written into the attempt folder before starting.
   */
  const id = (await readHostText({
    alias,
    os: 'windows',
    path: sandboxIdPath(note.folder,),
  },)).trim();
  return (id === '') ? NO_SANDBOX_ID : id;
}

/**
 Ends exactly the sandbox one note names, after stopping the attempt's task and
 its maker process, then removes the attempt folder. Another sandbox open beside
 it is never stopped.

 @param alias - SSH alias of the host

 @param note - note to end

 @param winapp - winapp executable path on the host

 @returns proof it is gone, or what is left

 @example
 ```ts
 const outcome = await endSandbox({ alias: 'a-host', note, winapp: String.raw`C:\ProgramData\mvm\winapp\winapp.exe` });
 ```
 */
export async function endSandbox({
  alias,
  note,
  winapp,
}: {
  readonly alias: string;
  readonly note: HostNote;
  readonly winapp: string;
},): Promise<HostEndOutcome> {
  /**
   Temporary task name of this attempt.
   */
  const taskName = sandboxTaskName(note.attempt,);
  /**
   Sandbox identity this note chose, when it reached that point.
   */
  const sandboxId = await sandboxIdOfNote({
    alias,
    note,
  },);
  /**
   What ending the maker task answered.
   */
  const maker = await runHostPowerShell({
    alias,
    deadlineMs: 30_000,
    script: endMakerScript({
      folder: note.folder,
      taskName,
    },),
  },);
  if ((maker.status !== 0) || (!maker.stdout
    .includes('MAKER_GONE',))) {
    return {
      gone: false,
      left: `the maker task of ${note.name} on host ${alias} is still running or could not be ended`,
    };
  }
  /**
   Whether every task in the attempt folder ended before its files are removed.
   */
  const tasksEnded = await endSandboxTasks({
    alias,
    folder: note.folder,
  },);
  if (!tasksEnded) {
    return {
      gone: false,
      left: `the tasks in the attempt folder ${note.folder} of ${note.name} on host ${alias} could not be ended`,
    };
  }
  if ((typeof sandboxId) === 'string') {
    /**
     Sandboxes open before this clean-up looks.
     */
    const before = await listOpenSandboxes({
      alias,
      folder: note.folder,
      taskName,
      winapp,
    },);
    if (before.includes(sandboxId,)) {
      /**
       What the stop task answered.
       */
      const stopped = await runSandboxTask({
        alias,
        folder: note.folder,
        operation: {
          kind: 'stop',
          sandboxId,
        },
        taskName,
        winapp,
      },);
      if (stopped.timedOut) {
        return {
          gone: false,
          left: `stopping Windows Sandbox ${sandboxId} of ${note.name} on host ${alias} timed out`,
        };
      }
      /**
       Sandboxes open after the stop.
       */
      const after = await listOpenSandboxes({
        alias,
        folder: note.folder,
        taskName,
        winapp,
      },);
      if (after.includes(sandboxId,)) {
        return {
          gone: false,
          left: `Windows Sandbox ${sandboxId} of ${note.name} on host ${alias} is still open`,
        };
      }
    }
  }
  /**
   What removing the attempt folder answered.
   */
  const removed = await runHostPowerShell({
    alias,
    deadlineMs: 15_000,
    script: removeFolderScript(note.folder,),
  },);
  if ((removed.status !== 0) || (!removed.stdout
    .includes('FOLDER_GONE',))) {
    return {
      gone: false,
      left: `the attempt folder ${note.folder} of ${note.name} on host ${alias} could not be removed`,
    };
  }
  return { gone: true, };
}

//endregion Ending one noted sandbox

//region State questions

/**
 Asks the host once for the open sandboxes and maps each ready note to running
 or ended, and each making note to running when its identity file names an open
 sandbox, or ended when it does not.

 @param alias - SSH alias of the host

 @param notes - notes standing on the host

 @param winapp - winapp executable path on the host

 @returns one state answer per note

 @example
 ```ts
 const states = await askSandboxStates({ alias: 'a-host', notes, winapp });
 ```
 */
export async function askSandboxStates({
  alias,
  notes,
  winapp,
}: {
  readonly alias: string;
  readonly notes: readonly HostNote[];
  readonly winapp: string;
},): Promise<readonly HostMachineStateAnswer[]> {
  /**
   Open sandbox identifiers on the host.
   */
  const open = await listOpenSandboxes({
    alias,
    folder: hostRootFolder('windows',),
    taskName: `mvm-sbx-state-${shortRandomId()}`,
    winapp,
  },);
  /**
   Notes of this backend on the host, in the order the caller gave them.
   */
  const sandboxNotes = notes.filter(function ownBackend(note,) {
    return note.backend === 'windows-sandbox';
  },);
  return await Promise.all(sandboxNotes.map(async function stateOf(note,) {
    /**
     Sandbox identity of this note.
     */
    const id = await sandboxIdOfNote({
      alias,
      note,
    },);
    return {
      attempt: note.attempt,
      state: ((typeof id) === 'string') && open.includes(id,) ? 'running' : 'ended',
    };
  },),);
}

//endregion State questions

/**
 Reads the sandbox identity of a ready note, exposed for tests.

 @param note - ready note

 @returns its machine identifier

 @example
 ```ts
 readySandboxId(note);
 ```
 */
export function readySandboxId(note: HostNoteReady,): string {
  return note.machineId;
}

/**
 Writes the sandbox identity file into an attempt folder, exposed for tests that
 shape a cut-off create.

 @param alias - SSH alias of the host

 @param folder - attempt folder

 @param sandboxId - chosen sandbox identity

 @example
 ```ts
 await writeSandboxId({ alias: 'a-host', folder: String.raw`C:\ProgramData\mvm\sb-1`, sandboxId: 'g' });
 ```
 */
export async function writeSandboxId({
  alias,
  folder,
  sandboxId,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly sandboxId: string;
},): Promise<void> {
  await writeHostText({
    alias,
    os: 'windows',
    path: sandboxIdPath(folder,),
    text: sandboxId,
  },);
}

/**
 Removes one staged host file, exposed for tests.

 @param alias - SSH alias of the host

 @param path - file path

 @example
 ```ts
 await removeStagedHostFile({ alias: 'a-host', path: String.raw`C:\ProgramData\mvm\sb-1\upload-x` });
 ```
 */
export async function removeStagedHostFile({
  alias,
  path,
}: {
  readonly alias: string;
  readonly path: string;
},): Promise<void> {
  await removeHostFile({
    alias,
    os: 'windows',
    path,
  },);
}
