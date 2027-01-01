/**
 Tests for `satisfiesOrThrow` and `satisfiesOrThrowAsync`.
 
 @module
 */

import { readFileSync, } from 'node:fs';

import {
  describe,
  expect,
  expectTypeOf,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  satisfiesOrThrow,
  satisfiesOrThrowAsync,
  type SatisfiesOrThrowAsyncPredicate,
  type SatisfiesOrThrowAsyncPredicateOptions,
  type SatisfiesOrThrowPredicate,
  type SatisfiesOrThrowPredicateOptions,
} from '@monochromatic-dev/or-throw-core';

/**
 Decision both twin declarations must point at.
 */
const parallelDecisionMarker = 'doc/decision/memoize-sync-async-parallel-impls.md';

/**
 Outcome of one helper call, holding either the returned value or the thrown error.
 */
type Outcome =
  | { readonly ok: true; readonly value: unknown; }
    | { readonly ok: false; readonly error: unknown; };

/**
 Captures the outcome of one synchronous helper call.
 
 @param run - thunk invoking the synchronous helper
 
 @returns returned value or thrown error
 */
function captureSync(run: () => unknown,): Outcome {
  try {
    return {
      ok: true,
      value: run(),
    };
  }
  catch (error) {
    return {
      ok: false,
      error,
    };
  }
}

/**
 Captures the outcome of one asynchronous helper call.
 
 @param run - thunk invoking the asynchronous helper
 
 @returns resolved value or thrown error
 */
async function captureAsync(run: () => Promise<unknown>,): Promise<Outcome> {
  try {
    return {
      ok: true,
      value: await run(),
    };
  }
  catch (error) {
    return {
      ok: false,
      error,
    };
  }
}

/**
 Reads this module's source so the arrangement statements can be guarded.
 
 @returns source text of the module under test
 */
function moduleSource(): string {
  return readFileSync(new URL('satisfies-or-throw.ts', import.meta.url,), 'utf8',);
}

/**
 TSDoc block immediately above one declaration.
 
 @param source - module text as written
 @param declaration - text opening the declaration whose documentation is wanted
 
 @returns documentation text between its opening and closing markers
 */
function declarationDocumentation(source: string, declaration: string,): string {
  const index = source.indexOf(declaration,);
  expect(index,).toBeGreaterThanOrEqual(0,);
  const closeIndex = source.lastIndexOf('*/', index,);
  expect(closeIndex,).toBeGreaterThanOrEqual(0,);
  const openIndex = source.lastIndexOf('/**', closeIndex,);
  expect(openIndex,).toBeGreaterThanOrEqual(0,);
  return source.slice(openIndex, closeIndex,);
}

/**
 Predicate accepting either casing of the configured ready value.
 
 @param parameters - candidate and configured value from the helper
 
 @returns whether candidate matches value case-insensitively
 */
function caseInsensitivePredicate({
  candidate,
  value,
}: {
  readonly candidate: unknown;
  readonly value: string;
},): boolean {
  return ((typeof candidate) === 'string') && (candidate.toLowerCase() === value);
}

/**
 Predicate accepting only the exact configured value.
 
 @param parameters - candidate and configured value from the helper
 
 @returns whether candidate equals value
 */
function equalityPredicate({
  candidate,
  value,
}: {
  readonly candidate: unknown;
  readonly value: string;
},): boolean {
  return candidate === value;
}

/**
 Predicate returning a non-boolean string, cast past the type so both helpers face the same input.
 */
const nonBooleanPredicate = (() => 'yes') as unknown as SatisfiesOrThrowPredicate<string>;

/**
 Shared error the throwing predicate raises, so both sides can be checked against it.
 */
const sharedPredicateError = new Error('shared predicate failure',);

/**
 Predicate that throws {@link sharedPredicateError}.
 
 @returns never, because the predicate always throws
 */
function throwingPredicate(): boolean {
  throw sharedPredicateError;
}

/**
 Inputs each parity case gives to both helpers.
 */
