import { readFile, } from 'node:fs/promises';
import { extname, } from 'node:path';

import {
  defineHandler,
  H3,
  serve,
} from 'h3';

/**
 Which built folder each URL prefix of the harness server reads from. A file of its own, because the push checks read it
 to find what a browser test's pages load, and build that before the tests run.
 */
import harnessRoutes from './harness-routes.json' with { type: 'json', };

/**
 Map file extensions to MIME types for browser test assets.
 */
const mimeTypes: Record<string, string> = {
  '.html': 'text/html',
  '.js': 'application/javascript',
  '.mjs': 'application/javascript',
  '.css': 'text/css',
  '.json': 'application/json',
  '.map': 'application/json',
};

/**
 Test-harness HTTP server; routes serve the harness HTML and built dist assets to Playwright.
 */
const app = new H3();

app.all(
  '/**',
  defineHandler(async function serveTestHarness(event,) {
    /**
     Request URL path; routed below by prefix match.
     */
    const { pathname, } = event.url;

    if ((pathname === '/') || (pathname === '/test-harness.html')) {
      return new Response(
        await readFile('playwright/test-harness.html',),
        {
          headers: { 'content-type': 'text/html', },
        },
      );
    }

    for (const [prefix, folder,] of Object.entries(harnessRoutes,)) {
      if (!pathname.startsWith(prefix,)) continue;
      /**
       Resolved MIME type for the requested asset; falls back to a safe binary type.
       */
      const contentType = mimeTypes[extname(pathname,)] ?? 'application/octet-stream';
      return new Response(
        // oxlint-disable-next-line eslint/no-await-in-loop -- the first route that matches answers the request.
        await readFile(`${folder}${pathname.slice(prefix.length,)}`,),
        { headers: { 'content-type': contentType, }, },
      );
    }

    return new Response(
      'Not found',
      { status: 404, },
    );
  },),
);

serve(
  app,
  { port: 3_005, },
);
