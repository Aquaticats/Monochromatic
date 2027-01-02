/**
 UTM list rows of the Mac's kept bases: deleting a stale row named as the base,
 so a replaced or damaged base does not stop UTM from registering its
 replacement.
 */

import {
  shellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import { utmBaseFolder, } from './config.ts';
import { runMacScript, } from './utm-base-host-script.ts';
import { utmList, } from './utm-list.ts';
import {
  runUtmctl,
} from './utmctl.ts';

//region Constants

/**
 Name every kept UTM base bundle carries in UTM's list.
 */
export const UTM_BASE_DISPLAY_NAME = 'mvm-base';

//endregion Constants

//region Rows

/**
 Reads the words one program printed for a refusal.

 @param stderr - standard error text

 @param stdout - standard output text

 @returns trimmed text, or `no output`
 */
function refusalWords({
  stderr,
  stdout,
}: {
  readonly stderr: string;
  readonly stdout: string;
},): string {
  /**
   Standard error text, trimmed.
   */
  const err = stderr.trim();
  /**
   Standard output text, trimmed.
   */
  const out = stdout.trim();
  if (err !== '') return err;
  if (out !== '') return out;
  return 'no output';
}

/**
 Removes every UTM list row named as the base, so a replaced or damaged base
 leaves no row that stops UTM from registering its replacement.

 @param alias - SSH alias of the Mac

 @throws Error when UTM's list or delete refuses

 @example
 ```ts
 await deleteBaseRows({ alias: 'm1' });
 ```
 */
export async function deleteBaseRows({ alias, }: { readonly alias: string; },): Promise<void> {
  /**
   Rows UTM lists.
   */
  const rows = await utmList({ alias, },);
  await Promise.all(rows.map(async function deleteWhenBase(row,) {
    if (row.name !== UTM_BASE_DISPLAY_NAME)
      return;
    // UTM's delete refuses a row whose bundle folder was removed, so stand the folder back up first.
    await runMacScript({
      alias,
      script: `mkdir -p ${shellQuote(`${utmBaseFolder()}/base/mvm-base.utm`,)}`,
    },);
    /**
     Answer UTM gave to the delete.
     */
    const deleted = await runUtmctl({
      alias,
      args: [
        'delete',
        row.uuid,
      ],
    },);
    if (deleted.status !== 0) {
      /**
       What UTM printed for its refusal.
       */
      const words = refusalWords({
        stderr: deleted.stderr,
        stdout: deleted.stdout,
      },);
      throw new Error(`deleting the stale base row ${row.uuid} in UTM failed: ${words}`,);
    }
  },),);
}

//endregion Rows
