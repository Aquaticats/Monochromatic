/**
 Creates one Windows Sandbox on the host through the temporary task in the
 signed-in session, refusing an open sandbox it may not touch.

 @module
 */

import { randomUUID, } from 'node:crypto';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type {
  CreatedMachine,
} from '../types.ts';
import {
  readHostText,
} from '../hosts/host-files.ts';
import {
  beginHostMachine,
  type HostMadeMachine,
  type HostMachinePlace,
} from '../hosts/host-machine.ts';
import { readHostNotes, } from '../hosts/host-note.ts';
import type { HostNote, } from '../hosts/host-note-json.ts';
import {
  endSandbox,
  listOpenSandboxes,
} from './end-sandbox.ts';
import {
  sandboxHostOf,
  type SandboxHost,
} from './sandbox-host-context.ts';
import {
  sandboxIdPath,
  sandboxTaskName,
  windowsSandboxFolder,
} from './power-shell.ts';
import {
  runSandboxTask,
  SANDBOX_TASK_WAIT_MS,
} from './sandbox-task.ts';
import { shortRandomId, } from './short-random-id.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Memory one Windows Sandbox takes and reports to the host's memory check, in
 gibibytes: the owner's limit is 6 GB for two machines at once, and the sandbox
 is refused when less than its own size would stay free.
 */
const SANDBOX_MEMORY_GIB = 4;

//endregion Constants

//region Create

/**
 Refuses a create when a sandbox is open already and not the one an unfinished
 create of this same name left, touching no note, sandbox or hold.

 @param alias - SSH alias of the host

 @param context - host context of this call

 @param name - machine name without mvm's prefix

 @param notes - notes standing before this create

 @throws Error when an open sandbox is somebody's or another machine's

 @example
 ```ts
 await refuseOpenSandbox({ alias: 'a-host', context, name: 'sb-1', notes: [] });
 ```
 */
async function refuseOpenSandbox({
  alias,
  context,
  name,
  notes,
}: {
  readonly alias: string;
  readonly context: SandboxHost;
  readonly name: string;
  readonly notes: readonly HostNote[];
},): Promise<void> {
  /**
   Sandboxes open on the host now.
   */
  const open = await listOpenSandboxes({
    alias,
    folder: context.root,
    taskName: `mvm-sbx-list-${shortRandomId()}`,
    winapp: context.winapp,
  },);
  if (open.length === 0)
    return;
  /**
   Note of an unfinished create of this same name whose sandbox may be cleaned.
   */
  const ownMaking = notes.find(function ownMakingNote(entry,) {
    return (entry.backend === 'windows-sandbox') && (entry.name === name)
      && (entry.state === 'making');
  },);
  /**
   Identity that unfinished create chose, when it wrote one.
   */
  const ownId = (ownMaking === undefined)
    ? ''
    : (await readHostText({
      alias,
      os: 'windows',
      path: sandboxIdPath(ownMaking.folder,),
    },)).trim();
  /**
   Open sandboxes this create may not touch.
   */
  const foreign = open.filter(function foreignId(id,) {
    return id !== ownId;
  },);
  if ((ownMaking === undefined) || (foreign.length > 0)
    || (ownId === '')) {
    throw new Error(`a Windows Sandbox is already open on host ${alias} (${open.join(', ',)}): it is somebody's, so create of ${name} refuses and touches nothing`,);
  }
}

/**
 Starts one sandbox through the temporary task in the signed-in session.

 @param context - host context of this create

 @param note - note being made

 @param sandboxId - identity chosen for the sandbox

 @returns what the maker made and the identity as the machine identifier

 @throws Error when the start task fails or `wsb list` does not show it

 @example
 ```ts
 const made = await makeSandbox({ context, note, sandboxId });
 ```
 */
