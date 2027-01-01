/**
 * A single asset entry directly under `dist` must not bless all of `dist`.
 *
 * `exports["./font"]` names `./dist/Face-Regular.otf`. Taking its containing
 * directory literally would make every intermediate output under `dist/temp`
 * eventual, which is the opposite of what this rule is for. The bare `dist`
 * root is therefore never counted, leaving only the default `dist/final` root.
 *
 * Every import below carries the verdict the test derives its expectations from.
 *
 * @module
 */

// Default artifact root, always eventual: allowed.
// expect: allowed
import { shipped, } from '../dist/final/neutral/index.mjs';
// Intermediate output beside the declared asset: rejected.
// expect: test-import(require-eventual-artifact)
import { intermediate, } from '../dist/temp/glyph.mjs';
// Source: rejected.
// expect: test-import(require-eventual-artifact)
import { glyph, } from './glyph.ts';

/**
 * Keeps every binding referenced.
 */
export const used: readonly unknown[] = [
  shipped,
  intermediate,
  glyph,
];
