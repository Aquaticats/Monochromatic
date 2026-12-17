/**
 The events worth a feed line of their own detail: a compaction of the session, how it ended, Pi's own automatic retry and whether
 it ended in a reply or gave up, and the other waits a run makes a reader sit through.

 @module
 */

import { FEED_PREVIEW_CHARACTERS, } from './driver-constants.ts';
import type { PiRecord, } from './driver-types.ts';
import { preview, } from './previews-of-pi-messages.ts';

/**
 The events worth a feed line of their own detail: a compaction of the session, how it ended, Pi's own automatic retry and whether
 it ended in a reply or gave up, and the other waits a run makes a reader sit through.
 */
const NOTED_EVENT_TYPES: ReadonlySet<string> = new Set([
  'auto_retry_start',
  'auto_retry_end',
  'compaction_start',
  'compaction_end',
  'queue_update',
],);

/**
 Notes the event as a feed line of its own detail when it is one of the kinds worth that line.

 @param note - where a feed line goes

 @param type - the kind of event

 @param event - the event Pi reported

 @example
 ```ts
 noteEventDetail({ note, type: 'compaction_start', event, },);
 ```
 */
export function noteEventDetail({
  note,
  type,
  event,
}: {
  readonly note: (entry: PiRecord,) => void;
  readonly type: string;
  readonly event: PiRecord;
},): void {
  if (NOTED_EVENT_TYPES.has(type,)) {
    note({
      kind: type,
      detail: preview({
        value: event,
        length: FEED_PREVIEW_CHARACTERS.eventDetail,
      },),
    },);
  }
}
