/**
 The starter process record a Mac guest machine's attempt folder holds: the
 maker script writes its process number and start time there, so clean-up and
 listing match the running starter by both and never signal a reused number.

 @module
 */

import {
  parseMakerProcess,
  readHostText,
  type MakerProcess,
  type NO_MAKER_PROCESS,
} from '../hosts/index.ts';

//region Starter process record

/**
 Path of the starter process record inside an attempt folder.

 @param folder - attempt folder

 @returns record path

 @example
 ```ts
 const result = macStarterProcessPath();
 ```
 */
export function macStarterProcessPath(folder: string,): string {
  return `${folder}/guest-process`;
}

/**
 Reads the starter process record a Mac guest machine's attempt folder holds.

 @param alias - SSH alias of the Mac

 @param folder - attempt folder

 @returns recorded process, or {@link NO_MAKER_PROCESS} when none was written

 @example
 ```ts
 const result = await readMacStarterProcess();
 ```
 */
export async function readMacStarterProcess({
  alias,
  folder,
}: {
  readonly alias: string;
  readonly folder: string;
},): Promise<MakerProcess | typeof NO_MAKER_PROCESS> {
  /**
   Text of the record.
   */
  const text = await readHostText({
    alias,
    os: 'macos',
    path: macStarterProcessPath(folder,),
  },);
  return parseMakerProcess(text,);
}

/**
 Path of the helper process record inside a macOS attempt folder.

 @param folder - attempt folder

 @returns record path

 @example
 ```ts
 macosHelperProcessPath('/Volumes/MacData/mvm/macos-mac-1-abc');
 ```
 */
export function macosHelperProcessPath(folder: string,): string {
  return macStarterProcessPath(folder,);
}

/**
 Reads the helper process record a macOS machine's attempt folder holds.

 @param alias - SSH alias of the Mac

 @param folder - attempt folder

 @returns recorded process, or {@link NO_MAKER_PROCESS} when none was written

 @example
 ```ts
 await readMacosHelperProcess({ alias: 'm1', folder: '/Volumes/MacData/mvm/macos-mac-1-abc' });
 ```
 */
export async function readMacosHelperProcess({
  alias,
  folder,
}: {
  readonly alias: string;
  readonly folder: string;
},): Promise<MakerProcess | typeof NO_MAKER_PROCESS> {
  return await readMacStarterProcess({
    alias,
    folder,
  },);
}

//endregion Starter process record
