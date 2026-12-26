/**
 `list` and `leftovers` for the backends that make machines on a host computer.

 Every host in the hosts file is asked; a host that does not answer costs a
 bounded moment and is named, and the other places' rows are still shown. Only
 `mvm`'s own folder on a host is read.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { Leftover, } from '../types.ts';
import type { VmInfo, } from '../../list.ts';
import {
  hostOsFor,
  hostsForBackend,
  type HostBackendKind,
  type HostEntry,
} from './config.ts';
import {
  hostNotesPath,
  hostRootFolder,
  listHostFolder,
} from './host-files.ts';
import {
  readHostNotes,
  removeHostNote,
} from './host-note.ts';
import { hostNotesFolderPath, } from './host-note-files.ts';
import type { HostNote, } from './host-note-json.ts';
import type {
  HostAskMachineStates,
  HostEndMachine,
  HostMachineStateAnswer,
} from './host-machine.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region One host

/**
 Clears ready notes whose machine the host no longer lists, ending each noted
 identity and removing its note only once nothing remains.

 @param endMachine - callback ending one noted machine whose machine is gone

 @param entry - host entry to ask

 @param notes - notes standing on the host

 @param os - host operating system

 @param states - state answers keyed by attempt identifier

 @returns notes that stay
 */
async function clearGoneNotes({
  endMachine,
  entry,
  notes,
  os,
  states,
}: {
  readonly endMachine: HostEndMachine;
  readonly entry: HostEntry;
  readonly notes: readonly HostNote[];
  readonly os: ReturnType<typeof hostOsFor>;
  readonly states: ReadonlyMap<string, HostMachineStateAnswer['state']>;
},): Promise<readonly HostNote[]> {
  /**
   Attempt identifiers whose notes are gone.
   */
  const removed = new Set<string>();
  for (const note of notes) {
    if ((note.state !== 'ready') || (states.get(note.attempt,) !== 'ended'))
      continue;
    /**
     What ending the machine proved.
     */
    // oxlint-disable-next-line no-await-in-loop -- one ended machine cleared at a time
    const outcome = await endMachine({
      alias: entry.alias,
      note,
      os,
    },);
    if (!outcome.gone)
      continue;
    // oxlint-disable-next-line no-await-in-loop -- one note removed at a time
    await removeHostNote({
      alias: entry.alias,
      attempt: note.attempt,
      name: note.name,
      os,
    },);
    removed.add(note.attempt,);
  }
  return notes.filter(function stays(note,) {
    return !removed.has(note.attempt,);
  },);
}

/**
 Lists the machines recorded by notes on one host.

 @param entry - host entry to ask

 @param backend - backend asked

 @returns rows for every note

 @throws Error when the notes or folder cannot be read
 
 @example
 ```ts
 const rows = await listMachinesOnHost({ backend: 'utm', entry });
 ```
 */
export async function listMachinesOnHost({
  askStates,
  endMachine,
  entry,
  backend,
  signal,
}: {
  readonly endMachine?: HostEndMachine;
  readonly entry: HostEntry;
  readonly backend: HostBackendKind;
  readonly askStates?: HostAskMachineStates;
  readonly signal?: AbortSignal;
},): Promise<readonly VmInfo[]> {
  /**
   Host operating system.
   */
  const os = hostOsFor(backend,);
  /**
   Notes standing on the host.
   */
  const notes = await readHostNotes({
    alias: entry.alias,
    os,
    ...(signal === undefined ? {} : { signal, }),
  },);
  /**
   Answers of one state question for every machine the notes name.
   */
  const answers: readonly HostMachineStateAnswer[] = ((askStates === undefined) || (notes.length === 0))
    ? []
    : await askStates({
      alias: entry.alias,
      notes,
      os,
      ...(signal === undefined ? {} : { signal, }),
    },);
  /**
   State answers keyed by the attempt identifier.
   */
  const states = new Map(answers.map(function byAttempt(answer,) {
    return [
      answer.attempt,
      answer.state,
    ] as const;
  },),);
  /**
   Notes staying after ready notes whose machine the host no longer lists go.
   */
  const keptNotes = (endMachine === undefined)
    ? notes
    : await clearGoneNotes({
      endMachine,
      entry,
      notes,
      os,
      states,
    },);
  return keptNotes.map(function row(note,) {
    return {
      name: note.name,
      owner: note.computer,
      provider: backend,
      region: entry.alias,
      state: states.get(note.attempt,)
        ?? ((note.state === 'ready') ? 'recorded' : 'making'),
    };
  },);
}

/**
 Names what lies in mvm's own folder on one host without a note, and removes
 nothing.

 @param entry - host entry to ask

 @param backend - backend asked

 @returns leftover entries

 @throws Error when the notes or folder cannot be read
 
 @example
 ```ts
 const left = await hostLeftoversOnHost({ backend: 'utm', entry });
 ```
 */
