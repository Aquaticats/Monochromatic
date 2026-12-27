import type { Scenario, } from '../../src/index.ts';

/**
 Fixture that records a zsh scenario, proving the staged start file avoids the
 new-user questions, sources the homed zsh config, places sample files and
 keeps an outside change with its caption.
 */
const scenario: Scenario = {
  name: 'zsh',
  title: 'Record a zsh scenario',
  shell: 'zsh',
  columns: 100,
  rows: 30,
  characterIntervalMs: 5,
  enterPauseMs: 10,
  readingPauseMs: 100,
  endPauseMs: 100,
  sampleFiles: [
    {
      path: '.zshrc',
      content: 'echo "loaded from zsh config"\n',
    },
    {
      path: 'inline.txt',
      content: 'inline zsh sample file\n',
    },
  ],
  steps: [
    {
      kind: 'waitFor',
      text: 'loaded from zsh config',
      label: 'text from home zsh config',
      timeoutMs: 5000,
    },
    {
      kind: 'waitFor',
      text: 'recorder@recording:~$ ',
      label: 'invented zsh prompt',
      timeoutMs: 5000,
    },
    {
      kind: 'type',
      text: 'cat inline.txt',
    },
    {
      kind: 'waitFor',
      text: 'inline zsh sample file',
    },
    {
      kind: 'waitFor',
      text: 'recorder@recording:~$ ',
      label: 'zsh prompt after the command ended',
      timeoutMs: 5000,
    },
    {
      kind: 'writeFile',
      path: 'inline.txt',
      content: 'changed in zsh\n',
      caption: 'edit inline.txt',
    },
    {
      kind: 'waitFor',
      text: '[outside the terminal] edit inline.txt',
    },
    {
      kind: 'type',
      text: 'cat inline.txt',
    },
    {
      kind: 'waitFor',
      text: 'changed in zsh',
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
