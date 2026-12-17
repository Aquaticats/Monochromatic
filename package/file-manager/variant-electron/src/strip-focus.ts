/**
 Focuses one live pane in the strip model.
 
 @example
 ```ts
 focusPane({ strip, id });
 ```
 
 @packageDocumentation
 */

import { paneById, } from './strip-query.js';
import type {
  PaneId,
  Strip,
} from './strip-types.js';

/**
 Focuses a live pane; a stale id is ignored.
 
 @param id - Pane to focus.
 
 @param strip - Strip before the focus change.
 
 @returns Strip after the focus change.
 
 @example
 ```ts
 const opened = openRoot({ strip: createStrip(), location: directoryLocation({ path: '/home' }) });
 focusPane({ strip: opened.strip, id: opened.id });
 ```
 */
export function focusPane(
  {
    id,
    strip,
  }: {
    readonly id: PaneId;
    readonly strip: Strip;
  },
): Strip {
  if ((typeof paneById({
    id,
    strip,
  },)) === 'symbol')
    return strip;

  return {
    ...strip,
    active: id,
  };
}
