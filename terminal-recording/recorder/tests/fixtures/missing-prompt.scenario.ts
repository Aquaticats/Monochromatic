import type { Scenario, } from '../../src/index.ts';

/**
 Fixture whose first step waits for output no recording can produce, so the
 recorder must fail with an error naming step 1.
 */
const scenario: Scenario = {
  name: 'missing-prompt',
  title: 'Missing prompt fixture',
  shell: 'bash',
  steps: [
    {
      kind: 'waitFor',
      text: 'THIS-OUTPUT-NEVER-APPEARS',
      label: 'absent output',
      timeoutMs: 1000,
    },
    {
      kind: 'waitForExit',
      timeoutMs: 1000,
    },
  ],
};

export default scenario;
