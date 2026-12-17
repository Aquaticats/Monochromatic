/**
 Behavioral parity between the synchronous and asynchronous dispatch ladders.
 
 `piped` and `pipedAsync` are the built public entry points over `runPipe` and `runPipeAsync`,
 which are internal. This suite gives both sides the same arguments, including invalid arguments
 and a throwing step, and compares the returned value or thrown error.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  piped,
  pipedAsync,
} from '@monochromatic-dev/pipe-core';

/**
 Input value every parity case starts from.
 */
const INITIAL_VALUE = 1;

/**
 Highest arity the dispatch ladders support.
 */
const MAX_STEP_COUNT = 9;

/**
 Outcome of one pipeline call, holding either the returned value or the thrown error.
 */
type Outcome =
  | { readonly ok: true; readonly value: unknown; }
    | { readonly ok: false; readonly error: unknown; };

/**
 Increments one numeric step input by one.
 
 @param input - value from the previous step
 
 @returns input plus one
 */
function incrementStep(input: number,): number {
  return input + 1;
}

/**
 Builds pipeline arguments with a contiguous run of incrementing steps.
 
 @param stepCount - number of step keys to include from `fn1`
 
 @returns argument object carrying the value and numbered step keys
 */
function buildPipelineArgs(stepCount: number,): Record<string, unknown> {
  const args: Record<string, unknown> = { value: INITIAL_VALUE, };
  for (let index = 1; index <= stepCount; index += 1)
    args[`fn${String(index,)}`] = incrementStep;
  return args;
}

/**
 Captures the outcome of one synchronous pipeline call.
 
 @param run - thunk invoking the synchronous pipeline
 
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
 Captures the outcome of one asynchronous pipeline call.
 
 @param run - thunk invoking the asynchronous pipeline
 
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
 Step error both sides receive unchanged from the same throwing step.
 */
const stepFailure = new Error('step failure',);

/**
 Invalid call that skips `fn2` before providing `fn3`.
 */
const gappedArgs: Record<string, unknown> = {
  value: INITIAL_VALUE,
  fn1: incrementStep,
  fn3: incrementStep,
};

/**
 Invalid call that provides one step beyond the supported nine.
 */
const overflowTenArgs: Record<string, unknown> = {
  ...buildPipelineArgs(MAX_STEP_COUNT,),
  fn10: incrementStep,
};

/**
 Invalid call that provides a step beyond the supported nine by name.
 */
const overflowElevenArgs: Record<string, unknown> = {
  value: INITIAL_VALUE,
  fn1: incrementStep,
  fn11: incrementStep,
};

/**
 Error-path arguments each parity case passes unchanged to both pipelines.
 */
const errorCases: readonly {
  readonly label: string;
  readonly args: Record<string, unknown>;
  readonly sharedError?: Error;
}[] = [
  {
    label: 'throws the step error',
    args: {
      value: INITIAL_VALUE,
      fn1: incrementStep,
      fn2: (): number => {
        throw stepFailure;
      },
    },
    sharedError: stepFailure,
  },
  {
    label: 'rejects a gap before fn2',
    args: gappedArgs,
  },
  {
    label: 'rejects fn10',
    args: overflowTenArgs,
  },
  {
    label: 'rejects fn11',
    args: overflowElevenArgs,
  },
];

await describe({
  name: '',
  children: [
    describe({
      name: 'runPipe and runPipeAsync behavioral parity',
      children: [
        it({
          name: 'returns and throws the same outcome for the same synchronous inputs',
          fn: async () => {
            const arityOutcomes = await Promise.all(
              Array.from(
                { length: MAX_STEP_COUNT, },
                function toStepCount(_, index,) {
                  return index + 1;
                },
              ).map(async function runArityCase(stepCount,) {
                const args = buildPipelineArgs(stepCount,);

                return {
                  label: `arity ${String(stepCount,)}`,
                  stepCount,
                  syncOutcome: captureSync(() => piped(args as never),),
                  asyncOutcome: await captureAsync(() => pipedAsync(args as never),),
                };
              },),
            );

            for (const arityOutcome of arityOutcomes) {
              expect({
                label: arityOutcome.label,
                outcome: arityOutcome.asyncOutcome,
              },).toEqual({
                label: arityOutcome.label,
                outcome: arityOutcome.syncOutcome,
              },);
              expect(arityOutcome.syncOutcome,).toEqual({
                ok: true,
                value: INITIAL_VALUE + arityOutcome.stepCount,
              },);
            }

            const errorOutcomes = await Promise.all(
              errorCases.map(async function runErrorCase(errorCase,) {
                return {
                  errorCase,
                  syncOutcome: captureSync(() => piped(errorCase.args as never),),
                  asyncOutcome: await captureAsync(
                    () => pipedAsync(errorCase.args as never),
                  ),
                };
              },),
            );

            for (const errorOutcome of errorOutcomes) {
              expect({
                label: errorOutcome.errorCase.label,
                outcome: errorOutcome.asyncOutcome,
              },).toEqual({
                label: errorOutcome.errorCase.label,
                outcome: errorOutcome.syncOutcome,
              },);

              if (errorOutcome.errorCase.sharedError !== undefined) {
                expect(errorOutcome.syncOutcome.ok,).toBe(false,);
                expect(errorOutcome.asyncOutcome.ok,).toBe(false,);
                if ((!errorOutcome.syncOutcome.ok) && (!errorOutcome.asyncOutcome.ok)) {
                  expect(errorOutcome.syncOutcome.error,).toBe(
                    errorOutcome.errorCase.sharedError,
                  );
                  expect(errorOutcome.asyncOutcome.error,).toBe(
                    errorOutcome.errorCase.sharedError,
                  );
                }
              }
            }
          },
        },),
      ],
    },),
  ],
},);