async function makeSandbox({
  context,
  note,
  sandboxId,
}: {
  readonly context: SandboxHost;
  readonly note: HostMachinePlace['note'];
  readonly sandboxId: string;
},): Promise<HostMadeMachine> {
  /**
   Name of the temporary task for this attempt.
   */
  const taskName = sandboxTaskName(note.attempt,);
  /**
   What the start task answered.
   */
  const started = await runSandboxTask({
    alias: context.alias,
    folder: note.folder,
    operation: {
      folder: note.folder,
      kind: 'start',
      sandboxId,
    },
    taskName,
    waitMilliseconds: SANDBOX_TASK_WAIT_MS,
    winapp: context.winapp,
  },);
  if (started.timedOut) {
    throw new Error(`starting Windows Sandbox ${sandboxId} for ${note.name} on host ${context.alias} timed out`,);
  }
  if (started.status !== 0) {
    throw new Error(`starting Windows Sandbox ${sandboxId} for ${note.name} on host ${context.alias} failed with status ${String(started.status,)}: ${started.stderr
      .trim()
      || started.stdout
        .trim()}`,);
  }
  /**
   Sandboxes the host lists after the start.
   */
  const open = await listOpenSandboxes({
    alias: context.alias,
    folder: note.folder,
    taskName,
    winapp: context.winapp,
  },);
  if (!open.includes(sandboxId,)) {
    throw new Error(`starting Windows Sandbox ${sandboxId} for ${note.name} on host ${context.alias} answered success but wsb list does not show it`,);
  }
  /**
   What making the work area answered. A fresh sandbox has no such folder until
   a file is copied in, and every command starts there.
   */
  const workArea = await runSandboxTask({
    alias: context.alias,
    folder: note.folder,
    operation: {
      kind: 'make-work-area',
      sandboxId,
    },
    taskName,
    winapp: context.winapp,
  },);
  if (workArea.timedOut || (workArea.status !== 0)) {
    throw new Error(`making the folder commands start in inside Windows Sandbox ${sandboxId} for ${note.name} on host ${context.alias} failed with status ${String(workArea.status,)}: ${workArea.stderr
      .trim()
      || workArea.stdout
        .trim()}`,);
  }
  /**
   What the create made.
   */
  const created: CreatedMachine = {
    sizeLine: `Windows Sandbox on host ${context.alias}`,
  };
  return {
    created,
    machineId: sandboxId,
  };
}

/**
 Creates one Windows Sandbox on the host, refusing an open sandbox that is not
 this name's unfinished create, then writing the making note and starting the
 sandbox under an identity mvm chose.

 @param args - machine name, optional host and memory floor

 @returns what the create made

 @throws Error when a sandbox is open already, memory is too low, or the start fails

 @example
 ```ts
 const made = await createWindowsSandbox({ name: 'sb-1' });
 ```
 */
export async function createWindowsSandbox(args: {
  readonly host?: string;
  readonly memoryGiB?: number;
  readonly name: string;
},): Promise<CreatedMachine> {
  /**
   Logger scoped to this create.
   */
  const rl = tagged({
    tag: createWindowsSandbox.name,
    l,
  },);
  /**
   The host this create reaches.
   */
  const context = await sandboxHostOf(args.host,);
  /**
   Notes standing before the create.
   */
  const notes = await readHostNotes({
    alias: context.alias,
    os: context.os,
  },);
  await refuseOpenSandbox({
    alias: context.alias,
    context,
    name: args.name,
    notes,
  },);
  /**
   Sandbox identity chosen before the task starts, so clean-up can name it.
   */
  const sandboxId = randomUUID();
  rl.info(`starting Windows Sandbox ${args.name} as ${sandboxId} on host ${context.alias}`,);
  /**
   What the maker made.
   */
  const made = await beginHostMachine({
    backend: 'windows-sandbox',
    endMachine: async function endMachine({
      alias,
      note,
    },) {
      return await endSandbox({
        alias,
        note,
        winapp: context.winapp,
      },);
    },
    folder: windowsSandboxFolder({
      name: args.name,
      root: context.root,
    },),
    host: context.alias,
    memoryGiB: args.memoryGiB ?? SANDBOX_MEMORY_GIB,
    maker: async function maker(place,) {
      return await makeSandbox({
        context,
        note: place.note,
        sandboxId,
      },);
    },
    name: args.name,
  },);
  return made.created;
}

//endregion Create
