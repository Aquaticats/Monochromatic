/**
 Unit tests for the matrix outcome assertion.

 Pure host tests (no containers): prove the `error` expectation checks the
 documented clear failure message, so a non-zero exit from a crash, a shim
 misfire, or other noise fails the scenario instead of passing it.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  assertOutcome,
} from './assert-outcome.ts';
import {
  EXPECTED_TIGHTENED,
  MISSING_NODE_MODULES_ERROR,
  MISSING_WORKSPACE_YAML_ERROR,
  SCENARIOS,
  type Scenario,
} from './combos.ts';
import type { ToolResult, } from './tool-result.ts';

//region Fixtures

/**
 Finds the scenario whose mutation is `mutation`.
 
 @param mutation - mutation identifying the error scenario
 
 @returns that scenario
 
 @throws Error when the matrix no longer declares it
 
 @example
 ```ts
 const scenario = scenarioWithMutation('remove-all-modules');
 ```
 */
function scenarioWithMutation(mutation: Scenario['mutation'],): Scenario {
  /**
   Scenario matching the requested mutation.
   */
  const scenario = SCENARIOS.find(function matches(candidate,): boolean {
    return candidate.mutation === mutation;
  },);
  if (scenario === undefined)
    throw new Error(`the matrix declares no ${mutation} scenario`,);
  return scenario;
}

/**
 Runs {@link assertOutcome}, returning the error it threw.
 
 @param input - scenario and tool result to assert
 
 @returns thrown value, or undefined when the assertion passed
 
 @example
 ```ts
 await thrownBy({ scenario, result: { ok: false, output: 'Error: ...' } });
 ```
 */
function thrownBy(input: {
  readonly scenario: Scenario;
  readonly result: ToolResult;
},): unknown {
  try {
    assertOutcome(input,);
  }
  catch (error) {
    return error;
  }
  return undefined;
}

//endregion Fixtures

await describe({
  name: assertOutcome.name,
  children: [
    //region Error scenarios

    it({
      name: 'accepts a non-zero exit whose output is the documented clear error',
      fn: async () => {
        /**
         Scenario for the missing-all-node_modules mutation.
         */
        const scenario = scenarioWithMutation('remove-all-modules',);
        expect(
          thrownBy({
            scenario,
            result: {
              ok: false,
              output: `Error: ${MISSING_NODE_MODULES_ERROR}\n    at file:///repo/index.ts:216:9\n`,
            },
          },),
        ).toBeUndefined();
      },
    },),

    it({
      name: 'fails a non-zero exit whose failure is a stack-trace crash of something else',
      fn: async () => {
        /**
         Scenario for the missing-workspace-yaml mutation.
         */
        const scenario = scenarioWithMutation('remove-workspace-yaml',);
        /**
         Assertion failure for garbage output with a non-zero exit.
         */
        const thrown = thrownBy({
          scenario,
          result: {
            ok: false,
            output: 'TypeError: Cannot read properties of undefined\n    at file:///repo/index.ts:10:3\n',
          },
        },);
        expect(thrown,).toBeInstanceOf(Error,);
        expect((thrown as Error).message,).toContain(MISSING_WORKSPACE_YAML_ERROR,);
      },
    },),

    it({
      name: 'fails a non-zero exit from a shim misfire',
      fn: async () => {
        /**
         Scenario for the missing-all-node_modules mutation.
         */
        const scenario = scenarioWithMutation('remove-all-modules',);
        /**
         Assertion failure for the shim's own error output.
         */
        const thrown = thrownBy({
          scenario,
          result: {
            ok: false,
            output: 'sh: corepack: command not found\n',
          },
        },);
        expect(thrown,).toBeInstanceOf(Error,);
        expect((thrown as Error).message,).toContain(MISSING_NODE_MODULES_ERROR,);
      },
    },),

    it({
      name: 'fails an error scenario whose clear message is not declared',
      fn: async () => {
        /**
         Error scenario that declares no clear failure message.
         */
        const scenario: Scenario = {
          label: 'missing workspace yaml, no declared clear message',
          nodeLinker: 'isolated',
          hoist: false,
          mutation: 'remove-workspace-yaml',
          expect: 'error',
        };
        /**
         Assertion failure for the undeclared clear message.
         */
        const thrown = thrownBy({
          scenario,
          result: {
            ok: false,
            output: 'Error: something failed\n',
          },
        },);
        expect(thrown,).toBeInstanceOf(Error,);
        expect((thrown as Error).message,).toContain('declares no expectedError',);
      },
    },),

    it({
      name: 'still fails an error scenario that exits zero',
      fn: async () => {
        /**
         Scenario for the missing-workspace-yaml mutation.
         */
        const scenario = scenarioWithMutation('remove-workspace-yaml',);
        /**
         Assertion failure for a successful exit.
         */
        const thrown = thrownBy({
          scenario,
          result: {
            ok: true,
            output: '',
          },
        },);
        expect(thrown,).toBeInstanceOf(Error,);
        expect((thrown as Error).message,).toContain('expected the tool to fail, but it exited 0',);
      },
    },),

    //endregion Error scenarios

    //region Other expectations

    it({
      name: 'accepts a tighten result that prints the expected line',
      fn: async () => {
        /**
         Tighten scenario.
         */
        const scenario: Scenario = {
          label: 'tighten',
          nodeLinker: 'isolated',
          hoist: true,
          mutation: 'none',
          expect: 'tighten',
        };
        expect(
          thrownBy({
            scenario,
            result: {
              ok: true,
              output: `${EXPECTED_TIGHTENED}\n`,
            },
          },),
        ).toBeUndefined();
      },
    },),

    //endregion Other expectations
  ],
},);
