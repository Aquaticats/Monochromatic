/**
 Finds the Windows host one Windows Sandbox call reaches and the ready note
 naming a sandbox on it.

 @module
 */

import {
  hostsForBackend,
} from '../hosts/config.ts';
import {
  hostRootFolder,
} from '../hosts/host-files.ts';
import { readHostNotes, } from '../hosts/host-note.ts';
import type { HostNoteReady, } from '../hosts/host-note-json.ts';
import {
  winappPath,
} from './power-shell.ts';

//region Context

/**
 The host one call reaches and the winapp path inside mvm's folder there.
 */
export type SandboxHost = {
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
export async function sandboxHostOf(host?: string,): Promise<SandboxHost> {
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
  const [entry,] = hosts;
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
export async function readySandboxNote({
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
