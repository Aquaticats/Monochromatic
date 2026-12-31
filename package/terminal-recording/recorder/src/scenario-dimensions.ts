/**
 Terminal size defaults and readers for a recording scenario.
 */

import type { Scenario, } from './scenario.ts';

/**
 Default terminal width of a recording, the size the accepted design measured
 (`doc/planning/terminal-recordings-in-every-cli-readme.md`, "What was
 measured": 100 columns by 30 rows).
 */
export const DEFAULT_COLUMNS = 100;

/**
 Default terminal height of a recording, from the same measurement.
 */
export const DEFAULT_ROWS = 30;

/**
 Terminal columns a scenario records at.

 @param scenario - validated scenario

 @returns the scenario's columns, or {@link DEFAULT_COLUMNS}

 @example
 ```ts
 const columns = scenarioColumns(validateScenario(raw));
 ```
 */
export function scenarioColumns(scenario: Scenario,): number {
  return scenario.columns ?? DEFAULT_COLUMNS;
}

/**
 Terminal rows a scenario records at. The prompt takes two rows, so each
 awaited prompt adds one to the rows the scenario counted for its lines.

 @param scenario - validated scenario

 @returns the scenario's rows, or {@link DEFAULT_ROWS}, and a row for each prompt

 @example
 ```ts
 const rows = scenarioRows(validateScenario(raw));
 ```
 */
export function scenarioRows(scenario: Scenario,): number {
  return (scenario.rows ?? DEFAULT_ROWS)
    + scenario.steps
      .filter(function isPrompt({ kind, },): boolean {
        return kind === 'waitForPrompt';
      },)
      .length;
}
