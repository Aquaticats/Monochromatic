/**
 Build script: generates a single self-contained HTML doodle widget.
 
 Reads default SVG backgrounds for each page, reads the pre-bundled
 client JS from tsdown output, then assembles HTML/CSS/JS into a
 single file. SVG backgrounds are embedded unmodified; the client
 overlay uses `mix-blend-mode: multiply` so white fills in user-uploaded
 SVGs become transparent.
 
 Requires `pants --no-pantsd export-codegen //package/doodle-widget/app:build.js.client` to have run first so
 `dist/client/main.js` and `dist/pdf-client/pdf-export-bundle-entry.js` exist.
 */
import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import { renderPage, } from './page.ts';
import { resolveSourceUrl, } from './source-url.ts';
import { renderStyles, } from './styles.ts';



/**
 Absolute path to this package's root directory
 */
const PACKAGE_DIR: string = fileURLToPath(
  new URL(
    '..',
    import.meta.url,
  ),
);

/**
 Output directory for the generated site
 */
const DIST_DIR = join(
  PACKAGE_DIR,
  'dist',
  'final',
);

console.error('[doodle-widget] building...',);

/**
 SVG backgrounds passed through unmodified; the bundled SVGs already
 have transparent backgrounds (`fill:none`). User-uploaded SVGs rely
 on the client overlay's `mix-blend-mode: multiply` to make white fills
 transparent.
 */
const svgBackgrounds = [
  await readFile(
    join(
      PACKAGE_DIR,
      'src',
      'asset',
      'output_1.svg',
    ),
    'utf8',
  ),
  await readFile(
    join(
      PACKAGE_DIR,
      'src',
      'asset',
      'output_2.svg',
    ),
    'utf8',
  ),
];

/**
 Minified CSS stylesheet, rendered by {@link renderStyles}
 */
const css = renderStyles();

/**
 Client-side canvas drawing and background management script, pre-bundled by tsdown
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
 Separately bundled PDF exporter JavaScript, embedded as inert text and loaded on the first PDF export.
 */
const pdfExporterJs = await readFile(
  join(
    PACKAGE_DIR,
    'dist',
    'pdf-client',
    'pdf-export-bundle-entry.js',
  ),
  'utf8',
);

/**
 Source code URL resolved from git remote and package.json by {@link resolveSourceUrl}
 */
const sourceUrl = await resolveSourceUrl(PACKAGE_DIR,);

/**
 Complete self-contained HTML document, assembled by {@link renderPage}
 */
const html = renderPage({
  css,
  js,
  pdfExporterJs,
  svgBackgrounds,
  sourceUrl,
},);

await mkdir(
  DIST_DIR,
  { recursive: true, },
);
await writeFile(
  join(
    DIST_DIR,
    'index.html',
  ),
  html,
  'utf8',
);

console.error(`[doodle-widget] wrote ${
  join(
    DIST_DIR,
    'index.html',
  )
}`,);
