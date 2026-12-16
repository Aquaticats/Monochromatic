/**
 A failed complete toggle from a task card must not escape as an unhandled
 rejection; the handler logs it instead.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import type { Task, } from '../../../dist/final/node/index.mjs';

const { renderTaskCardContent, } = await import('../../../dist/final/node/index.mjs');

/**
 Click listener stored by a fake element.
 */
type Listener = (event: unknown,) => void;

/**
 Element stand-in carrying the fields the card renderer writes.
 */
type FakeElement = {
  readonly tagName: string;
  className: string;
  textContent: string;
  innerHTML: string;
  readonly style: Record<string, string>;
  readonly attributes: Map<string, string>;
  readonly children: FakeElement[];
  readonly listeners: Map<string, Listener[]>;
  readonly setAttribute: (name: string, value: string,) => void;
  readonly addEventListener: (type: string, listener: Listener,) => void;
  readonly append: (...children: unknown[]) => number;
};

/**
 Builds one element stand-in.

 @param tagName - tag the builder asked for

 @returns element with empty text, attributes, and children
 */
function createFakeElement(tagName: string,): FakeElement {
  const attributes = new Map<string, string>();
  const children: FakeElement[] = [];
  const listeners = new Map<string, Listener[]>();
  const element: FakeElement = {
    tagName: tagName.toUpperCase(),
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
    addEventListener(type: string, listener: Listener,): void {
      const existing = listeners.get(type,)
        ?? [];
      existing.push(listener,);
      listeners.set(type, existing,);
    },
    append: Array.prototype.push.bind(children,),
  };
  return element;
}

/**
 Installs a document stand-in so the hyperscript factory reaches the fake element.

 @returns disposal restoring the previous document
 */
function installDocumentStandIn() {
  const originalDocument = Reflect.get(globalThis, 'document',);
  Reflect.set(globalThis, 'document', {
    createElement: createFakeElement,
  },);
  return {
    [Symbol.dispose](): void {
      Reflect.set(globalThis, 'document', originalDocument,);
    },
  };
}

/**
 Task shown on the rendered card.
 */
const task: Task = {
  id: 'task-1',
  title: 'Write report',
  tags: [],
  locations: [],
  reminders: [],
  blockedBy: [],
  trackedTime: 0,
  status: 'inbox',
  source: 'local',
  createdAt: '2026-01-01T00:00:00.000Z',
  updatedAt: '2026-01-01T00:00:00.000Z',
};

await describe({
  name: 'task card complete toggle',
  children: [
    it({
      name: 'catches a rejected toggle handler instead of leaving it unhandled',
      fn: async function rejectedToggleHandled(): Promise<void> {
        using _document = installDocumentStandIn();
        const children: FakeElement[] = [];
        const shadow = {
          replaceChildren: function replaceChildren(
            first: unknown,
            second: unknown,
            third: unknown,
            fourth: unknown,
            fifth: unknown,
            sixth: unknown,
            seventh: unknown,
            eighth: unknown,
          ): void {
            const nodes = [
              first,
              second,
              third,
              fourth,
              fifth,
              sixth,
              seventh,
              eighth,
            ].filter(function isChild(node,): node is FakeElement {
              return ((typeof node) === 'object') && (node !== null) && ('children' in node);
            },);
            children.splice(
              0,
              children.length,
              ...nodes,
            );
          },
        };
        /**
         Toggle invocation counter kept in an object so the test needs no root `let`.
         */
        const calls = { count: 0, };
        renderTaskCardContent({
          shadow: shadow as unknown as ShadowRoot,
          task,
          options: {
            onOpen: function onOpen(): void {
              // Opening is not exercised by this test.
            },
            onToggleComplete: async function failingToggle(): Promise<void> {
              calls.count += 1;
              throw new Error('complete failed',);
            },
          },
        },);
        /**
         Finds the rendered checkbox element in the card tree.
         */
        const checkbox = (function findCheckbox(): FakeElement {
          const stack: unknown[] = [...children,];
          while (stack.length > 0) {
            const current = stack.pop();
            if (!(((typeof current) === 'object') && (current !== null) && ('children' in current)))
              continue;
            const element = current as FakeElement;
            if (element.className === 'checkbox')
              return element;
            stack.push(...element.children,);
          }
          throw new Error('expected a checkbox control on the rendered card',);
        })();
        const event = {
          stopPropagation(): void {
            // The card row has no click listener in this test.
          },
        };
        for (const listener of checkbox.listeners.get('click',)
          ?? [])
          listener(event,);
        await new Promise(function settle(resolve,): void {
          setTimeout(resolve, 10,);
        },);
        expect(calls.count,).toBe(1,);
      },
    },),
  ],
},);
