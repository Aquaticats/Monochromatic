/**
 Tests for the `<task-detail>` component: repeated configuration keeps one
 shadow-root click listener, and Complete mirrors the server's rule that only
 unresolved blockers disable it.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import type { Task, } from '../../../dist/final/node/index.mjs';

/**
 Click listener stored by the fake shadow root.
 */
type Listener = (event: unknown,) => void;

/**
 Element stand-in carrying the fields the component and hyperscript factory use.
 */
type FakeElement = {
  readonly tagName: string;
  className: string;
  textContent: string;
  innerHTML: string;
  value: string;
  readonly style: Record<string, string>;
  readonly attributes: Map<string, string>;
  readonly dataset: Record<string, string>;
  readonly children: FakeElement[];
  readonly listeners: Map<string, Listener[]>;
  readonly setAttribute: (name: string, value: string,) => void;
  readonly getAttribute: (name: string,) => string;
  readonly addEventListener: (type: string, listener: Listener,) => void;
  readonly append: (...children: unknown[]) => number;
  readonly replaceChildren: (...children: unknown[]) => void;
  readonly focus: () => void;
};

/**
 Builds one element stand-in.

 @param tagName - tag the builder asked for

 @returns element with empty text, attributes, and children

 @example
 ```ts
 const element = createFakeElement('button');
 ```
 */
function createFakeElement(tagName: string,): FakeElement {
  const attributes = new Map<string, string>();
  const children: FakeElement[] = [];
  const listeners = new Map<string, Listener[]>();
  const dataset: Record<string, string> = {};
  const element: FakeElement = {
    tagName: tagName.toUpperCase(),
    className: '',
    textContent: '',
    innerHTML: '',
    value: '',
    style: {},
    attributes,
    dataset,
    children,
    listeners,
    setAttribute(name: string, value: string,): void {
      attributes.set(name, value,);
      if (name === 'value')
        element.value = value;
    },
    getAttribute(name: string,): string {
      return attributes.get(name,)
        ?? '';
    },
    addEventListener(type: string, listener: Listener,): void {
      const existing = listeners.get(type,)
        ?? [];
      existing.push(listener,);
      listeners.set(type, existing,);
    },
    append: Array.prototype.push.bind(children,),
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
      children.splice(
        0,
        children.length,
        ...[first, second, third, fourth, fifth, sixth, seventh, eighth,]
          .filter(function isChild(node,): node is FakeElement {
            return ((typeof node) === 'object') && (node !== null) && ('children' in node);
          },),
      );
    },
    focus: function focus(): void {
      // The test never depends on focus landing.
    },
  };
  return element;
}

/**
 Shadow-root stand-in recording children and click listeners.

 @returns shadow root view for the component

 @example
 ```ts
 const shadow = createFakeShadow();
 ```
 */
function createFakeShadow() {
  const children: FakeElement[] = [];
  const listeners = new Map<string, Listener[]>();
  return {
    children,
    listeners,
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
      children.splice(
        0,
        children.length,
        ...[first, second, third, fourth, fifth, sixth, seventh, eighth,]
          .filter(function isFakeElement(node,): node is FakeElement {
            return ((typeof node) === 'object') && (node !== null) && ('children' in node);
          },),
      );
    },
    querySelector(selector: string,) {
      if (!selector.startsWith('.'))
        return null;
      const className = selector.slice(1,);
      const stack: unknown[] = [...children,];
      while (stack.length > 0) {
        const current = stack.pop();
        if (!(((typeof current) === 'object') && (current !== null) && ('children' in current)))
          continue;
        const element = current as FakeElement;
        if (element.className.split(' ',).includes(className,))
          return element;
        stack.push(...element.children,);
      }
      return null;
    },
    addEventListener(type: string, listener: Listener,): void {
      const existing = listeners.get(type,)
        ?? [];
      existing.push(listener,);
      listeners.set(type, existing,);
    },
    removeEventListener(type: string, listener: Listener,): void {
      const existing = listeners.get(type,)
        ?? [];
      listeners.set(
        type,
        existing.filter(function remains(entry,) {
          return entry !== listener;
        },),
      );
    },
    dispatchClick(target: unknown,): void {
      const event = { target, };
      for (const listener of listeners.get('click',)
        ?? [])
        listener(event,);
    },
  };
}

/**
 Event target stand-in that is instanceof Element and resolves its own action button.
 */
class FakeClickElement extends EventTarget {
  readonly dataset: Record<string, string> = {};
  closest(selector: string,) {
    return selector === '[data-action]' ? this : null;
  }
}

