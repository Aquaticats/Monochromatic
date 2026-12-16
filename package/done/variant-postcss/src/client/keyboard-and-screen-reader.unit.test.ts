/**
 Components and inputs the keyboard and screen reader must reach.

 Toggle switches expose switch semantics and keyboard activation, focus
 dropdown options are native buttons that mark the selected preset, toasts
 announce through a live region, search chips and text inputs keep a visible
 focus indicator, and every input carries an accessible name instead of
 relying on placeholder text. The built component chunks run against a DOM
 stand-in that records attributes, listeners, and emitted events.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import type { Task, } from '../../dist/final/node/index.mjs';

//region DOM stand-in

/**
 Event passed to a listener recorded by the stand-in.
 */
type FakeEvent = {
  key: string;
  newState?: string;
  target?: unknown;
  stopPropagation: () => void;
  preventDefault: () => void;
};

/**
 Listener recorded by the stand-in.
 */
type FakeListener = (event: FakeEvent) => void;

/**
 Element created through the stand-in document.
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
  readonly listeners: Map<string, FakeListener[]>;
  popoverOpen: boolean;
  setAttribute: (name: string, value: string) => void;
  getAttribute: (name: string) => string;
  hasAttribute: (name: string) => boolean;
  removeAttribute: (name: string) => void;
  addEventListener: (type: string, listener: FakeListener) => void;
  removeEventListener: (type: string, listener: FakeListener) => void;
  append: (...added: FakeElement[]) => void;
  matches: (selector: string) => boolean;
  togglePopover: () => void;
  hidePopover: () => void;
  click: () => void;
  focus: () => void;
  remove: () => void;
};

/**
 Stand-in focus tracker recording the last element whose `focus()` ran.
 */
const focusTracker: { current?: FakeElement; } = {};

/**
 Event recorded by the custom element stand-in's `dispatchEvent`.
 */
type RecordedEvent = {
  readonly type: string;
  readonly detail?: unknown;
};

/**
 Builds one element stand-in.

 @param tagName - tag name the DOM factory asked for

 @returns element stand-in with empty text, attributes, and children

 @example
 ```ts
 const style = fakeElement('style');
 ```
 */
function fakeElement(tagName: string): FakeElement {
  const attributes = new Map<string, string>();
  const children: FakeElement[] = [];
  const listeners = new Map<string, FakeListener[]>();
  const element: FakeElement = {
    tagName: tagName.toUpperCase(),
    className: '',
    textContent: '',
    innerHTML: '',
    style: {},
    dataset: {},
    attributes,
    children,
    listeners,
    popoverOpen: false,
    setAttribute(name: string, value: string): void {
      attributes.set(name, value);
      if (name === 'data-preset')
        element.dataset.preset = value;
    },
    getAttribute(name: string): string {
      return attributes.get(name) ?? '';
    },
    hasAttribute(name: string): boolean {
      return attributes.has(name);
    },
    removeAttribute(name: string): void {
      attributes.delete(name);
      if (name === 'data-preset')
        delete element.dataset.preset;
    },
    addEventListener(type: string, listener: FakeListener): void {
      const existing = listeners.get(type) ?? [];
      existing.push(listener);
      listeners.set(type, existing);
    },
    removeEventListener(type: string, listener: FakeListener): void {
      const existing = listeners.get(type) ?? [];
      listeners.set(type, existing.filter((entry) => entry !== listener));
    },
    append: (...added: FakeElement[]): void => {
      children.push(...added);
    },
    matches(selector: string): boolean {
      return (selector === ':popover-open') && element.popoverOpen;
    },
    togglePopover(): void {
      element.popoverOpen = !element.popoverOpen;
      invokeListeners(
        element,
        'toggle',
        fakeEvent('', element.popoverOpen ? 'open' : 'closed'),
      );
    },
    hidePopover(): void {
      element.popoverOpen = false;
      invokeListeners(element, 'toggle', fakeEvent('', 'closed',),);
    },
    click(): void {
      invokeListeners(element, 'click', fakeEvent());
    },
    focus(): void {
      focusTracker.current = element;
    },
    remove(): void {
      // The stand-in has no parent to detach from; clearing the timer is enough for toast tests.
    },
  };
  return element;
}

/**
 Builds an event stand-in.

 @param key - key name for keyboard listeners

 @param newState - popover state carried by a `toggle` event

 @returns event recording whether the component cancelled it

 @example
 ```ts
 const event = fakeEvent(' ');
 ```
 */
