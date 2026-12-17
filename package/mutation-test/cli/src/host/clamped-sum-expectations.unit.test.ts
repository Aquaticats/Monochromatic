import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  checkClampedSumExpectations,
  type IgnoredMutant,
  type RunMutantRecord,
} from '../../dist/final/node/index.mjs';

/**
 Fixture source whose clampedSum declaration precedes describeSign's.
 */
const FIXTURE_SOURCE = [
  'export function clampedSum(options: { readonly a: number; },): number {',
  '  return options.a;',
  '}',
  '',
  'export function describeSign(value: number,): string {',
  "  return 'positive';",
  '}',
].join('\n',);

/**
 One-based line where clampedSum's declaration begins, derived from the source.
 */
const CLAMPED_SUM_LINE = FIXTURE_SOURCE.split('\n',)
  .findIndex(function isClampedSum(line,): boolean {
    return line.startsWith('export function clampedSum(',);
  },) + 1;

/**
 Builds one report mutant record at a chosen status.

 @param options - Status and operator/replacement pair.

 @returns Complete mutant record.

 @example
 ```ts
 record({ status: 'killed', operator: 'equality', replacement: '>=' });
 ```
 */
function record(options: {
  readonly operator: string;
  readonly replacement: string;
  readonly status: RunMutantRecord['status'];
},): RunMutantRecord {
  return {
    id: `${options.operator}-${options.replacement}-${options.status}`,
    file: 'src/calc.ts',
    line: CLAMPED_SUM_LINE,
    column: 0,
    operator: options.operator,
    original: '>',
    replacement: options.replacement,
    description: 'swapped > with >=',
    status: options.status,
    position: 1,
    rerunCount: 0,
    confirmed: true,
    detail: 'detail',
  };
}

/**
 Builds the documented equivalent suppressed mutant.

 @returns Ignored mutant record.

 @example
 ```ts
 suppressedEquivalent();
 ```
 */
function suppressedEquivalent(): IgnoredMutant {
  return {
    id: 'equality->=-suppressed',
    file: 'src/calc.ts',
    start: 0,
    end: 1,
    line: CLAMPED_SUM_LINE,
    column: 0,
    operator: 'equality',
    original: '>',
    replacement: '>=',
    description: 'swapped > with >=',
    reason: 'at a sum equal to the maximum both branches return that maximum',
  };
}

await describe({
  name: checkClampedSumExpectations.name,
  children: [
    it({
      name: 'accepts a killed clampedSum mutant set with its equivalent swap suppressed',
      fn: async () => {
        checkClampedSumExpectations({
          fixtureSource: FIXTURE_SOURCE,
          report: {
            ignored: [suppressedEquivalent(),],
            mutants: [record({
              operator: 'equality',
              replacement: '<=',
              status: 'killed',
            },),],
          },
        },);
      },
    },),
    it({
      name: 'accepts a compile error from an emptied function body block',
      fn: async () => {
        checkClampedSumExpectations({
          fixtureSource: FIXTURE_SOURCE,
          report: {
            ignored: [suppressedEquivalent(),],
            mutants: [
              record({
                operator: 'block',
                replacement: '{}',
                status: 'compileError',
              },),
              record({
                operator: 'equality',
                replacement: '<=',
                status: 'killed',
              },),
            ],
          },
        },);
      },
    },),
    it({
      name: 'rejects a block mutant that compiles and survives',
      fn: async () => {
        let caught: unknown;
        try {
          checkClampedSumExpectations({
            fixtureSource: FIXTURE_SOURCE,
            report: {
              ignored: [suppressedEquivalent(),],
              mutants: [
                record({
                  operator: 'block',
                  replacement: '{}',
                  status: 'survived',
                },),
                record({
                  operator: 'equality',
                  replacement: '<=',
                  status: 'killed',
                },),
              ],
            },
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('every compilable clampedSum mutant must be killed',);
      },
    },),
    it({
      name: 'rejects a surviving active clampedSum mutant',
      fn: async () => {
        let caught: unknown;
        try {
          checkClampedSumExpectations({
            fixtureSource: FIXTURE_SOURCE,
            report: {
              ignored: [],
              mutants: [record({
                operator: 'equality',
                replacement: '>=',
                status: 'survived',
              },),],
            },
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('every compilable clampedSum mutant must be killed',);
      },
    },),
  ],
},);