/**
 Fake HTML element base installing shadow support and event capture.
 */
class FakeHtmlElement extends EventTarget {
  readonly shadowRoot: ReturnType<typeof createFakeShadow>;
  readonly events: CustomEvent[] = [];
  constructor() {
    super();
    this.shadowRoot = createFakeShadow();
  }
  attachShadow(): ReturnType<typeof createFakeShadow> {
    return this.shadowRoot;
  }
  override dispatchEvent(event: Event,): boolean {
    this.events.push(event as CustomEvent,);
    return true;
  }
}

/**
 Installs the browser globals the component module needs before it loads.

 @returns registered custom element constructors and a disposal restoring globals
 */
function installFakePage() {
  const originalDocument = Reflect.get(globalThis, 'document',);
  const originalElement = Reflect.get(globalThis, 'Element',);
  const originalHTMLElement = Reflect.get(globalThis, 'HTMLElement',);
  const originalCustomElements = Reflect.get(globalThis, 'customElements',);
  const definitions = new Map<string, new () => FakeHtmlElement>();

  Reflect.set(globalThis, 'Element', FakeClickElement,);
  Reflect.set(globalThis, 'HTMLElement', FakeHtmlElement,);
  Reflect.set(globalThis, 'customElements', {
    define: function define(name: string, constructor: new () => FakeHtmlElement,): void {
      definitions.set(name, constructor,);
    },
  },);
  Reflect.set(globalThis, 'document', {
    createElement: createFakeElement,
    querySelector: function querySelector(): undefined {
      return undefined;
    },
    body: {
      append: function append(): void {
        // The component test appends nothing to the document body.
      },
    },
  },);

  return {
    definitions,
    [Symbol.dispose](): void {
      Reflect.set(globalThis, 'document', originalDocument,);
      Reflect.set(globalThis, 'Element', originalElement,);
      Reflect.set(globalThis, 'HTMLElement', originalHTMLElement,);
      Reflect.set(globalThis, 'customElements', originalCustomElements,);
    },
  };
}

/**
 Task detail instance shape carrying the member the test reads.
 */
type TaskDetailInstance = FakeHtmlElement & {
  configure: (data: {
    readonly task: Task;
    readonly blockerSummaries: readonly { id: string; title: string; status: string; }[];
    readonly mode?: 'create' | 'edit';
  },) => void;
};

/**
 Finds a button by its action inside a recorded shadow tree.

 @param shadow - shadow root view holding the rendered children

 @param action - action name the button attributes carry

 @returns matching fake button

 @throws Error when no rendered button carries the action
 */
function buttonForAction(
  shadow: ReturnType<typeof createFakeShadow>,
  action: string,
): FakeElement {
  const stack: unknown[] = [...shadow.children,];
  while (stack.length > 0) {
    const current = stack.pop();
    if (!(((typeof current) === 'object') && (current !== null) && ('children' in current)))
      continue;
    const element = current as FakeElement;
    if ((element.tagName === 'BUTTON') && (element.attributes.get('data-action',) === action))
      return element;
    stack.push(...element.children,);
  }
  throw new Error(`expected a ${action} button in the shadow root`,);
}

/**
 Collects every element in a recorded shadow tree.

 @param shadow - shadow root view holding the rendered children

 @returns all fake elements in tree order

 @example
 ```ts
 const elements = elementsUnder(shadow);
 ```
 */
function elementsUnder(shadow: ReturnType<typeof createFakeShadow>,): FakeElement[] {
  const elements: FakeElement[] = [];
  const stack: unknown[] = [...shadow.children,];
  while (stack.length > 0) {
    const current = stack.pop();
    if (!(((typeof current) === 'object') && (current !== null) && ('children' in current)))
      continue;
    const element = current as FakeElement;
    elements.push(element,);
    stack.push(...element.children,);
  }
  return elements;
}

/**
 Collects every text value in a recorded shadow tree.

 @param shadow - shadow root view holding the rendered children

 @returns non-empty text values in tree order

 @example
 ```ts
 const texts = textsUnder(shadow);
 ```
 */
function textsUnder(shadow: ReturnType<typeof createFakeShadow>,): string[] {
  const texts: string[] = [];
  for (const element of elementsUnder(shadow,)) {
    if (element.textContent.length > 0)
      texts.push(element.textContent,);
  }
  return texts;
}

using page = installFakePage();
await import('../../../dist/final/node/taskDetail.mjs');

