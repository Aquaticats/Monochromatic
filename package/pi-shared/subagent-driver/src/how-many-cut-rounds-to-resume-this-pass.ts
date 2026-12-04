#!/usr/bin/env node
/**
 `how-many-cut-rounds-to-resume-this-pass`: how many of the cut rounds one pass of the loop that starts cut rounds again may
 start, printed as the number and then one line that says why.

 This is the first cut of the command, committed before the controls that judge it, so that each control has a red run kept
 against it. It carries the reading of the coordinating session's scratch script `how-many-cut-rounds-to-resume-this-pass.py`
 (`~/temp/agent/briefs-script-of-2026-11-29/`, which the day-old cleaner may take at any moment) ported to the two options a
 fixture needs to aim it: the script's own fixed numbers typed in, its listing read for a count whatever the manager answered, and
 no batch list kept. The command this round ships answers the options instead, reads a listing that failed as no answer, and keeps
 a batch list. See `README.md` for what the finished command does.

 @module
 */

import {
  readdir,
  readFile,
  stat,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';
import { argv, } from 'node:process';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import { errorCodeOf, } from './error-code-of.ts';
import { optionIn, } from './option-in.ts';
import { runCommandWithChildProcess, } from './run-command.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';

/**
 The window the script counted the pool's cuts over, in seconds.
 */
const WINDOW_SECONDS = 300;

/**
 The ceiling the script held, which it read as 22 at 2026-12-02T23:37:50-05:00.
 */
const CEILING = 22;

/**
 How many cut rounds the script started again in one pass.
 */
const STEP = 6;

/**
 The two texts the script counted a cut by.
 */
const CUT_TEXTS: readonly string[] = [
  'no eligible writer-pool member',
  'concurrent flex request limit',
];

/**
 The command's command line, for the error message.
 */
const USAGE =
  'how-many-cut-rounds-to-resume-this-pass [--runs-folder=<folder>] [--window-seconds=<n>] [--ceiling-rounds=<n>] [--step=<n>] [--batch-file=<file>]';

/**
 The option that names the folder the runs live in.
 */
const RUNS_FOLDER_OPTION = '--runs-folder=';

if (usageWasAsked({
  words: argv.slice(2,),
  usage: USAGE,
},)) {
  process.exitCode = 0;
  process.exit(0,);
}

/**
 The words this run of the command was given.
 */
const words = argv.slice(2,);

/**
 The folder the runs live in.
 */
const runsFolder = optionIn({
  commandLine: words,
  option: RUNS_FOLDER_OPTION,
},) || join(
  homedir(),
  'temp',
  'agent',
  'pi-runs',
);

/**
 The clock the window is read from, in seconds.
 */
const nowSeconds = Date.now() / MILLISECONDS_PER_SECOND;

/**
 How many runs the pool cut inside the window.
 */
let cuts = 0;
for (const entry of await readdir(
  runsFolder,
  { withFileTypes: true, },
)) {
  if (!entry.isDirectory()) {
    continue;
  }
  /**
   The run's summary, which is the last thing a run writes.
   */
  const summary = join(
    runsFolder,
    entry.name,
    'summary.json',
  );
  try {
    if ((await stat(summary,)).mtimeMs < ((nowSeconds - WINDOW_SECONDS) * MILLISECONDS_PER_SECOND)) {
      continue;
    }
    /**
     The error the run ended on, which is empty when it ended on none.
     */
    const error = String((JSON.parse(await readFile(
      summary,
      'utf8',
    ),) as { readonly modelError?: unknown } | null)?.modelError ?? '',);
    if (CUT_TEXTS.some(function refuses(wanted,) {
      return error.includes(wanted,);
    },)) {
      cuts += 1;
    }
  }
  catch (error) {
    if ((errorCodeOf(error,) !== 'ENOENT') && (!(error instanceof SyntaxError))) {
      throw error;
    }
  }
}

/**
 What the manager answered the listing with, of which the script read the listing alone.
 */
const listed = await runCommandWithChildProcess({
  command: 'systemctl',
  words: [
    '--user',
    'list-units',
    '--type=service',
    '--state=running',
    '--no-legend',
    '--plain',
  ],
},);

/**
 How many rounds are running, counted the way the script counted them.
 */
const running = listed.stdout
  .split('\n',)
  .filter(function isARun(line,) {
    return line.split(' ',)[0]
      ?.startsWith('pi-',)
      ?? false;
  },).length;

/**
 How many cut rounds this pass may start again.
 */
const allowed = (cuts === 0)
  ? Math.max(
    0,
    Math.min(
      STEP,
      CEILING - running,
    ),
  )
  : 0;

process.stdout
  .write(`${String(allowed,)}\n`,);
process.stdout
  .write(`the pool cut ${String(cuts,)} run(s) in the last ${String(WINDOW_SECONDS / 60,)} minutes and ${String(running,)} round(s) run against a ceiling of ${String(CEILING,)}, so this pass starts at most ${String(allowed,)}\n`,);
