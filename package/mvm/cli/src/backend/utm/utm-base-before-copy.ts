/**
 Looks at the chosen UTM base again under the Mac's hold before a machine copies
 it, so a base another call removed between the first choice and the note
 standing is replaced by a standing one instead of failing the copy.
 */

import { ensureUtmBase, } from './utm-base.ts';
import { baseFolderStands, } from './utm-base-folders.ts';
import type { UtmBaseRecord, } from './utm-base-record.ts';

/**
 Answers the base a machine copy should use: the chosen one when its bundle
 still stands, otherwise a base chosen once more under the Mac's hold.

 @param alias - SSH alias of the Mac

 @param base - base chosen before the hold was taken

 @param onLine - sink for the line naming the vanished base

 @returns a base whose bundle stands on the Mac

 @throws Error when no base stands and making one fails

 @example
 ```ts
 const base = await standingBaseForCopy({ alias: 'm1', base: chosen, onLine: console.log });
 ```
 */
export async function standingBaseForCopy({
  alias,
  base,
  onLine,
}: {
  readonly alias: string;
  readonly base: UtmBaseRecord;
  readonly onLine: (line: string,) => void;
},): Promise<UtmBaseRecord> {
  if (await baseFolderStands({
    alias,
    folder: base.folder,
  },))
    return base;
  onLine(`the UTM base ${base.folder} on host ${alias} left before this machine took it; choosing a standing base`,);
  return await ensureUtmBase({
    alias,
    holding: true,
  },);
}