const parityCases = [
  {
    label: 'default equality passes',
    runSync: () => satisfiesOrThrow({ value: 'ready', })('ready',),
    runAsync: () => satisfiesOrThrowAsync({ value: 'ready', })('ready',),
  },
  {
    label: 'default equality rejects -0 against 0',
    runSync: () => satisfiesOrThrow({ value: 0, })(-0,),
    runAsync: () => satisfiesOrThrowAsync({ value: 0, })(-0,),
  },
  {
    label: 'custom predicate passes',
    runSync: () => satisfiesOrThrow({
      value: 'ready',
      predicate: caseInsensitivePredicate,
    },)('READY',),
    runAsync: () => satisfiesOrThrowAsync({
      value: 'ready',
      predicate: caseInsensitivePredicate,
    },)('READY',),
  },
  {
    label: 'custom predicate rejects a false result',
    runSync: () => satisfiesOrThrow({
      value: 'ready',
      predicate: equalityPredicate,
    },)('pending',),
    runAsync: () => satisfiesOrThrowAsync({
      value: 'ready',
      predicate: equalityPredicate,
    },)('pending',),
  },
  {
    label: 'custom predicate rejects a non-boolean result',
    runSync: () => satisfiesOrThrow({
      value: 'ready',
      predicate: nonBooleanPredicate,
    },)('ready',),
    runAsync: () => satisfiesOrThrowAsync({
      value: 'ready',
      predicate: nonBooleanPredicate,
    },)('ready',),
  },
  {
    label: 'custom predicate propagates its thrown error',
    runSync: () => satisfiesOrThrow({
      value: 'ready',
      predicate: throwingPredicate,
    },)('ready',),
    runAsync: () => satisfiesOrThrowAsync({
      value: 'ready',
      predicate: throwingPredicate,
    },)('ready',),
  },
] as const;

