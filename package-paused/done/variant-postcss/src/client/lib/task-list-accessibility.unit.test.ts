/**
 Task list items and the task card open control must be usable from the keyboard.

 Every direct child of a task-list `<ul>` is an `<li>`, blocked tasks nest
 inside the owning list item, and the primary open action is a native button
 with an accessible name that Enter and Space activate. Completion stays a
 separate control. The elements come from the built package index; a document
 stand-in records the tree and its click listeners, and models a button's
 native Enter and Space activation so the red/green boundary is the control's
 tag rather than browser event dispatch (real browser activation is checked
 separately).

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import type { Task, } from '../../../dist/final/node/index.mjs';

const {
  buildTaskListItems,
  createTaskListItem,
  renderTaskCardContent,
} = await import('../../../dist/final/node/index.mjs');

/**
 Fixture creation and update timestamps for the sample tasks.
 */
const SAMPLE_TIMESTAMP = '2026-01-01T00:00:00.000Z';

/**
 ID of the unblocked sample task.
 */
const BLOCKER_TASK_ID = 'task-blocker';

/**
 ID of the sample task blocked by {@link BLOCKER_TASK_ID}.
 */
const BLOCKED_TASK_ID = 'task-blocked';

//region Document stand-in

/**
 Event the stand-in passes to click listeners.
 */
type FakeEvent = {
  /**
   Stops the click from reaching ancestor listeners.
   */
  readonly stopPropagation: () => void;
};

/**
 Listener stored by {@link FakeElement.addEventListener}.
 */
type FakeListener = (event: FakeEvent,) => void;

/**
 Element stand-in carrying the members the builders and renderer write.
 */
type FakeElement = {
  /**
   Uppercase tag name, as a real HTML element reports it.
   */
  readonly tagName: string;
  /**
   Space-separated class names.
   */
  className: string;
  /**
   Text content set by the builders.
   */
  textContent: string;
  /**
   Markup set by the builders.
   */
  innerHTML: string;
  /**
   Inline styles the builders set.
   */
  readonly style: Record<string, string>;
  /**
   Attributes recorded through `setAttribute` or written for the fixture.
   */
  readonly attributes: Map<string, string>;
  /**
   Children in append order.
   */
  readonly children: FakeElement[];
  /**
   Click listeners registered on this element.
   */
  readonly listeners: Map<string, FakeListener[]>;
  /**
   Records one attribute.
   */
  readonly setAttribute: (name: string, value: string,) => void;
  /**
   Reads one attribute, or the empty string when absent.
   */
  readonly getAttribute: (name: string,) => string;
  /**
   Records one click listener.
   */
  readonly addEventListener: (type: string, listener: FakeListener,) => void;
  /**
   Appends children in call order.
   */
  readonly append: (...added: readonly FakeElement[]) => number;
  /**
   Dispatches a click to this element's own listeners.
   */
  readonly click: () => void;
};

/**
 Builds one element stand-in.

 @param tagName - tag the builder asked for

 @returns element with empty text, attributes, and children

 @example
 ```ts
 const element = fakeElement('li');
 ```
 */
function fakeElement(tagName: string,): FakeElement {
  /**
   Click listeners by event type; only `click` is registered by these tests.
   */
  const listeners = new Map<string, FakeListener[]>();
  /**
   Child list shared by the element and its bound `append`.
   */
  const children: FakeElement[] = [];
  /**
   Element stand-in handed back to the builder.
   */
  const element: FakeElement = {
    tagName: tagName.toUpperCase(),
    className: '',
    textContent: '',
    innerHTML: '',
    style: {},
    attributes: new Map(),
    children,
    listeners,
    setAttribute(name: string, value: string,): void {
      element.attributes.set(name, value,);
    },
    getAttribute(name: string,): string {
      return element.attributes.get(name,)
        ?? '';
    },
    addEventListener(type: string, listener: FakeListener,): void {
      const existing = listeners.get(type,)
        ?? [];
      existing.push(listener,);
      listeners.set(type, existing,);
    },
    append: Array.prototype.push.bind(children,),
    click(): void {
      const event: FakeEvent = {
        stopPropagation(): void {
          // Bubbling is not modelled; the card controls register no row listener.
        },
      };
      for (const listener of listeners.get('click',)
        ?? [])
        listener(event,);
    },
  };
  return element;
}

/**
 Installs a document stand-in so `hDom` reaches {@link fakeElement}.

 @returns elements created from now on and a disposal restoring the previous global

 @example
 ```ts
 using page = installDocumentStandIn();
 ```
 */
