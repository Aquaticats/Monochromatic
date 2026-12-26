/**
 Paths of a Windows machine's attempt folder on a Hyper-V host and the marker
 file inside it that tells a Windows machine from a Linux one.

 @module
 */

import { hostRootFolder, } from '../hosts/host-files.ts';
import { hostPath, } from './base-image-facts.ts';
import { WINDOWS_MACHINE_MARKER_FILE, } from './windows-machine-facts.ts';

//region Paths

/**
 Attempt folder on the host for one Windows machine. Its last path part begins
 `windows-`, which tells a Windows note from a Linux one.

 @param name - machine name

 @returns folder path on the host

 @example
 ```ts
 windowsMachineFolder({ name: 'win-1' }); // 'C:\\ProgramData\\mvm\\windows-win-1'
 ```
 */
export function windowsMachineFolder({ name, }: { readonly name: string; },): string {
  return hostPath({
    parts: [`windows-${name}`,],
    root: hostRootFolder('windows',),
  },);
}

/**
 Whether a note's attempt folder names a Windows machine: its last path part
 begins `windows-`.

 @param folder - attempt folder a note carries

 @returns whether the folder belongs to a Windows machine

 @example
 ```ts
 isWindowsMachineFolder('C:\\ProgramData\\mvm\\windows-win-1'); // true
 ```
 */
export function isWindowsMachineFolder(folder: string,): boolean {
  /**
   Last path part of the folder.
   */
  const base = folder.slice(
    Math.max(
      folder.lastIndexOf('\\',),
      folder.lastIndexOf('/',),
    ) + 1,
  );
  return base.startsWith('windows-',);
}

/**
 Marker file path inside a Windows machine's attempt folder.

 @param folder - attempt folder on the host

 @returns marker file path

 @example
 ```ts
 windowsMachineMarkerPath('C:\\ProgramData\\mvm\\windows-win-1');
 ```
 */
export function windowsMachineMarkerPath(folder: string,): string {
  return windowsMachineChildPath({
    file: WINDOWS_MACHINE_MARKER_FILE,
    folder,
  },);
}

/**
 Path of one file inside a Windows machine's attempt folder, under the
 separator the folder's own spelling uses.

 @param file - file name inside the folder

 @param folder - attempt folder on the host

 @returns file path

 @example
 ```ts
 windowsMachineChildPath({ file: 'disk.vhdx', folder: 'C:\\ProgramData\\mvm\\windows-win-1' });
 ```
 */
export function windowsMachineChildPath({
  file,
  folder,
}: {
  readonly file: string;
  readonly folder: string;
},): string {
  /**
   Separator the folder's own spelling asks for.
   */
  const separator = folder.includes('/',) ? '/' : '\\';
  return `${folder}${separator}${file}`;
}

//endregion Paths
