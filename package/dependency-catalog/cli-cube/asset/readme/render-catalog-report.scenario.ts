/**
 Records `deps-cube` rendering the invented catalog into a timestamped HTML page.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Package folder name under the invented home's node_modules.
 */
const INSTALLED_PACKAGE =
  'node_modules/@monochromatic-dev/dependency-catalog-cli-cube';

/**
 Shell start-up that maps the manifest's bin name to the installed entry,
 because the recorder stages the package in the home without linking bins.
 */
const BASHRC = [
  // A command file, and no function, so that every recorded shell finds it.
  'mkdir --parents "$HOME/.local/bin" && export PATH="$HOME/.local/bin:$PATH"',
  String.raw`printf '#!/bin/sh\nexec node "%s" "$@"\n' "$HOME/${INSTALLED_PACKAGE}/dist/readme-cli.mjs" > "$HOME/.local/bin/deps-cube"`,
  'chmod +x "$HOME/.local/bin/deps-cube"',
  '',
].join('\n',);

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'render-catalog-report',
  title: 'deps-cube renders an invented pnpm catalog into a timestamped HTML report',
  columns: 100,
  rows: 15,
  sampleFiles: [
    {
      path: '.bashrc',
      content: BASHRC,
    },
    {
      path: `${INSTALLED_PACKAGE}/package.json`,
      content: '{"name":"@monochromatic-dev/dependency-catalog-cli-cube"}\n',
    },
    {
      path: `${INSTALLED_PACKAGE}/src/script/controller.ts`,
      content: 'import \'../../dist/readme-controller.mjs\';\n',
    },
    {
      path: `${INSTALLED_PACKAGE}/src/styles.css`,
      content: '/* The recording never opens the page, so it needs no styles. */\n',
    },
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
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'bat pnpm-workspace.yaml',
    },
    {
      kind: 'waitFor',
      text: '\'example-gitlab-tool\': \'^2.0.0\'',
      label: 'invented catalog entries',
      readingPauseMs: 900,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the catalog',
    },
    {
      kind: 'type',
      text: 'deps-cube',
    },
    {
      kind: 'waitFor',
      text: 'Saved to /home/recorder/node_modules/@monochromatic-dev/dependency-catalog-cli-cube/dist/deps-cube-',
      label: 'saved report path',
      readingPauseMs: 1_500,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the report',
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
