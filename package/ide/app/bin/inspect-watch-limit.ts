#!/usr/bin/env node
/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// Positive control for the inotify watch limit: run the real IDE in the nested compositor inside a disposable
// user namespace whose own watch limit (user.max_inotify_watches) is lowered, so only a few shown folders
// can be watched. The host's limit is never touched; the namespace and its limit end with the session.
// The script expands every folder with real keys, then checks that the IDE logged the limit once, made only a
// few failing watch calls (counted by strace) instead of one per folder per sweep, still listed a file created
// in an unwatched folder through the timers and the safety sweep, retried at once when the tree was scrolled
// (Home moves the selection from the last row to the first), and logged once when the limit was raised.
import { spawn } from 'node:child_process';
import { spawnProcess } from './async-child-process.ts';
import { once } from 'node:events';
import {
  copyFile,
  cp,
  mkdir,
  mkdtemp,
  open,
  readFile,
  realpath,
  rm,
  stat,
  statfs,
  writeFile
} from 'node:fs/promises';
import { createConnection } from 'node:net';
import { homedir } from 'node:os';
import {
  join,
  relative,
  resolve,
  sep
} from 'node:path';
import { setTimeout as wait } from 'node:timers/promises';
import {
  compositor,
  demandCurrentCompositor,
  endSession,
  sweepSessionLeftovers
} from './nested-compositor.ts';
import { bringWhatTheBuildEmbeds } from './bring-what-the-build-embeds.ts';
import { containerBounds } from './container-bounds.ts';
import { listedDirectoryPath } from './directory-snapshot-path.ts';
import { straceLineMilliseconds } from './strace-timestamp.ts';
import { withoutColourSequences } from './language-log-records.ts';
import { VALUE_2_500, MILLISECONDS_PER_SECOND, artifact } from './inspect-watch-limit.setup.ts';
import './inspect-watch-limit.project.ts';
import { results } from './inspect-watch-limit.session-helpers.ts';
import './inspect-watch-limit.session.ts';



console.log(JSON.stringify(
  results,
  null,
  2
));
/**
 The failures value.
 */
const failures: string[] = [];
if (results.limit_warnings !== 1) failures.push(`expected one limit warning, saw ${  results.limit_warnings}`);
if (results.directory_failure_warnings !== 0) failures.push(`per-directory failure warnings: ${  results.directory_failure_warnings}`);
if ((results.created_file_listed_after_ms === null) || ((results.created_file_listed_after_ms ?? 0) > VALUE_2_500)) failures.push('the file in an unwatched folder was not listed within 2.5 s');
if ((results.failed_watch_calls_in_window ?? 0) > 10) failures.push(`too many failing watch calls: ${  results.failed_watch_calls_in_window}`);
if (((results.scroll_retry_lines ?? 0) < 1) || (results.first_watch_call_after_scroll_ms === null)
  || ((results.first_watch_call_after_scroll_ms ?? 0) > MILLISECONDS_PER_SECOND)) failures.push('scrolling did not retry the watches within a second');
if (results.watch_calls_before_scroll !== 0) failures.push(`watch calls in the 1.5 s before the scroll: ${  results.watch_calls_before_scroll}`);
if (results.available_again_lines !== 1) failures.push(`expected one line when watches became available, saw ${  results.available_again_lines}`);
if (failures.length > 0) throw new Error(`Watch-limit control failed: ${  failures.join('; ')
   }; inspect ${
   artifact}`);
console.log(`Watch-limit control passed: ${  artifact}`);
/* oxlint-enable eslint/no-await-in-loop */
