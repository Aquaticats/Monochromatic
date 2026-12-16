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
 Element stand-in carrying the members the settings page and layout touch.
 */
class FakeElement {
  readonly tagName: string;
  className = '';
  textContent = '';
  innerHTML = '';
  readonly style: Record<string, string> = {};
  readonly dataset: Record<string, string> = {};
  readonly attributes = new Map<string, string>();
  readonly children: FakeElement[] = [];
  constructor(tagName: string,) {
    this.tagName = tagName.toUpperCase();
  }
  setAttribute(name: string, value: string,): void {
    this.attributes.set(name, value,);
  }
  getAttribute(name: string,): string {
    return this.attributes.get(name,)
      ?? '';
  }
  hasAttribute(name: string,): boolean {
    return this.attributes.has(name,);
  }
  addEventListener(): void {
    // No event is dispatched here.
  }
  append(...added: unknown[]): void {
    for (const child of added) {
      if (child instanceof FakeElement)
        this.children.push(child,);
    }
  }
  replaceChildren(...added: unknown[]): void {
    this.children.splice(0, this.children.length,);
    this.append(...added,);
  }
}

/**
 Page-data script stand-in so `readPageData` finds the embedded JSON.
 */
class FakeScriptElement {
  readonly textContent: string;
  constructor(text: string,) {
    this.textContent = text;
  }
}

/**
 The #app element the settings script appends its copy to.
 */
const app = new FakeElement('main',);
const head = new FakeElement('head',);
const pageData = new FakeScriptElement(
  JSON.stringify({ message: 'Settings are not available yet.', },),
);

Reflect.set(globalThis, 'HTMLElement', FakeElement,);
Reflect.set(globalThis, 'HTMLScriptElement', FakeScriptElement,);
Reflect.set(globalThis, 'customElements', {
  define: function define(): void {
    // The page registers its custom elements; none need upgrading here.
  },
},);
Reflect.set(globalThis, 'document', {
  createElement: function createElement(tagName: string,): FakeElement {
    return new FakeElement(tagName,);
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