function installDocumentStandIn() {
  const created: FakeElement[] = [];
  const originalDocument = Reflect.get(globalThis, 'document',);
  Reflect.set(globalThis, 'document', {
    createElement(tagName: string,): FakeElement {
      const element = fakeElement(tagName,);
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

/**
 Shadow root stand-in recording what the card renderer replaces its children with.

 @returns container the renderer writes into and the shadow root view

 @example
 ```ts
 const shadow = createShadowRoot();
 ```
 */
function createShadowRoot() {
  const root = fakeElement('div',);
  const shadow = {
    replaceChildren(first: FakeElement, second: FakeElement, third: FakeElement,): void {
      root.children.splice(
        0,
        root.children.length,
        first,
        second,
        third,
      );
    },
  };
  return {
    root,
    shadow: shadow as unknown as ShadowRoot,
  };
}

//endregion Document stand-in

//region Reading the rendered tree

/**
 Reads a built element through its stand-in shape.

 @param node - element created by the document stand-in

 @returns the same object as {@link FakeElement}

 @example
 ```ts
 const element = fakeOf(list);
 ```
 */
function fakeOf(node: unknown,): FakeElement {
  return node as FakeElement;
}

/**
 Collects every descendant element, including `root`, in document order.

 @param root - element to walk

 @returns every element in the subtree

 @example
 ```ts
 const all = descendantsOf(list);
 ```
 */
function descendantsOf(root: FakeElement,): FakeElement[] {
  const found: FakeElement[] = [root,];
  for (const child of root.children)
    found.push(...descendantsOf(child,),);
  return found;
}

/**
 Collects focusable elements in document order, the order Tab reaches them.

 @param root - element to walk

 @returns native buttons and linked anchors in document order

 @example
 ```ts
 const order = focusableUnder(card);
 ```
 */
function focusableUnder(root: FakeElement,): FakeElement[] {
  return descendantsOf(root,)
    .filter(function isFocusable(element,) {
      if (element.tagName === 'BUTTON')
        return true;
      return (element.tagName === 'A') && element.attributes.has('href',);
    },);
}

/**
 Reads the accessible name a control carries: its text, else its aria-label, else its title.

 @param element - control to read

 @returns name a person hears for the control

 @example
 ```ts
 const name = accessibleNameOf(titleButton);
 ```
 */
function accessibleNameOf(element: FakeElement,): string {
  if (element.textContent.length > 0)
    return element.textContent;
  const ariaLabel = element.getAttribute('aria-label',);
  if (ariaLabel.length > 0)
    return ariaLabel;
  return element.getAttribute('title',);
}

/**
 Activates a control the way a native button responds to Enter and Space.
 A span or other non-button element ignores both keys.

 @param element - control that received the key

 @param key - key name, such as `Enter` or a single space

 @example
 ```ts
 pressKey(titleButton, 'Enter');
 ```
 */
function pressKey(element: FakeElement, key: string,): void {
  const activates = (element.tagName === 'BUTTON')
    && ((key === 'Enter') || (key === ' '));
  if (activates)
    element.click();
}

//endregion Reading the rendered tree

//region Sample tasks

/**
 Builds a task fixture with values the card renderer reads.

 @param id - task ID

 @param title - visible task title

 @returns task with empty metadata lists

 @example
 ```ts
 const task = makeTask(BLOCKER_TASK_ID, 'Prepare presentation');
 ```
 */
function makeTask(id: string, title: string,): Task {
  return {
    id,
    title,
    tags: [],
    locations: [],
    reminders: [],
    blockedBy: [],
    trackedTime: 0,
    status: 'inbox',
    source: 'local',
    createdAt: SAMPLE_TIMESTAMP,
    updatedAt: SAMPLE_TIMESTAMP,
  };
}

//endregion Sample tasks

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: 'task list semantics',
      children: [
        it({
          name: 'wraps every card in a list item and nests blocked tasks inside the owning item',
          fn: async function runListSemantics() {
            using page = installDocumentStandIn();
            const blocker = makeTask(BLOCKER_TASK_ID, 'Prepare presentation',);
            const blocked = makeTask(BLOCKED_TASK_ID, 'Buy printer ink',);
            const list = fakeOf(buildTaskListItems({
              tasks: [blocker,],
              blockedTasksByBlocker: {
                [BLOCKER_TASK_ID]: [{
                  blockerId: BLOCKER_TASK_ID,
                  task: blocked,
                },],
              },
              onOpen(): void {
                // Opening is exercised by the card control tests below.
              },
              async onToggleComplete(): Promise<void> {
                // Completing is exercised by the card control tests below.
              },
              createCard({ task, }) {
                const card = document.createElement('task-card',);
                card.setAttribute('task-id', task.id,);
                return card;
              },
            },),);

            const singleItem = createTaskListItem(document.createElement('task-card',),);
            expect(fakeOf(singleItem,).tagName,).toBe('LI',);
            expect(list.tagName,).toBe('UL',);
            expect(list.children.map(function tagOf(child,) {
              return child.tagName;
            },),).toEqual(['LI',],);

            const [owningItem,] = list.children;
            if (owningItem === undefined)
              throw new Error('task list item missing',);
            expect(owningItem.children[0]?.attributes.get('task-id',),).toBe(BLOCKER_TASK_ID,);
            const [, childrenWrapper,] = owningItem.children;
            expect(childrenWrapper?.tagName,).toBe('DIV',);
            expect(childrenWrapper?.className,).toBe('task-children',);
            const nestedList = childrenWrapper?.children[0];
            expect(nestedList?.tagName,).toBe('UL',);
            expect(nestedList?.children.map(function tagOf(child,) {
              return child.tagName;
            },),).toEqual(['LI',],);
            expect(nestedList?.children[0]?.children[0]?.attributes.get('task-id',),).toBe(BLOCKED_TASK_ID,);

            const nonListItems = descendantsOf(list,)
              .filter(function isTaskList(element,) {
                return element.tagName === 'UL';
              },)
              .flatMap(function directChildren(element,) {
                return element.children;
              },)
              .filter(function isNotListItem(child,) {
                return child.tagName !== 'LI';
              },);
            expect(nonListItems,).toEqual([],);
            expect(page.created.length,).toBeGreaterThan(0,);
          },
        },),
      ],
    },),
    describe({
      name: 'task card controls',
      children: [
        it({
          name: 'orders a focused checkbox and a named open button for Tab order',
          fn: async function runTabOrder() {
            using page = installDocumentStandIn();
            const task = makeTask(BLOCKER_TASK_ID, 'Prepare presentation',);
            const shadow = createShadowRoot();
            renderTaskCardContent({
              shadow: shadow.shadow,
              styles: '',
              task,
              options: {
                onOpen(): void {
                  // Activation is exercised by the keyboard and pointer tests below.
                },
              },
            },);
            const row = descendantsOf(shadow.root,)
              .find(function isRow(element,) {
                return element.className === 'row';
              },);
            expect(row?.tagName,).toBe('DIV',);
            const focusable = focusableUnder(shadow.root,);
            expect(focusable.map(function describeControl(element,) {
              return {
                tag: element.tagName,
                className: element.className,
                name: accessibleNameOf(element,),
                type: element.getAttribute('type',),
              };
            },),).toEqual([
              {
                tag: 'BUTTON',
                className: 'checkbox',
                name: 'Complete task',
                type: 'button',
              },
              {
                tag: 'BUTTON',
                className: 'title',
                name: task.title,
                type: 'button',
              },
            ],);
            expect(page.created.length,).toBeGreaterThan(0,);
          },
        },),
        it({
          name: 'opens on Enter and Space from the title button and completes without opening',
          fn: async function runKeyboardAndPointer() {
            using page = installDocumentStandIn();
            const task = makeTask(BLOCKER_TASK_ID, 'Prepare presentation',);
            const opened: string[] = [];
            const completed: string[] = [];
            const shadow = createShadowRoot();
            renderTaskCardContent({
              shadow: shadow.shadow,
              styles: '',
              task,
              options: {
                onOpen(id: string,): void {
                  opened.push(id,);
                },
                async onToggleComplete(id: string,): Promise<void> {
                  completed.push(id,);
                },
              },
            },);
            const controls = focusableUnder(shadow.root,);
            const openButton = controls.find(function isOpenControl(element,) {
              return element.className === 'title';
            },);
            const checkbox = controls.find(function isCheckbox(element,) {
              return element.className === 'checkbox';
            },);
            if ((openButton === undefined) || (checkbox === undefined))
              throw new Error('task card controls missing',);

            openButton.click();
            expect(opened,).toEqual([BLOCKER_TASK_ID,],);
            pressKey(openButton, 'Enter',);
            pressKey(openButton, ' ',);
            expect(opened,).toEqual([BLOCKER_TASK_ID, BLOCKER_TASK_ID, BLOCKER_TASK_ID,],);
            checkbox.click();
            expect(completed,).toEqual([BLOCKER_TASK_ID,],);
            expect(opened,).toEqual([BLOCKER_TASK_ID, BLOCKER_TASK_ID, BLOCKER_TASK_ID,],);
            expect(page.created.length,).toBeGreaterThan(0,);
          },
        },),
      ],
    },),
  ],
},);
