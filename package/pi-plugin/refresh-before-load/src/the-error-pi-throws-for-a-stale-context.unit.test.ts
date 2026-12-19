/**
 Tests for recognising Pi's stale-context error.

 The callers drop a late background answer when Pi throws this error, and pass every other failure through, so the matcher's
 yes and no answers are tested here.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  isTheErrorPiThrowsForAStaleContext,
} from './the-error-pi-throws-for-a-stale-context.ts';

/**
 The message Pi's extension runner throws when a captured context is used after the runtime was invalidated.
 */
const STALE_CONTEXT_MESSAGE = 'This extension ctx is stale after session replacement or reload.'
  + ' Do not use a captured pi or command ctx after ctx.newSession(), ctx.fork(), ctx.switchSession(), or ctx.reload().';

await describe({
  name: '',
  children: [
    describe({
      name: isTheErrorPiThrowsForAStaleContext.name,
      children: [
        it({
          name: 'recognises the stale-context error Pi throws after reload, replacement or disposal',
          fn: async () => {
            expect(isTheErrorPiThrowsForAStaleContext({ error: new Error(STALE_CONTEXT_MESSAGE,), },),).toBe(true,);
          },
        },),
        it({
          name: 'answers false for another error and for a thrown value that is not an Error',
          fn: async () => {
            expect(isTheErrorPiThrowsForAStaleContext({ error: new Error('something else',), },),).toBe(false,);
            expect(isTheErrorPiThrowsForAStaleContext({ error: STALE_CONTEXT_MESSAGE, },),).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
