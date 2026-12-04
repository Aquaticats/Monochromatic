/**
 Tests for how a step's label matches one accessibility node: on the node's text or on its description, as the whole
 attribute, as its start, or anywhere in it.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import type { UiNode, } from './driver.ts';
import { labelMatches, } from './labels.ts';
import {
  description,
  descriptionPrefix,
  DISMISS_PREFIX,
  MENU_DETAILS_ACTION,
  text,
  textContaining,
} from './steps.ts';

/**
 A stand-in for the true peak the File details row carries after the action's name; no claim rests on its value.
 */
const PEAK_SUFFIX = ' · -3.5 dBTP';

/**
 The File details row of a row menu: its text is the action's name and the track's peak, and its description is the
 dismiss label of the card the action shows, so the two attributes differ.
 */
const DETAILS_ROW: UiNode = {
  className: 'android.widget.TextView',
  description: `${DISMISS_PREFIX}${MENU_DETAILS_ACTION}`,
  rect: {
    bottom: 0,
    left: 0,
    right: 0,
    top: 0,
  },
  text: `${MENU_DETAILS_ACTION}${PEAK_SUFFIX}`,
};

await describe({
  name: labelMatches.name,
  children: [
    it({
      name: 'matches an exact label only on the whole attribute',
      fn: async () => {
        expect(labelMatches({ label: text(DETAILS_ROW.text,), node: DETAILS_ROW, },),).toBe(true,);
        expect(labelMatches({ label: text(MENU_DETAILS_ACTION,), node: DETAILS_ROW, },),).toBe(false,);
      },
    },),
    it({
      name: 'matches a prefix label on the start of the attribute and nowhere else',
      fn: async () => {
        expect(labelMatches({ label: descriptionPrefix(DISMISS_PREFIX,), node: DETAILS_ROW, },),).toBe(true,);
        expect(labelMatches({ label: descriptionPrefix(MENU_DETAILS_ACTION,), node: DETAILS_ROW, },),).toBe(false,);
      },
    },),
    it({
      name: 'matches a containing label anywhere in the attribute',
      fn: async () => {
        expect(labelMatches({ label: textContaining(PEAK_SUFFIX.trim(),), node: DETAILS_ROW, },),).toBe(true,);
        expect(labelMatches({ label: textContaining(DISMISS_PREFIX.trim(),), node: DETAILS_ROW, },),).toBe(false,);
      },
    },),
    it({
      name: 'reads the description for a description label and the text for a text label',
      fn: async () => {
        expect(labelMatches({ label: description(DETAILS_ROW.description,), node: DETAILS_ROW, },),).toBe(true,);
        expect(labelMatches({ label: text(DETAILS_ROW.description,), node: DETAILS_ROW, },),).toBe(false,);
      },
    },),
  ],
},);
