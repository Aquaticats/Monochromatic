/**
 Tests for the `<setting-group>` component's rendered action control.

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
  setAttribute: (name: string, value: string,) => void;
  addEventListener: () => void;
  append: (first?: FakeElement, second?: FakeElement,) => void;
};

/**
 Build a DOM element stand-in recording the properties and children the component sets.

 @param tagName - tag name the DOM factory asked for

 @returns element stand-in the component can populate
 */
function createFakeElement(tagName: string,): FakeElement {
  const attributes = new Map<string, string>();
  const children: FakeElement[] = [];
  return {
    tagName,
    className: '',
    textContent: '',
    innerHTML: '',
    style: {},
    attributes,
    children,
    setAttribute: function setAttribute(name: string, value: string,): void {
      attributes.set(name, value,);
    },
    addEventListener: function addEventListener(): void {
      // The component only renders here; listeners are not under test.
    },
    append: function append(
      first?: FakeElement,
      second?: FakeElement,
    ): void {
      if (first !== undefined)
        children.push(first,);
      if (second !== undefined)
        children.push(second,);
    },
  };
}

/**
 Element instance fields the DOM base-class stand-in installs on each custom element.
 */
type FakeDomElementInstance = {
  attributes: Map<string, string>;
  shadowChildren: unknown[];
  attachShadow: () => {
    readonly replaceChildren: (...children: unknown[]) => void;
  };
  getAttribute: (name: string,) => string;
  setAttribute: (name: string, value: string,) => void;
  hasAttribute: (name: string,) => boolean;
  removeAttribute: (name: string,) => void;
};

/**
 Constructor stand-in for the DOM base class the custom elements extend.

 Installs its state and helpers on the subclass instance so the subclass's own
 prototype methods, such as `connectedCallback`, stay reachable.
 */
function FakeDomElement(this: FakeDomElementInstance,): void {
  const attributes = new Map<string, string>();
  const shadowChildren: unknown[] = [];
  this.attributes = attributes;
  this.shadowChildren = shadowChildren;
  this.attachShadow = function attachShadow() {
    return {
      replaceChildren: (...children: unknown[]): void => {
        shadowChildren
          .splice(0, shadowChildren.length, ...children,);
      },
    };
  };
  this.getAttribute = function getAttribute(name: string,): string {
    return attributes.get(name,)
      ?? '';
  };
  this.setAttribute = function setAttribute(name: string, value: string,): void {
    attributes.set(
      name,
      value,
    );
  };
  this.hasAttribute = function hasAttribute(name: string,): boolean {
    return attributes.has(name,);
  };
  this.removeAttribute = function removeAttribute(name: string,): void {
    attributes.delete(name,);
  };
}

/**
 Install the browser globals the component modules need before they load.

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
      definitions.set(
        name,
        constructor,
      );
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
 Reports whether a rendered child is an element stand-in.

 @param value - child value read from a stand-in

 @returns true when the value is an element stand-in
 */
function isFakeElement(value: unknown,): value is FakeElement {
  return ((typeof value) === 'object')
    && (value !== null)
    && ('children' in value);
}

/**
 Narrow a rendered child to an element stand-in.

 @param value - child value read from a stand-in

 @returns the element stand-in

 @throws Error when the child is not an element stand-in
 */
function asFakeElement(value: unknown,): FakeElement {
  if (!isFakeElement(value,))
    throw new Error('Expected the component to render an element',);
  return value;
}

/**
 Read the action control the component rendered into its header.

 @param element - rendered setting group instance

 @returns the header's second child, the action control
 */
function actionElementOf(element: FakeDomElementInstance,): FakeElement {
  const header = asFakeElement(element.shadowChildren[1],);
  return asFakeElement(header.children[1],);
}

//endregion Fakes

using page = installFakePage();
await import('../../../dist/final/node/settingGroup.mjs');
const SettingGroup = page.definitions.get('setting-group',);
if (SettingGroup === undefined)
  throw new Error('setting-group did not register its element',);

/**
 Setting group instance type with the component lifecycle hook the stand-in base class omits.
 */
type SettingGroupElement = FakeDomElementInstance & {
  connectedCallback: () => void;
};

await describe({
  name: 'setting-group',
  children: [
    it({
      name: 'labels a button-mode action slot with the action it connects',
      fn: async function runButtonMode() {
        const element = new SettingGroup() as SettingGroupElement;
        element.setAttribute('label', 'System calendar',);
        element.setAttribute(
          'description',
          'Connect to start two-way auto-syncing.',
        );
        element.setAttribute('mode', 'button',);

        element.connectedCallback();

        const button = actionElementOf(element,);
        expect(button.tagName,).toBe('button',);
        const slot = asFakeElement(button.children[0],);
        expect(slot.tagName,).toBe('slot',);
        expect(slot.attributes.get('name',),).toBe('action',);
        expect(slot.textContent,).toBe('Connect',);
      },
    },),
    it({
      name: 'renders a toggle switch in the default toggle mode',
      fn: async function runToggleMode() {
        const element = new SettingGroup() as SettingGroupElement;
        element.setAttribute('label', 'Dark theme',);
        element.setAttribute('on', '',);

        element.connectedCallback();

        const toggle = actionElementOf(element,);
        expect(toggle.tagName,).toBe('toggle-switch',);
        expect(toggle.attributes.has('on',),).toBe(true,);
      },
    },),
  ],
},);
