/**
 Records `deps-cube` run twice, showing that each run leaves its own timestamped
 HTML report in the package's `dist` folder.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Prompt of the recorded shell in the invented home folder.
 */
const PROMPT = 'recorder@recording:~$ ';

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'keep-each-report',
  title: 'deps-cube keeps each run as its own timestamped HTML report',
  columns: 100,
  rows: 20,
  sampleFiles: [
    {
      path: 'pnpm-workspace.yaml',
      from: 'files/workspace-pnpm-workspace.yaml',
    },
    {
      path: '.cache/monochromatic/deps-cube/example-tiny-json/_pkg.json',
      from: 'files/cache-example-tiny-json-package.json',
    },
    {
      path: '.cache/monochromatic/deps-cube/example-tiny-json/1.2.0.json',
      from: 'files/cache-example-tiny-json-transitive.json',
    },
    {
      path: '.cache/monochromatic/deps-cube/invented-org/example-tiny-json/_repo.json',
      from: 'files/cache-example-tiny-json-repo.json',
    },
    {
      path: '.cache/monochromatic/deps-cube/example-gitlab-tool/_pkg.json',
      from: 'files/cache-example-gitlab-tool-package.json',
    },
    {
      path: '.cache/monochromatic/deps-cube/example-gitlab-tool/2.0.0.json',
      from: 'files/cache-example-gitlab-tool-transitive.json',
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
      text: 'cat pnpm-workspace.yaml',
    },
    {
      kind: 'waitFor',
      text: '\'example-gitlab-tool\': \'^2.0.0\'',
      label: 'invented catalog entries',
      readingPauseMs: 900,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the catalog',
    },
    {
      kind: 'type',
      text: 'deps-cube',
    },
    {
      kind: 'waitFor',
      text: 'Saved to /home/recorder/node_modules/@monochromatic-dev/dependency-catalog-cli-cube/dist/deps-cube-',
      label: 'first saved report path',
      readingPauseMs: 1_500,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the first report',
    },
    {
      kind: 'type',
      text: 'deps-cube',
    },
    {
      kind: 'waitFor',
      text: 'Saved to /home/recorder/node_modules/@monochromatic-dev/dependency-catalog-cli-cube/dist/deps-cube-',
      label: 'second saved report path',
      readingPauseMs: 1_500,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the second report',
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
