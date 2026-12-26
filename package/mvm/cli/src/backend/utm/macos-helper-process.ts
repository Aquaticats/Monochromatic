/**
 The helper process record a macOS machine's attempt folder holds: the maker
 script writes its process number and start time there, so clean-up and listing
 match the running helper by both and never signal a reused number.

 @module
 */

import {
  NO_MAKER_PROCESS,
  parseMakerProcess,
  readHostText,
  type MakerProcess,
} from '../hosts/index.ts';

//region Helper process record

/**
 Path of the helper process record inside an attempt folder.
 *
 * @param folder - attempt folder
 *
 * @returns record path
 */
export function macosHelperProcessPath(folder: string,): string {
  return `${folder}/guest-process`;
}

/**
 Reads the helper process record a macOS machine's attempt folder holds.
 *
 * @param alias - SSH alias of the Mac
 *
 * @param folder - attempt folder
 *
 * @returns recorded process, or {@link NO_MAKER_PROCESS} when none was written
 */
export async function readMacosHelperProcess({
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
    path: macosHelperProcessPath(folder,),
  },);
  return parseMakerProcess(text,);
}

//endregion Helper process record
