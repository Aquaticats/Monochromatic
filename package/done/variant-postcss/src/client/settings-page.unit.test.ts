/**
 The settings page renders honest copy and no inert controls.

 The settings contract is not built, so the page used to render a button and
 two switches whose state lived only in shadow DOM.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Element stand-in type carrying the members the settings page and layout touch.
 */
type FakeElement = {
  readonly tagName: string;
  className: string;
  textContent: string;
  innerHTML: string;
  readonly style: Record<string, string>;
  readonly dataset: Record<string, string>;
  readonly attributes: Map<string, string>;
  readonly children: FakeElement[];
  setAttribute: (name: string, value: string,) => void;
  getAttribute: (name: string,) => string;
  hasAttribute: (name: string,) => boolean;
  addEventListener: () => void;
  append: (
    first?: unknown,
    second?: unknown,
    third?: unknown,
    fourth?: unknown,
    fifth?: unknown,
    sixth?: unknown,
    seventh?: unknown,
    eighth?: unknown,
  ) => void;
  replaceChildren: (
    first?: unknown,
    second?: unknown,
    third?: unknown,
    fourth?: unknown,
    fifth?: unknown,
    sixth?: unknown,
    seventh?: unknown,
    eighth?: unknown,
  ) => void;
};

/**
 Builds one element stand-in.

 @param tagName - tag name the DOM factory asked for

 @returns element stand-in with empty text and children

 @example
 ```ts
 const element = createFakeElement('main');
 ```
 */
function createFakeElement(tagName: string,): FakeElement {
  const attributes = new Map<string, string>();
  const children: FakeElement[] = [];
  const element: FakeElement = {
    tagName: tagName.toUpperCase(),
    className: '',
    textContent: '',
    innerHTML: '',
    style: {},
    dataset: {},
    attributes,
    children,
    setAttribute(name: string, value: string,): void {
      attributes.set(name, value,);
    },
    getAttribute(name: string,): string {
      return attributes.get(name,)
        ?? '';
    },
    hasAttribute(name: string,): boolean {
      return attributes.has(name,);
    },
    addEventListener(): void {
      // No event is dispatched here.
    },
    append: function append(
      first?: unknown,
      second?: unknown,
      third?: unknown,
      fourth?: unknown,
      fifth?: unknown,
      sixth?: unknown,
      seventh?: unknown,
      eighth?: unknown,
    ): void {
      for (const child of [first, second, third, fourth, fifth, sixth, seventh, eighth,]) {
        if (((typeof child) === 'object') && (child !== null) && ('children' in child))
          children.push(child as FakeElement,);
      }
    },
    replaceChildren: function replaceChildren(
      first?: unknown,
      second?: unknown,
      third?: unknown,
      fourth?: unknown,
      fifth?: unknown,
      sixth?: unknown,
      seventh?: unknown,
      eighth?: unknown,
    ): void {
      children.splice(0,);
      element.append(first, second, third, fourth, fifth, sixth, seventh, eighth,);
    },
  };
  return element;
}

/**
 Function constructor stand-in for the global `HTMLElement` so the page's app check passes.

 @param tagName - tag name of the created element

 @example
 ```ts
 const app = new FakeHTMLElement('main');
 ```
 */
function FakeHTMLElement(this: FakeElement, tagName: string,): void {
  Object.assign(this, createFakeElement(tagName,),);
}

/**
 Function constructor stand-in for the global `HTMLScriptElement` so page data reads.

 @param text - JSON text the script element holds

 @example
 ```ts
 const pageData = new FakeScriptElement('{}');
 ```
 */
function FakeScriptElement(this: { textContent: string; }, text: string,): void {
  this.textContent = text;
}

/**
 The #app element the settings script appends its copy to.
 */
const app = Reflect.construct(FakeHTMLElement, ['main',],) as FakeElement;
const head = createFakeElement('head',);
const pageData = Reflect.construct(FakeScriptElement, [
  JSON.stringify({ message: 'Settings are not available yet.', },),
],) as { readonly textContent: string; };

Reflect.set(globalThis, 'HTMLElement', FakeHTMLElement,);
Reflect.set(globalThis, 'HTMLScriptElement', FakeScriptElement,);
Reflect.set(globalThis, 'customElements', {
  define: function define(): void {
    // The page registers its custom elements; none need upgrading here.
  },
},);
Reflect.set(globalThis, 'document', {
  createElement: function createElement(tagName: string,): FakeElement {
    return createFakeElement(tagName,);
  },
  querySelector: function querySelector(selector: string,): unknown {
    if (selector === '#app')
      return app;
    if (selector === '#page-data')
      return pageData;
    return null;
  },
  head,
},);

await import('../../dist/final/node/settings.mjs');

/**
 Collects every tag name in a rendered subtree.

 @param root - root element of the subtree

 @returns uppercase tag names in tree order

 @example
 ```ts
 const tags = tagsUnder(element);
 ```
 */
function tagsUnder(root: FakeElement,): string[] {
  const tags = [root.tagName,];
  for (const child of root.children)
    tags.push(...tagsUnder(child,),);
  return tags;
}

/**
 Collects every text node in a rendered subtree.

 @param root - root element of the subtree

 @returns non-empty text values in tree order

 @example
 ```ts
 const texts = textsUnder(element);
 ```
 */
function textsUnder(root: FakeElement,): string[] {
  const texts: string[] = [];
  if (root.textContent.length > 0)
    texts.push(root.textContent,);
  for (const child of root.children)
    texts.push(...textsUnder(child,),);
  return texts;
}

await describe({
  name: '',
  children: [
    describe({
      name: 'settings page',
      children: [
        it({
          name: 'renders no inert setting controls and states that settings are unavailable',
          fn: async () => {
            const tags = tagsUnder(app,);
            expect(tags,).not.toContain('SETTING-GROUP',);
            expect(tags,).not.toContain('TOGGLE-SWITCH',);
            const texts = textsUnder(app,);
            expect(texts,).toContain('Settings are not available yet.',);
            expect(texts.join(' '),).not.toContain('connect?');
          },
        },),
      ],
    },),
  ],
},);
