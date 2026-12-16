import { hDom as $, } from '@monochromatic-dev/hyperscript-core';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Minimal element stand-in for hDom's property writes.
 
 It is a test-local stand-in for the browser DOM, not a DOM implementation:
 it only records the members hDom writes and demonstrates that content-mode
 checks reject before creating an element.
 */
type FakeElement = {
  className: string;
  textContent: string;
  innerHTML: string;
  readonly style: Record<string, string>;
  readonly attributes: Record<string, string>;
  readonly appended: unknown[];
  readonly setAttribute: (name: string, value: string,) => void;
  readonly addEventListener: () => void;
  readonly append: (...children: readonly unknown[]) => number;
};

/**
 Builds one element stand-in with empty recorded state.
 
 @returns element stand-in ready for hDom to write
 */
function fakeElement(): FakeElement {
  /**
   Children received through append, kept in call order.
   */
  const appended: unknown[] = [];
  return {
    className: '',
    textContent: '',
    innerHTML: '',
    style: {},
    attributes: {},
    appended,
    setAttribute(name: string, value: string,): void {
      this.attributes[name] = value;
    },
    addEventListener(): void {
      // No test dispatches a DOM event.
    },
    append: Array.prototype.push.bind(appended,),
  };
}

/**
 Installs a document stand-in so hDom reaches {@link fakeElement} without a browser.
 
 @returns created elements and a disposal restoring the previous global
 */
function installDocumentStandIn(): {
  readonly created: FakeElement[];
  readonly [Symbol.dispose]: () => void;
} {
  /**
   Elements created after installation, in creation order.
   */
  const created: FakeElement[] = [];
  const originalDocument = Reflect.get(globalThis, 'document',);
  Reflect.set(globalThis, 'document', {
    createElement(): FakeElement {
      /**
       Element handed to hDom.
       */
      const element = fakeElement();
      created.push(element,);
      return element;
    },
  },);
  return {
    created,
    [Symbol.dispose](): void {
      Reflect.set(globalThis, 'document', originalDocument,);
    },
  };
}

await describe({
  name: 'hDom content modes',
  concurrency: 1,
  children: [
    it({
      name: 'rejects text and html together without creating an element',
      fn: async () => {
        using page = installDocumentStandIn();
        expect(() => $({ tag: 'div', text: 'A', html: '<span>B</span>', },),)
          .toThrow('choose text or html',);
        expect(page.created,).toHaveLength(0,);
      },
    },),
    it({
      name: 'rejects text and children together without creating an element',
      fn: async () => {
        using page = installDocumentStandIn();
        expect(() => $({ tag: 'div', text: 'A', children: ['B',], },),)
          .toThrow('choose text or children',);
        expect(page.created,).toHaveLength(0,);
      },
    },),
    it({
      name: 'rejects html and children together without creating an element',
      fn: async () => {
        using page = installDocumentStandIn();
        expect(() => $({ tag: 'div', html: '<span>B</span>', children: ['C',], },),)
          .toThrow('choose html or children',);
        expect(page.created,).toHaveLength(0,);
      },
    },),
    it({
      name: 'creates an element and sets text alone',
      fn: async () => {
        using page = installDocumentStandIn();
        $({ tag: 'div', text: 'A', },);
        expect(page.created,).toHaveLength(1,);
        expect(page.created[0]?.textContent,).toBe('A',);
        expect(page.created[0]?.innerHTML,).toBe('',);
      },
    },),
    it({
      name: 'creates an element and sets html alone',
      fn: async () => {
        using page = installDocumentStandIn();
        $({ tag: 'div', html: '<span>B</span>', },);
        expect(page.created,).toHaveLength(1,);
        expect(page.created[0]?.innerHTML,).toBe('<span>B</span>',);
      },
    },),
  ],
},);
