/**
 Tests the choice of the translation a root language page heads with in the browser.

 The owner answered on 2026-12-05 that a root language page follows the browser's
 stated language list ("Swap the heading in the browser"); this pins how that list
 is matched against the page's language codes.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { offeredLanguagesInBrowserOrder, } from '../../dist/final/node/index.mjs';

/**
 Language codes a root language page offers in these cases: the site's own codes.
 */
const OFFERED = ['ca', 'en', 'zh',] as const;

await describe({
  name: offeredLanguagesInBrowserOrder.name,
  children: [
    it({
      name: 'lists the offered languages the browser names, in the browser order',
      fn: async function listsInBrowserOrder(): Promise<void> {
        expect(offeredLanguagesInBrowserOrder({
          browserLanguages: ['fr', 'en', 'ca',],
          offeredLanguages: OFFERED,
        },),).toEqual(['en', 'ca',],);
      },
    },),
    it({
      name: 'matches a regional tag by its primary subtag',
      fn: async function matchesThePrimarySubtag(): Promise<void> {
        expect(offeredLanguagesInBrowserOrder({
          browserLanguages: ['zh-CN', 'en',],
          offeredLanguages: OFFERED,
        },),).toEqual(['zh', 'en',],);
      },
    },),
    it({
      name: 'ignores letter case on both sides',
      fn: async function ignoresLetterCase(): Promise<void> {
        expect(offeredLanguagesInBrowserOrder({
          browserLanguages: ['CA-es',],
          offeredLanguages: OFFERED,
        },),).toEqual(['ca',],);
      },
    },),
    it({
      name: 'lists a language the browser names twice once, at its first place',
      fn: async function listsARepeatOnce(): Promise<void> {
        expect(offeredLanguagesInBrowserOrder({
          browserLanguages: ['en-US', 'ca', 'en-GB',],
          offeredLanguages: OFFERED,
        },),).toEqual(['en', 'ca',],);
      },
    },),
    it({
      name: 'lists nothing when the browser names none of the page languages',
      fn: async function listsNothing(): Promise<void> {
        expect(offeredLanguagesInBrowserOrder({
          browserLanguages: ['fr-FR', 'de',],
          offeredLanguages: OFFERED,
        },),).toEqual([],);
      },
    },),
    it({
      name: 'lists nothing for an empty browser list',
      fn: async function listsNothingForNoList(): Promise<void> {
        expect(offeredLanguagesInBrowserOrder({
          browserLanguages: [],
          offeredLanguages: OFFERED,
        },),).toEqual([],);
      },
    },),
  ],
},);
