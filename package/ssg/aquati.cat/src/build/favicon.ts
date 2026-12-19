/**
 Favicon generation from SVG source.
 
 Generates ICO, PNG, and web manifest files per the Evil Martians favicon guide.
 Files are written to `public/` only when any are missing, ensuring consistency.
 
 @see https://evilmartians.com/chronicles/how-to-favicon-in-2021-six-files-that-fit-most-needs
 */
import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import { fileExists, } from '../image/convert.ts';
import type { Logger, } from '../lib/types.ts';
import { PRIMARY_LIGHT, } from '../style/tokens.ts';
import { createIco, } from './ico.ts';
import {
  renderPadded,
  renderPng,
} from './render.ts';

/**
 Public directory where favicon files are placed alongside other static assets.
 */
const PUBLIC = 'public';

/**
 Apple touch icon total size (px).
 */
const APPLE_SIZE = 180;

/**
 Apple touch icon content size after 20px padding per side.
 */
const APPLE_CONTENT = 140;

/**
 Maskable icon safe zone diameter within a 512px canvas.
 */
const MASKABLE_SAFE = 409;

/**
 Colour an installed copy paints its launch screen with.

 The light scheme's page surface, measured as `rgb(255, 245, 255)` on a build of
 main (`SURVEY.visible-defects-of-a-build-of-main-2026-12-02.md`, finding D6).
 It is stated as a literal because a manifest takes a colour and not a custom
 property, and `--color-bg` is computed by the browser from the brand colour.
 */
export const WEB_MANIFEST_BACKGROUND_COLOR = '#fff5ff';

/**
 Favicon file names that must all exist in public/.
 */
const TARGETS = [
  'favicon.ico',
  'apple-touch-icon.png',
  'icon-192.png',
  'icon-512.png',
  'icon-mask.png',
  'manifest.webmanifest',
] as const;

/**
 Indentation the manifest is written with, so a reader can diff it.
 */
const MANIFEST_INDENT = 2;

/**
 Site name an installed copy shows on its launch screen and in a store listing.
 */
const MANIFEST_NAME = 'Aquaticat';

/**
 Where an installed copy opens; the language picker decides the language from there.
 */
const MANIFEST_START_URL = '/';

/**
 One icon entry of the web app manifest.
 */
type ManifestIcon = {
  readonly src: string;
  readonly type: string;
  readonly sizes: string;
  readonly purpose?: string;
};

/**
 Web app manifest members the site's icons and identity need.

 A manifest with `icons` alone meets none of a browser's installability
 criteria: the name, the start address, the display mode and both required
 icon sizes have to be there (issue 3494).
 */
export type WebManifest = {
  readonly name: string;
  readonly short_name: string;
  readonly start_url: string;
  readonly display: string;
  readonly theme_color: string;
  readonly background_color: string;
  readonly icons: readonly ManifestIcon[];
};

/**
 Builds the web app manifest the site ships at `/manifest.webmanifest`.

 This is the one owner of the manifest's content: the generator writes it, and
 the committed copy under `public/` is checked against it, so the file a visitor
 fetches cannot drift from the code that describes it.

 @returns manifest members, ready to serialise

 @example
 ```ts
 const manifest = webManifest();
 manifest.display; // 'standalone'
 ```
 */
export function webManifest(): WebManifest {
  return {
    name: MANIFEST_NAME,
    short_name: MANIFEST_NAME,
    start_url: MANIFEST_START_URL,
    display: 'standalone',
    theme_color: PRIMARY_LIGHT,
    background_color: WEB_MANIFEST_BACKGROUND_COLOR,
    icons: [
      {
        src: '/icon-192.png',
        type: 'image/png',
        sizes: '192x192',
      },
      {
        src: '/icon-512.png',
        type: 'image/png',
        sizes: '512x512',
      },
      {
        src: '/icon-mask.png',
        type: 'image/png',
        sizes: '512x512',
        purpose: 'maskable',
      },
    ],
  };
}

/**
 Generates all favicon files into `public/` when any target is missing.
 
 Regenerates the complete set from SVG source to ensure consistency
 across ICO, PNG, and manifest files.
 
 @param l - parent logger for tagged output
 
 
 @example
 ```ts
 await ensureFavicons({ l: rootLogger });
 ```
 */
export async function ensureFavicons(
  { l, }: { readonly l: Logger; },
): Promise<void> {
  /**
   Parent logger retained by tagged wrapper.
   */
  const parentLogger = l;
  /**
   Function-scoped logger tagged with the caller name for traceable log lines.
   */
  const childLogger = tagged({
    tag: ensureFavicons.name,
    l: parentLogger,
  },);

  /**
   Existence flags collected in parallel so the early-return path stays cheap when all targets exist.
   */
  const checks = await Promise.all(
    TARGETS.map(function checkTarget(name,) {
      return fileExists({
        filePath: join(
          PUBLIC,
          name,
        ),
      },);
    },),
  );

  if (checks.every(Boolean,)) {
    childLogger.info('all favicon files present',);
    return;
  }

  childLogger.info('generating favicon files from SVG source',);

  /**
   Rasterised PNG buffers prepared in parallel for the favicon family and PWA icons.
   */
  const [png32, png192, png512, appleTouchIcon, maskableIcon,] = await Promise.all([
    renderPng({ size: 32, },),
    renderPng({ size: 192, },),
    renderPng({ size: 512, },),
    renderPadded({
      contentSize: APPLE_CONTENT,
      canvasSize: APPLE_SIZE,
    },),
    renderPadded({
      contentSize: MASKABLE_SAFE,
      canvasSize: 512,
    },),
  ],);

  /**
   Serialised web app manifest written alongside the PNG icons, ending in a newline like every text file the
   repository commits; a regeneration on 2026-12-06 left the committed copy one byte short without it.
   */
  const manifest = `${JSON.stringify(
    webManifest(),
    undefined,
    MANIFEST_INDENT,
  )}\n`;

  await Promise.all([
    writeFile(
      join(
        PUBLIC,
        'favicon.ico',
      ),
      createIco({ pngData: png32, },),
    ),
    writeFile(
      join(
        PUBLIC,
        'apple-touch-icon.png',
      ),
      appleTouchIcon,
    ),
    writeFile(
      join(
        PUBLIC,
        'icon-192.png',
      ),
      png192,
    ),
    writeFile(
      join(
        PUBLIC,
        'icon-512.png',
      ),
      png512,
    ),
    writeFile(
      join(
        PUBLIC,
        'icon-mask.png',
      ),
      maskableIcon,
    ),
    writeFile(
      join(
        PUBLIC,
        'manifest.webmanifest',
      ),
      manifest,
      'utf8',
    ),
  ],);

  childLogger.info('favicon files generated',);
}

//region Standalone execution: allows running via `pants --no-pantsd export-codegen //package/ssg/aquati.cat:generate.favicons`
if (import.meta.main) {
  await ensureFavicons({ l: logger, },);
}
//endregion
