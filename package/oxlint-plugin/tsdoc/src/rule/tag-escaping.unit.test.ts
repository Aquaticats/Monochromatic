import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import type { Context, } from '@oxlint/plugins';

import tsdocPlugin, { hasUnescapedCommentClose, } from '../../dist/final/node/index.mjs';

/** Count of repeated closers used to exercise the walk across many matches. */
const LONG_RUN = 1_000;

await describe({
  name: hasUnescapedCommentClose.name,
  children: [
    it({
      name: 'returns false for empty string',
      fn: async () => {
        expect(hasUnescapedCommentClose('',),).toBe(false,);
      },
    },),
    it({
      name: 'returns false when no comment closer is present',
      fn: async () => {
        expect(hasUnescapedCommentClose('plain content',),).toBe(false,);
      },
    },),
    it({
      name: 'returns true when the line begins with an unescaped closer',
      fn: async () => {
        expect(hasUnescapedCommentClose('*/',),).toBe(true,);
      },
    },),
    it({
      name: 'returns true for an unescaped closer mid-line',
      fn: async () => {
        expect(hasUnescapedCommentClose('a */ b',),).toBe(true,);
      },
    },),
    it({
      name: 'returns false for a backslash-escaped closer',
      fn: async () => {
        // value: \*/  (backslash precedes the closer)
        expect(hasUnescapedCommentClose(String.raw`\*/`,),).toBe(false,);
      },
    },),
    it({
      name: 'returns true when an unescaped closer follows an escaped one',
      fn: async () => {
        // value: \*/ */
        expect(hasUnescapedCommentClose(String.raw`\*/ */`,),).toBe(true,);
      },
    },),
    it({
      name: 'returns false when every closer is escaped',
      fn: async () => {
        // value: \*/\*/
        expect(hasUnescapedCommentClose(String.raw`\*/\*/`,),).toBe(false,);
      },
    },),
    it({
      name: 'returns false across a long run of escaped closers',
      fn: async () => {
        /** Long escaped comment closers used to prove linear scanning. */
        const longEscaped = String.raw`\*/ `.repeat(LONG_RUN,);
        expect(hasUnescapedCommentClose(longEscaped,),).toBe(false,);
      },
    },),
    it({
      name: 'returns true when a long escaped run ends with an unescaped closer',
      fn: async () => {
        /** Long run of escaped closers; the trailing unescaped closer is appended below. */
        const longEscaped = String.raw`\*/ `.repeat(LONG_RUN,);
        expect(hasUnescapedCommentClose(`${longEscaped}*/`,),).toBe(true,);
      },
    },),
    it({
      name: 'reports an unescaped closer delivered in a comment body',
      fn: async () => {
        /**
         Comment body holding a raw closer, which no parseable source can deliver
         because the parser ends a block comment at its first closer.
         */
        const comment = {
          type: 'Block',
          value: '*\n * content with */ inside\n ',
          loc: {
            start: { line: 1, column: 0, },
            end: { line: 3, column: 4, },
          },
          range: [0, 40,],
        };
        /** Diagnostics the rule handed to the stand-in context. */
        const reported: unknown[] = [];
        /** Minimal stand-in for the oxlint context the rule reads. */
        const context = {
          filename: '/stand-in.ts',
          sourceCode: {
            getCommentsBefore: () => [comment,],
            getAllComments: () => [comment,],
            getText: () => '/** body */',
          },
          report: (diagnostic: unknown) => {
            reported.push(diagnostic,);
          },
        };
        /** Rule under test from the built plugin surface. */
        const rule = tsdocPlugin.rules['escape-inline-tags'];
        if ((rule === undefined) || (!('createOnce' in rule)))
          throw new Error('escape-inline-tags rule is missing from the built plugin',);
        /** Visitor the rule built for this stand-in context. */
        const visitor = rule.createOnce(context as unknown as Context,);
        visitor.FunctionDeclaration?.({ loc: { start: { line: 4, column: 0, }, end: { line: 4, column: 2, }, }, range: [41, 43,], } as never,);
        expect(reported,).toHaveLength(1,);
        expect(reported[0],).toMatchObject({
          messageId: 'unescaped',
          loc: { start: { line: 2, column: 0, }, },
        },);
      },
    },),
  ],
},);
