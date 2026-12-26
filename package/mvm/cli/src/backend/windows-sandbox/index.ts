/**
 The Windows Sandbox backend: one sandbox at a time on a host computer, started
 under an identity `mvm` chose through a temporary scheduled task in the
 signed-in session, every `winapp` call naming that identity.

 @module
 */

import { randomUUID, } from 'node:crypto';
import { readFile, } from 'node:fs/promises';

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
  readHostText,
  removeHostFile,
} from '../hosts/host-files.ts';
import {
  beginHostMachine,
  type HostMadeMachine,
  type HostMachinePlace,
} from '../hosts/host-machine.ts';
import {
  hostBackend,
} from '../hosts/host-backend.ts';
import {
  readHostNotes,
  removeHostNote,
  type HostNote,
  type HostNoteReady,
} from '../hosts/host-note.ts';
import {
  askSandboxStates,
  endSandbox,
  listOpenSandboxes,
} from './end-sandbox.ts';
import {
  readHostBinary,
  writeHostBinary,
} from './host-binary.ts';
import {
  hostPathJoin,
  sandboxIdPath,
  sandboxTaskName,
  windowsSandboxFolder,
  winappPath,
} from './power-shell.ts';
import {
  runSandboxTask,
  SANDBOX_TASK_WAIT_MS,
} from './sandbox-task.ts';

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

//region Context

/**
 The host one call reaches and the winapp path inside mvm's folder there.
 */
type SandboxHost = {
  readonly alias: string;
  readonly os: 'windows';
  readonly root: string;
  readonly winapp: string;
};

/**
 Resolves the single host offering the Windows Sandbox backend, or the one the
 call named.

 @param host - host alias the call named, when any

 @returns the host's alias, root and winapp path

 @throws Error when no host offers the backend or several do and none was named

 @example
 ```ts
 const context = await sandboxHostOf(undefined);
 ```
 */
async function sandboxHostOf(host?: string,): Promise<SandboxHost> {
  /**
   Hosts offering the backend for this call.
   */
  const hosts = await hostsForBackend({
    backend: 'windows-sandbox',
    ...(host === undefined ? {} : { host, }),
  },);
  /**
   The one host entry.
   */
  const entry = hosts[0];
  if (entry === undefined) {
    throw new Error('no host offers the windows-sandbox backend',);
  }
  /**
   Host operating system of this backend, which is the Windows computer.
   */
  const os = 'windows' as const;
  /**
   Root folder mvm keeps its own files in there.
   */
  const root = hostRootFolder(os,);
  return {
    alias: entry.alias,
    os,
    root,
    winapp: winappPath(root,),
  };
}

/**
 Finds the ready Windows Sandbox note one name names on a host.

 @param alias - SSH alias of the host

 @param name - machine name without mvm's prefix

 @returns the ready note

 @throws Error when no note of that name belongs to this backend or it is not ready

 @example
 ```ts
 const note = await readySandboxNote({ alias: 'a-host', name: 'sb-1' });
 ```
 */
async function readySandboxNote({
  alias,
  name,
}: {
  readonly alias: string;
  readonly name: string;
},): Promise<HostNoteReady> {
  /**
   Notes standing on the host.
   */
  const notes = await readHostNotes({
    alias,
    os: 'windows',
  },);
  /**
   Note of this backend with that name.
   */
  const note = notes.find(function sameMachine(entry,) {
    return (entry.backend === 'windows-sandbox') && (entry.name === name);
  },);
  if (note === undefined) {
    throw new Error(`no Windows Sandbox named ${name} stands on host ${alias}`,);
  }
  if (note.state !== 'ready') {
    throw new Error(`the Windows Sandbox ${name} on host ${alias} is recorded ${note.state}, not ready; run create or destroy to finish or end it`,);
  }
  return note;
}

//endregion Context

//region Create

