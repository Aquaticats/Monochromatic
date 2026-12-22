import type { Scenario, } from '../../src/index.ts';

/**
 Fixture whose program exits on step 2 while step 3 waits for output, so the
 recorder must fail naming step 3 and the early exit.
 */
const scenario: Scenario = {
  name: 'early-exit',
  title: 'Early exit fixture',
  steps: [
    {
      kind: 'waitFor',
      text: 'recorder@recording:~$ ',
      label: 'invented shell prompt',
      timeoutMs: 5000,
    },
    {
      kind: 'type',
      text: 'exit',
    },
    {
      kind: 'waitFor',
      text: 'AFTER-EXIT-NEVER-APPEARS',
      label: 'output after an early exit',
      timeoutMs: 5000,
    },
    {
      kind: 'waitForExit',
      code: 0,
    },
  ],
};

export default scenario;
