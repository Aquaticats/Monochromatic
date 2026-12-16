/**
 The mount prefix contract: plain absolute paths are normalized, every value
 that could leave the mount or break an attribute is refused, and one address
 builder joins the prefix to a logical path.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

const {
  InvalidBasePathError,
  appPath,
  joinBasePath,
  parseBasePath,
} = await import('../../dist/final/node/index.mjs');

/**
 Runs one operation and returns the value it threw.

 @param operation - Call that must refuse its input

 @returns The caught error value

 @example
 ```ts
 const error = caughtErrorOf(() => parseBasePath('//other.example'));
 ```
 */
function caughtErrorOf(operation: () => unknown,): unknown {
  try {
    operation();
  }
  catch (error: unknown) {
    return error;
  }
  throw new Error('expected the call to throw',);
}

/**
 Installs a document stand-in whose meta element reports one prefix.

 @param content - Prefix text the stand-in meta element returns

 @returns Resource restoring the previous global state when disposed

 @example
 ```ts
 using documentStandIn = withDocumentMeta('/u/test-user');
 ```
 */
function withDocumentMeta(content: string,): { readonly [Symbol.dispose]: () => void; } {
  Object.defineProperty(globalThis, 'document', {
    configurable: true,
    value: {
      querySelector(): {
        readonly getAttribute: (name: string,) => string;
      } {
        return {
          getAttribute(name: string,): string {
            return name === 'content' ? content : '';
          },
        };
      },
    },
  },);
  return {
    [Symbol.dispose]() {
      Reflect.deleteProperty(globalThis, 'document',);
    },
  };
}

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: parseBasePath.name,
      children: [
        it({
          name: 'treats an absent header and the root path as the root',
          fn: async () => {
            expect(parseBasePath(),).toBe('',);
            expect(parseBasePath('/',),).toBe('',);
          },
        },),
        it({
          name: 'normalizes a prefixed path and drops one trailing slash',
          fn: async () => {
            expect(parseBasePath('/u/test-user',),).toBe('/u/test-user',);
            expect(parseBasePath('/u/test-user/',),).toBe('/u/test-user',);
            expect(parseBasePath('/u/a-b_c.d~e',),).toBe('/u/a-b_c.d~e',);
          },
        },),
        ...([
          ['scheme-relative authority', '//other.example',],
          ['quote in a segment', '/u/a"b/',],
          ['parent traversal segment', '/u/../',],
          ['line break in the value', '/u/line\nbreak/',],
          ['carriage return in the value', '/u/line\rbreak/',],
          ['empty segment', '/u//id',],
          ['backslash', String.raw`/u\id`,],
          ['percent escape', '/u/%2e%2e',],
          ['missing leading slash', 'u/test-user',],
        ] as const).map(function toRefusalCase([reason, value,],) {
          return it({
            name: `refuses ${reason}`,
            fn: async () => {
              /**
               Error thrown by the parser for this value.
               */
              const error = caughtErrorOf(function parse() {
                parseBasePath(value,);
              },);
              expect(error,).toBeInstanceOf(InvalidBasePathError,);
              if (error instanceof InvalidBasePathError) {
                expect(error.name,).toBe('InvalidBasePathError',);
                expect(error.value,).toBe(value,);
                expect(error.message,).toContain('expected a plain',);
              }
            },
          },);
        },),
      ],
    },),
    describe({
      name: joinBasePath.name,
      children: [
        it({
          name: 'keeps root deployment addresses at the root',
          fn: async () => {
            expect(joinBasePath({ basePath: '', path: '', },),).toBe('/',);
            expect(joinBasePath({ basePath: '', path: 'search', },),).toBe('/search',);
            expect(joinBasePath({ basePath: '', path: '/api/tasks', },),).toBe('/api/tasks',);
          },
        },),
        it({
          name: 'anchors prefixed deployment addresses under the prefix',
          fn: async () => {
            expect(joinBasePath({ basePath: '/u/test-user', path: '', },),).toBe('/u/test-user/',);
            expect(joinBasePath({ basePath: '/u/test-user', path: 'in-progress', },),).toBe('/u/test-user/in-progress',);
            expect(joinBasePath({ basePath: '/u/test-user', path: 'dist/client/inbox.js', },),).toBe('/u/test-user/dist/client/inbox.js',);
          },
        },),
        it({
          name: 'refuses an invalid prefix when building an address',
          fn: async () => {
            /**
             Error thrown for a prefix that is not a plain path.
             */
            const error = caughtErrorOf(function build() {
              joinBasePath({ basePath: '//other.example', path: 'search', },);
            },);
            expect(error,).toBeInstanceOf(InvalidBasePathError,);
          },
        },),
      ],
    },),
    describe({
      name: appPath.name,
      children: [
        it({
          name: 'reads the mount prefix from the rendered meta element',
          fn: async () => {
            using _documentStandIn = withDocumentMeta('/u/test-user',);
            expect(appPath('tasks/abc-123',),).toBe('/u/test-user/tasks/abc-123',);
            expect(appPath('search?q=one',),).toBe('/u/test-user/search?q=one',);
          },
        },),
        it({
          name: 'stays at the root without a page meta element',
          fn: async () => {
            expect(appPath('search',),).toBe('/search',);
          },
        },),
      ],
    },),
  ],
},);
