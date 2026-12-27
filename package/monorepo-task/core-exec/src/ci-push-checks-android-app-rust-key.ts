#!/usr/bin/env node

/**
 The step of `.github/workflows/push-checks.yml` that prints the digest of the `chromapm.lock.json` rows the Android
 app's cached Rust tasks use into `GITHUB_OUTPUT`, so their cache keys change only when one of those rows changes.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's Node and no dependency
 installed.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/ci-push-checks-android-app-rust-key.ts
 ```
 */

import { readFile, } from 'node:fs/promises';

import { androidAppRustToolRowsDigestOf, } from './ci-push-checks-android-app-rust-tool-rows.ts';
import {
  appendToRunnerFile,
  runStep,
  say,
} from './github-actions-step-support.ts';

await runStep(async function androidAppRustToolRowsKey(): Promise<void> {
  /**
   The text of the tool lock.
   */
  const lockText = await readFile(
    'chromapm.lock.json',
    'utf8',
  );
  /**
   The digest of the rows the two tasks use.
   */
  const digest = androidAppRustToolRowsDigestOf({ lockText, },);
  say(`Android app Rust tool lock rows digest: ${digest}`,);
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `tool-rows=${digest}\n`,
  },);
},);
