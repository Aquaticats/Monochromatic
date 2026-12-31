/**
 PowerShell text quoting, shared Windows Sandbox paths and the marker lines the
 stand-in connection reads.

 @module
 */

//region Constants

/**
 File inside an attempt folder naming the sandbox this create chose, written by
 the task before it starts the sandbox so clean-up can end exactly that one.
 */
export const SANDBOX_ID_FILE: string = 'sandbox-id';

/**
 File inside an attempt folder holding the maker task's process number and
 start time, written as the task's first act.
 */
export const MAKER_FILE: string = 'maker.json';

/**
 Folder inside the guest where `winapp target` puts pushed files.
 */
export const SANDBOX_WORK_AREA: string = String.raw`C:\WinApp\work`;

/**
 Prefix every temporary scheduled task mvm makes for a sandbox carries.
 */
export const SANDBOX_TASK_NAME_PREFIX: string = 'mvm-sbx-';

/**
 Marker line carrying the base64 JSON payload of a sandbox host script, which
 the stand-in connection reads.
 */
export const SANDBOX_REQUEST_MARKER: string = '# mvm-sandbox-request ';

/**
 Marker line carrying a sandbox task stop request payload.
 */
export const SANDBOX_STOP_TASK_MARKER: string = '# mvm-sandbox-stop-task';

/**
 Marker line carrying the list of task identity files in one machine folder.
 */
export const SANDBOX_LIST_TASKS_MARKER: string = '# mvm-sandbox-list-tasks ';

/**
 Marker line carrying clean-up's maker-ending request payload.
 */
export const SANDBOX_END_MAKER_MARKER: string = '# mvm-sandbox-end-maker ';

/**
 Marker line carrying clean-up's folder removal request payload.
 */
export const SANDBOX_REMOVE_FOLDER_MARKER: string = '# mvm-sandbox-remove-folder ';

/**
 Marker line carrying a host binary write request payload.
 */
export const SANDBOX_WRITE_BINARY_MARKER: string = '# mvm-sandbox-write-binary ';

/**
 Marker line carrying a host binary read request payload.
 */
export const SANDBOX_READ_BINARY_MARKER: string = '# mvm-sandbox-read-binary ';

//endregion Constants

//region Quoting

/**
 Quotes text as one PowerShell single-quoted string.

 @param text - text to quote

 @returns the quoted literal

 @example
 ```ts
 powerShellSingleQuoted('a b'); // "'a b'"
 ```
 */
export function powerShellSingleQuoted(text: string,): string {
  return `'${text.replaceAll(
    "'",
    "''",
  )}'`;
}

//endregion Quoting

//region Paths

/**
 Joins a child path onto a host folder with the separator that folder already
 uses, so throwaway Linux-host tests and Windows hosts both read the same.

 @param child - child name

 @param folder - parent folder

 @returns joined path

 @example
 ```ts
 hostPathJoin({ child: 'notes.json', folder: String.raw`C:\ProgramData\mvm` });
 ```
 */
export function hostPathJoin({
  child,
  folder,
}: {
  readonly child: string;
  readonly folder: string;
},): string {
  /**
   Whether the folder is spelled with forward slashes only, as tests do.
   */
  const usesForwardSlashes = folder.includes('/',) && (!folder.includes('\\',));
  return `${folder}${usesForwardSlashes ? '/' : '\\'}${child}`;
}

/**
 Folder mvm's own files stand in on the Windows host for one machine.

 @param root - root folder of mvm on the host

 @param name - machine name without mvm's prefix

 @returns the attempt folder path

 @example
 ```ts
 windowsSandboxFolder({ name: 'sb-1', root: String.raw`C:\ProgramData\mvm` });
 ```
 */
export function windowsSandboxFolder({
  name,
  root,
}: {
  readonly root: string;
  readonly name: string;
},): string {
  return hostPathJoin({
    child: name,
    folder: root,
  },);
}

/**
 Path of the winapp program mvm keeps inside its own folder on the Windows host.

 @param root - root folder of mvm on the host

 @returns the winapp executable path

 @example
 ```ts
 winappPath(String.raw`C:\ProgramData\mvm`);
 ```
 */
export function winappPath(root: string,): string {
  return hostPathJoin({
    child: 'winapp.exe',
    folder: hostPathJoin({
      child: 'winapp',
      folder: root,
    },),
  },);
}

/**
 Path of the sandbox identity file inside one attempt folder.

 @param folder - attempt folder on the host

 @returns the identity file path

 @example
 ```ts
 sandboxIdPath(String.raw`C:\ProgramData\mvm\sb-1`);
 ```
 */
export function sandboxIdPath(folder: string,): string {
  return hostPathJoin({
    child: SANDBOX_ID_FILE,
    folder,
  },);
}

/**
 Path of the maker identity file inside one attempt folder.

 @param folder - attempt folder on the host

 @returns the identity file path

 @example
 ```ts
 makerFilePath(String.raw`C:\ProgramData\mvm\sb-1`);
 ```
 */
export function makerFilePath(folder: string,): string {
  return hostPathJoin({
    child: MAKER_FILE,
    folder,
  },);
}

/**
 Name of the temporary scheduled task for one create attempt.

 @param attempt - attempt identifier of the note

 @returns the task name

 @example
 ```ts
 sandboxTaskName('attempt-1'); // 'mvm-sbx-attempt-1'
 ```
 */
export function sandboxTaskName(attempt: string,): string {
  return `${SANDBOX_TASK_NAME_PREFIX}${attempt}`;
}

//endregion Paths
