/**
 Tests for the `<section-heading>` disclosure's accessible state.

 The heading must be a native button that carries `aria-expanded` and names
 its content region through `aria-controls`; toggling must update that state
 without replacing the control element, so keyboard focus stays on it.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region Fakes

/**
 Element node the DOM factory stand-in creates, exposing the fields the component writes.
 */
type FakeElement = {
  readonly tagName: string;
  className: string;
  textContent: string;
  innerHTML: string;
  readonly style: Record<string, string>;
  readonly attributes: Map<string, string>;
  readonly children: FakeElement[];
  readonly listeners: Map<string, (() => void)[]>;
  readonly setAttribute: (name: string, value: string,) => void;
  readonly addEventListener: (name: string, listener: () => void,) => void;
  readonly append: (...added: readonly FakeElement[]) => number;
};

/**
 Event recorded when the component dispatches one.
 */
type RecordedEvent = {
  readonly type: string;
  readonly detail: unknown;
};

/**
 Element instance fields the DOM base-class stand-in installs on each custom element.
 */
type FakeDomElementInstance = {
  attributes: Map<string, string>;
  shadowChildren: unknown[];
  events: RecordedEvent[];
  attachShadow: () => {
    readonly replaceChildren: (...children: unknown[]) => void;
    readonly querySelector: (selector: string,) => FakeElement | undefined;
  };
  getAttribute: (name: string,) => string | undefined;
  setAttribute: (name: string, value: string,) => void;
  hasAttribute: (name: string,) => boolean;
  removeAttribute: (name: string,) => void;
  dispatchEvent: (event: RecordedEvent,) => boolean;
};

/**
 Reports whether a rendered child is a fake element carrying class names.

 @param value - child value read from a stand-in

 @returns true when the value is a fake element
 */
function isFakeElement(value: unknown,): value is FakeElement {
  return ((typeof value) === 'object')
    && (value !== null)
    && ('children' in value);
}

/**
 Finds the first fake element with a class name in a subtree.

 @param children - child nodes to search, in document order

 @param className - class name to match

 @returns the matching element, or undefined when none has that class
 */
function findByClass(
  children: readonly unknown[],
  className: string,
): FakeElement | undefined {
  for (const child of children) {
    if (!isFakeElement(child,))
      continue;
    if (child.className.split(' ',).includes(className,))
      return child;
    const nested = findByClass(child.children, className,);
    if (nested !== undefined)
      return nested;
  }
  return undefined;
}

/**
 Constructor stand-in for the DOM base class the custom elements extend.
 */
function FakeDomElement(this: FakeDomElementInstance,): void {
  const attributes = new Map<string, string>();
  const shadowChildren: unknown[] = [];
  const events: RecordedEvent[] = [];
  this.attributes = attributes;
  this.shadowChildren = shadowChildren;
  this.events = events;
  this.attachShadow = function attachShadow() {
    return {
      replaceChildren: (...children: unknown[]): void => {
        shadowChildren
          .splice(0, shadowChildren.length, ...children,);
      },
      querySelector: function querySelector(selector: string,): FakeElement | undefined {
        const className = selector.startsWith('.',) ? selector.slice(1,) : selector;
        return findByClass(shadowChildren, className,);
      },
    };
  };
  this.getAttribute = function getAttribute(name: string,): string | undefined {
    return attributes.get(name,);
  };
  this.setAttribute = function setAttribute(name: string, value: string,): void {
    attributes.set(name, value,);
  };
  this.hasAttribute = function hasAttribute(name: string,): boolean {
    return attributes.has(name,);
  };
  this.removeAttribute = function removeAttribute(name: string,): void {
    attributes.delete(name,);
  };
  this.dispatchEvent = function dispatchEvent(event: RecordedEvent,): boolean {
    events.push(event,);
    return true;
  };
}

/**
 Builds an element stand-in recording the properties, attributes, and listeners the component sets.

 @param tagName - tag name the DOM factory asked for

 @returns element stand-in the component can populate
 */
function createFakeElement(tagName: string,): FakeElement {
  const attributes = new Map<string, string>();
  const children: FakeElement[] = [];
  const listeners = new Map<string, (() => void)[]>();
  const element = Object.create(FakeDomElement.prototype,);
  Object.assign(element, {
    tagName,
    className: '',
    textContent: '',
    innerHTML: '',
    style: {},
    attributes,
    children,
    listeners,
    setAttribute(name: string, value: string,): void {
      attributes.set(name, value,);
    },
    addEventListener(name: string, listener: () => void,): void {
      const existing = listeners.get(name,) ?? [];
      existing.push(listener,);
      listeners.set(name, existing,);
    },
    append: Array.prototype.push.bind(children,),
  },);
  return element as FakeElement;
}

