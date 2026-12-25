/**
 The rule of a test that lacks what it needs: the absence fails the test unless the run states it, and then it is a skip that
 names the reason and the variable. Without it a test whose need is absent is counted as passed after checking nothing.

 @module
 */

import {
  describe,
  expect,
  it,
  NeedAbsentError,
  testWithItsNeeds,
} from '@monochromatic-dev/test-harness-core';

/**
 A variable only this file sets, so no other test's environment changes.
 */
const VARIABLE = 'STAND_IN_NEED_ABSENT_ACKNOWLEDGED';

/**
 A lack made up for these cases.
 */
const LACK = {
  reason: 'the stand-in need is not there',
  variable: VARIABLE,
};

/**
 A caller's part of the failure, made up for these cases.

 @param variable - the variable the lack names

 @returns a sentence holding the variable

 @example
 ```ts
 howToGoOn('A_VARIABLE',); // 'Do the stand-in thing, or set A_VARIABLE=1'
 ```
 */
function howToGoOn(variable: string,): string {
  return `Do the stand-in thing, or set ${variable}=1`;
}

/**
 Runs a body and returns what it threw.

 @param body - the body to run

 @returns what was thrown, or nothing when it returned

 @example
 ```ts
 const caught = await thrownBy(async () => {},);
 ```
 */
async function thrownBy(body: () => Promise<void>,): Promise<unknown> {
  try {
    await body();
  }
  catch (error) {
    return error;
  }
  return undefined;
}

await describe({
  name: testWithItsNeeds.name,
  // Each case sets or clears the one variable, so they take turns.
  concurrency: 1,
  children: [
    it({
      name: 'runs the body as it is when nothing is missing, also when the run states an absence',
      fn: async () => {
        process.env[VARIABLE] = '1';
        async function body(): Promise<void> {}
        const made = testWithItsNeeds({ howToGoOn, fn: body, },);
        expect(made.skip,).toBe(false,);
        expect(made.fn,).toBe(body,);
        Reflect.deleteProperty(process.env, VARIABLE,);
      },
    },),
    ...[
      ['unset', undefined,] as const,
      ['empty', '',] as const,
    ].map(function aCaseWithoutAStatement([called, value,],) {
      return it({
        name: `fails, naming what is missing and the variable, without running the body, when the variable is ${called}`,
        fn: async () => {
          if (value === undefined) {
            Reflect.deleteProperty(process.env, VARIABLE,);
          }
          else {
            process.env[VARIABLE] = value;
          }
          const ran: string[] = [];
          const made = testWithItsNeeds({
            lack: LACK,
            howToGoOn,
            fn: async function body(): Promise<void> {
              ran.push('body',);
            },
          },);
          expect(made.skip,).toBe(false,);
          const caught = await thrownBy(made.fn,);
          expect(caught,).toBeInstanceOf(NeedAbsentError,);
          expect(String(caught,),).toContain(LACK.reason,);
          expect(String(caught,),).toContain(howToGoOn(VARIABLE,),);
          expect(ran,).toEqual([],);
          Reflect.deleteProperty(process.env, VARIABLE,);
        },
      },);
    },),
    it({
      name: 'skips, naming what is missing and the variable, when the run states the absence',
      fn: async () => {
        process.env[VARIABLE] = '1';
        const made = testWithItsNeeds({
          lack: LACK,
          howToGoOn,
          fn: async function body(): Promise<void> {},
        },);
        expect(made.skip,).toContain(LACK.reason,);
        expect(made.skip,).toContain(VARIABLE,);
        Reflect.deleteProperty(process.env, VARIABLE,);
      },
    },),
  ],
},);
