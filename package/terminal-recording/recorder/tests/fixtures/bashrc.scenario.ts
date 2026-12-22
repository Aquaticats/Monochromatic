import type { Scenario, } from '../../src/index.ts';

/**
 Fixture whose invented home has a `~/.bashrc`, proving the recording shell
 sources a person's own bash start-up and provides a usable runtime folder.
 */
const scenario: Scenario = {
  name: 'bashrc',
  title: 'A home bashrc and runtime folder fixture',
  steps: [
    {
      kind: 'waitFor',
      text: 'loaded from home bashrc',
      label: 'text from the home bashrc',
      timeoutMs: 5000,
    },
    {
      kind: 'waitFor',
      text: 'runtime folder ready',
      label: 'runtime folder check from the home bashrc',
      timeoutMs: 5000,
    },
    {
      kind: 'waitFor',
      text: 'recorder@recording:~$ ',
      label: 'invented shell prompt after the home bashrc',
      timeoutMs: 5000,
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
  sampleFiles: [
    {
      path: '.bashrc',
      content: [
        'echo "loaded from home bashrc"',
        'if [[ -d $XDG_RUNTIME_DIR && -w $XDG_RUNTIME_DIR ]]; then',
        '  echo "runtime folder ready"',
        'fi',
        '',
      ].join('\n',),
    },
  ],
};

export default scenario;
