/**
 Short descriptions of scenario steps for failure messages.
 */

import type { ScenarioStep, } from './scenario.ts';

/**
 Short description of one step for errors.

 @param step - one scenario step
 
 @param index - zero-based step position

 @returns text naming the step number, kind, label and expected text

 @example
 ```ts
 describeScenarioStep({ step: { kind: 'waitFor', text: 'READY' }, index: 0 });
 // 'step 1 (waitFor "READY")'
 ```
 */
export function describeScenarioStep({
  step,
  index,
}: {
  readonly step: ScenarioStep;
  readonly index: number;
},): string {
  /**
   Optional label suffix for the description.
   */
  const label = step.label === undefined ? '' : `: ${step.label}`;
  /**
   Kind-specific detail suffix for the description.
   */
  const detail = step.kind === 'waitFor'
    ? ` "${step.text}"`
    : step.kind === 'type'
      ? ` "${step.text}"`
      : step.kind === 'key'
        ? ` ${step.key}`
        : step.kind === 'writeFile'
          ? ` "${step.path}"`
          : (step.kind === 'waitForPrompt') || (step.code === undefined)
            ? ''
            : ` code ${String(step.code,)}`;
  return `step ${String(index + 1,)} (${step.kind}${detail}${label})`;
}
