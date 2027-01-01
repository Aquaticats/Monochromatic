/**
 The file transfer operations shared by the mvm command and the mvm MCP server.

 Each operation calls the chosen backend once, performs the host side of a pull,
 and returns the data both renderers print: the backend's own guest path for a
 push, and the pulled bytes for a pull, whose length is the MCP byte count.
 Backend selection, argument validation, failure reporting and wording stay
 with the caller, so the command and the MCP server keep their interfaces.

 @module
 */

import type { Backend, } from './backend/types.ts';

//region Push (host file into the guest)

/**
 What one push moved and where the backend reports the file is reachable.

 The requested guest path is kept beside the backend's own answer because the
 MCP reply names the path the caller asked for and, when it differs, the path
 the backend returned for the shared mount or cloud target, which is also the
 path that the command prints.
 */
export type PushTransferResult = {
  readonly name: string;
  readonly hostPath: string;
  readonly requestedGuestPath: string;
  readonly guestPath: string;
};

/**
 Copies one host file into a running VM through the selected backend.

 @param backend - selected backend whose `pushFile` moves the bytes

 @param name - VM name without the mvm- prefix

 @param hostPath - host path to read from

 @param guestPath - guest destination path as the caller requested it

 @returns VM name, host path, requested guest path and the path the backend returned

 @throws Error when the backend refuses or fails the push

 @example
 ```ts
 const pushed = await pushToVm({
   backend,
   name: 'dev-01',
   hostPath: './setup.sh',
   guestPath: 'setup.sh',
 });
 ```
 */
export async function pushToVm({
  backend,
  guestPath,
  hostPath,
  name,
}: {
  readonly backend: Pick<Backend, 'pushFile'>;
  readonly guestPath: string;
  readonly hostPath: string;
  readonly name: string;
},): Promise<PushTransferResult> {
  /**
   Guest path the backend reports after applying its shared-mount or provider route.
   */
  const guestFilePath = await backend.pushFile({
    name,
    hostPath,
    guestPath,
  },);
  return {
    name,
    hostPath,
    requestedGuestPath: guestPath,
    guestPath: guestFilePath,
  };
}

//endregion Push (host file into the guest)

//region Pull (guest file onto the host)

/**
 What one pull wrote to the host, with the pulled bytes kept for their exact length.

 The bytes stay a Buffer so the MCP reply counts bytes rather than decoded
 characters, including for binary and multibyte files.
 */
export type PullTransferResult = {
  readonly name: string;
  readonly guestPath: string;
  readonly hostPath: string;
  readonly content: Buffer;
};

/**
 Pulls one guest file onto the host through the selected backend and writes it.

 @param backend - selected backend whose `pullFile` returns the bytes

 @param name - VM name without the mvm- prefix

 @param guestPath - guest source path to read from

 @param hostPath - host destination path to write

 @returns VM name, guest path, host path and the bytes written

 @throws Error when the backend refuses or fails the pull, or the host write fails

 @example
 ```ts
 const pulled = await pullFromVm({
   backend,
   name: 'dev-01',
   guestPath: 'output.txt',
   hostPath: './output.txt',
 });
 ```
 */
export async function pullFromVm({
  backend,
  guestPath,
  hostPath,
  name,
}: {
  readonly backend: Pick<Backend, 'pullFile'>;
  readonly guestPath: string;
  readonly hostPath: string;
  readonly name: string;
},): Promise<PullTransferResult> {
  /**
   Raw file bytes retrieved from the guest before anything is written on the host.
   */
  const content = await backend.pullFile({
    name,
    guestPath,
  },);
  /**
   Dynamic import keeps the pull-only fs/promises cost off a push or the rest of a cold start.
   */
  const { writeFile, } = await import('node:fs/promises');
  await writeFile(
    hostPath,
    content,
  );
  return {
    name,
    guestPath,
    hostPath,
    content,
  };
}

//endregion Pull (guest file onto the host)