/**
 Refuses a create when a sandbox is open already and not the one an unfinished
 create of this same name left, touching no note, sandbox or hold.

 @param args - host alias, name and notes standing

 @throws Error when an open sandbox is somebody's or another machine's

 @example
 ```ts
 await refuseOpenSandbox({ alias: 'a-host', name: 'sb-1', notes: [] });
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
    taskName: `mvm-sbx-list-${randomUUID()
      .slice(
        0,
        8,
      )}`,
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
  if ((ownMaking === undefined) || (foreign.length > 0) || (ownId === '')) {
    throw new Error(`a Windows Sandbox is already open on host ${alias} (${open.join(', ',)}): it is somebody's, so create of ${name} refuses and touches nothing`,);
  }
}

/**
 Starts one sandbox through the temporary task in the signed-in session.

 @param args - host context, note being made, and sandbox identity chosen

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
    throw new Error(`starting Windows Sandbox ${sandboxId} for ${note.name} on host ${context.alias} failed with status ${String(started.status,)}: ${started.stderr.trim() || started.stdout.trim()}`,);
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

 @returns what the create made and the identity as the machine identifier

 @throws Error when a sandbox is open already, memory is too low, or the start fails

 @example
 ```ts
 const made = await createWindowsSandbox({ name: 'sb-1' });
 ```
 */
