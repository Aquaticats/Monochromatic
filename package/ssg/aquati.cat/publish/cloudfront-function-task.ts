/**
 `publish:cloudfront-function`: render the distribution's viewer-request function
 from its template and the languages the content holds.

 The checked-in `cloudfront/clean-url-rewrite.js` is what a person pastes into the
 distribution, so it is a build output of this task and never edited by hand:
 `test:cloudfront-function` compares it with this render.

 Run through `pants --no-pantsd export-codegen //package/ssg/aquati.cat:publish.cloudfront-function`.
 */

import { writeFile, } from 'node:fs/promises';
import { resolve, } from 'node:path';

import { renderFromContent, } from './cloudfront-function.ts';

/**
 The checked-in template, relative to this package.
 */
const TEMPLATE_PATH = 'cloudfront/clean-url-rewrite.template.js';

/**
 The rendered function a person uploads, relative to this package.
 */
const RENDERED_PATH = 'cloudfront/clean-url-rewrite.js';

/**
 The content directory whose languages the function indexes.
 */
const CONTENT_DIR = 'src/content';

/**
 The package directory, which every path here is resolved against.
 */
const PACKAGE_ROOT = resolve(
  import.meta.dirname,
  '..',
);

/**
 The function's own source, rendered from the template and the content.
 */
const source = await renderFromContent({
  contentDir: resolve(
    PACKAGE_ROOT,
    CONTENT_DIR,
  ),
  templatePath: resolve(
    PACKAGE_ROOT,
    TEMPLATE_PATH,
  ),
},);

await writeFile(
  resolve(
    PACKAGE_ROOT,
    RENDERED_PATH,
  ),
  source,
  'utf8',
);

console.log(`wrote ${RENDERED_PATH}: ${String(source.length,)} bytes`,);
