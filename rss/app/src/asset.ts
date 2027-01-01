import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import {
  findRoot,
  packageNamed,
} from '@monochromatic-dev/fs-path-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

/**
 Logger root for rss after removing the package log shim.
 
 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'rss', },);

l.debug(`asset module loading`,);

/**
 CSS source for the RSS reader interface.
 Read from `src/client.css` at startup; inlined into served HTML.
 Also used by {@link itemToFeed} in html.ts for iframe content styling.
 
 @see {@link indexHtmlStart} for where it is inlined into the page
 */
export const css: string = await readFile(
  new URL(
    'client.css',
    import.meta.url,
  ),
  'utf8',
);

/**
 Package root discovered from this module's own location, so the client bundle
 read does not depend on the process working directory.
 */
const PACKAGE_ROOT: string = await findRoot({
  cwd: import.meta.dirname,
  marker: packageNamed('@monochromatic-dev/rss-app',),
},);

/**
 Bundled client-side JavaScript for the RSS reader interface.
 Pre-built by tsdown via `pants --no-pantsd export-codegen //package/rss/app:build.js.client` and read from disk at startup.
 Resolved from {@link PACKAGE_ROOT} so the server starts from any working directory.
 
 @see {@link indexHtmlStart} for where it is inlined into the page
 */
export const js: string = await readFile(
  join(
    PACKAGE_ROOT,
    'dist',
    'client',
    'client.js',
  ),
  'utf8',
);

/**
 Opening HTML fragment (doctype through body start) with inlined CSS and JS.
 Served as the beginning of every page response.
 
 @see {@link css} for the inlined stylesheet
 
 @see {@link js} for the inlined client bundle
 */
export const indexHtmlStart: string = `<!DOCTYPE html>
    <html lang=en>
    <head>
    <meta charset=UTF-8>
    <meta name=viewport content='width=device-width,initial-scale=1.0'>
    <title>RSS Reader</title>
    <style>${css}</style>
    <script type=module>${
  js.replaceAll(
    '</script>',
    String.raw`<\/script>`,
  )
}</script>
    </head>
    <body>`;

l.debug(`asset module loaded, css ${css.length} chars, js ${js.length} chars`,);
