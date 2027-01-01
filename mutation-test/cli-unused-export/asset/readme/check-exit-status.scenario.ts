/**
 Records `unused-export --check` exiting nonzero while the workspace has findings.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Workspace manifest placed in the invented home folder.
 */
const WORKSPACE_MANIFEST = "packages:\n  - 'pkg/*'\n";

/**
 Manifest of the invented catalog package.
 */
const CATALOG_MANIFEST = `${JSON.stringify(
  { name: '@monochromatic-dev/example-catalog', },
  null,
  2,
)}\n`;

/**
 Manifest of the invented store package.
 */
const STORE_MANIFEST = `${JSON.stringify(
  { name: '@monochromatic-dev/example-store', },
  null,
  2,
)}\n`;

/**
 Catalog sources with two used exports and two exports nothing references.
 */
const CATALOG_SOURCE = [
  `export const formatPrice = (cents: number): string => \`$\${(cents / 100).toFixed(2)}\`;`,
  `export const legacyLabel = (name: string): string => \`old:\${name}\`;`,
  'export type LegacyRecord = { readonly id: string };',
  "export const readCatalog = (): readonly string[] => ['tea', 'coffee'];",
  '',
].join('\n',);

/**
 Store source that consumes both used exports of the catalog package.
 */
const STORE_SOURCE = [
  "import { formatPrice, readCatalog } from '@monochromatic-dev/example-catalog/ts';",
  '',
  "console.log(readCatalog().map(formatPrice).join(', '));",
  '',
].join('\n',);

/**
 What the recorder types, waits for and checks.
 */
const scenario: Scenario = {
  name: 'check-exit-status',
  title: 'unused-export --check exits nonzero while findings exist',
  columns: 110,
  rows: 12,
  sampleFiles: [
    {
      path: 'pnpm-workspace.yaml',
      content: WORKSPACE_MANIFEST,
    },
    {
      path: 'pkg/catalog/package.json',
      content: CATALOG_MANIFEST,
    },
    {
      path: 'pkg/catalog/src/index.ts',
      content: CATALOG_SOURCE,
    },
    {
      path: 'pkg/store/package.json',
      content: STORE_MANIFEST,
    },
    {
      path: 'pkg/store/src/index.ts',
      content: STORE_SOURCE,
    },
  ],
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'unused-export --check',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the check',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'echo "exit status: $?"',
      inShell: {
        fish: 'echo "exit status: $status"',
        pwsh: 'echo "exit status: $LASTEXITCODE"',
      },
    },
    {
      kind: 'waitFor',
      text: 'exit status: 1',
      label: 'reported exit status',
      readingPauseMs: 1_500,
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