export async function hostLeftoversOnHost({
  entry,
  backend,
}: {
  readonly entry: HostEntry;
  readonly backend: HostBackendKind;
},): Promise<readonly Leftover[]> {
  /**
   Host operating system.
   */
  const os = hostOsFor(backend,);
  /**
   Root folder mvm keeps its own files in.
   */
  const root = hostRootFolder(os,);
  /**
   Notes standing on the host.
   */
  const notes: readonly HostNote[] = await readHostNotes({
    alias: entry.alias,
    os,
  },);
  /**
   Names the notes account for.
   */
  const noted = new Set(notes.map(function name(note,) {
    return note.name;
  },),);
  /**
   Every entry of mvm's folder.
   */
  const entries = await listHostFolder({
    alias: entry.alias,
    os,
    path: root,
  },);
  /**
   Names of mvm's own bookkeeping files, not machines.
   */
  const bookkeeping = new Set([
    hostNotesFolderPath(os,)
      .slice(root.length + 1,),
    hostNotesPath(os,)
      .slice(root.length + 1,),
    'hold.json',
    'base',
  ],);
  return entries
    .filter(function unaccounted(entryName,) {
      return (!bookkeeping.has(entryName,)) && (!noted.has(entryName,));
    },)
    .map(function leftover(entryName,): Leftover {
      return {
        backend,
        display: `${entryName} in mvm's folder on host ${entry.alias} (${root})`,
        host: entry.alias,
        kind: 'host-leftover',
        name: entryName,
      };
    },);
}

//endregion One host

//region Every host

/**
 Asks every host the file names for this backend, keeping each host's failure
 apart.

 @param backend - backend asked

 @param host - host alias the call named, or absent

 @param ask - what to ask one host

 @returns answers of the hosts that answered, and the names of those that did not

 @example
 ```ts
 const { values } = await askEveryHost({ ask, backend: 'utm' });
 ```
 */
export async function askEveryHost<T>({
  backend,
  host,
  ask,
  signal,
}: {
  readonly backend: HostBackendKind;
  readonly host?: string;
  readonly ask: (entry: HostEntry,) => Promise<T>;
  readonly signal?: AbortSignal;
},): Promise<{
  readonly failures: readonly string[];
  readonly values: readonly T[];
}> {
  /**
   Hosts to ask.
   */
  const hosts = await hostsForBackend({
    askAll: true,
    backend,
    ...(host === undefined ? {} : { host, }),
  },);
  /**
   Settled answers of the hosts, in the file's order.
   */
  const settled = await Promise.allSettled(hosts.map(async function one(entry,) {
    return await ask(entry,);
  },),);
  /**
   Answers of hosts that answered.
   */
  const values: T[] = [];
  /**
   Sentences naming hosts that did not answer.
   */
  const failures: string[] = [];
  settled.forEach(function collect(
    answer,
    index,
  ) {
    /**
     Host this answer belongs to.
     */
    const alias = hosts[index]
      ?.alias
      ?? '';
    if (answer.status === 'fulfilled') {
      values.push(answer.value,);
      return;
    }
    /**
     Why this host did not answer.
     */
    const why = caughtValueText(answer.reason,);
    tagged({
      tag: askEveryHost.name,
      l,
    },)
      .warn(`host ${alias} could not be asked: ${why}`,);
    failures.push(`host ${alias}: ${why}`,);
  },);
  if ((failures.length > 0) && (values.length === 0)) {
    throw new Error(`no host answered: ${failures.join('; ')}`,);
  }
  return {
    failures,
    values,
  };
}

/**
 Lists the machines on every host the file names for a backend.

 @param backend - backend asked

 @param host - host alias the call named, or absent

 @returns every machine's row

 @throws Error when no host answered
 
 @example
 ```ts
 const rows = await listOnHosts({ backend: 'utm' });
 ```
 */
export async function listOnHosts({
  askStates,
  backend,
  endMachine,
  host,
  signal,
}: {
  readonly backend: HostBackendKind;
  readonly endMachine?: HostEndMachine;
  readonly host?: string;
  readonly askStates?: HostAskMachineStates;
  readonly signal?: AbortSignal;
},): Promise<readonly VmInfo[]> {
  /**
   Answers of the hosts that answered.
   */
  const { values, } = await askEveryHost({
    ask: function askHost(entry,) {
      return listMachinesOnHost({
        backend,
        entry,
        ...(signal === undefined ? {} : { signal, }),
        ...(askStates === undefined ? {} : { askStates, }),
        ...(endMachine === undefined ? {} : { endMachine, }),
      },);
    },
    backend,
    ...(host === undefined ? {} : { host, }),
    ...(signal === undefined ? {} : { signal, }),
  },);
  return values.flatMap(function rows(list,) {
    return list;
  },);
}

/**
 Lists the leftovers on every host the file names for a backend.

 @param backend - backend asked

 @param host - host alias the call named, or absent

 @returns every leftover entry

 @throws Error when no host answered
 
 @example
 ```ts
 const left = await leftoversOnHosts({ backend: 'utm' });
 ```
 */
export async function leftoversOnHosts({
  backend,
  host,
}: {
  readonly backend: HostBackendKind;
  readonly host?: string;
},): Promise<readonly Leftover[]> {
  /**
   Answers of the hosts that answered.
   */
  const { values, } = await askEveryHost({
    ask: function askHost(entry,) {
      return hostLeftoversOnHost({
        backend,
        entry,
      },);
    },
    backend,
    ...(host === undefined ? {} : { host, }),
  },);
  return values.flatMap(function entries(list,) {
    return list;
  },);
}

//endregion Every host
