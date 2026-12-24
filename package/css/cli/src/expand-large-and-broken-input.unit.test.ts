/**
 `expandCssMixins` on large and broken input: chains of definitions far
 longer than a call stack is deep, time that grows with the input, and CSS
 that ends inside a comment or a quoted string.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { expectLinearTimeGrowth, } from '@monochromatic-dev/test-harness-core-expect/ts';

import {
  CircularCssMixinError,
  expandCssMixins,
  UnknownCssMixinError,
} from '@monochromatic-dev/css-cli';

//region Inputs

/**
 Definitions in a chain that must not be limited by the call stack. Node's
 default stack ran out near 1,500 definitions when each one was a nested call,
 so this is more than ten times what a recursive walk survives.
 */
const LONG_CHAIN = 20_000;

/**
 Declarations in one mixin body, more than a single function call accepts as
 separate arguments (that limit was near 125,000 on the stack this ran on).
 */
const LARGE_BODY = 200_000;

/**
 Definitions at the smaller size of each timing, doubled for the larger one.
 */
const TIMED_CHAIN = 10_000;

/**
 Largest time ratio accepted when the input doubles. Work in proportion to
 the input measures near 2 and work in proportion to its square near 4, so
 this is between the two.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

/**
 What the last definition of a chain declares.
 */
const LAST_DECLARATION = ' color: red; ';

/**
 One input to `expandCssMixins`.
 */
type MixinInput = {
  /**
   Sheet holding the `@apply` references.
   */
  readonly css: string;
  /**
   Sheet holding the definitions.
   */
  readonly mixinCss: string;
};

/**
 One sheet that ends inside a comment or a string.
 */
type BrokenCase = {
  /**
   What is broken and where, for the test name.
   */
  readonly shape: string;
  /**
   Input handed to the expansion.
   */
  readonly input: MixinInput;
  /**
   Which of the two sheets is the broken one.
   */
  readonly broken: keyof MixinInput;
  /**
   Text that opens what never closes; its offset is what the error reports.
   */
  readonly opening: string;
  /**
   What the tokenizer says it was reading.
   */
  readonly reason: string;
};

/**
 Sheets that must be refused.
 */
const BROKEN_CASES: readonly BrokenCase[] = [
  {
    shape: 'a comment in the sheet',
    input: {
      css: '.a { color: red; } /* never closed',
      mixinCss: '',
    },
    broken: 'css',
    opening: '/*',
    reason: 'consuming a comment',
  },
  {
    shape: 'a comment in the definitions',
    input: {
      css: '.a {}',
      mixinCss: '@mixin --x { top: 0; } /* never closed',
    },
    broken: 'mixinCss',
    opening: '/*',
    reason: 'consuming a comment',
  },
  {
    shape: 'a double-quoted string in the sheet',
    input: {
      css: '.a { content: "never closed; }',
      mixinCss: '',
    },
    broken: 'css',
    opening: '"',
    reason: 'consuming a string token',
  },
  {
    shape: 'a single-quoted string in the definitions',
    input: {
      css: '.a {}',
      mixinCss: "@mixin --x { content: 'never closed; }",
    },
    broken: 'mixinCss',
    opening: "'",
    reason: 'consuming a string token',
  },
  {
    shape: 'a quoted string that a line break cuts off',
    input: {
      css: '.a { content: "never\n closed; }',
      mixinCss: '',
    },
    broken: 'css',
    opening: '"',
    reason: 'consuming a string token',
  },
];

/**
 Names the definition at one position of a chain.

 @param index - Position in the chain

 @returns Mixin name
 */
function linkName(index: number,): string {
  return `--m${String(index,)}`;
}

/**
 Writes a chain of definitions, each applying the one after it.

 @param length - Definitions in the chain

 @param body - Body of a definition that applies the next one

 @param last - Body of the final definition

 @returns Definitions listed from the first of the chain to the last
 */
function chainDefinitions({
  length,
  body,
  last,
}: {
  readonly length: number;
  readonly body: (link: { readonly index: number; readonly next: string; },) => string;
  readonly last: string;
},): string[] {
  return Array.from(
    { length, },
    function definitionAt(_unused, index,) {
      /**
       Body this position takes.
       */
      const ownBody = index === (length - 1)
        ? last
        : body({
          index,
          next: linkName(index + 1,),
        },);
      return `@mixin ${linkName(index,)} {${ownBody}}`;
    },
  );
}

