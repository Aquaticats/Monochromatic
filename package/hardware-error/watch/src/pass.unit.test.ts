import { findingKeys, } from './pass.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  CLOCKSOURCE_TIMEOUT_BUFFER_LINE,
  CLOCKSOURCE_TIMEOUT_LINE,
  CLOCKSOURCE_TIMEOUT_REPEATED_BUFFER_LINE,
} from './fixtures/journal-lines.ts';
import { readBufferLine, } from './buffer-lines.ts';

await describe({
  name: findingKeys.name,
  children: [
    it({
      name: 'keys a line the kernel stamped on that stamp and its text, which the journal and the ring buffer give the same way',
      fn: async function kernelStamp() {
        /**
         The journal's record of the line, keyed most specific first.
         */
        const journalKeys = findingKeys(CLOCKSOURCE_TIMEOUT_LINE,);
        /**
         The journal's stamp-and-text key.
         */
        const [fromJournal,] = journalKeys;
        /**
         The ring buffer's copy of the same line, read through the watcher's own reader.
         */
        const bufferLine = readBufferLine(CLOCKSOURCE_TIMEOUT_BUFFER_LINE,);
        expect(bufferLine.found,).toBe(true,);
        if (!bufferLine.found) return;
        const bufferKeys = findingKeys({
          at: '2026-11-29T11:01:25.381Z',
          message: bufferLine.value.text,
          kernelStampUsec: bufferLine.value.sinceBootUsec,
        },);
        /**
         The buffer's stamp-and-text key, which is the journal's for the same record.
         */
        const [fromBuffer,] = bufferKeys;
        expect(fromBuffer,).toBe(fromJournal,);
      },
    },),
    it({
      name: 'keeps two lines of one text at two kernel stamps apart',
      fn: async function twoStamps() {
        /**
         The later line's stamp and text.
         */
        const later = readBufferLine(CLOCKSOURCE_TIMEOUT_REPEATED_BUFFER_LINE,);
        expect(later.found,).toBe(true,);
        if (!later.found) return;
        /**
         The later line's keys, most specific first.
         */
        const laterKeys = findingKeys({
          at: '2026-11-29T11:08:55.000Z',
          message: later.value.text,
          kernelStampUsec: later.value.sinceBootUsec,
        },);
        /**
         The journal's record of the line, keyed the same way.
         */
        const journalKeys = findingKeys(CLOCKSOURCE_TIMEOUT_LINE,);
        const [laterByStamp,] = laterKeys;
        const [journalByStamp,] = journalKeys;
        expect(laterByStamp,).not.toBe(journalByStamp,);
      },
    },),
    it({
      name: 'keys a line whose source gave no kernel stamp on the time and text it was given',
      fn: async function noStamp() {
        expect(
          findingKeys({
            at: '2026-11-29T06:00:00-05:00',
            message: 'traps: node[12345] segfault at 0',
          },),
        ).toEqual(['2026-11-29T06:00:00-05:00|traps: node[12345] segfault at 0',],);
      },
    },),
  ],
},);
