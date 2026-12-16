/**
 Tests for the written list of captures: that every image of each half appears once, that a narrow image's README width
 is stated, that the Android setups and their crops are named, and that an image whose AVIF search has not run says so.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  type ListedAndroidImage,
  type ListedImage,
  renderCaptureList,
} from './capture-list.ts';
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
 An Android image: the cover library, cropped to the rectangle the platform's insets made.
 */
const ANDROID_IMAGE: ListedAndroidImage = {
  crop: '1080x2213+0+152',
  device: 'fold',
  displayHeightPx: 2_424,
  displayWidthCss: 360,
  displayWidthPx: 1_080,
  name: 'android-library-fold-cover-light',
  pngBytes: 3_000,
  pixelHeight: 2_213,
  pixelWidth: 1_080,
  scheme: 'light',
  setup: 'fold-cover',
  view: 'library',
};

/**
 The crop of a media card capture: the rectangle the platform drew the card in.
 */
const CARD_CROP = '1002x430+39+120';

/**
 What the list says a media card view's crop keeps.
 */
const CARD_CROP_SENTENCE = 'the rectangle the platform draws the app\'s media card in';

/**
 What the list says every other Android view's crop removes.
 */
const INSET_CROP_SENTENCE = 'which removes the status bar, the display cutout and the navigation bar';

/**
 The summary a test renders with.
 */
const SUMMARY = {
  avifSearched: false,
  commit: 'abcdef123456',
  host: 'monochromatic-nested-wayland-session 0.6.3',
};

/**
 The Android summary a test renders with.
 */
const ANDROID_SUMMARY = {
  avifSearched: false,
  commit: 'abcdef123456',
  host: 'Android Emulator 37.2.12.0',
};