function fakeEvent(
  key = '',
  newState?: string,
): FakeEvent & { cancelled: boolean; stopped: boolean } {
  const event = {
    key,
    ...(newState === undefined ? {} : { newState, }),
    cancelled: false,
    stopped: false,
    stopPropagation(): void {
      event.stopped = true;
    },
    preventDefault(): void {
      event.cancelled = true;
    },
  };
  return event;
}

/**
 Invokes every listener registered for one event type on an element stand-in.

 @param element - element whose listeners run

 @param type - event type to dispatch

 @param event - event passed to each listener

 @example
 ```ts
 invokeListeners(optionButton, 'click', fakeEvent());
 ```
 */
function invokeListeners(
  element: FakeElement,
  type: string,
  event: FakeEvent,
): void {
  for (const listener of element.listeners.get(type) ?? [])
    listener(event);
}

/**
 Base-class stand-in type for custom elements, installing the attributes,
 shadow root, listeners, and event log the components use.
 */
type FakeDomElementInstance = {
  attributes: Map<string, string>;
  shadowChildren: FakeElement[];
  listeners: Map<string, FakeListener[]>;
  events: RecordedEvent[];
  shadowListeners: Map<string, FakeListener[]>;
  removed: boolean;
  attachShadow: () => {
    readonly replaceChildren: (...children: FakeElement[]) => void;
    readonly addEventListener: (type: string, listener: FakeListener) => void;
  };
  getAttribute: (name: string) => string;
  setAttribute: (name: string, value: string) => void;
  removeAttribute: (name: string) => void;
  hasAttribute: (name: string) => boolean;
  addEventListener: (type: string, listener: FakeListener) => void;
  removeEventListener: (type: string, listener: FakeListener) => void;
  dispatchEvent: (event: { type: string; detail?: unknown }) => boolean;
  click: () => void;
  remove: () => void;
};

/**
 Calls `attributeChangedCallback` when the constructor observes the attribute.

 @param instance - custom element stand-in whose attribute changed

 @param name - changed attribute name

 @param oldValue - previous value, or the empty string when absent

 @param newValue - new value, or the empty string when removed
 */
function notifyAttributeChanged(
  instance: FakeDomElementInstance,
  name: string,
  oldValue: string,
  newValue: string,
): void {
  const observed: unknown = Reflect.get(instance.constructor, 'observedAttributes');
  if (!Array.isArray(observed))
    return;
  if (!observed.includes(name))
    return;
  const callback: unknown = Reflect.get(instance, 'attributeChangedCallback');
  if ((typeof callback) === 'function')
    Reflect.apply(callback, instance, [name, oldValue, newValue]);
}

/**
 Constructor stand-in for the DOM base class the custom elements extend.

 Installs its state and helpers on the subclass instance so the subclass's own
 prototype methods, such as `connectedCallback`, stay reachable.
 */
function FakeDomElement(this: FakeDomElementInstance): void {
  const attributes = new Map<string, string>();
  const shadowChildren: FakeElement[] = [];
  const listeners = new Map<string, FakeListener[]>();
  const events: RecordedEvent[] = [];
  const shadowListeners = new Map<string, FakeListener[]>();
  const instance = this;
  this.attributes = attributes;
  this.shadowChildren = shadowChildren;
  this.listeners = listeners;
  this.events = events;
  this.shadowListeners = shadowListeners;
  this.removed = false;
  this.attachShadow = () => ({
    replaceChildren: (...children: FakeElement[]): void => {
      shadowChildren.splice(0, shadowChildren.length, ...children);
    },
    addEventListener: (type: string, listener: FakeListener): void => {
      const existing = shadowListeners.get(type) ?? [];
      existing.push(listener);
      shadowListeners.set(type, existing);
    },
  });
  this.getAttribute = (name: string): string => attributes.get(name) ?? '';
  this.setAttribute = (name: string, value: string): void => {
    const oldValue = attributes.get(name) ?? '';
    attributes.set(name, value);
    notifyAttributeChanged(instance, name, oldValue, value);
  };
  this.removeAttribute = (name: string): void => {
    const oldValue = attributes.get(name) ?? '';
    attributes.delete(name);
    notifyAttributeChanged(instance, name, oldValue, '');
  };
  this.hasAttribute = (name: string): boolean => attributes.has(name);
  this.addEventListener = (type: string, listener: FakeListener): void => {
    const existing = listeners.get(type) ?? [];
    existing.push(listener);
    listeners.set(type, existing);
  };
  this.removeEventListener = (type: string, listener: FakeListener): void => {
    const existing = listeners.get(type) ?? [];
    listeners.set(type, existing.filter((entry) => entry !== listener));
  };
  this.dispatchEvent = (event: { type: string; detail?: unknown }): boolean => {
    events.push(event);
    return true;
  };
  this.click = (): void => {
    for (const listener of listeners.get('click') ?? [])
      listener(fakeEvent());
  };
  this.remove = (): void => {
    instance.removed = true;
  };
}

