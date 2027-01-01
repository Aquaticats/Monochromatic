import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { messageContentText, } from '../dist/final/neutral/index.mjs';

await describe({
  name: '',
  children: [
    describe({
      name: messageContentText.name,
      children: [
        it({
          name: 'returns string content unchanged including empty and multi-line text',
          fn: async () => {
            expect(messageContentText({
              content: 'plain text',
              emptyText: 'keep',
            },),).toBe('plain text',);
            expect(messageContentText({
              content: '',
              emptyText: 'skip',
            },),).toBe('',);
            expect(messageContentText({
              content: 'line one\nline two',
              emptyText: 'skip',
            },),).toBe('line one\nline two',);
          },
        },),
        it({
          name: 'joins kept text blocks in source order with newline by default',
          fn: async () => {
            expect(messageContentText({
              content: [
                { type: 'thinking', thinking: 'hidden', },
                { type: 'text', text: 'first', },
                { type: 'image', mimeType: 'image/png', },
                { type: 'text', text: 'second', },
              ],
              emptyText: 'keep',
            },),).toBe('first\nsecond',);
          },
        },),
        it({
          name: 'joins kept text blocks with a custom separator',
          fn: async () => {
            expect(messageContentText({
              content: [
                { type: 'text', text: 'a', },
                { type: 'text', text: 'b', },
              ],
              emptyText: 'keep',
              separator: ' | ',
            },),).toBe('a | b',);
            expect(messageContentText({
              content: [
                { type: 'text', text: 'a', },
                { type: 'text', text: 'b', },
              ],
              emptyText: 'keep',
              separator: '',
            },),).toBe('ab',);
          },
        },),
        it({
          name: 'omits non-text and ill-shaped blocks',
          fn: async () => {
            expect(messageContentText({
              content: [
                null,
                undefined,
                42,
                'string block',
                {},
                { type: 'text', },
                { type: 'text', text: 42, },
                { type: 'text', text: null, },
                { type: 'image', mimeType: 'image/png', },
                { type: 'thinking', thinking: 'hidden', },
                { type: 'text', text: 'kept', },
              ],
              emptyText: 'keep',
            },),).toBe('kept',);
          },
        },),
        it({
          name: 'keeps empty text blocks as blank lines under keep policy',
          fn: async () => {
            expect(messageContentText({
              content: [
                { type: 'text', text: '', },
                { type: 'text', text: 'kept', },
              ],
              emptyText: 'keep',
            },),).toBe('\nkept',);
            expect(messageContentText({
              content: [
                { type: 'text', text: 'one', },
                { type: 'text', text: '', },
                { type: 'text', text: 'two', },
              ],
              emptyText: 'keep',
            },),).toBe('one\n\ntwo',);
            expect(messageContentText({
              content: [
                { type: 'text', text: 'only', },
                { type: 'text', text: '', },
              ],
              emptyText: 'keep',
            },),).toBe('only\n',);
            expect(messageContentText({
              content: [
                { type: 'text', text: '', },
                { type: 'text', text: '', },
              ],
              emptyText: 'keep',
            },),).toBe('\n',);
          },
        },),
        it({
          name: 'drops empty text blocks under skip policy',
          fn: async () => {
            expect(messageContentText({
              content: [
                { type: 'text', text: '', },
                { type: 'text', text: 'kept', },
              ],
              emptyText: 'skip',
            },),).toBe('kept',);
            expect(messageContentText({
              content: [
                { type: 'text', text: 'one', },
                { type: 'text', text: '', },
                { type: 'text', text: 'two', },
              ],
              emptyText: 'skip',
            },),).toBe('one\ntwo',);
            expect(messageContentText({
              content: [
                { type: 'text', text: 'only', },
                { type: 'text', text: '', },
              ],
              emptyText: 'skip',
            },),).toBe('only',);
            expect(messageContentText({
              content: [
                { type: 'text', text: '', },
                { type: 'text', text: '', },
              ],
              emptyText: 'skip',
            },),).toBe('',);
          },
        },),
        it({
          name: 'returns empty string for content with no text blocks under both policies',
          fn: async () => {
            expect(messageContentText({
              content: [
                { type: 'thinking', thinking: 'hidden', },
              ],
              emptyText: 'keep',
            },),).toBe('',);
            expect(messageContentText({
              content: [],
              emptyText: 'skip',
            },),).toBe('',);
          },
        },),
        it({
          name: 'reads content without changing the input array',
          fn: async () => {
            const content = [
              { type: 'text', text: 'first', },
              { type: 'text', text: '', },
            ];
            const snapshot = content.map(function copyBlock(block,) {
              return { ...block, };
            },);
            expect(messageContentText({
              content,
              emptyText: 'skip',
            },),).toBe('first',);
            expect(content,).toEqual(snapshot,);
          },
        },),
      ],
    },),
  ],
},);