async function createWindowsSandbox(args: {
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
    endMachine: async function endMachine({ alias, note, },) {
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

//region Run, copy and end

/**
 Runs one command in a named Windows Sandbox and returns both streams and its
 status.

 @param args - machine name and command words

 @returns captured stdout, stderr and exit code

 @throws Error when the machine is unknown or the task fails

 @example
 ```ts
 const result = await execWindowsSandbox({ name: 'sb-1', words: ['cmd.exe', '/c', 'exit', '7'] });
 ```
 */
async function execWindowsSandbox({
  name,
  words,
}: {
  readonly name: string;
  readonly words: readonly string[];
},): Promise<ExecResult> {
  /**
   The host this call reaches.
   */
  const context = await sandboxHostOf();
  /**
   Ready note naming the sandbox.
   */
  const note = await readySandboxNote({
    alias: context.alias,
    name,
  },);
  /**
   What the exec task answered.
   */
  const result = await runSandboxTask({
    alias: context.alias,
    folder: note.folder,
    operation: {
      command: words,
      kind: 'exec',
      sandboxId: note.machineId,
    },
    taskName: sandboxTaskName(note.attempt,),
    winapp: context.winapp,
  },);
  if (result.timedOut) {
    throw new Error(`running the command in Windows Sandbox ${name} on host ${context.alias} timed out`,);
  }
  if (result.status === undefined) {
    throw new Error(`running the command in Windows Sandbox ${name} on host ${context.alias} answered no exit status: ${result.stderr.trim()}`,);
  }
  return {
    exitCode: result.status,
    stderr: result.stderr,
    stdout: result.stdout,
  };
}

/**
 Copies one local file into a named Windows Sandbox through a staging file in
 the attempt folder.

 @param args - machine name, local file path and guest path relative to the managed work area

 @returns the guest path as the caller asked for it

 @throws Error when the machine is unknown or the copy fails

 @example
 ```ts
 const guestPath = await pushFileToSandbox({ guestPath: 'in.bin', hostPath: './in.bin', name: 'sb-1' });
 ```
 */
async function pushFileToSandbox({
  guestPath,
  hostPath,
  name,
}: {
  readonly name: string;
  readonly hostPath: string;
  readonly guestPath: string;
},): Promise<string> {
  /**
   The host this call reaches.
   */
  const context = await sandboxHostOf();
  /**
   Ready note naming the sandbox.
   */
  const note = await readySandboxNote({
    alias: context.alias,
    name,
  },);
  /**
   Bytes of the local file.
   */
  const bytes = await readFile(hostPath,);
  /**
   Staging path on the host.
   */
  const stagePath = hostPathJoin(note.folder, `upload-${randomUUID()
    .slice(
      0,
      8,
    )}`,);
  await writeHostBinary({
    alias: context.alias,
    bytes,
    path: stagePath,
  },);
  try {
    /**
     What the push task answered.
     */
    const pushed = await runSandboxTask({
      alias: context.alias,
      folder: note.folder,
      operation: {
        guestPath,
        hostPath: stagePath,
        kind: 'push',
        sandboxId: note.machineId,
      },
      taskName: sandboxTaskName(note.attempt,),
      winapp: context.winapp,
    },);
    if (pushed.timedOut || (pushed.status !== 0)) {
      throw new Error(`copying ${hostPath} into Windows Sandbox ${name} on host ${context.alias} failed with status ${String(pushed.status,)}: ${pushed.stderr.trim() || pushed.stdout.trim()}`,);
    }
  }
  finally {
    await removeHostFile({
      alias: context.alias,
      os: context.os,
      path: stagePath,
    },);
  }
  return guestPath;
}

/**
 Copies one file out of a named Windows Sandbox through a staging file in the
 attempt folder.

 @param args - machine name and guest path relative to the managed work area

 @returns the file's bytes

 @throws Error when the machine is unknown or the copy fails

 @example
 ```ts
 const bytes = await pullFileFromSandbox({ guestPath: 'out.bin', name: 'sb-1' });
 ```
 */
async function pullFileFromSandbox({
  guestPath,
  name,
}: {
  readonly name: string;
  readonly guestPath: string;
},): Promise<Buffer> {
  /**
   The host this call reaches.
   */
  const context = await sandboxHostOf();
  /**
   Ready note naming the sandbox.
   */
  const note = await readySandboxNote({
    alias: context.alias,
    name,
  },);
  /**
   Staging path on the host.
   */
  const stagePath = hostPathJoin(note.folder, `download-${randomUUID()
    .slice(
      0,
      8,
    )}`,);
  try {
    /**
     What the pull task answered.
     */
    const pulled = await runSandboxTask({
      alias: context.alias,
      folder: note.folder,
      operation: {
        guestPath,
        hostPath: stagePath,
        kind: 'pull',
        sandboxId: note.machineId,
      },
      taskName: sandboxTaskName(note.attempt,),
      winapp: context.winapp,
    },);
    if (pulled.timedOut || (pulled.status !== 0)) {
      throw new Error(`copying ${guestPath} out of Windows Sandbox ${name} on host ${context.alias} failed with status ${String(pulled.status,)}: ${pulled.stderr.trim() || pulled.stdout.trim()}`,);
    }
    return await readHostBinary({
      alias: context.alias,
      path: stagePath,
    },);
  }
  finally {
    await removeHostFile({
      alias: context.alias,
      os: context.os,
      path: stagePath,
    },);
  }
}

/**
 Finds the note one destroy word names on a host and ends exactly the sandbox it
 names, removing the note only after clean-up proves it gone.

 @param args - host alias, destroy word and its reading

 @throws Error when no note of this backend matches or clean-up leaves something

 @example
 ```ts
 await destroyOnHost({ alias: 'a-host', target: { word: 'sb-1' } });
 ```
 */
async function destroyOnHost({
  alias,
  target,
  winapp,
}: {
  readonly alias: string;
  readonly target: DestroyTarget;
  readonly winapp: string;
},): Promise<void> {
  /**
   Notes standing on the host.
   */
  const notes = await readHostNotes({
    alias,
    os: 'windows',
  },);
  /**
   Note the word names.
   */
  const note = notes.find(function matches(entry,) {
    if (entry.backend !== 'windows-sandbox')
      return false;
    if (target.by === 'id')
      return (entry.state === 'ready') && (entry.machineId === target.word);
    return entry.name === target.word;
  },);
  if (note === undefined) {
    throw new Error(`no Windows Sandbox named ${target.word} stands on host ${alias}`,);
  }
  /**
   What ending its identity proved.
   */
  const outcome = await endSandbox({
    alias,
    note,
    winapp,
  },);
  if (!outcome.gone) {
    throw new Error(`ending Windows Sandbox ${note.name} on host ${alias} left something: ${outcome.left}; the note stays`,);
  }
  await removeHostNote({
    alias,
    attempt: note.attempt,
    name: note.name,
    notes,
    os: 'windows',
  },);
}

/**
 Ends one named Windows Sandbox on the single host offering this backend.

 @param target - destroy word and its reading

 * @throws Error when no note matches or clean-up leaves something

 @example
 ```ts
 await destroyWindowsSandbox({ word: 'sb-1' });
 ```
 */
async function destroyWindowsSandbox(target: DestroyTarget,): Promise<void> {
  /**
   The host this call reaches.
   */
  const context = await sandboxHostOf();
  await destroyOnHost({
    alias: context.alias,
    target,
    winapp: context.winapp,
  },);
}

/**
 Ends every Windows Sandbox this backend recorded on every host offering it.

 @throws Error when clean-up leaves something

 @example
 ```ts
 await destroyAllWindowsSandboxes();
 ```
 */
async function destroyAllWindowsSandboxes(): Promise<void> {
  /**
   Every host offering this backend.
   */
  const hosts = await hostsForBackend({
    askAll: true,
    backend: 'windows-sandbox',
  },);
  for (const entry of hosts) {
    /**
     Host operating system.
     */
    const os = 'windows' as const;
    /**
     Root folder mvm keeps its files in there.
     */
    const root = hostRootFolder(os,);
    /**
     Notes standing on this host.
     */
    const notes = await readHostNotes({
      alias: entry.alias,
      os,
    },);
    for (const note of notes) {
      if (note.backend !== 'windows-sandbox')
        continue;
      /**
       What ending its identity proved.
       */
      const outcome = await endSandbox({
        alias: entry.alias,
        note,
        winapp: winappPath(root,),
      },);
      if (!outcome.gone) {
        throw new Error(`ending Windows Sandbox ${note.name} on host ${entry.alias} left something: ${outcome.left}; the note stays`,);
      }
      await removeHostNote({
        alias: entry.alias,
        attempt: note.attempt,
        name: note.name,
        notes: await readHostNotes({
          alias: entry.alias,
          os,
        },),
        os,
      },);
    }
  }
}

//endregion Run, copy and end

//region Backend

/**
 The Windows Sandbox backend with create, exec, both file copies, destroy, list
 and leftovers.

 @example
 ```ts
 const backend = windowsSandboxBackend;
 ```
 */
export const windowsSandboxBackend: Backend = hostBackend({
  backend: 'windows-sandbox',
  operations: {
    create: createWindowsSandbox,
    destroy: destroyWindowsSandbox,
    destroyAll: destroyAllWindowsSandboxes,
    exec: execWindowsSandbox,
    machineStates: async function machineStates({ alias, notes, },) {
      /**
       Host operating system.
       */
      const os = 'windows' as const;
      return await askSandboxStates({
        alias,
        notes,
        winapp: winappPath(hostRootFolder(os,),),
      },);
    },
    pullFile: pullFileFromSandbox,
    pushFile: pushFileToSandbox,
  },
},);

//endregion Backend

export {
  parseWindowsSandboxIds,
  endSandbox,
  listOpenSandboxes,
  askSandboxStates,
  endMakerScript,
  removeFolderScript,
} from './end-sandbox.ts';
export {
  argumentString,
  sandboxTaskScript,
  type SandboxOperation,
  type TaskOutputPaths,
} from './sandbox-operation.ts';
export {
  runSandboxTask,
  registerAndWaitScript,
  SANDBOX_TASK_WAIT_MS,
  type SandboxTaskResult,
} from './sandbox-task.ts';
export {
  powerShellSingleQuoted,
  SANDBOX_ID_FILE,
  SANDBOX_TASK_NAME_PREFIX,
  SANDBOX_WORK_AREA,
  sandboxIdPath,
  sandboxTaskName,
  windowsSandboxFolder,
  winappPath,
} from './power-shell.ts';