/**
 Builder for a custom element constructor registered by a built chunk.
 */
type ElementConstructor = new () => FakeDomElementInstance;

/**
 Installs the browser globals the component modules need before they load.

 @returns registered custom element constructors and a disposal restoring the previous globals

 @example
 ```ts
 using page = installFakePage();
 ```
 */
function installFakePage() {
  const originalDocument = Reflect.get(globalThis, 'document');
  const originalHTMLElement = Reflect.get(globalThis, 'HTMLElement');
  const originalCustomElements = Reflect.get(globalThis, 'customElements');
  const definitions = new Map<string, ElementConstructor>();

  Reflect.set(globalThis, 'HTMLElement', FakeDomElement);
  Reflect.set(globalThis, 'customElements', {
    define(name: string, constructor: ElementConstructor): void {
      definitions.set(name, constructor);
    },
  });
  Reflect.set(globalThis, 'document', {
    createElement(tagName: string): FakeElement {
      return fakeElement(tagName);
    },
    body: fakeElement('body'),
    querySelector(): null {
      return null;
    },
  });

  return {
    definitions,
    [Symbol.dispose](): void {
      Reflect.set(globalThis, 'document', originalDocument);
      Reflect.set(globalThis, 'HTMLElement', originalHTMLElement);
      Reflect.set(globalThis, 'customElements', originalCustomElements);
    },
  };
}

/**
 Returns the registered constructor for a custom element name.

 @param definitions - registered constructors

 @param name - custom element tag name

 @returns the constructor

 @example
 ```ts
 const ToggleSwitch = registeredConstructor(page.definitions, 'toggle-switch');
 ```
 */
function registeredConstructor(
  definitions: ReadonlyMap<string, ElementConstructor>,
  name: string,
): ElementConstructor {
  const constructor = definitions.get(name);
  if (constructor === undefined)
    throw new Error(`${name} did not register its element`);
  return constructor;
}

/**
 Reads the stylesheet text rendered into a component's shadow root.

 @param element - rendered component

 @returns concatenated style text, or the empty string when none rendered

 @example
 ```ts
 const styles = styleTextOf(toggle);
 ```
 */
function styleTextOf(element: FakeDomElementInstance): string {
  return element.shadowChildren
    .filter((child) => child.tagName === 'STYLE')
    .map((child) => child.textContent)
    .join('');
}

/**
 Finds the first shadow child whose tag name matches.

 @param element - rendered component

 @param tagName - uppercase tag name to match

 @returns matching child, or undefined when none rendered

 @example
 ```ts
 const menu = shadowChildByTag(focusDropdown, 'UL');
 ```
 */
function shadowChildByTag(
  element: FakeDomElementInstance,
  tagName: string,
): FakeElement {
  const found = element.shadowChildren.find((child) => child.tagName === tagName);
  if (found === undefined)
    throw new Error(`Expected a ${tagName} shadow child`);
  return found;
}

/**
 Compacts stylesheet text so whitespace does not affect rule checks.

 @param css - stylesheet text

 @returns stylesheet text with all whitespace removed

 @example
 ```ts
 const compact = compactCss(searchStyles);
 ```
 */
function compactCss(css: string): string {
  return css
    .replaceAll(' ', '')
    .replaceAll('\n', '')
    .replaceAll('\t', '')
    .replaceAll('\r', '');
}

/**
 Index `matchingBraceEnd` returns when no matching closing brace exists.
 */
const BRACE_NOT_FOUND = -1;

/**
 Finds the closing brace of the block opened at `open`, ignoring nested blocks.

 @param compact - whitespace-free stylesheet text

 @param open - index of the opening brace

 @returns index of the matching closing brace, or {@link BRACE_NOT_FOUND}

 @example
 ```ts
 const end = matchingBraceEnd('.a{color:red}', 2);
 ```
 */
