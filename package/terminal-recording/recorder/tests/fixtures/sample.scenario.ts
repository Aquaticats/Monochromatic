import type { Scenario, } from '../../src/index.ts';

/**
 Small sample scenario kept as a test fixture: shows the built recorder's help
 inside the invented shell, then leaves the shell cleanly.
 */
const scenario: Scenario = {
  name: 'sample',
  title: 'Record a terminal scenario',
  columns: 100,
  rows: 30,
  steps: [
    {
      kind: 'waitFor',
      text: 'recorder@recording:~$ ',
      label: 'invented shell prompt',
    },
    {
      kind: 'type',
      text: 'terminal-recorder --help',
    },
    {
      kind: 'waitFor',
      text: 'Record a terminal scenario',
    },
    {
      kind: 'type',
      text: 'exit',
    },
    {
      kind: 'waitForExit',
      code: 0,
    },
  ],
};

export default scenario;
