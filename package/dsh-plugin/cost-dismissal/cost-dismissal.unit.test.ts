import {
  describe,
  expect as verify,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  findSizeDismissal,
  costDismissalProjection,
  readShadowLogTail,
  SEEN_LOG_BYTES,
} from './index.js';

/**
 Scratch folder for this suite's log fixtures, removed when the module's scope
 unwinds.
 */
await using scratchDirectory = await mkdtempDisposable(join(scratchRoot(), 'dsh-cost-dismissal-',),);

await describe({
  name: 'cost-dismissal dsh plugin',
  children: [
    it({
      name: 'flags a sentence that carries cost and a dismissal together',
      fn: async () => {
        const hits = findSizeDismissal('The scan is quadratic, but the rows are short.',);
        verify(hits.length,).toBe(1,);
        verify(hits[0]?.pattern,).toBe('size-dismissal',);
        verify(hits[0]?.sentenceIndex,).toBe(0,);
        verify(hits[0]?.blockHash.length,).toBe(16,);
      },
    },),
    it({
      name: 'leaves a block that names cost without dismissing it unflagged',
      fn: async () => {
        const hits = findSizeDismissal('The scan is quadratic. Rewrite it as one linear pass.',);
        verify(hits.length,).toBe(0,);
      },
    },),
    it({
      name: 'folds assistant prose into hits and counts, and ignores other events',
      fn: async () => {
        const initial = costDismissalProjection.init();
        verify(initial.textBlocks,).toBe(0,);
        const folded = costDismissalProjection.apply(initial, {
          type: 'assistant/message',
          seq: 1,
          data: {
            turn: 1,
            step: 1,
            message: {
              content: [
                { type: 'reasoning', text: 'Quadratic, but the rows are short.', },
                { type: 'text', text: 'Done.', },
              ],
            },
          },
        },);
        verify(folded.textBlocks,).toBe(2,);
        verify(folded.hits.length,).toBe(1,);
        const untouched = costDismissalProjection.apply(folded, {
          type: 'turn/start',
          seq: 2,
          data: {},
        },);
        verify(untouched === folded,).toBe(true,);
      },
    },),
    it({
      name: 'seeds from only the log tail, never whole records before the window',
      fn: async () => {
        /**
         Log path this case plants.
         */
        const logPath = join(scratchDirectory.path, 'shadow.jsonl',);
        /**
         Record carried by the oldest planted line, which lies outside the tail window.
         */
        const oldest = JSON.stringify({
          sessionId: 'oldest',
          time: '2026-12-04T00:00:00.000Z',
          hookEvent: 'turn_end',
          textBlocks: 0,
          hits: [{ pattern: 'size-dismissal', blockHash: 'outside', sentenceIndex: 0, },],
        },);
        /**
         Record carried by the newest planted line, which lies inside the window.
         */
        const newest = JSON.stringify({
          sessionId: 'newest',
          time: '2026-12-04T00:00:00.000Z',
          hookEvent: 'turn_end',
          textBlocks: 0,
          hits: [{ pattern: 'size-dismissal', blockHash: 'inside', sentenceIndex: 0, },],
        },);
        /**
         Filler longer than twice the window so the oldest line cannot fit in it.
         */
        const filler = Array.from(
          { length: Math.ceil((SEEN_LOG_BYTES * 2) / 64,) + 16, },
          function fillerLine(_, index,) {
            return JSON.stringify({ sessionId: 'filler', index, hits: [], },);
          },
        );
        await writeFile(
          logPath,
          `${[oldest, ...filler, newest,].join('\n',)}\n`,
          'utf8',
        );

        const lines = await readShadowLogTail(logPath,);

        verify(lines.includes(oldest,),).toBe(false,);
        verify(lines.includes(newest,),).toBe(true,);
        const bytes = lines.reduce(
          function sumLine(total, line,) {
            return total + Buffer.byteLength(line,) + 1;
          },
          0,
        );
        verify(bytes,).toBeLessThanOrEqual(SEEN_LOG_BYTES,);
      },
    },),
  ],
},);