/**
 Constructs the registered task-detail element.
 */
function createDetail(): TaskDetailInstance {
  const constructor = page.definitions.get('task-detail',);
  if (constructor === undefined)
    throw new Error('task-detail did not register its element',);
  return new constructor() as TaskDetailInstance;
}

/**
 Fixed task row shared by the component tests.
 */
const baseTask: Task = {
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
  name: 'task-detail',
  children: [
    it({
      name: 'dispatches one action event after repeated configure calls',
      fn: async function oneClickListener(): Promise<void> {
        const detail = createDetail();
        const data = {
          task: baseTask,
          blockerSummaries: [],
        };
        detail.configure(data,);
        detail.configure(data,);
        const target = new FakeClickElement();
        target.dataset.action = 'save';
        detail.shadowRoot.dispatchClick(target,);
        expect(detail.events,).toHaveLength(1,);
        expect(detail.events[0]?.detail,).toEqual({
          action: 'save',
          title: 'Write report',
          description: '',
        },);
      },
    },),
    it({
      name: 'leaves Complete enabled when every listed blocker is done',
      fn: async function doneBlockersAllowCompletion(): Promise<void> {
        const detail = createDetail();
        detail.configure({
          task: { ...baseTask, blockedBy: ['blocker-1',], },
          blockerSummaries: [{
            id: 'blocker-1',
            title: 'Finished blocker',
            status: 'done',
          },],
        },);
        expect(buttonForAction(detail.shadowRoot, 'complete',).attributes.has('disabled',),).toBe(false,);
      },
    },),
    it({
      name: 'disables Complete while a blocker is unresolved',
      fn: async function unresolvedBlockerDisablesCompletion(): Promise<void> {
        const detail = createDetail();
        detail.configure({
          task: { ...baseTask, blockedBy: ['blocker-1',], },
          blockerSummaries: [{
            id: 'blocker-1',
            title: 'Open blocker',
            status: 'in_progress',
          },],
        },);
        expect(buttonForAction(detail.shadowRoot, 'complete',).attributes.has('disabled',),).toBe(true,);
      },
    },),
    it({
      name: 'leaves Complete enabled when the task has no blockers',
      fn: async function noBlockersAllowCompletion(): Promise<void> {
        const detail = createDetail();
        detail.configure({
          task: baseTask,
          blockerSummaries: [],
        },);
        expect(buttonForAction(detail.shadowRoot, 'complete',).attributes.has('disabled',),).toBe(false,);
      },
    },),
    it({
      name: 'renders no enabled Attach file or Take photo action with no handler',
      fn: async function noUnhandledAttachmentActions(): Promise<void> {
        const detail = createDetail();
        detail.configure({
          task: baseTask,
          blockerSummaries: [],
        },);
        const actions = elementsUnder(detail.shadowRoot,)
          .map(function actionOf(element,) {
            return element.attributes.get('data-action',);
          },)
          .filter(function hasAction(action,) {
            return action !== undefined;
          },);
        expect(actions,).not.toContain('attach',);
        expect(actions,).not.toContain('photo',);
        const texts = textsUnder(detail.shadowRoot,);
        expect(texts,).not.toContain('Attach file',);
        expect(texts,).not.toContain('Take photo',);
      },
    },),
    it({
      name: 'renders each blocker title and status',
      fn: async function blockerSummariesRendered(): Promise<void> {
        const detail = createDetail();
        detail.configure({
          task: { ...baseTask, blockedBy: ['blocker-1',], },
          blockerSummaries: [{
            id: 'blocker-1',
            title: 'Open blocker',
            status: 'in_progress',
          },],
        },);
        const texts = textsUnder(detail.shadowRoot,)
          .join(' ',);
        expect(texts,).toContain('Open blocker');
        expect(texts,).toContain('in_progress');
      },
    },),
    it({
      name: 'renders every reminder instead of only the first',
      fn: async function everyReminderRendered(): Promise<void> {
        const detail = createDetail();
        const firstReminder = '2027-01-14T09:00:00.000Z';
        const secondReminder = '2027-01-15T17:00:00.000Z';
        detail.configure({
          task: {
            ...baseTask,
            reminders: [firstReminder, secondReminder,],
          },
          blockerSummaries: [],
        },);
        const texts = textsUnder(detail.shadowRoot,)
          .join(' ',);
        expect(texts,).toContain(firstReminder);
        expect(texts,).toContain(secondReminder);
      },
    },),
  ],
},);