await describe({
  name: '',
  children: [
    describe({
      name: satisfiesOrThrow.name,
      children: [
        it({
          name: 'returns candidate when Object.is passes',
          fn: async () => {
            const checker = satisfiesOrThrow({ value: 'ready' as const, },);
            expect(checker('ready',),).toBe('ready',);

            const nanChecker = satisfiesOrThrow({ value: Number.NaN, },);
            const nanResult = nanChecker(Number.NaN,);
            expect(Number.isNaN(nanResult,),).toBe(true,);
          },
        },),

        it({
          name: 'throws when Object.is fails',
          fn: async () => {
            const checker = satisfiesOrThrow({ value: 'ready' as const, },);
            expect(() => checker('pending',),).toThrow('ready',);

            const zeroChecker = satisfiesOrThrow({ value: 0, },);
            expect(() => zeroChecker(-0,),).toThrow('-0',);
          },
        },),

        it({
          name: 'returns candidate unchanged when custom predicate passes',
          fn: async () => {
            const checker = satisfiesOrThrow({
              value: 'ready',
              predicate: ({ candidate, value, }) =>
                ((typeof candidate) === 'string')
                  && (candidate.toLowerCase() === value),
            },);

            expect(checker('READY',),).toBe('READY',);
          },
        },),

        it({
          name: 'throws when custom predicate fails',
          fn: async () => {
            const checker = satisfiesOrThrow({
              value: 'ready',
              predicate: ({ candidate, value, }) => candidate === value,
            },);

            expect(() => checker('pending',),).toThrow('ready',);
          },
        },),

        it({
          name: 'throws when custom predicate returns non-boolean result',
          fn: async () => {
            const checker = satisfiesOrThrow({
              value: 'ready',
              predicate: (() => 'yes') as unknown as SatisfiesOrThrowPredicate<
                string
                >,
            },);

            expect(() => checker('ready',),).toThrow('boolean',);
          },
        },),

        it({
          name: 'throws when custom predicate returns promise in sync helper',
          fn: async () => {
            const checker = satisfiesOrThrow({
              value: 'ready',
              predicate: (async () => true) as unknown as SatisfiesOrThrowPredicate<
                string
                >,
            },);

            expect(() => checker('ready',),).toThrow(satisfiesOrThrowAsync.name,);
          },
        },),

        it({
          name: 'propagates errors thrown by custom predicates',
          fn: async () => {
            const predicateError = new Error('domain-specific predicate failure',);
            const checker = satisfiesOrThrow({
              value: 'ready',
              predicate: () => {
                throw predicateError;
              },
            },);
            let caught: unknown;

            try {
              checker('pending',);
            }
            catch (error) {
              caught = error;
            }

            expect(caught,).toBe(predicateError,);
          },
        },),

        it({
          name: 'accepts custom predicates with typed candidate parameters',
          fn: async () => {
            const options: SatisfiesOrThrowPredicateOptions<string, string> = {
              value: 'ready',
              predicate: ({ candidate, value, }) => candidate.toLowerCase() === value,
            };
            const checker = satisfiesOrThrow(options,);
            const output = checker('READY' as string,);

            expect(output,).toBe('READY',);
            expectTypeOf(output,).toEqualTypeOf<string>();
          },
        },),

        it({
          name: 'narrows default equality to configured value type',
          fn: async () => {
            const unknownInput: unknown = 'ready';
            const unknownOutput = satisfiesOrThrow({
              value: 'ready' as const,
            },)(unknownInput,);
            expectTypeOf(unknownOutput,).toEqualTypeOf<'ready'>();

            const stringInput: string = 'ready';
            const stringOutput = satisfiesOrThrow({
              value: 'ready' as const,
            },)(stringInput,);
            expectTypeOf(stringOutput,).toEqualTypeOf<'ready'>();

            const unionInput = 'ready' as string | number;
            const unionOutput = satisfiesOrThrow({
              value: 'ready' as const,
            },)(unionInput,);
            expectTypeOf(unionOutput,).toEqualTypeOf<'ready'>();
          },
        },),

        it({
          name: 'narrows object identity equality to candidate and value intersection',
          fn: async () => {
            const expected = { status: 'ready' as const, };
            const candidate: { readonly status: string; } = expected;
            const output = satisfiesOrThrow({ value: expected, })(candidate,);

            expect(output,).toBe(expected,);
            expectTypeOf(output.status,).toEqualTypeOf<'ready'>();
          },
        },),

        it({
          name: 'keeps custom predicate return type as candidate type',
          fn: async () => {
            const unionInput = 'READY' as string | number;
            const output = satisfiesOrThrow({
              value: 'ready',
              predicate: ({ candidate, value, }) =>
                ((typeof candidate) === 'string')
                  && (candidate.toLowerCase() === value),
            },)(unionInput,);

            expectTypeOf(output,).toEqualTypeOf<string | number>();
          },
        },),
      ],
    },),

    describe({
      name: satisfiesOrThrowAsync.name,
      children: [
        it({
          name: 'resolves candidate when Object.is passes',
          fn: async () => {
            const checker = satisfiesOrThrowAsync({ value: 'ready' as const, },);
            const result = await checker('ready',);
            expect(result,).toBe('ready',);
          },
        },),

        it({
          name: 'throws when async Object.is fails',
          fn: async () => {
            const checker = satisfiesOrThrowAsync({ value: 'ready' as const, },);
            let caught: unknown;
            try {
              await checker('pending',);
            }
            catch (error) {
              caught = error;
            }

            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('ready',);
          },
        },),

        it({
          name: 'resolves candidate when sync predicate passes async helper',
          fn: async () => {
            const checker = satisfiesOrThrowAsync({
              value: 'ready',
              predicate: ({ candidate, value, }) => candidate === value,
            },);

            const result = await checker('ready',);
            expect(result,).toBe('ready',);
          },
        },),

        it({
          name: 'resolves candidate when async predicate passes',
          fn: async () => {
            const checker = satisfiesOrThrowAsync({
              value: 'ready',
              predicate: async ({ candidate, value, }) =>
                ((typeof candidate) === 'string')
                  && (candidate.toLowerCase() === value),
            },);

            const result = await checker('READY',);
            expect(result,).toBe('READY',);
          },
        },),

        it({
          name: 'throws when async predicate fails',
          fn: async () => {
            const checker = satisfiesOrThrowAsync({
              value: 'ready',
              predicate: async ({ candidate, value, }) => candidate === value,
            },);

            let caught: unknown;
            try {
              await checker('pending',);
            }
            catch (error) {
              caught = error;
            }

            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('ready',);
          },
        },),

        it({
          name: 'throws when async predicate resolves non-boolean result',
          fn: async () => {
            const checker = satisfiesOrThrowAsync({
              value: 'ready',
              predicate: (async () => 'yes') as unknown as SatisfiesOrThrowAsyncPredicate<
                string
                >,
            },);

            let caught: unknown;
            try {
              await checker('ready',);
            }
            catch (error) {
              caught = error;
            }

            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('boolean',);
          },
        },),

        it({
          name: 'propagates errors rejected by async custom predicates',
          fn: async () => {
            const predicateError = new Error('async predicate failure',);
            const checker = satisfiesOrThrowAsync({
              value: 'ready',
              predicate: async () => {
                throw predicateError;
              },
            },);
            let caught: unknown;

            try {
              await checker('pending',);
            }
            catch (error) {
              caught = error;
            }

            expect(caught,).toBe(predicateError,);
          },
        },),

        it({
          name: 'narrows async default equality to configured value type',
          fn: async () => {
            const unknownInput: unknown = 'ready';
            const unknownOutput = await satisfiesOrThrowAsync({
              value: 'ready' as const,
            },)(unknownInput,);
            expectTypeOf(unknownOutput,).toEqualTypeOf<'ready'>();

            const unionInput = 'ready' as string | number;
            const unionOutput = await satisfiesOrThrowAsync({
              value: 'ready' as const,
            },)(unionInput,);
            expectTypeOf(unionOutput,).toEqualTypeOf<'ready'>();
          },
        },),

        it({
          name: 'accepts async custom predicates with typed candidate parameters',
          fn: async () => {
            const options: SatisfiesOrThrowAsyncPredicateOptions<string, string> = {
              value: 'ready',
              predicate: async ({ candidate, value, }) => candidate.toLowerCase() === value,
            };
            const checker = satisfiesOrThrowAsync(options,);
            const output = await checker('READY' as string,);

            expect(output,).toBe('READY',);
            expectTypeOf(output,).toEqualTypeOf<string>();
          },
        },),

        it({
          name: 'keeps async custom predicate return type as candidate type',
          fn: async () => {
            const unionInput = 'READY' as string | number;
            const output = await satisfiesOrThrowAsync({
              value: 'ready',
              predicate: async ({ candidate, value, }) =>
                ((typeof candidate) === 'string')
                  && (candidate.toLowerCase() === value),
            },)(unionInput,);

            expectTypeOf(output,).toEqualTypeOf<string | number>();
          },
        },),
      ],
    },),

    describe({
      name: 'satisfiesOrThrow and satisfiesOrThrowAsync twin arrangement',
      children: [
        it({
          name: 'states the parallel twin arrangement at both declarations, pointing to the decision',
          fn: async () => {
            const source = moduleSource();
            const syncDocumentation = declarationDocumentation(
              source,
              'export function satisfiesOrThrow<const Value,>(',
            );
            const asyncDocumentation = declarationDocumentation(
              source,
              'export function satisfiesOrThrowAsync<const Value,>(',
            );

            expect(syncDocumentation,).toContain('hand-written',);
            expect(syncDocumentation,).toContain('satisfiesOrThrowAsync',);
            expect(syncDocumentation,).toContain(parallelDecisionMarker,);

            expect(asyncDocumentation,).toContain('hand-written',);
            expect(asyncDocumentation,).toContain('satisfiesOrThrow',);
            expect(asyncDocumentation,).toContain(parallelDecisionMarker,);
          },
        },),

        it({
          name: 'returns and throws the same outcome for the same inputs',
          fn: async () => {
            const outcomes = await Promise.all(
              parityCases.map(async function runParityCase(parityCase,) {
                return {
                  label: parityCase.label,
                  syncOutcome: captureSync(parityCase.runSync,),
                  asyncOutcome: await captureAsync(parityCase.runAsync,),
                };
              },),
            );

            for (const outcome of outcomes) {
              expect({
                label: outcome.label,
                outcome: outcome.asyncOutcome,
              },).toEqual({
                label: outcome.label,
                outcome: outcome.syncOutcome,
              },);
            }
          },
        },),
      ],
    },),
  ],
},);
