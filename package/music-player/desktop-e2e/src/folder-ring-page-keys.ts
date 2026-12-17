/**
 The folder list's PageUp and PageDown check: it anchors the first and last folders with Home and End, then requires
 PageUp to land on the first folder and PageDown on the last.

 @example
 ```ts
 import { pageKeysMoveFolderRing, } from './folder-ring-page-keys.ts';

 await pageKeysMoveFolderRing(session,);
 ```

 @packageDocumentation
 */

import { tapKey, } from './actions.ts';
import { hasFolderRing, } from './conditions.ts';
import { press, } from './press.ts';
import type { Session, } from './session.ts';
import type { UiState, } from './ui-state.ts';

/**
 Moves the folder ring to both ends with PageUp and PageDown, anchored to the ends Home and End reach.

 @param session - the wide session, with the folder list focused

 @returns the folder names before and after each key

 @throws CheckFailureError when PageUp or PageDown does not land on the end Home or End reached

 @example
 ```ts
 await pageKeysMoveFolderRing(session,);
 ```
 */
export async function pageKeysMoveFolderRing(session: Session,): Promise<string> {
  await press({
    session,
    act: tapKey('home',),
    until: hasFolderRing,
    what: 'Home',
  },);

  /**
   The first folder, the one Home reaches.
   */
  const first = (await session.last()).ring_folder;

  /**
   The state after End.
   */
  const last = await press({
    session,
    act: tapKey('end',),
    until: function ringLeftFirst(state: UiState,): boolean {
      return state.ring_folder !== first;
    },
    what: 'End',
  },);

  /**
   The state after PageUp, which must land on the first folder.
   */
  const top = await press({
    session,
    act: tapKey('pageup',),
    until: function ringOnFirstFolder(state: UiState,): boolean {
      return state.ring_folder === first;
    },
    what: `PageUp to the first folder "${first}"`,
  },);

  /**
   The state after PageDown, which must land on the last folder.
   */
  const bottom = await press({
    session,
    act: tapKey('pagedown',),
    until: function ringOnLastFolder(state: UiState,): boolean {
      return state.ring_folder === last.ring_folder;
    },
    what: `PageDown to the last folder "${last.ring_folder}"`,
  },);
  return `Home ${first}, End ${last.ring_folder}, PageUp ${top.ring_folder}, PageDown ${bottom.ring_folder}`;
}
