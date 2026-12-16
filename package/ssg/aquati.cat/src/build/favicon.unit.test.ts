/**
 Tests the web manifest the favicon generator writes.
 
 The shipped manifest held only an `icons` array, so none of the installability
 members a browser reads existed (issue 3494). The generator is the one owner of
 the file, and the committed copy under `public/` is what the build copies, so
 this suite checks both the generated object and the file on disk against it.
 
 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  PRIMARY_LIGHT,
  WEB_MANIFEST_BACKGROUND_COLOR,
  webManifest,
} from '../../dist/final/node/index.mjs';

//region Fixtures

/**
 Committed manifest the build copies into `dist/`, read from this file's folder.
 */
const COMMITTED_MANIFEST_PATH = join(
  import.meta.dirname,
  '..',
  '..',
  'public',
  'manifest.webmanifest',
);

/**
 Indentation the generator writes the manifest with.
 */
const MANIFEST_INDENT = 2;

//endregion Fixtures

await describe({
  name: 'web manifest',
  children: [
    it({
      name: 'names the site so an install prompt has a name',
      fn: async function namesTheSite(): Promise<void> {
        /**
         Generated manifest object.
         */
        const manifest = webManifest();

        expect(manifest.name.length,).toBeGreaterThan(0,);
        expect(manifest.short_name.length,).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'starts at the site root',
      fn: async function startsAtTheSiteRoot(): Promise<void> {
        expect(webManifest().start_url,).toBe('/',);
      },
    },),
    it({
      name: 'opens without browser chrome so installability is met',
      fn: async function opensStandalone(): Promise<void> {
        expect(webManifest().display,).toBe('standalone',);
      },
    },),
    it({
      name: 'takes its theme colour from the light brand token',
      fn: async function takesTheBrandThemeColour(): Promise<void> {
        expect(webManifest().theme_color,).toBe(PRIMARY_LIGHT,);
      },
    },),
    it({
      name: 'paints its launch screen the colour the light page uses',
      fn: async function paintsTheLaunchScreen(): Promise<void> {
        expect(webManifest().background_color,).toBe(
          WEB_MANIFEST_BACKGROUND_COLOR,
        );
      },
    },),
    it({
      name: 'carries a 192 and a 512 pixel icon, as installability requires',
      fn: async function carriesInstallIcons(): Promise<void> {
        /**
         Icon sizes the manifest declares.
         */
        const sizes = webManifest()
          .icons
          .map(function sizeOf(icon,) {
            return icon.sizes;
          },);

        expect(sizes,).toContain('192x192',);
        expect(sizes,).toContain('512x512',);
      },
    },),
    it({
      name: 'keeps the committed copy byte for byte, so the build copies what this generator writes',
      fn: async function matchesTheCommittedCopy(): Promise<void> {
        /**
         Manifest text the generator produces.
         */
        const generated = JSON.stringify(
          webManifest(),
          undefined,
          MANIFEST_INDENT,
        );

        expect((await readFile(COMMITTED_MANIFEST_PATH, 'utf8',)).trimEnd(),).toBe(
          generated,
        );
      },
    },),
  ],
},);
