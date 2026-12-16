/**
 Click targets inside an action button include SVG glyph children, which are
 Elements but not HTMLElements, so the action button lookup must walk from
 Element and return the owning button.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

const { actionButtonOf, } = await import('../../../dist/final/node/index.mjs');

/**
 Element stand-in carrying the `closest` method the lookup calls.
 */
type FakeElement = EventTarget & {
  readonly closest: (selector: string,) => unknown;
};

/**
 Installs a global Element stand-in around one `closest` resolver.
 
 @param resolver - What `closest` answers for the stand-in
 
 @returns Disposable resource installing and restoring the stand-in
 
 @example
 ```ts
 using _element = withElementStandIn(() => button);
 ```
 */
function withElementStandIn(
  resolver: (selector: string,) => unknown,
): { readonly [Symbol.dispose]: () => void; } {
  /**
   Minimal Element base so `instanceof Element` holds for fake targets.
   */
  class ElementStandIn {
    /**
     Answers the selector lookup for this target.
     
     @param selector - Selector the lookup asks for
     
     @returns Resolved button or null
     
     @example
     ```ts
     const button = this.closest('[data-action]');
     ```
     */
    closest(selector: string,): unknown {
      return resolver(selector,);
    }
  }
  /**
   HTML element base distinct from Element so an SVG glyph is not mistaken for one.
   */
  class HTMLElementStandIn extends ElementStandIn {}
  const originalElement = Reflect.get(globalThis, 'Element',);
  const originalHtmlElement = Reflect.get(globalThis, 'HTMLElement',);
  Reflect.set(globalThis, 'Element', ElementStandIn,);
  Reflect.set(globalThis, 'HTMLElement', HTMLElementStandIn,);
  return {
    [Symbol.dispose](): void {
      Reflect.set(globalThis, 'Element', originalElement,);
      Reflect.set(globalThis, 'HTMLElement', originalHtmlElement,);
    },
  };
}

await describe({
  name: 'action button target lookup',
  concurrency: 1,
  children: [
    it({
      name: 'returns the action button when a nested element is clicked',
      fn: async () => {
        /**
         Button the lookup must return.
         */
        const button = { tagName: 'BUTTON', };
        using _element = withElementStandIn(function resolve(selector,) {
          return selector === '[data-action]' ? button : null;
        },);
        /**
         Element instance standing in for a clicked SVG glyph.
         */
        const glyph = Reflect.construct(
          Reflect.get(globalThis, 'Element',),
          [],
        ) as unknown as EventTarget;
        expect(actionButtonOf(glyph,),).toBe(button,);
      },
    },),
    it({
      name: 'returns null when the click target is not an element',
      fn: async () => {
        using _element = withElementStandIn(function resolve() {
          return null;
        },);
        expect(actionButtonOf(null,),).toBeNull();
        expect(
          actionButtonOf(new EventTarget(),),
        ).toBeNull();
      },
    },),
  ],
},);
