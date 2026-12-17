/**
 Server-side library surface of the SSG.

 The site build itself runs from source (`node src/build.ts`), and the browser
 bundle stays in `rolldown.client.config.ts`. This entry exists so unit tests
 load the render, content, and style code through the rolldown bundle under
 `dist/final/node` rather than through sibling source: a test that reaches
 source proves nothing about what the package builds, which is what the
 `test-import/require-eventual-artifact` rule enforces.

 Every export is internal. The package declares no `exports` map and nothing
 outside the package imports this entry, so the entry tracks the tests rather
 than a consumer contract.

 @module
 */

export * from './library-surface-of-build-and-rendering.ts';
export * from './library-surface-of-content-and-style.ts';
export * from './library-surface-of-publish-and-checks.ts';
