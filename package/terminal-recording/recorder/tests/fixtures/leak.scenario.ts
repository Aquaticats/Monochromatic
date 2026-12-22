import type { Scenario, } from '../../src/index.ts';

/**
 Fixture that deliberately prints an invented home-folder path so the
 private-data scan must refuse it. The path is a made-up stand-in, not any
 host's folder.
 */
const scenario: Scenario = {
  name: 'leak',
  title: 'Private data leak fixture',
  steps: [
    {
      kind: 'waitFor',
      text: 'recorder@recording:~$ ',
      label: 'invented shell prompt',
      timeoutMs: 5000,
    },
    {
      kind: 'type',
      text: 'echo /home/example-person/private',
    },
    {
      kind: 'waitFor',
      text: '/home/example-person/private',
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
