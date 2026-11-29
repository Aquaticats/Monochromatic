// A program the stop control starts, so that control sends its signal to a process it owns: it runs the
// watcher over a recorded host and a journal follower that never ends on its own, and writes every line the
// watcher logs to standard output, so the parent reads the last line the watcher says.
//
// The host, the state folder and the paths come from one JSON file the parent writes, so this program touches
// no real machine and no real state folder.

import { once, } from 'node:events';
import { readFile, } from 'node:fs/promises';
import type { Logger, } from '@monochromatic-dev/logger-core/ts';
import {
  found,
  type Found,
} from '../found.ts';
import type { JournalReader, } from '../journal-reader.ts';
import { recordedHost, } from '../test-host.ts';
import { watch, } from '../watch.ts';

/**
 What the parent hands this program: the environment the watcher reads its paths from, and the files the host
 it reads is recorded as.
 */
type ChildConfig = {
  /**
   The watcher's own environment, which names the state folder and every overridden path.
   */
  readonly env: Readonly<Record<string, string>>;
  /**
   The recorded host, keyed by the path a reader asks for.
   */
  readonly files: Readonly<Record<string, string>>;
};

/**
 Writes one line to standard output, so the parent reads it as the watcher's own line.
 
 @param message - the line the watcher logged
 
 @example
 ```ts
 say('WATCHER-STOPPED received SIGTERM',);
 ```
 */
function say(message: string,): void {
  process.stdout.write(`${message}\n`,);
}

/**
 Does nothing, for the levels this program does not need to pass on.
 
 @example
 ```ts
 ignore('LOOKALIKE crash-vocabulary',);
 ```
 */
function ignore(): void {
  // This program passes on the levels a reader reads; debug and trace carry nothing the parent asserts on.
}

/**
 The watcher's logger in this program: every line it logs goes to standard output, uncut.
 */
const l: Logger = {
  debug: ignore,
  error: say,
  fatal: say,
  info: say,
  trace: ignore,
  warn: say,
  flush: function flush(): Promise<void> {
    return Promise.resolve();
  },
};

/**
 A journal that hands nothing to the start's reads and never ends its follower, which is a journal with no
 new records: the follower ends when the watcher is told to stop.
 
 @param flags - what the read asked for
 
 @param signal - the watch's own signal, which ends the follower
 
 @returns how many records it handed back

 @example
 ```ts
 await quietJournal({ flags: ['--follow'], signal, },);
 ```
 */
async function quietJournal({
  flags,
  signal,
}: Readonly<{
  flags: readonly string[];
  signal: AbortSignal;
}>): Promise<Found<number>> {
  if (flags.includes('--follow',)) await once(
    signal,
    'abort',
  );
  return found(0,);
}

const configPath = process.argv[2];
if (configPath === undefined) throw new Error('this program needs the path of the config file as its one argument',);
// oxlint-disable-next-line typescript/no-unsafe-type-assertion -- the parent wrote this file with the type below, and every field it reads is then checked by the readers themselves.
const config = JSON.parse(await readFile(configPath, 'utf8',),) as ChildConfig;

await watch({
  env: config.env,
  tree: recordedHost(config.files,).tree,
  journal: quietJournal,
  notify: async function collect(): Promise<void> {
    // A control must never put a notification on this machine's screen, so the collector keeps nothing.
  },
  l,
},);
