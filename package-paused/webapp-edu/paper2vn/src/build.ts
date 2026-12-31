/**
 * Build script: assembles the paper2vn page and the pictures it links.
 *
 * Reads the bundled client JavaScript, the placeholder sprite manifest,
 * and the per-locale i18n bundle, then renders the HTML shell with
 * everything but the pictures inlined, and copies the pictures beside it,
 * so the output works from `file://` or any static host.
 *
 * Requires `mise run build:js:client` to have run first so
 * `dist/client/main.js` exists.
 */
import {
  cp,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  join,
} from 'node:path';

import { renderPage, } from './page.ts';
import { renderStyles, } from './styles.ts';

export {};

/**
 * Absolute path to this package's root directory
 */
const PACKAGE_DIR: string = new URL(
  '..',
  import.meta.url,
)
  .pathname;

/**
 * Output directory for the generated app
 */
const DIST_DIR = join(
  PACKAGE_DIR,
  'dist',
  'final',
);

console.error('[paper2vn] building...',);

/**
 * Pre-bundled client SPA, produced by tsdown
 */
const js = await readFile(
  join(
    PACKAGE_DIR,
    'dist',
    'client',
    'main.js',
  ),
  'utf8',
);

/**
 * File name of the sprite pack manifest, the one file of the pack that is
 * inlined instead of copied.
 */
const MANIFEST_FILE = 'manifest.json';

/**
 * Sprite pack directory: the manifest and the pictures it names
 */
const SPRITE_PACK_DIR = join(
  PACKAGE_DIR,
  'src',
  'assets',
  'sprites',
);

/**
 * Sprite pack manifest read as raw text so it can be embedded as a
 * JSON island. Reading instead of importing keeps TS from inferring
 * the parsed-object shape.
 */
const spritePackManifest = await readFile(
  join(
    SPRITE_PACK_DIR,
    MANIFEST_FILE,
  ),
  'utf8',
);

/**
 * Minified CSS stylesheet
 */
const css = renderStyles();

/**
 * Complete HTML document
 */
const html = renderPage({
  css,
  js,
  spritePackManifest,
},);

await mkdir(
  DIST_DIR,
  { recursive: true, },
);
/**
 * Final HTML output path inside the dist directory.
 */
const outPath = join(
  DIST_DIR,
  'index.html',
);
await writeFile(
  outPath,
  html,
  'utf8',
);
await cp(
  SPRITE_PACK_DIR,
  join(
    DIST_DIR,
    'sprites',
  ),
  {
    recursive: true,
    filter: function isPicture(source,): boolean {
      return basename(source,) !== MANIFEST_FILE;
    },
  },
);

console.error(`[paper2vn] wrote ${outPath}`,);
