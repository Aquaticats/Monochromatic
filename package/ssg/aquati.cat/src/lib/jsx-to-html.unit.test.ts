/**
 Tests that the JSX runtime refuses children it cannot render instead of
 silently dropping them.

 An MDX expression that evaluates to an object, symbol, function, or bigint used
 to disappear from the page, and children of a void element were ignored before
 being read. Both must throw so a content mistake stops the build loudly.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { renderMdx, } from '../../dist/final/node/index.mjs';

/**
 Name of the error the runtime throws for a child type it cannot render.
 */
const UNSUPPORTED_CHILD_ERROR_NAME = 'UnsupportedJsxChildError';

/**
 Name of the error the runtime throws for children of a void element.
 */
const VOID_ELEMENT_CHILDREN_ERROR_NAME = 'VoidElementChildrenError';

/**
 Returns the value an operation threw, so a test can assert on it.
 
 @param operation - work expected to throw, synchronous or asynchronous
 
 @returns whatever the operation threw
 
 @throws when the operation returns instead of throwing
 */
async function errorFrom(operation: () => unknown,): Promise<unknown> {
  try {
    await operation();
  }
  catch (error) {
    return error;
  }
  throw new Error('the operation returned a value instead of throwing',);
}

/**
 MDX bodies whose expression child has a type the runtime cannot render, with
 the type name the error must name.
 */
const UNRENDERABLE_CHILDREN = [
  ['object', '{({ a: 1 })}',],
  ['object', '{new Date(0)}',],
  ['symbol', '{Symbol("hidden")}',],
  ['function', '{() => "hidden"}',],
  ['bigint', '{1n}',],
] as const;

await describe({
  name: 'jsx-to-html child checks',
  children: [
    ...UNRENDERABLE_CHILDREN.map(function unrenderableCase([type, expression,],) {
      return it({
        name: `throws instead of dropping an ${type} child: ${expression}`,
        fn: async function throwsOnUnrenderable(): Promise<void> {
          /**
           Error thrown while rendering the MDX body.
           */
          const caught = await errorFrom(function render(): Promise<string> {
            return renderMdx({
              body: `# Title\n\n${expression}`,
              lang: 'en',
            },);
          },);

          expect(caught,).toBeInstanceOf(Error,);
          expect((caught as Error).name,).toBe(UNSUPPORTED_CHILD_ERROR_NAME,);
          expect((caught as Error).message,).toContain(type,);
        },
      },);
    },),
    it({
      name: 'throws when content is placed inside a void element',
      fn: async function throwsOnVoidChildren(): Promise<void> {
        /**
         Error thrown while rendering a break element with text inside.
         */
        const caught = await errorFrom(function render(): Promise<string> {
          return renderMdx({
            body: '# Title\n\n<br>lost</br>',
            lang: 'en',
          },);
        },);

        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).name,).toBe(VOID_ELEMENT_CHILDREN_ERROR_NAME,);
        expect((caught as Error).message,).toContain('br',);
      },
    },),
    it({
      name: 'still renders empty and conditional children',
      fn: async function rendersEmptyChildren(): Promise<void> {
        /**
         Rendered HTML for a paragraph with a nullish and a false conditional.
         */
        const html = await renderMdx({
          body: '# Title\n\n<p>{null}{false}kept</p>',
          lang: 'en',
        },);

        expect(html,).toContain('<p>kept</p>',);
      },
    },),
  ],
},);
