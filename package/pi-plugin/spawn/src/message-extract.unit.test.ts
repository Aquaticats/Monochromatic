import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  assistantContentText,
  extractLastAssistantText,
  isAssistantMessage,
  isTextBlock,
} from '../dist/final/node/index.mjs';

await describe({
  name: '',
  children: [
    describe({
      name: isTextBlock.name,
      children: [
        it({
          name: 'accepts text blocks and rejects other content',
          fn: async function testTextBlockGuard() {
            expect(isTextBlock({ type: 'text', text: 'hello', },),).toBe(true,);
            expect(isTextBlock({ type: 'thinking', thinking: 'hmm', },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: isAssistantMessage.name,
      children: [
        it({
          name: 'accepts assistant messages with string or array content',
          fn: async function testAssistantGuard() {
            expect(isAssistantMessage({ role: 'assistant', content: 'hello', },),).toBe(true,);
            expect(isAssistantMessage({ role: 'assistant', content: [], },),).toBe(true,);
            expect(isAssistantMessage({ role: 'user', content: 'hello', },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: assistantContentText.name,
      children: [
        it({
          name: 'returns string content unchanged',
          fn: async function testStringContent() {
            expect(assistantContentText('hello',),).toBe('hello',);
          },
        },),
        it({
          name: 'joins only text blocks from array content',
          fn: async function testArrayContent() {
            expect(assistantContentText([
              { type: 'thinking', thinking: 'hidden', },
              { type: 'text', text: 'first', },
              { type: 'text', text: 'second', },
            ],),).toBe('first\nsecond',);
          },
        },),
        it({
          name: 'keeps empty text blocks as blank lines',
          fn: async function testEmptyTextBlocks() {
            expect(assistantContentText([
              { type: 'text', text: '', },
              { type: 'text', text: 'kept', },
            ],),).toBe('\nkept',);
            expect(assistantContentText([
              { type: 'text', text: 'one', },
              { type: 'text', text: '', },
              { type: 'text', text: 'two', },
            ],),).toBe('one\n\ntwo',);
          },
        },),
        it({
          name: 'omits non-text and ill-shaped blocks',
          fn: async function testIllShapedBlocks() {
            expect(assistantContentText([
              null,
              {},
              { type: 'text', text: 42, },
              { type: 'image', mimeType: 'image/png', },
              { type: 'text', text: 'kept', },
            ],),).toBe('kept',);
          },
        },),
      ],
    },),
    describe({
      name: extractLastAssistantText.name,
      children: [
        it({
          name: 'returns newest assistant text',
          fn: async function testNewestAssistantText() {
            expect(extractLastAssistantText([
              { role: 'assistant', content: [{ type: 'text', text: 'old', },], },
              { role: 'user', content: 'ignored', },
              { role: 'assistant', content: [{ type: 'text', text: 'new', },], },
            ],),).toBe('new',);
          },
        },),
        it({
          name: 'returns empty string when no assistant text exists',
          fn: async function testNoAssistantText() {
            expect(extractLastAssistantText([
              { role: 'user', content: 'ignored', },
              { role: 'assistant', content: [{ type: 'thinking', thinking: 'hidden', },], },
            ],),).toBe('',);
          },
        },),
        it({
          name: 'preserves blank lines from the newest assistant message',
          fn: async function testNewestBlankLines() {
            expect(extractLastAssistantText([
              { role: 'assistant', content: [{ type: 'text', text: 'old', },], },
              {
                role: 'assistant',
                content: [
                  { type: 'text', text: 'first', },
                  { type: 'text', text: '', },
                  { type: 'text', text: 'second', },
                ],
              },
            ],),).toBe('first\n\nsecond',);
          },
        },),
        it({
          name: 'skips a newest assistant whose only text block is empty',
          fn: async function testSingleEmptyBlockSkips() {
            expect(extractLastAssistantText([
              { role: 'assistant', content: [{ type: 'text', text: 'older', },], },
              { role: 'assistant', content: [{ type: 'text', text: '', },], },
            ],),).toBe('older',);
          },
        },),
        it({
          name: 'treats several empty blocks in the newest assistant as newline text',
          fn: async function testSeveralEmptyBlocksSelect() {
            expect(extractLastAssistantText([
              { role: 'assistant', content: [{ type: 'text', text: 'older', },], },
              {
                role: 'assistant',
                content: [
                  { type: 'text', text: '', },
                  { type: 'text', text: '', },
                ],
              },
            ],),).toBe('\n',);
          },
        },),
      ],
    },),
  ],
},);