/**
 Body that declares one property of its own, then applies the next definition.

 @param link - Position and the name of the next definition

 @returns Body text
 */
function declaringBody({
  index,
  next,
}: {
  readonly index: number;
  readonly next: string;
},): string {
  return ` --v${String(index,)}: ${String(index,)}; @apply ${next}; `;
}

/**
 Body that applies the next definition inside a rule, so every step of the
 chain nests the result one block deeper.

 @param link - Name of the next definition

 @returns Body text
 */
function nestingBody({ next, }: { readonly next: string; },): string {
  return ` a { @apply ${next}; } `;
}

/**
 Chain whose definitions each declare a property, applied once at its start.

 @param length - Definitions in the chain

 @param fromLast - Whether the sheet lists the definitions from the end of the chain

 @returns Input for one expansion
 */
function declaringChain({
  length,
  fromLast = false,
}: {
  readonly length: number;
  readonly fromLast?: boolean;
},): MixinInput {
  /**
   Definitions from the first of the chain to the last.
   */
  const definitions = chainDefinitions({
    length,
    body: declaringBody,
    last: LAST_DECLARATION,
  },);
  return {
    css: `.x { @apply ${linkName(0,)}; }`,
    mixinCss: (fromLast ? definitions.toReversed() : definitions).join('\n',),
  };
}

/**
 Output a declaring chain must expand to, byte for byte: the text around each
 `@apply` stays where its definition wrote it.

 @param length - Definitions in the chain

 @returns Expected sheet
 */
function expandedDeclaringChain(length: number,): string {
  /**
   What the definitions before the last write ahead of their reference.
   */
  const openings = Array.from(
    { length: length - 1, },
    function opening(_unused, index,) {
      return ` --v${String(index,)}: ${String(index,)}; `;
    },
  )
    .join('',);
  return `.x { ${openings}${LAST_DECLARATION}${' '.repeat(length - 1,)} }`;
}

/**
 Error an expansion threw, for assertions on its class and fields.

 @param input - Input expected to be refused

 @returns Thrown value, or undefined when the expansion succeeded
 */
function thrownBy(input: MixinInput,): unknown {
  try {
    expandCssMixins(input,);
  }
  catch (error) {
    return error;
  }
  return undefined;
}

/**
 Times one shape at two sizes and prints what was measured, so a passing run
 shows how far two runs of the same size differ.

 @param shape - What the shape is, for the printed line

 @param grow - Input at a given number of definitions
 */
function expectGrowsWithInput({
  shape,
  grow,
}: {
  readonly shape: string;
  readonly grow: (size: number,) => MixinInput;
},): void {
  /**
   Timings of the two sizes, taken in turns on this thread's processor time.
   */
  const {
    base,
    doubled,
    ratio,
  } = expectLinearTimeGrowth({
    grow,
    run: expandCssMixins,
    size: TIMED_CHAIN,
    maxRatio: MAX_GROWTH_PER_DOUBLING,
  },);
  console.log(
    `${shape}: ${String(base.size,)} definitions ${base.bestMs.toFixed(1,)} to ${base.worstMs.toFixed(1,)} ms, `
      + `${String(doubled.size,)} definitions ${doubled.bestMs.toFixed(1,)} to ${doubled.worstMs.toFixed(1,)} ms, `
      + `ratio ${ratio.toFixed(2,)}; equal runs differ by up to `
      + `${(base.worstMs / base.bestMs).toFixed(2,)}x and ${(doubled.worstMs / doubled.bestMs).toFixed(2,)}x`,
  );
}