function matchingBraceEnd(compact: string, open: number): number {
  const result = Array.from(compact.slice(open)).reduce(
    (state, character, offset) => {
      if (state.end !== BRACE_NOT_FOUND)
        return state;
      if (character === '{')
        return { depth: state.depth + 1, end: BRACE_NOT_FOUND };
      if (character === '}') {
        const depth = state.depth - 1;
        return depth === 0
          ? { depth, end: open + offset }
          : { depth, end: BRACE_NOT_FOUND };
      }
      return state;
    },
    { depth: 0, end: BRACE_NOT_FOUND },
  );
  return result.end;
}

/**
 Reads the body of the first rule whose selector is `selector`, nested blocks included.

 @param css - stylesheet text

 @param selector - selector text, for example `.title-input` or `&:focus-visible`

 @returns compact body between the rule's braces, or the empty string when no rule matches

 @example
 ```ts
 const body = ruleBody(TASK_DETAIL_STYLES, '.title-input');
 ```
 */
function ruleBody(css: string, selector: string): string {
  const compact = compactCss(css);
  const needle = `${selector}{`;
  const start = compact.indexOf(needle);
  if (start === BRACE_NOT_FOUND)
    return '';
  const open = (start + needle.length) - 1;
  const end = matchingBraceEnd(compact, open);
  if (end === BRACE_NOT_FOUND)
    return '';
  return compact.slice(open + 1, end);
}

//endregion DOM stand-in

using page = installFakePage();
await import('../../dist/final/node/settingGroup.mjs');
await import('../../dist/final/node/focusDropdown.mjs');
await import('../../dist/final/node/toastMessage.mjs');
await import('../../dist/final/node/searchBar.mjs');
const {
  renderTaskDetail,
  searchStyles,
  TASK_DETAIL_STYLES,
} = await import('../../dist/final/node/index.mjs');

/**
 Task fixture rendered by the task detail builder.
 */
