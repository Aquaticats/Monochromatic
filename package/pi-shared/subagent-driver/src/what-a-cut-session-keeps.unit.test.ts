/**
 What a session cut at its last whole entry keeps, what it leaves behind, and the one line a run's own feed says about the cut.

 The shapes are the ones `@earendil-works/pi-coding-agent` 1.8.0 writes to a session file, built in
 `./a-session-file-of-a-run-fixture.ts` and said there to be stand-ins for a capture this package keeps none of.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  droppedTextOf,
  wholeSessionTailOf,
} from '../dist/final/node/index.mjs';
import {
  aHalfWrittenLine,
  anAssistantAskingFor,
  aResultFor,
  aUserMessage,
} from './a-session-file-of-a-run-fixture.ts';

await describe({
  name: '',
  children: [
    describe({
      name: wholeSessionTailOf.name,
      children: [
        it({
          name: 'keeps every line of a session that ends on its own line feed, and reports nothing to say',
          fn: async () => {
            /**
             A session of whole entries, each ending with the line feed that makes it a record.
             */
            const shown = aUserMessage({ text: 'one', },) + aUserMessage({ text: 'two', },);
            expect(wholeSessionTailOf({ shown, },),).toEqual({ text: shown, },);
          },
        },),
        it({
          name: 'leaves out a whole line that is no record, and counts it among the lines it cut',
          fn: async () => {
            /**
             A session whose last line the writer finished but which no reader can parse.
             */
            const shown = aUserMessage({ text: 'one', },) + 'not a record at all\n';
            expect(wholeSessionTailOf({ shown, },),).toEqual({
              text: aUserMessage({ text: 'one', },),
              dropped: {
                openMessages: 0,
                openToolCalls: 0,
                unfinishedLines: 1,
              },
            },);
          },
        },),
        it({
          name: 'leaves a whole turn alone when the result of its call answers it',
          fn: async () => {
            /**
             A call, its result, and then an answer that only wrote text: every entry of it is whole.
             */
            const shown = aUserMessage({ text: 'one', },)
              + anAssistantAskingFor({ id: 'call-1', },)
              + aResultFor({ id: 'call-1', },);
            expect(wholeSessionTailOf({ shown, },),).toEqual({ text: shown, },);
          },
        },),
        it({
          name: 'counts the messages a cut took and the calls they asked for, when both shapes ended the file',
          fn: async () => {
            /**
             A session that ends with a call nothing answered and a line the writer had not finished.
             */
            const shown = aUserMessage({ text: 'one', },) + anAssistantAskingFor({ id: 'call-1', },) + aHalfWrittenLine();
            expect(wholeSessionTailOf({ shown, },),).toEqual({
              text: aUserMessage({ text: 'one', },),
              dropped: {
                openMessages: 1,
                openToolCalls: 1,
                unfinishedLines: 1,
              },
            },);
          },
        },),
        it({
          name: 'keeps an empty file empty, which names no entry at all',
          fn: async () => {
            expect(wholeSessionTailOf({ shown: '', },),).toEqual({ text: '', },);
          },
        },),
      ],
    },),
    describe({
      name: droppedTextOf.name,
      children: [
        it({
          name: 'names the assistant messages a cut took, the calls they asked for, and the lines the writer had not finished',
          fn: async () => {
            expect(droppedTextOf({
              dropped: {
                openMessages: 1,
                openToolCalls: 2,
                unfinishedLines: 1,
              },
            },),).toBe(
              'the session file ended mid-turn, so the copy Pi resumes starts after its last whole entry and leaves out '
                + '1 assistant message asking for 2 tool calls no result answered and 1 line the writer had not finished',
            );
          },
        },),
        it({
          name: 'names only the shape that was there, with the word a count of one takes',
          fn: async () => {
            expect(droppedTextOf({
              dropped: {
                openMessages: 2,
                openToolCalls: 3,
                unfinishedLines: 0,
              },
            },),).toBe(
              'the session file ended mid-turn, so the copy Pi resumes starts after its last whole entry and leaves out '
                + '2 assistant messages asking for 3 tool calls no result answered',
            );
            expect(droppedTextOf({
              dropped: {
                openMessages: 0,
                openToolCalls: 0,
                unfinishedLines: 2,
              },
            },),).toBe(
              'the session file ended mid-turn, so the copy Pi resumes starts after its last whole entry and leaves out '
                + '2 lines the writer had not finished',
            );
          },
        },),
      ],
    },),
  ],
},);
