#!/usr/bin/env node
/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// Check one single application executable: the `bundle` task's output, or any copy of it.
// The checked file is only read. It is compared with the runtime directory it was built from, and its startup
// checks run copies of it, each alone in a folder below the private agent scratch root, hosted in the repository's
// nested compositor, on a one-file project whose language configures no server.
import { spawn } from 'node:child_process';
import { spawnProcess } from './async-child-process.ts';
import { once } from 'node:events';
import {
  chmod,
  copyFile,
  lstat,
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  realpath,
  stat,
  utimes,
  writeFile
} from 'node:fs/promises';
import { createConnection } from 'node:net';
import { homedir } from 'node:os';
import {
  join,
  resolve,
  sep
} from 'node:path';
import { setTimeout as wait } from 'node:timers/promises';
import { namesApplicationVersion } from './application-version-line.ts';
import {
  compositor,
  demandCurrentCompositor,
  quietReply,
  silentFor,
  sweepSessionLeftovers
} from './nested-compositor.ts';
import {
  hasProjectAuthorsCopyrightLine,
  mentionsCopyright
} from './copyright-lines.ts';
import { crateLicenseSections } from './crate-license-sections.ts';
import {
  whitespaceSeparatedTokens,
  withoutUsedByPrefix
} from './crate-license-listing.ts';
import { isGrammarLibraryName } from './grammar-library-name.ts';
import { isHexadecimalText } from './hexadecimal-text.ts';
import { withoutColourSequences } from './language-log-records.ts';
import { loggedElapsedMicroseconds } from './logged-elapsed-time.ts';
import { preparedSyntaxSpanCount } from './prepared-syntax-record.ts';
import { registryCratesNamedIn } from './registry-crate-paths.ts';
import {
  isRuntimeCacheKeyFolderName,
  isRuntimeCacheLastUsedMarker
} from './runtime-cache-key.ts';
import {
  MINIMUM_DRAWN_SAMPLED_COLORS,
  sampledColors
} from './png-sampled-colors.ts';
import {
  names,
  only,
  artifact,
  executable
} from './inspect-bundle.setup.ts';
import { checks } from './inspect-bundle.checks.ts';
import * as bundleSweepAndSettle from './inspect-bundle.sweep-and-settle.ts';
import * as bundleSession from './inspect-bundle.session.ts';
import * as bundleLoneCopyAndFiles from './inspect-bundle.lone-copy-and-files.ts';
import * as bundleParserCacheChecks from './inspect-bundle.parser-cache-checks.ts';
import * as bundleDamagedCacheChecks from './inspect-bundle.damaged-cache-checks.ts';
import * as bundleConcurrentStartChecks from './inspect-bundle.concurrent-start-checks.ts';
import * as bundleOldCacheCheck from './inspect-bundle.old-cache-check.ts';
import * as bundleCrateLicenseCheck from './inspect-bundle.crate-license-check.ts';
import { caughtValueText } from '../../../caught-value/core/src/index.ts';




/**
 The results value.
 */
const results: {
  readonly name: string;
  readonly passed: boolean;
  readonly detail: unknown
}[] = [];
for (const name of names) {
  if ((only.names !== undefined) && (!only.names
    .has(name))) continue;
  try {
    /**
     The check value.
     */
    const check = checks[name];
    if (check === undefined) throw new Error(`No check is defined under the name ${  name}`);
    results.push({
      name,
      passed: true,
      detail: await check()
    });
  } catch (error) {
    results.push({
      name,
      passed: false,
      detail: caughtValueText(error)
    });
  }
  (await writeFile(
    join(
      artifact,
      'results.json'
    ),
    JSON.stringify(
      results,
      null,
      2
    )
  ));
  console.log(
    JSON.stringify(results.at(-1)),
  );
}
/**
 The failed value.
 */
const failed = results.filter(function filterResult(result) {
  return !result.passed; 
})
  .map(function mapResult(result) { return result.name; });
if (failed.length > 0) throw new Error(`Bundle checks failed for ${  executable
   }: ${
   failed.join(', ')
   }; inspect ${
   artifact}`);
console.log(`Bundle checks passed for ${  executable
   } (${
   results.length
   } of ${
   names.length
   } checks): ${
   artifact}`);
/* oxlint-enable eslint/no-await-in-loop */
