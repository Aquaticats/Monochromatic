#!/usr/bin/env node
/* oxlint-disable no-restricted-syntax/no-regex -- why-regex: fixed literal format or wording checked against known strings; input-bound: one line or a short completed output; backtracking-safety: linear patterns with no nested quantifiers. */
/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// Check at the user boundary that a reader that stops reading the IDE's log does not freeze the window,
// and observe the defect it replaced as the guard control.
//
// Two builds come from one disposable package copy: the sources as they are, and the same sources with the
// log written synchronously from the logging thread (the writer swapped for plain standard output, where the
// log goes). Each runs in the repository's nested compositor with every record of the application on
// (`RUST_LOG=ide_app=debug,monochromatic_ide=debug`, the fixed level before 2026-10-06); a bare `debug` would
// add every library's records, about twelve times the startup log, without changing what is measured.
// The IDE's standard output goes to a FIFO that this script opens and never reads, so once the kernel's
// pipe buffer is full every write to it blocks. While keys move the caret, the script photographs the
// compositor's screen over and over (`screenshot`, which composites the latest frame the IDE committed, on the GPU)
// and records when the picture changes. A caret that moves, or blinks, redraws the window, and the redraw happens
// on the window's event loop, so a blocked event loop leaves the picture still. The IDE also stamps each key it
// handles in its own log, and the longest pause between two of those stamps is the second account of the same
// stall. After the measurement the FIFO is drained, so the log's gap warning, if any, can be read, and the IDE is quit.
import { spawn } from 'node:child_process';
import { spawnProcess } from './async-child-process.ts';
import { once } from 'node:events';
import { createHash } from 'node:crypto';
import { constants } from 'node:fs';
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
import { pathExists } from './async-file-system.ts';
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
  endedWithin
} from './nested-compositor.ts';
import { bringWhatTheBuildEmbeds } from './bring-what-the-build-embeds.ts';
import { containerBounds } from './container-bounds.ts';
import { withoutColourSequences } from './language-log-records.ts';
import { artifact, VALUE_5_000 } from './inspect-log-stall.setup.ts';
import { type Variant, variants } from './inspect-log-stall.build-and-variants.ts';
import './inspect-log-stall.session-helpers.ts';
import { session } from './inspect-log-stall.session-runner.ts';

// endregion

/**
 The results value.
 */
const results: Variant[] = [];
for (const variant of variants) {
  results.push(await session(variant));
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
 The anonymous value.
 */
const [current, synchronous] = results;
if ((current === undefined) || (synchronous === undefined)) throw new Error('The check measures two builds; a build is missing from the results');
/**
 Two accounts of the window's thread: the longest pause between two keys it handled (its own records,
 stamped when handled), and the longest time the compositor's picture of the window stood still while the caret
 moved. A pause or a still picture of 5 s counts as a stall. A busy host can delay single redraws by seconds,
 so a stall needs 5 s, and slower answers are recorded in results.json but do not decide the check.
 
@param item - The item argument.
 
 @returns The describe result.
 */
function describe(item: Variant): string {
  return `${item.keysHandled  } keys handled, longest pause ${
   item.longestInputPauseMs
   } ms; window shown: ${
   item.windowShown}`;
}
/**
 The describePicture function.

 @param item - The item argument.

 @returns The describePicture result.
 */
function describePicture(item: Variant): string {
  return !item.windowShown ? 'no window was mapped in 120 s, so no photograph was taken' : `${item.pictureChanges  } picture changes in ${
   item.photographs
   } photographs, longest still ${
   item.longestStillMs
   } ms`;
}
/**
 The stalled function.

 @param item - The item argument.

 @returns The stalled result.
 */
function stalled(item: Variant): boolean {
  return (!item.windowShown) || (item.keysHandled === 0)
    || ((item.longestInputPauseMs ?? 0) >= VALUE_5_000);
}
/**
 The stillPicture function.

 @param item - The item argument.

 @returns The stillPicture result.
 */
function stillPicture(item: Variant): boolean {
  return (!item.windowShown) || (item.longestStillMs === null)
    || ((item.longestStillMs ?? 0) >= VALUE_5_000);
}
/**
 The checks value.
 */
const checks: [
  string,
  boolean
][] = [
  [
    `with the background writer, the window kept handling input (${  describe(current)
       })`,
    !stalled(current)
  ],
  [
    `with the background writer, the picture kept changing (${  describePicture(current)
       })`,
    !stillPicture(current)
  ],
  [
    `with the synchronous writer, the window stopped handling input (${  describe(synchronous)
       })`,
    stalled(synchronous)
  ],
  [
    `with the synchronous writer, the picture stood still (${  describePicture(synchronous)
       })`,
    stillPicture(synchronous)
  ],
  [
    'no process the compositor started outlived it',
    results.every(function everyItem(item) { return item.leftovers
      ?.length
      === 0; })
  ],
];
for (const [check, passed] of checks) console.log((passed ? 'PASS ' : 'FAIL ') + check);
/**
 The results path value.
 */
const resultsPath = join(
  artifact,
  'results.json'
);
(await writeFile(
  resultsPath,
  JSON.stringify(
    {
      load: (await readFile(
        '/proc/loadavg',
        'utf8'
      ))
        .trim(),
      results,
      checks
    },
    null,
    2
  )
));
if (!checks.every(function everyValue([, passed]) {
  return passed; 
})) throw new Error(`Log stall check FAILED: ${  resultsPath}`);
console.log(`Log stall check passed: ${  resultsPath}`);
/* oxlint-enable eslint/no-await-in-loop */
/* oxlint-enable no-restricted-syntax/no-regex */
