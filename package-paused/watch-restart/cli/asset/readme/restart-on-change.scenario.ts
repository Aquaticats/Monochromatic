/**
 Records `watch-restart` restarting a server after its file changed.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Prompt of the recorded shell.
 */
const PROMPT = 'recorder@recording:~$ ';

/**
 Text of a small server that says which version runs.

 @param version - word the server prints when it starts

 @returns module text for the sample file
 */
function serverText(version: string,): string {
  return [
    `console.log('server running: ${version}',);`,
    'setInterval(() => {}, 1000,);',
    "process.on('SIGTERM', () => process.exit(0,),);",
    '',
  ].join('\n',);
}

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'restart-on-change',
  title: 'watch-restart restarts a server when its file changes',
  columns: 110,
  rows: 20,
  sampleFiles: [
    {
      path: 'src/server.js',
      content: serverText('one',),
    },
  ],
  steps: [
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'watch-restart -w src -- node src/server.js',
    },
    {
      kind: 'waitFor',
      text: 'server running: one',
    },
    {
      kind: 'writeFile',
      path: 'src/server.js',
      content: serverText('two',),
      caption: 'edit src/server.js',
    },
    {
      kind: 'waitFor',
      text: 'edit src/server.js',
    },
    {
      kind: 'waitFor',
      text: 'server running: two',
    },
    {
      kind: 'key',
      key: 'Control-C',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the watcher stopped',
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
