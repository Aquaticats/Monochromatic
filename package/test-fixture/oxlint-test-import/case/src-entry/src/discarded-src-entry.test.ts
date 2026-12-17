/**
 * Manifest entries pointing into `src` are discarded, never blessed.
 *
 * `main` and `bin` here both name files under `src`. Honouring them as
 * shipping directories would make all of `src` eventual, blessing exactly the
 * imports this rule exists to reject. The sanctioned source channel is the
 * `./ts` export, so a runtime entry naming source is a misconfiguration.
 *
 * Every import below carries the verdict the test derives its expectations from.
 *
 * @module
 */

// Default artifact root, always eventual: allowed.
// expect: allowed
import { shipped, } from '../dist/final/node/index.mjs';
// The declared `main`, which points into source: rejected.
// expect: test-import(require-eventual-artifact)
import { entry, } from './index.ts';
// The declared `bin`, which also points into source: rejected.
// expect: test-import(require-eventual-artifact)
import { run, } from './cli.ts';

/**
 * Keeps every binding referenced.
 */
export const used: readonly unknown[] = [
  shipped,
  entry,
  run,
];
