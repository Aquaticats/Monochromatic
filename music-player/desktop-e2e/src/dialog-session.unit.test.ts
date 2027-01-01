/**
 Tests for the dialog coverage threshold: the poll and the assertion after it decide with one question, so a
 difference exactly at the threshold counts as covered instead of passing the poll and failing the assertion.
 
 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  DIALOG_COVER_SHARE,
  dialogCoversWindow,
} from './dialog-session.ts';
import { WIDE_WINDOW, } from './layout.ts';

/**
 Pixels of the wide window that make a dialog count as shown at the exact threshold.
 */
const THRESHOLD_PIXELS = WIDE_WINDOW.width * WIDE_WINDOW.height * DIALOG_COVER_SHARE;

await describe({
  name: dialogCoversWindow.name,
  children: [
    it({
      name: 'accepts the exact threshold, so the poll and the assertion agree there',
      fn: async ({ expect, }) => {
        expect(dialogCoversWindow({
          count: THRESHOLD_PIXELS,
          height: WIDE_WINDOW.height,
          width: WIDE_WINDOW.width,
        },),).toBe(true,);
      },
    },),
    it({
      name: 'rejects one pixel below the threshold and accepts one pixel above it',
      fn: async ({ expect, }) => {
        expect(dialogCoversWindow({
          count: THRESHOLD_PIXELS - 1,
          height: WIDE_WINDOW.height,
          width: WIDE_WINDOW.width,
        },),).toBe(false,);
        expect(dialogCoversWindow({
          count: THRESHOLD_PIXELS + 1,
          height: WIDE_WINDOW.height,
          width: WIDE_WINDOW.width,
        },),).toBe(true,);
      },
    },),
  ],
},);