const SAMPLE_TASK: Task = {
  id: 'task-accessibility',
  title: 'Plan the garden beds',
  description: 'Pick tomatoes and basil',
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
  name: '',
  concurrency: 1,
  children: [
    //region Search chips
    describe({
      name: 'search tag chips',
      children: [
        it({
          name: 'keeps a visible focus indicator on the chip rule',
          fn: async () => {
            const compact = compactCss(searchStyles);
            expect(compact).toContain('.tag-chip{');
            const focusIndex = compact.indexOf(':focus-visible');
            expect(focusIndex).toBeGreaterThan(-1);
            expect(compact.slice(focusIndex)).toContain('outline-style:solid');
          },
        }),
      ],
    }),
    //endregion Search chips

    //region Inputs
    describe({
      name: 'search and task detail inputs',
      children: [
        it({
          name: 'names the search input and keeps a visible focus indicator',
          fn: async () => {
            const SearchBar = registeredConstructor(page.definitions, 'search-bar');
            const element = new SearchBar();
            (element as unknown as { connectedCallback: () => void }).connectedCallback();

            const input = shadowChildByTag(element, 'INPUT');
            expect(input.attributes.get('aria-label')).toBe('Search titles and tags');
            expect(input.attributes.get('placeholder')).toBe('Search titles, tags, ...');

            const styles = styleTextOf(element);
            const focusBody = ruleBody(styles, 'input:focus-visible');
            expect(focusBody).not.toBe('');
            expect(focusBody).toContain('outline-style:solid');
          },
        }),
        it({
          name: 'names the title and description inputs and keeps a visible title focus indicator',
          fn: async () => {
            const rendered: FakeElement[] = [];
            const shadow = {
              replaceChildren: (...children: FakeElement[]): void => {
                rendered.splice(0, rendered.length, ...children);
              },
              addEventListener: (): void => {
                // Action clicks are not under test here.
              },
            };
            const { titleInput, descInput } = renderTaskDetail({
              shadow: shadow as unknown as ShadowRoot,
              task: SAMPLE_TASK,
              mode: 'edit',
              hasUnresolvedBlockers: false,
            });
            const title = titleInput as unknown as FakeElement;
            const description = descInput as unknown as FakeElement;
            expect(title.attributes.get('aria-label')).toBe('Task title');
            expect(description.attributes.get('aria-label')).toBe('Task description');
            expect(description.attributes.get('placeholder')).toBe('Description');

            const focusBody = ruleBody(TASK_DETAIL_STYLES, '.title-input:focus-visible');
            expect(focusBody).not.toBe('');
            expect(focusBody).toContain('outline-style:solid');
          },
        }),
      ],
    }),
    //endregion Inputs

    //region Setting group
    describe({
      name: 'setting group toggle',
      children: [
        it({
          name: 'gives the rendered toggle the label as its accessible name',
          fn: async () => {
            const SettingGroup = registeredConstructor(page.definitions, 'setting-group');
            const element = new SettingGroup();
            element.setAttribute('label', 'Dark theme');
            element.setAttribute('description', 'Unlock the dark side.');
            (element as unknown as { connectedCallback: () => void }).connectedCallback();

            const header = element.shadowChildren.find((child) => child.className === 'header');
            const toggle = header?.children.find((child) => child.tagName === 'TOGGLE-SWITCH');
            expect(toggle?.attributes.get('aria-label')).toBe('Dark theme');
          },
        }),
      ],
    }),
    //endregion Setting group

    //region Toggle switch
    describe({
      name: 'toggle switch',
      children: [
        it({
          name: 'exposes switch semantics, a focus ring, and Enter or Space activation',
          fn: async () => {
            const ToggleSwitch = registeredConstructor(page.definitions, 'toggle-switch');
            const element = new ToggleSwitch();
            element.setAttribute('on', '');
            (element as unknown as { connectedCallback: () => void }).connectedCallback();

            expect(element.attributes.get('role')).toBe('switch');
            expect(element.attributes.get('tabindex')).toBe('0');
            expect(element.attributes.get('aria-checked')).toBe('true');
            const baseStyles = styleTextOf(element);
            expect(ruleBody(baseStyles, ':host(:focus-visible)')).toContain('outline-style:solid');

            const keydownListeners = element.listeners.get('keydown') ?? [];
            expect(keydownListeners.length).toBeGreaterThan(0);
            const spaceEvent = fakeEvent(' ');
            for (const listener of keydownListeners)
              listener(spaceEvent);
            expect(spaceEvent.cancelled).toBe(true);
            expect(element.attributes.get('aria-checked')).toBe('false');
            expect(element.events.at(-1)?.type).toBe('change');
            expect(element.events.at(-1)?.detail).toEqual({ on: false });

            const enterEvent = fakeEvent('Enter');
            for (const listener of keydownListeners)
              listener(enterEvent);
            expect(enterEvent.cancelled).toBe(true);
            expect(element.attributes.get('aria-checked')).toBe('true');

            const thumb = shadowChildByTag(element, 'DIV').children.find((child) => child.className.startsWith('thumb'));
            expect(thumb?.textContent).toBe('\u2713');

            element.click();
            expect(element.attributes.get('aria-checked')).toBe('false');
            (element as unknown as { disconnectedCallback: () => void }).disconnectedCallback();
            expect(element.listeners.get('click')?.length ?? 0).toBe(0);
            expect(element.listeners.get('keydown')?.length ?? 0).toBe(0);
          },
        }),
      ],
    }),
    //endregion Toggle switch

    //region Focus dropdown
    describe({
      name: 'focus dropdown',
      children: [
        it({
          name: 'renders option buttons with a selected marker and keyboard-reachable focus style',
          fn: async () => {
            const FocusDropdown = registeredConstructor(page.definitions, 'focus-dropdown');
            const element = new FocusDropdown();
            element.setAttribute('value', 'Quick wins only');
            (element as unknown as { connectedCallback: () => void }).connectedCallback();

            const menu = shadowChildByTag(element, 'UL');
            const trigger = shadowChildByTag(element, 'BUTTON');
            expect(trigger.attributes.get('aria-haspopup')).toBe('true');
            expect(trigger.attributes.get('aria-expanded')).toBe('false');
            const listItems = menu.children;
            expect(listItems).toHaveLength(3);
            const options = listItems.map((item) => item.children[0]);
            expect(options.map((option) => option?.tagName)).toEqual(['BUTTON', 'BUTTON', 'BUTTON']);
            expect(options.map((option) => option?.textContent)).toEqual([
              'Adulting tasks first',
              'Quick wins only',
              'Deep work focus',
            ]);
            expect(options[0]?.attributes.has('aria-current')).toBe(false);
            expect(options[1]?.attributes.get('aria-current')).toBe('true');
            expect(options[2]?.attributes.has('aria-current')).toBe(false);

            const styles = styleTextOf(element);
            expect(ruleBody(styles, '.menu').split(';')).toContain('color:var(--fg)');
            expect(ruleBody(styles, '.option:focus-visible')).toContain('outline-style:solid');
            expect(ruleBody(styles, '.option[aria-current="true"]')).toContain('font-weight:700');
            expect(ruleBody(styles, '.option[aria-current="true"]::before')).toContain('content:');

            const deepWork = options.at(2);
            if (deepWork === undefined)
              throw new Error('focus dropdown option missing');
            invokeListeners(trigger, 'click', fakeEvent());
            expect(menu.popoverOpen).toBe(true);
            expect(trigger.attributes.get('aria-expanded')).toBe('true');
            invokeListeners(deepWork, 'click', fakeEvent());
            expect(menu.popoverOpen).toBe(false);
            expect(trigger.attributes.get('aria-expanded')).toBe('false');
            expect(element.events.at(-1)?.type).toBe('change');
            expect(element.events.at(-1)?.detail).toEqual({ value: 'Deep work focus' });
            expect(options[1]?.attributes.has('aria-current')).toBe(false);
            expect(options[2]?.attributes.get('aria-current')).toBe('true');

            const label = trigger.children.find((child) => child.className === 'text');
            if (label === undefined)
              throw new Error('trigger label span missing');
            expect(label.textContent).toBe('Deep work focus');
          },
        }),
        it({
          name: 'moves focus with arrow keys and restores it on Escape and selection',
          fn: async () => {
            const FocusDropdown = registeredConstructor(page.definitions, 'focus-dropdown');
            const element = new FocusDropdown();
            element.setAttribute('value', 'Quick wins only');
            (element as unknown as { connectedCallback: () => void }).connectedCallback();

            const menu = shadowChildByTag(element, 'UL');
            const trigger = shadowChildByTag(element, 'BUTTON');
            const options = menu.children.map((item) => item.children[0]);
            function optionAt(index: number): FakeElement {
              const found = options.at(index);
              if (found === undefined)
                throw new Error('focus dropdown option missing');
              return found;
            }
            delete focusTracker.current;
            const openEvent = fakeEvent('ArrowDown');
            invokeListeners(trigger, 'keydown', openEvent);
            expect(openEvent.cancelled).toBe(true);
            expect(menu.popoverOpen).toBe(true);
            expect(trigger.attributes.get('aria-expanded')).toBe('true');
            expect(focusTracker.current).toBe(optionAt(1));

            invokeListeners(optionAt(1), 'keydown', fakeEvent('ArrowDown'));
            expect(focusTracker.current).toBe(optionAt(2));

            invokeListeners(optionAt(2), 'keydown', fakeEvent('ArrowDown'));
            expect(focusTracker.current).toBe(optionAt(0));

            invokeListeners(optionAt(0), 'keydown', fakeEvent('ArrowUp'));
            expect(focusTracker.current).toBe(optionAt(2));

            invokeListeners(optionAt(2), 'keydown', fakeEvent('Home'));
            expect(focusTracker.current).toBe(optionAt(0));

            invokeListeners(optionAt(0), 'keydown', fakeEvent('End'));
            expect(focusTracker.current).toBe(optionAt(2));

            invokeListeners(optionAt(2), 'keydown', fakeEvent('Escape'));
            expect(menu.popoverOpen).toBe(false);
            expect(trigger.attributes.get('aria-expanded')).toBe('false');
            expect(focusTracker.current).toBe(trigger);

            invokeListeners(trigger, 'click', fakeEvent());
            expect(menu.popoverOpen).toBe(true);
            delete focusTracker.current;
            invokeListeners(optionAt(2), 'click', fakeEvent());
            expect(focusTracker.current).toBe(trigger);
            expect(trigger.attributes.get('aria-expanded')).toBe('false');
          },
        }),
      ],
    }),
    //endregion Focus dropdown

    //region Toast
    describe({
      name: 'toast message',
      children: [
        it({
          name: 'announces the toast through a status live region',
          fn: async () => {
            const ToastMessage = registeredConstructor(page.definitions, 'toast-message');
            const element = new ToastMessage();
            element.setAttribute('message', 'Could not save task');
            (element as unknown as { connectedCallback: () => void }).connectedCallback();

            expect(element.attributes.get('role')).toBe('status');
            expect(element.attributes.get('aria-live')).toBe('polite');
            const content = shadowChildByTag(element, 'DIV');
            expect(content.textContent).toBe('Could not save task');
            (element as unknown as { disconnectedCallback: () => void }).disconnectedCallback();
          },
        }),
      ],
    }),
    //endregion Toast
  ],
});
