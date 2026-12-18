#!/usr/bin/env node
/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// Acceptance tests for language-server write confinement, from
// doc/planning/slint-ide-write-confinement.md ("Acceptance tests the application must carry").
// Every run goes through the application's real start path: ide-language-inspect drives LanguageWorker
// with the production setup (bubblewrap), or with the unconfined setup for the guard control.
// Real servers run only against disposable projects: below the private agent scratch root, which is
// on the same file system as real projects, and below fresh private directories in /tmp and
// $XDG_RUNTIME_DIR (/run/user/<uid>), which the sandbox replaces and the policy binds back read-only.
import {
  spawnProcess,
  execFileProcess
} from './async-child-process.ts';
import {
  createHash,
  randomBytes
} from 'node:crypto';
import {
  cp,
  lstat,
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  readlink,
  realpath,
  rm,
  stat,
  symlink,
  writeFile
} from 'node:fs/promises';
import { pathExists } from './async-file-system.ts';
import { createServer } from 'node:net';
import { homedir } from 'node:os';
import {
  dirname,
  join,
  resolve
} from 'node:path';
import { isCredentialEnvironmentName } from './credential-environment-name.ts';
import {
  isMustFailLabel,
  mentionsReadOnlyFileSystem
} from './confinement-probe-classification.ts';
import {
  homeWriteControl,
  isEmptyDirectoryDifference
} from './home-write-control.ts';
import { isProcessNumberName } from './process-number-name.ts';
import { projectStateDirectoryName } from './project-state-directory-name.ts';
import { typescriptInStore } from './typescript-in-store.ts';
import { results } from './inspect-language-confinement.fixtures.ts';
import * as languageConfinementObservationHelpers from './inspect-language-confinement.observation-helpers.ts';
import { listener } from './inspect-language-confinement.environment.ts';
import * as languageConfinementPlanAndRun from './inspect-language-confinement.plan-and-run.ts';
import { failed } from './inspect-language-confinement.summary-and-verdicts.ts';
import * as languageConfinementRustCase from './inspect-language-confinement.rust-case.ts';
import * as languageConfinementRustCheck from './inspect-language-confinement.rust-check.ts';
import * as languageConfinementTypescriptChecks from './inspect-language-confinement.typescript-checks.ts';
import { replacedParents } from './inspect-language-confinement.replaced-parents.ts';
import * as languageConfinementScriptedAudit from './inspect-language-confinement.scripted-audit.ts';
import * as languageConfinementScriptedAuditRun from './inspect-language-confinement.scripted-audit-run.ts';
import * as languageConfinementHomeUnchanged from './inspect-language-confinement.home-unchanged.ts';
import * as languageConfinementGuardControl from './inspect-language-confinement.guard-control.ts';











listener.close();
// Fixtures below /tmp and /run live in memory; the results above hold everything the checks read.
for (const parent of replacedParents) (await rm(
  parent,
  { recursive: true }
));
/**
 The results path value.
 */
const resultsPath = join(
  results,
  'results.json'
);
if (failed.happened) throw new Error(`Language confinement FAILED: ${  resultsPath}`);
console.log(`Language confinement passed: ${  resultsPath}`);
