#!/usr/bin/env node
/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// Lifecycle check of the headless Language module against real servers on disposable projects:
// open, one request, close, and the worker's shutdown, with every record the application logged
// captured. helix-lsp forwards each line a server writes to standard error into that log, so the
// capture holds the servers' standard error too. The log goes through the application's pipeline,
// which re-labels helix-lsp's records for healthy servers (src/logging/relabel.rs); every helix-lsp
// record is made visible here, so the re-labelled ones are checked for, not only their absence at ERROR.
// Part 1 (quiet shutdown): no ERROR-level record, no shutdown error text at WARN or ERROR or outside a
// record, helix-lsp's healthy-server records kept whole below WARN, no process left.
// Part 2 (abrupt end): SIGKILL of the application process leaves no server and no sandbox process.
// Servers run with the production launch policy, confined by bubblewrap.
// No server is ever pointed at this repository; it is read only to copy the TypeScript 7 packages.
import { spawn } from 'node:child_process';
import {
  spawnProcess,
  execFileProcess
} from './async-child-process.ts';
import {
  cp,
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  readlink,
  realpath,
  stat,
  writeFile
} from 'node:fs/promises';
import { pathExists } from './async-file-system.ts';
import { homedir } from 'node:os';
import {
  join,
  resolve
} from 'node:path';
import { setTimeout as wait } from 'node:timers/promises';
import { typescriptInStore } from './typescript-in-store.ts';
import {
  isBareShutdownError,
  isMootErrorAnswer,
  isServerStandardErrorEnd,
  isServerStandardErrorLine,
  levelOf,
  withoutColourSequences
} from './language-log-records.ts';
import { isProcessNumberName } from './process-number-name.ts';
import { results } from './inspect-language-lifecycle.disposable-projects.ts';
import './inspect-language-lifecycle.observation-helpers.ts';
import { summary, failed } from './inspect-language-lifecycle.cases-and-records.ts';
import './inspect-language-lifecycle.quiet-shutdown-checks.ts';
import './inspect-language-lifecycle.sigkill-checks.ts';

// endregion





/**
 The results path value.
 */
const resultsPath = join(
  results,
  'results.json'
);
(await writeFile(
  resultsPath,
  JSON.stringify(
    summary,
    null,
    2
  )
));
if (failed) throw new Error(`Language lifecycle FAILED: ${  resultsPath}`);
console.log(`Language lifecycle passed: ${  resultsPath}`);
/* oxlint-enable eslint/no-await-in-loop */
