#!/usr/bin/env node

/**
 The step of `.github/workflows/push-checks.yml` that prints the digest of the `chromapm.lock.json` rows the closure
 rule's two tools are built from into `GITHUB_OUTPUT`, so their cache key changes only when one of those rows changes.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's Node and no dependency
 installed.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/ci-push-checks-closure-tools-key.ts
 ```
 */

import { readFile, } from 'node:fs/promises';

import { closureToolsRowsDigestOf, } from './ci-push-checks-closure-tools-stored.ts';
import {
  appendToRunnerFile,
  runStep,
  say,
} from './github-actions-step-support.ts';

await runStep(async function closureToolsKey(): Promise<void> {
  /**
   The digest of the rows the two tools are built from.
   */
  const digest = closureToolsRowsDigestOf({
    lockText: await readFile(
      'chromapm.lock.json',
      'utf8',
    ),
  },);
  say(`Closure rule tools lock rows digest: ${digest}`,);
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `tool-rows=${digest}\n`,
  },);
},);
