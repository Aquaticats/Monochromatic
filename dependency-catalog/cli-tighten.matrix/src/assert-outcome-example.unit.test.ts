/**
 Guards the `assertOutcome` TSDoc example against the package's `ToolResult` shape.
 
 The example is copied and compiled by readers; it must name the `output` field
 `ToolResult` declares and narrow the indexed scenario before passing it.
 
 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  SCENARIOS,
  type Scenario,
} from './combos.ts';
import type { ToolResult, } from './tool-result.ts';

//region Compiled example

/**
 Stand-in for the entrypoint's assertion whose parameter type is the package's own.
 
 @param input - scenario and tool result the example passes
 
 @example
 ```ts
 assertOutcome({ scenario, result });
 ```
 */
function assertOutcome(
  {
    scenario,
    result,
  }: {
    readonly scenario: Scenario;
    readonly result: ToolResult;
  },
): void {
  if ((!result.ok) || (scenario.label.length === 0))
    throw new Error('documented example expects an ok result and a labelled scenario',);
}

/**
 The documented call, compiled against `Scenario` and `ToolResult`.
 
 @example
 ```ts
 documentedExample();
 ```
 */
function documentedExample(): void {
  const [scenario,] = SCENARIOS;
  if (scenario === undefined)
    throw new Error('the matrix declares no scenario',);
  assertOutcome({ scenario, result: { ok: true, output: '...' } });
}

//endregion Compiled example

await describe({
  name: 'assertOutcome TSDoc example',
  children: [
    it({
      name: 'names the ToolResult output field and narrows the scenario it passes',
      fn: async () => {
        expect(typeof documentedExample,).toBe('function',);
        /**
         Assertion module source whose TSDoc example is guarded.
         */
        const source = await readFile(join(import.meta.dirname, 'assert-outcome.ts',), 'utf8',);
        expect(source,).toContain('const [scenario] = SCENARIOS;',);
        expect(source,).toContain('if (scenario === undefined)',);
        expect(source,).toContain("assertOutcome({ scenario, result: { ok: true, output: '...' } });",);
        expect(source,).not.toContain("stdout: '...'",);
      },
    },),
  ],
},);
