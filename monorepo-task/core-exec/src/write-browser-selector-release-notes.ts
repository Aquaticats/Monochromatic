#!/usr/bin/env node

/**
 The "Write the release notes" step of `.github/workflows/browser-selector-release.yml`: fills the notes' placeholders
 with the values of the run, writes `notes.md` and prints it.

 Reads `VERSION`, `SHA`, `RUN_URL`, `TAG` and `REPO`. Imports only `node:` modules and sibling files that do, because
 the release job runs it on the runner's own Node.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/write-browser-selector-release-notes.ts
 ```
 */

import { runStep, } from './github-actions-step-support.ts';
import { browserSelectorReleaseNotes, } from './ide-release-notes.ts';
import { writeReleaseNotes, } from './write-release-notes.ts';

await runStep(async function writeBrowserSelectorReleaseNotes(): Promise<void> {
  await writeReleaseNotes(browserSelectorReleaseNotes,);
},);
