/**
 `test:cloudfront-function`: the checked-in viewer-request function is the render
 of its template and the languages the content holds.

 The languages come from the content tree, through the same module the publish
 task reads, so this suite states the rule the distribution depends on: a
 language added to the content and not rendered into the function fails here
 before a publish can ship it.

 The second half drives the rendered function itself against the four shapes of
 address the build writes, which is what makes "the render is correct" a claim
 about behaviour rather than about text.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, resolve, } from 'node:path';
import { runInNewContext, } from 'node:vm';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CLOUDFRONT_TEMPLATE_PLACEHOLDER,
  CloudFrontFunctionError,
  directoryIndexLiteral,
  readContentLanguages,
  renderCloudFrontFunction,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 The package directory, which every path here is resolved against.
 */
const PACKAGE_ROOT = resolve(
  import.meta.dirname,
  '..',
);

/**
 The checked-in template the function is rendered from.
 */
const TEMPLATE_PATH = join(
  PACKAGE_ROOT,
  'cloudfront',
  'clean-url-rewrite.template.js',
);

/**
 The checked-in function a person pastes into the distribution.
 */
const RENDERED_PATH = join(
  PACKAGE_ROOT,
  'cloudfront',
  'clean-url-rewrite.js',
);

/**
 The content directory whose languages the function indexes.
 */
const CONTENT_DIR = join(
  PACKAGE_ROOT,
  'src',
  'content',
);

/**
 Addresses the function is driven with, each paired with the address the flat
 build answers it from.

 The cases are the three shapes the build writes: a directory index, a page at a
 language, and a file that already carries its extension. `/` is the root index,
 `/en` a language index, `/en/about` a page, and `/styles.ff45fb5dc8.css` a file.
 */
const ADDRESS_CASES = [
  { request: '/', expected: '/index.html', reason: 'the root is a directory index', },
  { request: '/en', expected: '/en/index.html', reason: 'a language is a directory index', },
  { request: '/en/about', expected: '/en/about.html', reason: 'a page needs its own extension', },
  { request: '/en/tag/design', expected: '/en/tag/design.html', reason: 'a tag page needs its own extension', },
  { request: '/en/', expected: '/en/index.html', reason: 'a trailing slash names the index inside', },
  { request: '/styles.ff45fb5dc8.css', expected: '/styles.ff45fb5dc8.css', reason: 'a file name keeps its own extension', },
] as const;

/**
 Run the rendered function over one address, as CloudFront does.

 @param source - the function's own source, as a person uploads it

 @param request - the address the viewer asked for

 @returns the address the function rewrote it to

 @throws Error when the source defines no `handler`
 */
function rewrite(
  {
    source,
    request,
  }: {
    readonly source: string;
    readonly request: string;
  },
): string {
  /**
   The handler the source defines, taken as the script's own completion value in
   a fresh context, which is CloudFront's module scope for this function: it
   imports nothing and reads only its argument.
   */
  const handler = runInNewContext(
    `${source}\n;handler;`,
    {},
  ) as (event: { readonly request: { uri: string; }; }) => { readonly uri: string; };
  return handler({ request: { uri: request, }, },).uri;
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: renderCloudFrontFunction.name,
      children: [
        it({
          name: 'renders the checked-in function from the template and the content languages',
          fn: async () => {
            /**
             The template as it is checked in.
             */
            const template = await readFile(
              TEMPLATE_PATH,
              'utf8',
            );
            /**
             The languages the content tree holds, read through the publish task's own module.
             */
            const languages = await readContentLanguages({ contentDir: CONTENT_DIR, },);
            /**
             The function those two render.
             */
            const rendered = renderCloudFrontFunction({
              template,
              languages,
            },);
            /**
             The function as it is checked in.
             */
            const checkedIn = await readFile(
              RENDERED_PATH,
              'utf8',
            );
            expect(rendered,).toBe(checkedIn,);
          },
        },),
        it({
          name: 'renders every language the content holds and the root',
          fn: async () => {
            /**
             The languages the content tree holds.
             */
            const languages = await readContentLanguages({ contentDir: CONTENT_DIR, },);
            /**
             The list the function indexes, as source text.
             */
            const literal = directoryIndexLiteral({ languages, },);
            for (const code of languages) {
              expect(literal,).toContain(`'/${code}'`,);
            }
            expect(literal.endsWith(`'/'`,),).toBe(true,);
          },
        },),
        it({
          name: 'fails when a language the content holds is not in the checked-in function',
          fn: async () => {
            /**
             The template as it is checked in.
             */
            const template = await readFile(
              TEMPLATE_PATH,
              'utf8',
            );
            /**
             The languages the content holds, with one the render has not seen.
             */
            const languages = await readContentLanguages({ contentDir: CONTENT_DIR, },);
            /**
             The render for that longer list, which must differ from the checked-in file.
             */
            const rendered = renderCloudFrontFunction({
              template,
              languages: [...languages, 'de',],
            },);
            /**
             The function as it is checked in.
             */
            const checkedIn = await readFile(
              RENDERED_PATH,
              'utf8',
            );
            expect(rendered,).not.toBe(checkedIn,);
            expect(rendered,).toContain('\'/de\'',);
          },
        },),
        it({
          name: 'refuses a template with no place for the list, and content with no language',
          fn: async () => {
            /**
             The failure a template without the placeholder raised.
             */
            let noPlace: unknown;
            try {
              renderCloudFrontFunction({
                template: 'var OTHER = 1;\n',
                languages: ['en',],
              },);
            }
            catch (error) {
              noPlace = error;
            }
            expect(noPlace,).toBeInstanceOf(CloudFrontFunctionError,);
            expect((noPlace as Error).message,).toContain(CLOUDFRONT_TEMPLATE_PLACEHOLDER,);
            /**
             The failure content with no language raised.
             */
            let noLanguage: unknown;
            try {
              renderCloudFrontFunction({
                template: `var DIRECTORY_INDEXES = ${CLOUDFRONT_TEMPLATE_PLACEHOLDER};`,
                languages: [],
              },);
            }
            catch (error) {
              noLanguage = error;
            }
            expect(noLanguage,).toBeInstanceOf(CloudFrontFunctionError,);
          },
        },),
      ],
    },),

    describe({
      name: 'the rendered handler',
      children: [
        ...ADDRESS_CASES.map(function addressCase({ request, expected, reason, },) {
          return it({
            name: `rewrites ${request} to its flat file (${reason})`,
            fn: async () => {
              /**
               The function as it is checked in, which is what the distribution runs.
               */
              const source = await readFile(
                RENDERED_PATH,
                'utf8',
              );
              expect(rewrite({
                source,
                request,
              },),).toBe(expected,);
            },
          },);
        },),
      ],
    },),
  ],
},);