//endregion Inputs

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: 'chains longer than the call stack is deep',
      children: [
        it({
          name: 'expands a chain listed from its start',
          fn: async () => {
            const result = expandCssMixins(declaringChain({ length: LONG_CHAIN, },),);

            expect(result === expandedDeclaringChain(LONG_CHAIN,),).toBe(true,);
          },
        },),

        it({
          name: 'expands a chain listed from its end',
          fn: async () => {
            // Listed this way each definition finds the one it applies already
            // expanded, so no walk gets deep. Keeping a copy of each expansion
            // cost memory in proportion to the square of the length here.
            const result = expandCssMixins(declaringChain({
              length: LONG_CHAIN,
              fromLast: true,
            },),);

            expect(result === expandedDeclaringChain(LONG_CHAIN,),).toBe(true,);
          },
        },),

        it({
          name: 'expands a chain that nests each step one rule deeper',
          fn: async () => {
            const result = expandCssMixins({
              css: `.x { @apply ${linkName(0,)}; }`,
              mixinCss: chainDefinitions({
                length: LONG_CHAIN,
                body: nestingBody,
                last: LAST_DECLARATION,
              },)
                .join('\n',),
            },);

            expect(
              result === `.x { ${' a { '.repeat(LONG_CHAIN - 1,)}${LAST_DECLARATION}${
                ' } '.repeat(LONG_CHAIN - 1,)
              } }`,
            )
              .toBe(true,);
          },
        },),

        it({
          name: 'names the whole cycle when the last definition applies the first',
          fn: async () => {
            const thrown = thrownBy({
              css: '.x {}',
              mixinCss: chainDefinitions({
                length: LONG_CHAIN,
                body: declaringBody,
                last: ` @apply ${linkName(0,)}; `,
              },)
                .join('\n',),
            },);

            expect(thrown,).toBeInstanceOf(CircularCssMixinError,);
            const { trail, } = thrown as CircularCssMixinError;
            expect(trail,).toHaveLength(LONG_CHAIN + 1,);
            expect(trail.at(0,),).toBe(linkName(0,),);
            expect(trail.at(-2,),).toBe(linkName(LONG_CHAIN - 1,),);
            expect(trail.at(-1,),).toBe(linkName(0,),);
          },
        },),

        it({
          name: 'names a missing definition that the end of the chain applies',
          fn: async () => {
            const thrown = thrownBy({
              css: '.x {}',
              mixinCss: chainDefinitions({
                length: LONG_CHAIN,
                body: declaringBody,
                last: ' @apply --missing; ',
              },)
                .join('\n',),
            },);

            expect(thrown,).toBeInstanceOf(UnknownCssMixinError,);
            expect((thrown as UnknownCssMixinError).mixinName,).toBe('--missing',);
          },
        },),

        it({
          name: 'applies one definition that holds very many declarations',
          fn: async () => {
            const body = Array.from(
              { length: LARGE_BODY, },
              function declaration(_unused, index,) {
                return ` --v${String(index,)}: 1;`;
              },
            )
              .join('',);

            const result = expandCssMixins({
              css: '.x { @apply --large; }',
              mixinCss: `@mixin --large {${body} }`,
            },);

            expect(result === `.x { ${body}  }`,).toBe(true,);
          },
        },),
      ],
    },),

    describe({
      name: 'time grows with the input',
      concurrency: 1,
      children: [
        it({
          name: 'on a chain listed from its start',
          fn: async () => {
            expectGrowsWithInput({
              shape: 'chain listed from its start',
              grow: (size,) => declaringChain({ length: size, },),
            },);
          },
        },),

        it({
          name: 'on a chain listed from its end',
          fn: async () => {
            expectGrowsWithInput({
              shape: 'chain listed from its end',
              grow: (size,) => declaringChain({
                length: size,
                fromLast: true,
              },),
            },);
          },
        },),

        it({
          name: 'on as many rules applying a chain as the chain has definitions',
          fn: async () => {
            expectGrowsWithInput({
              shape: 'many rules applying one chain',
              // No blank space in any definition, so every rule's expansion is
              // the last declaration alone and the output grows with the input.
              grow: (size,) => ({
                css: `.c{@apply ${linkName(0,)};}`.repeat(size,),
                mixinCss: chainDefinitions({
                  length: size,
                  body: ({ next, },) => `@apply ${next};`,
                  last: 'color: red',
                },)
                  .join('',),
              }),
            },);
          },
        },),
      ],
    },),

    describe({
      name: 'CSS that ends inside a comment or a quoted string',
      children: BROKEN_CASES.map(function brokenCase({
        shape,
        input,
        broken,
        opening,
        reason,
      },) {
        return it({
          name: `refuses ${shape}`,
          fn: async () => {
            const thrown = thrownBy(input,) as Error & { readonly offset: number; };

            expect(thrown,).toBeInstanceOf(Error,);
            // The class is bundled into this package's build, so it is told
            // by its name rather than by `instanceof`.
            expect(thrown.name,).toBe('CssParseError',);
            expect(thrown.message,).toContain(reason,);
            expect(thrown.offset,).toBe(input[broken].indexOf(opening,),);
          },
        },);
      },),
    },),
  ],
},);
