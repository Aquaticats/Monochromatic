/**
 * Directory granularity from a `main` entry outside `dist/final`.
 *
 * `main` names one file, `dist/app/main.mjs`, and the whole of `dist/app`
 * counts as eventual. Exact-file matching would reject every sibling the
 * bundler emits next to that entry.
 *
 * Every import below carries the verdict the test derives its expectations from.
 *
 * @module
 */

// Sibling of the declared `main` entry: allowed by directory granularity.
// expect: allowed
import { strip, } from '../dist/app/strip.js';
// The declared entry itself: allowed.
// expect: allowed
import { boot, } from '../dist/app/main.mjs';
// Source: rejected, since `exports` serves only `./ts/*` here.
// expect: test-import(require-eventual-artifact)
import { helper, } from './helper.ts';

/**
 * Keeps every binding referenced.
 */
export const used: readonly unknown[] = [
  strip,
  boot,
  helper,
];
