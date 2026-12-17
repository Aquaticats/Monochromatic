/**
 Asserts one catalog-tighten matrix run matched its scenario's documented outcome.

 Kept outside the in-container entrypoint so host-only unit tests can import it:
 the entrypoint reads a scenario from argv and runs a fixture install on import.
 The error branch checks the documented clear failure message, not merely a
 non-zero exit: a stack-trace crash, a shim misfire, or garbage returning
 non-zero must fail the scenario instead of passing it.

 @module
 */

import {
  EXPECTED_TIGHTENED,
  FIXTURE_PACKAGE,
  type Scenario,
} from './combos.ts';
import type { ToolResult, } from './tool-result.ts';

//region Assertion

/**
 Asserts the tool result matches the scenario's expectation, checking the
 output against {@link EXPECTED_TIGHTENED} and the {@link FIXTURE_PACKAGE}
 MISS and UNDCL lines, throwing a labelled error on mismatch.
 
 @param scenario - scenario under test
 
 @param result - tool result to check
 
 @throws Error when the result does not match the scenario's expected outcome
 
 @example
 ```ts
 const [scenario] = SCENARIOS;
 if (scenario === undefined)
   throw new Error('the matrix declares no scenario',);
 assertOutcome({ scenario, result: { ok: true, output: '...' } });
 ```
 */
export function assertOutcome(
  {
    scenario,
    result,
  }: {
    readonly scenario: Scenario;
    readonly result: ToolResult;
  },
): void {
  /**
   Tool exit status and combined output for this scenario.
   */
  const {
    ok,
    output,
  } = result;
  /**
   Whether the output reports a MISS for the fixture package (the MISS line is on stderr).
   */
  const reportedMiss = output.includes(`MISS  ${FIXTURE_PACKAGE}`,);
  /**
   Whether the output reports an UNDCL for the fixture package (store-present but undeclared; on stderr).
   */
  const reportedUndeclared = output.includes(`UNDCL ${FIXTURE_PACKAGE}`,);
  /**
   Whether the output reports the expected tightened line (on stdout).
   */
  const tightened = output.includes(EXPECTED_TIGHTENED,);

  if (scenario.expect
    === 'error') {
    if (ok)
      throw new Error(`[${scenario.label}] expected the tool to fail, but it exited 0:\n${output}`,);
    if (scenario.expectedError === undefined) {
      throw new Error(
        `[${scenario.label}] error scenario declares no expectedError, so its clear failure cannot be asserted:\n${output}`,
      );
    }
    /**
     Exact error line the tool prints for this scenario's documented failure.
     */
    const clearErrorLine = `Error: ${scenario.expectedError}`;
    /**
     Whether any output line is the documented clear error message.
     */
    const reportedClearError = output
      .split('\n',)
      .some(function isClearError(line,): boolean {
        return line.trim() === clearErrorLine;
      },);
    if (!reportedClearError) {
      throw new Error(
        `[${scenario.label}] expected a clean failure with the line "${clearErrorLine}", got:\n${output}`,
      );
    }
    return;
  }
  if (scenario.expect
    === 'miss') {
    if (!ok)
      throw new Error(`[${scenario.label}] tool failed unexpectedly:\n${output}`,);
    if ((!reportedMiss) || tightened)
      throw new Error(`[${scenario.label}] expected a MISS, got:\n${output}`,);
    return;
  }
  if (scenario.expect
    === 'undeclared') {
    if (!ok)
      throw new Error(`[${scenario.label}] tool failed unexpectedly:\n${output}`,);
    if ((!reportedUndeclared) || tightened)
      throw new Error(`[${scenario.label}] expected an UNDCL, got:\n${output}`,);
    return;
  }
  if ((!ok) || (!tightened))
    throw new Error(`[${scenario.label}] expected "${EXPECTED_TIGHTENED}", got:\n${output}`,);
}

//endregion Assertion
