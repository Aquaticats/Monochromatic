import type { Scenario, } from '../../src/index.ts';

/**
 Fixture that places sample files in the invented home folder and changes one
 from outside the terminal while the shell runs, checking the caption line.
 */
const scenario: Scenario = {
  name: 'sample-files',
  title: 'Sample files and an outside change',
  columns: 100,
  rows: 30,
  characterIntervalMs: 5,
  enterPauseMs: 10,
  readingPauseMs: 100,
  endPauseMs: 100,
  sampleFiles: [
    {
      path: 'inline.txt',
      content: 'inline sample file\n',
    },
    {
      path: 'notes/demo-note.txt',
      from: 'files/demo-note.txt',
    },
  ],
  steps: [
    {
      kind: 'waitFor',
      text: 'recorder@recording:~$ ',
      label: 'invented shell prompt',
    },
    {
      kind: 'type',
      text: 'cat inline.txt notes/demo-note.txt',
    },
    {
      kind: 'waitFor',
      text: 'inline sample file',
    },
    {
      kind: 'waitFor',
      text: 'initial note beside the scenario',
    },
    {
      kind: 'writeFile',
      path: 'notes/demo-note.txt',
      content: 'changed from outside the terminal\n',
      caption: 'edit notes/demo-note.txt',
    },
    {
      kind: 'waitFor',
      text: '[outside the terminal] edit notes/demo-note.txt',
    },
    {
      kind: 'type',
      text: 'cat notes/demo-note.txt',
    },
    {
      kind: 'waitFor',
      text: 'changed from outside the terminal',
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