await describe({
  name: renderCaptureList.name,
  children: [
    it({
      name: 'names every image of the record once',
      fn: async () => {
        const markdown = renderCaptureList({
          desktop: {
            images: [COLUMN_IMAGE, NARROW_IMAGE,],
            summary: SUMMARY,
          },
        },);
        expect(markdown,).toContain('`desktop-library-two-pane-light.avif`',);
        expect(markdown,).toContain('`desktop-player-narrow-dark.avif`',);
        expect(markdown.split('`desktop-library-two-pane-light.avif`',).length - 1,).toBe(1,);
      },
    },),
    it({
      name: 'states the README width of an image the column cannot take',
      fn: async () => {
        const markdown = renderCaptureList({
          desktop: {
            images: [NARROW_IMAGE,],
            summary: SUMMARY,
          },
        },);
        expect(markdown,).toContain('443 CSS px',);
        expect(markdown,).toContain('width attribute',);
      },
    },),
    it({
      name: 'says the column fills an image without an attribute',
      fn: async () => {
        const markdown = renderCaptureList({
          desktop: {
            images: [COLUMN_IMAGE,],
            summary: SUMMARY,
          },
        },);
        expect(markdown,).toContain('without a width attribute',);
        expect(markdown,).toContain('1012 CSS px',);
      },
    },),
    it({
      name: 'says the AVIF search has not run when the record holds no AVIF size',
      fn: async () => {
        const markdown = renderCaptureList({
          desktop: {
            images: [COLUMN_IMAGE,],
            summary: SUMMARY,
          },
        },);
        expect(markdown,).toContain('the settings search has not run yet',);
      },
    },),
    it({
      name: 'names the settings and the score once the search has run',
      fn: async () => {
        const markdown = renderCaptureList({
          desktop: {
            images: [
              {
                ...COLUMN_IMAGE,
                avifBytes: 400,
                avifScore: 91.5,
                avifSettings: 'lossless',
              },
            ],
            summary: { ...SUMMARY, avifSearched: true, },
          },
        },);
        expect(markdown,).toContain('400 bytes',);
        expect(markdown,).toContain('91.50',);
        expect(markdown,).toContain('`lossless`',);
      },
    },),
    it({
      name: 'says the list is unapproved and names the commit it came from',
      fn: async () => {
        const markdown = renderCaptureList({
          desktop: {
            images: [COLUMN_IMAGE,],
            summary: SUMMARY,
          },
        },);
        expect(markdown,).toContain('Unapproved and non-final.',);
        expect(markdown,).toContain('abcdef123456',);
      },
    },),
    it({
      name: 'names the accent of an image, and where it sits in the accent row',
      fn: async () => {
        const markdown = renderCaptureList({
          desktop: {
            images: [
              {
                ...COLUMN_IMAGE,
                accent: '2563EB',
                name: 'desktop-library-two-pane-light-2563EB',
              },
            ],
            summary: SUMMARY,
          },
        },);
        expect(markdown,).toContain('#2563EB',);
        expect(markdown,).toContain('place 2 of the accent row',);
      },
    },),
    it({
      name: 'leaves out a view the record holds no image for',
      fn: async () => {
        const markdown = renderCaptureList({
          desktop: {
            images: [COLUMN_IMAGE,],
            summary: SUMMARY,
          },
        },);
        expect(markdown,).not.toContain('### template-none',);
        expect(markdown,).toContain('### library',);
      },
    },),
    it({
      name: 'names the Android setup, its display and the crop it kept',
      fn: async () => {
        const markdown = renderCaptureList({
          android: {
            images: [ANDROID_IMAGE,],
            summary: ANDROID_SUMMARY,
          },
        },);
        expect(markdown,).toContain('`android-library-fold-cover-light.avif`',);
        expect(markdown,).toContain('### fold-cover',);
        expect(markdown,).toContain('1080 by 2424 pixels on the fold emulator',);
        expect(markdown,).toContain('1080x2213+0+152',);
        expect(markdown,).toContain('360 CSS px',);
        expect(markdown,).toContain('Android Emulator 37.2.12.0',);
      },
    },),
    it({
      name: 'names the card rectangle as the crop of a media card view, and the inset crop of any other view',
      fn: async () => {
        const card = renderCaptureList({
          android: {
            images: [
              {
                ...ANDROID_IMAGE,
                crop: CARD_CROP,
                name: 'android-notification-fold-cover-light',
                view: 'notification',
              },
            ],
            summary: ANDROID_SUMMARY,
          },
        },);
        const library = renderCaptureList({
          android: {
            images: [ANDROID_IMAGE,],
            summary: ANDROID_SUMMARY,
          },
        },);
        expect(card,).toContain(`\`${CARD_CROP}\`, ${CARD_CROP_SENTENCE}`,);
        expect(library,).not.toContain(CARD_CROP_SENTENCE,);
        expect(library,).toContain(`\`${ANDROID_IMAGE.crop}\`, ${INSET_CROP_SENTENCE}`,);
      },
    },),
    it({
      name: 'leaves the Android half out when only the desktop capture ran',
      fn: async () => {
        const markdown = renderCaptureList({
          desktop: {
            images: [COLUMN_IMAGE,],
            summary: SUMMARY,
          },
        },);
        expect(markdown,).not.toContain('## The Android images',);
        expect(markdown,).not.toContain('## The Android setups',);
      },
    },),
    it({
      name: 'leaves the desktop half out when only the Android capture ran',
      fn: async () => {
        const markdown = renderCaptureList({
          android: {
            images: [ANDROID_IMAGE,],
            summary: ANDROID_SUMMARY,
          },
        },);
        expect(markdown,).not.toContain('## The desktop images',);
        expect(markdown,).not.toContain('## The window shapes',);
        expect(markdown,).toContain('## The Android setups',);
      },
    },),
    it({
      name: 'says what is not in the list, so a reader is not left looking for it',
      fn: async () => {
        const markdown = renderCaptureList({
          desktop: {
            images: [COLUMN_IMAGE,],
            summary: SUMMARY,
          },
          android: {
            images: [ANDROID_IMAGE,],
            summary: ANDROID_SUMMARY,
          },
        },);
        expect(markdown,).toContain('title bar',);
        expect(markdown,).toContain('media card',);
        expect(markdown,).not.toContain('wait for');
      },
    },),
  ],
},);
