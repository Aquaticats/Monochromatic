/**
 Tests for the written list of captures: that every image of the record appears once, that a narrow image's README width
 is stated, and that an image whose AVIF search has not run says so.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { renderCaptureList, type ListedImage, } from './capture-list.ts';
import { DEFAULT_ACCENT, } from './capture-plan.ts';

/**
 An image that fills the README column: a two-pane capture at scale 3.
 */
const COLUMN_IMAGE: ListedImage = {
  accent: DEFAULT_ACCENT,
  displayWidthCss: 1_012,
  name: 'desktop-library-two-pane-light',
  pngBytes: 1_000,
  pixelHeight: 2_400,
  pixelWidth: 3_036,
  scale: 3,
  scheme: 'light',
  shape: 'two-pane',
  view: 'library',
};

/**
 An image that cannot fill the column: the narrow window at scale 3.
 */
const NARROW_IMAGE: ListedImage = {
  accent: DEFAULT_ACCENT,
  displayWidthCss: 443,
  name: 'desktop-player-narrow-dark',
  pngBytes: 2_000,
  pixelHeight: 2_700,
  pixelWidth: 1_329,
  scale: 3,
  scheme: 'dark',
  shape: 'narrow',
  view: 'player',
};

/**
 The summary a test renders with.
 */
const SUMMARY = {
  avifSearched: false,
  commit: 'abcdef123456',
  compositor: 'monochromatic-nested-wayland-session 0.6.3',
};

await describe({
  name: renderCaptureList.name,
  children: [
    it({
      name: 'names every image of the record once',
      fn: async () => {
        const markdown = renderCaptureList({
          images: [COLUMN_IMAGE, NARROW_IMAGE,],
          summary: SUMMARY,
        },);
        expect(markdown,).toContain('`desktop-library-two-pane-light.avif`',);
        expect(markdown,).toContain('`desktop-player-narrow-dark.avif`',);
        expect(markdown.split('`desktop-library-two-pane-light.avif`',).length - 1,).toBe(1,);
      },
    },),
    it({
      name: 'states the README width of an image the column cannot take',
      fn: async () => {
        const markdown = renderCaptureList({ images: [NARROW_IMAGE,], summary: SUMMARY, },);
        expect(markdown,).toContain('443 CSS px',);
        expect(markdown,).toContain('width attribute',);
      },
    },),
    it({
      name: 'says the column fills an image without an attribute',
      fn: async () => {
        const markdown = renderCaptureList({ images: [COLUMN_IMAGE,], summary: SUMMARY, },);
        expect(markdown,).toContain('without a width attribute',);
        expect(markdown,).toContain('1012 CSS px',);
      },
    },),
    it({
      name: 'says the AVIF search has not run when the record holds no AVIF size',
      fn: async () => {
        const markdown = renderCaptureList({ images: [COLUMN_IMAGE,], summary: SUMMARY, },);
        expect(markdown,).toContain('the settings search has not run yet',);
      },
    },),
    it({
      name: 'names the settings and the score once the search has run',
      fn: async () => {
        const markdown = renderCaptureList({
          images: [
            {
              ...COLUMN_IMAGE,
              avifBytes: 400,
              avifScore: 91.5,
              avifSettings: 'lossless',
            },
          ],
          summary: { ...SUMMARY, avifSearched: true, },
        },);
        expect(markdown,).toContain('400 bytes',);
        expect(markdown,).toContain('91.50',);
        expect(markdown,).toContain('`lossless`',);
      },
    },),
    it({
      name: 'says the list is unapproved and names the commit it came from',
      fn: async () => {
        const markdown = renderCaptureList({ images: [COLUMN_IMAGE,], summary: SUMMARY, },);
        expect(markdown,).toContain('Unapproved and non-final.',);
        expect(markdown,).toContain('abcdef123456',);
      },
    },),
    it({
      name: 'names the accent of an image, and where it sits in the accent row',
      fn: async () => {
        const markdown = renderCaptureList({
          images: [
            {
              ...COLUMN_IMAGE,
              accent: '2563EB',
              name: 'desktop-library-two-pane-light-2563EB',
            },
          ],
          summary: SUMMARY,
        },);
        expect(markdown,).toContain('#2563EB',);
        expect(markdown,).toContain('place 2 of the accent row',);
      },
    },),
    it({
      name: 'leaves out a view the record holds no image for',
      fn: async () => {
        const markdown = renderCaptureList({ images: [COLUMN_IMAGE,], summary: SUMMARY, },);
        expect(markdown,).not.toContain('### template-none',);
        expect(markdown,).toContain('### library',);
      },
    },),
    it({
      name: 'says what is not in the list, so a reader is not left looking for it',
      fn: async () => {
        const markdown = renderCaptureList({ images: [COLUMN_IMAGE,], summary: SUMMARY, },);
        expect(markdown,).toContain('Android gallery',);
        expect(markdown,).toContain('D135 to D139',);
      },
    },),
  ],
},);