/**
 Installs the browser globals the component module needs before it loads.

 @returns registered custom element constructors and a disposal restoring the previous globals
 */
function installFakePage() {
  const originalDocument = Reflect.get(globalThis, 'document',);
  const originalHTMLElement = Reflect.get(globalThis, 'HTMLElement',);
  const originalCustomElements = Reflect.get(globalThis, 'customElements',);
  const definitions = new Map<string, new () => FakeDomElementInstance>();

  Reflect.set(globalThis, 'HTMLElement', FakeDomElement,);
  Reflect.set(globalThis, 'customElements', {
    define: function define(
      name: string,
      constructor: new () => FakeDomElementInstance,
    ): void {
      definitions.set(name, constructor,);
    },
  },);
  Reflect.set(globalThis, 'document', {
    createElement: function createElement(tagName: string,) {
      return createFakeElement(tagName,);
    },
  },);

  return {
    definitions,
    [Symbol.dispose](): void {
      Reflect.set(globalThis, 'document', originalDocument,);
      Reflect.set(globalThis, 'HTMLElement', originalHTMLElement,);
      Reflect.set(globalThis, 'customElements', originalCustomElements,);
    },
  };
}

/**
 Reads a shadow-root child by class name.

 @param element - rendered heading instance

 @param className - class name to look up

 @returns the matching element

 @throws Error when the shadow root holds no element with that class
 */
function shadowChildByClass(
  element: FakeDomElementInstance,
  className: string,
): FakeElement {
  const match = findByClass(element.shadowChildren, className,);
  if (match === undefined)
    throw new Error(`Expected a .${className} element in the shadow root`,);
  return match;
}

/**
 Activates the click handler the component attached to an element.

 @param element - element whose click listeners run
 */
function clickElement(element: FakeElement,): void {
  for (const listener of element.listeners.get('click',) ?? [])
    listener();
}

//endregion Fakes

using page = installFakePage();
await import('../../../dist/final/node/sectionHeading.mjs');
const SectionHeading = page.definitions.get('section-heading',);
if (SectionHeading === undefined)
  throw new Error('section-heading did not register its element',);

/**
 Heading instance type with the component lifecycle hook the stand-in base class omits.
 */
type SectionHeadingElement = FakeDomElementInstance & {
  connectedCallback: () => void;
};

/**
 Renders a heading with the test label and icon.
 */
function renderHeading(): SectionHeadingElement {
  const element = new SectionHeading() as SectionHeadingElement;
  element.setAttribute('icon', '\u2728',);
  element.setAttribute('label', 'Suggested',);
  element.connectedCallback();
  return element;
}

await describe({
  name: 'section-heading',
  children: [
    it({
      name: 'exposes a native button disclosure tied to its content region',
      fn: async function runExpandedState() {
        const element = renderHeading();

        const heading = shadowChildByClass(element, 'heading',);
        const content = shadowChildByClass(element, 'content',);
        expect(heading.tagName,).toBe('button',);
        expect(heading.attributes.get('type',),).toBe('button',);
        expect(heading.attributes.get('aria-expanded',),).toBe('true',);
        const contentId = content.attributes.get('id',);
        expect(contentId,).toBeDefined();
        expect(contentId,).not.toBe('',);
        expect(heading.attributes.get('aria-controls',),).toBe(contentId,);
        expect(content.style.display,).not.toBe('none',);
      },
    },),
    it({
      name: 'updates aria-expanded and content visibility without replacing the button',
      fn: async function runCollapsedState() {
        const element = renderHeading();

        const heading = shadowChildByClass(element, 'heading',);
        const content = shadowChildByClass(element, 'content',);

        clickElement(heading,);
        expect(shadowChildByClass(element, 'heading',),).toBe(heading,);
        expect(heading.attributes.get('aria-expanded',),).toBe('false',);
        expect(content.style.display,).toBe('none',);
        expect(element.events,).toHaveLength(1,);
        expect(element.events[0]?.type,).toBe('toggle',);
        expect(element.events[0]?.detail,).toEqual({ open: false, },);

        clickElement(heading,);
        expect(shadowChildByClass(element, 'heading',),).toBe(heading,);
        expect(heading.attributes.get('aria-expanded',),).toBe('true',);
        expect(content.style.display,).toBe('flex',);
        expect(element.events,).toHaveLength(2,);
        expect(element.events[1]?.type,).toBe('toggle',);
        expect(element.events[1]?.detail,).toEqual({ open: true, },);
      },
    },),
  ],
},);
