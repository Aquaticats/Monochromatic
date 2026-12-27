import type { Scenario, } from '../../src/index.ts';

/**
 Fixture that records a fish scenario, proving the homed fish config is
 sourced, sample files are placed and an outside change keeps its caption.
 */
const scenario: Scenario = {
  name: 'fish',
  title: 'Record a fish scenario',
  shell: 'fish',
  columns: 100,
  rows: 30,
  characterIntervalMs: 5,
  enterPauseMs: 10,
  readingPauseMs: 100,
  endPauseMs: 100,
  sampleFiles: [
    {
      path: '.config/fish/config.fish',
      content: 'echo "loaded from fish config"\n',
    },
    {
      path: 'inline.txt',
      content: 'inline fish sample file\n',
    },
  ],
  steps: [
    {
      kind: 'waitFor',
      text: 'loaded from fish config',
      label: 'text from home fish config',
      timeoutMs: 5000,
    },
    {
      kind: 'waitFor',
      text: 'recorder@recording:~$ ',
      label: 'invented fish prompt',
      timeoutMs: 5000,
    },
    {
      kind: 'type',
      text: 'cat inline.txt',
    },
    {
      kind: 'waitFor',
      text: 'inline fish sample file',
    },
    {
      kind: 'writeFile',
      path: 'inline.txt',
      content: 'changed in fish\n',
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
      text: 'changed in fish',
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
