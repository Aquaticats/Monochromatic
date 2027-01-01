import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { unwrapExpression, } from '../dist/final/node/index.mjs';

/**
 Runtime expression wrapped by each generated case.
 */
const INNER_EXPRESSION = {
  type: 'Identifier',
  name: 'value',
};

/**
 Wrapper node kinds `unwrapExpression` is expected to strip.
 */
const WRAPPER_TYPES = [
  'ParenthesizedExpression',
  'TSAsExpression',
  'TSSatisfiesExpression',
  'TSTypeAssertion',
  'TSNonNullExpression',
  'TSInstantiationExpression',
] as const;

await describe({
  name: '',
  children: [
    describe({
      name: unwrapExpression.name,
      children: [
        ...WRAPPER_TYPES.map(function mapWrapperType(type,) {
          return it({
            name: `strips a ${type} wrapper`,
            fn: async () => {
              expect(
                unwrapExpression({
                  expression: {
                    type,
                    expression: INNER_EXPRESSION,
                  },
                },),
              ).toBe(INNER_EXPRESSION,);
            },
          },);
        },),
        it({
          name: 'strips nested wrappers down to the runtime expression',
          fn: async () => {
            expect(
              unwrapExpression({
                expression: {
                  type: 'TSAsExpression',
                  expression: {
                    type: 'ParenthesizedExpression',
                    expression: INNER_EXPRESSION,
                  },
                },
              },),
            ).toBe(INNER_EXPRESSION,);
          },
        },),
        it({
          name: 'returns an expression with no wrapper unchanged',
          fn: async () => {
            expect(
              unwrapExpression({ expression: INNER_EXPRESSION, },),
            ).toBe(INNER_EXPRESSION,);
          },
        },),
      ],
    },),
  ],
},);
