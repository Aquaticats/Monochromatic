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
  key?: string;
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
  getAttribute: (name: string) => string | null;
  hasAttribute: (name: string) => boolean;
  removeAttribute: (name: string) => void;
  addEventListener: (type: string, listener: FakeListener) => void;
  removeEventListener: (type: string, listener: FakeListener) => void;
  append: (...added: FakeElement[]) => void;
  togglePopover: () => void;
  hidePopover: () => void;
  click: () => void;
  remove: () => void;
};

/**
 Event recorded by {@link FakeDomElement.dispatchEvent}.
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
    },
    getAttribute(name: string): string | null {
      return attributes.get(name) ?? null;
    },
    hasAttribute(name: string): boolean {
      return attributes.has(name);
    },
    removeAttribute(name: string): void {
      attributes.delete(name);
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
    append(...added: FakeElement[]): void {
      children.push(...added);
    },
    togglePopover(): void {
      element.popoverOpen = !element.popoverOpen;
    },
    hidePopover(): void {
      element.popoverOpen = false;
    },
    click(): void {
      invokeListeners(element, 'click', fakeEvent());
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

 @returns event recording whether the component cancelled it

 @example
 ```ts
 const event = fakeEvent(' ');
 ```
 */
function fakeEvent(key?: string): FakeEvent & { cancelled: boolean; stopped: boolean } {
  const event = {
    key,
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
 Base-class stand-in for custom elements, installing the attributes, shadow
 root, listeners, and event log the components use.
 */
class FakeDomElement {
  /**
   Attributes read through `getAttribute` and recorded by `setAttribute`.
   */
  readonly attributes = new Map<string, string>();

  /**
   Children written into the shadow root by `replaceChildren`.
   */
  readonly shadowChildren: FakeElement[] = [];

  /**
   Host listeners by event type.
   */
  readonly listeners = new Map<string, FakeListener[]>();

  /**
   Events dispatched from the host.
   */
  readonly events: RecordedEvent[] = [];

  /**
   Shadow-root listeners by event type.
   */
  readonly shadowListeners = new Map<string, FakeListener[]>();

  /**
   Whether `remove` detached this element.
   */
  removed = false;

  /**
   Installs a shadow root whose children land in {@link shadowChildren}.

   @returns the shadow-root stand-in

   @example
   ```ts
   const shadow = element.attachShadow();
   ```
   */
  attachShadow(): {
    readonly replaceChildren: (...children: FakeElement[]) => void;
    readonly addEventListener: (type: string, listener: FakeListener) => void;
    readonly querySelector: (selector: string) => FakeElement | null;
  } {
    return {
      replaceChildren: (...children: FakeElement[]): void => {
        this.shadowChildren.splice(0, this.shadowChildren.length, ...children);
      },
      addEventListener: (type: string, listener: FakeListener): void => {
        const existing = this.shadowListeners.get(type) ?? [];
        existing.push(listener);
        this.shadowListeners.set(type, existing);
      },
      querySelector: (selector: string): FakeElement | null => {
        const className = selector.startsWith('.') ? selector.slice(1) : selector;
        return this.shadowChildren.find((child) => child.className === className) ?? null;
      },
    };
  }

  /**
   Reads one attribute.

   @param name - attribute name

   @returns attribute value, or null when absent

   @example
   ```ts
   const on = toggle.getAttribute('on');
   ```
   */
  getAttribute(name: string): string | null {
    return this.attributes.get(name) ?? null;
  }

  /**
   Records an attribute and notifies the component when it is observed.

   @param name - attribute name

   @param value - attribute value

   @example
   ```ts
   toggle.setAttribute('on', '');
   ```
   */
  setAttribute(name: string, value: string): void {
    const oldValue = this.attributes.get(name) ?? null;
    this.attributes.set(name, value);
    this.#notifyAttributeChanged(name, oldValue, value);
  }

  /**
   Records an absent attribute.

   @param name - attribute name

   @example
   ```ts
   toggle.removeAttribute('on');
   ```
   */
  removeAttribute(name: string): void {
    const oldValue = this.attributes.get(name) ?? null;
    this.attributes.delete(name);
    this.#notifyAttributeChanged(name, oldValue, null);
  }

  /**
   Reports attribute presence.

   @param name - attribute name

   @returns true when the attribute is set

   @example
   ```ts
   const on = toggle.hasAttribute('on');
   ```
   */
  hasAttribute(name: string): boolean {
    return this.attributes.has(name);
  }

  /**
   Calls `attributeChangedCallback` when the constructor observes the attribute.

   @param name - changed attribute name

   @param oldValue - previous value, or null

   @param newValue - new value, or null
   */
  #notifyAttributeChanged(
    name: string,
    oldValue: string | null,
    newValue: string | null,
  ): void {
    const observed: unknown = Reflect.get(this.constructor, 'observedAttributes');
    if (!Array.isArray(observed) || !observed.includes(name))
      return;
    const callback: unknown = Reflect.get(this, 'attributeChangedCallback');
    if (typeof callback === 'function')
      Reflect.apply(callback, this, [name, oldValue, newValue]);
  }

  /**
   Records a listener on the host.

   @param type - event type

   @param listener - listener to record

   @example
   ```ts
   toggle.addEventListener('click', handler);
   ```
   */
  addEventListener(type: string, listener: FakeListener): void {
    const existing = this.listeners.get(type) ?? [];
    existing.push(listener);
    this.listeners.set(type, existing);
  }

  /**
   Removes a recorded host listener.

   @param type - event type

   @param listener - listener to remove

   @example
   ```ts
   toggle.removeEventListener('click', handler);
   ```
   */
  removeEventListener(type: string, listener: FakeListener): void {
    const existing = this.listeners.get(type) ?? [];
    this.listeners.set(type, existing.filter((entry) => entry !== listener));
  }

  /**
   Records a dispatched event.

   @param event - event to record

   @returns true, as a non-cancelled dispatch does

   @example
   ```ts
   toggle.dispatchEvent(new CustomEvent('change'));
   ```
   */
  dispatchEvent(event: { type: string; detail?: unknown }): boolean {
    this.events.push(event);
    return true;
  }

  /**
   Dispatches a click to the host's click listeners.

   @example
   ```ts
   toggle.click();
   ```
   */
  click(): void {
    for (const listener of this.listeners.get('click') ?? [])
      listener(fakeEvent());
  }

  /**
   Detaches the element stand-in.

   @example
   ```ts
   toast.remove();
   ```
   */
  remove(): void {
    this.removed = true;
  }
}

/**
 Builder for a custom element constructor registered by a built chunk.
 */
type ElementConstructor = new () => FakeDomElement;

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
function styleTextOf(element: FakeDomElement): string {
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
  element: FakeDomElement,
  tagName: string,
): FakeElement | undefined {
  return element.shadowChildren.find((child) => child.tagName === tagName);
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
  return css.replaceAll(/\s+/gu, '');
}

/**
 Reads the declaration block of a flat rule whose selector is exactly `selector`.

 @param css - stylesheet text

 @param selector - exact selector text, for example `.option:focus-visible`

 @returns compact declarations between the braces, or the empty string when no rule matches

 @example
 ```ts
 const declarations = declarationsFor(TASK_DETAIL_STYLES, '.title-input:focus-visible');
 ```
 */
function declarationsFor(css: string, selector: string): string {
  const compact = compactCss(css);
  const needle = `${selector}{`;
  const start = compact.indexOf(needle);
  if (start === -1)
    return '';
  const open = start + needle.length;
  const end = compact.indexOf('}', open);
  if (end === -1)
    return '';
  return compact.slice(open, end);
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
            expect(input?.attributes.get('aria-label')).toBe('Search titles and tags');
            expect(input?.attributes.get('placeholder')).toBe('Search titles, tags, ...');

            const styles = styleTextOf(element);
            const declarations = declarationsFor(styles, 'input:focus-visible');
            expect(declarations).not.toBe('');
            expect(declarations).toContain('outline-style:solid');
          },
        }),
        it({
          name: 'names the title and description inputs and keeps a visible title focus indicator',
          fn: async () => {
            const rendered: FakeElement[] = [];
            const shadow = {
              replaceChildren(...children: FakeElement[]): void {
                rendered.splice(0, rendered.length, ...children);
              },
              addEventListener(): void {
                // Action clicks are not under test here.
              },
            };
            const host = new FakeDomElement();
            const { titleInput, descInput } = renderTaskDetail({
              shadow: shadow as unknown as ShadowRoot,
              task: SAMPLE_TASK,
              mode: 'edit',
              host: host as unknown as HTMLElement,
            });
            const title = titleInput as unknown as FakeElement;
            const description = descInput as unknown as FakeElement;
            expect(title.attributes.get('aria-label')).toBe('Task title');
            expect(description.attributes.get('aria-label')).toBe('Task description');
            expect(description.attributes.get('placeholder')).toBe('Description');

            const declarations = declarationsFor(TASK_DETAIL_STYLES, '.title-input:focus-visible');
            expect(declarations).not.toBe('');
            expect(declarations).toContain('outline-style:solid');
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
            expect(baseStyles).toContain(':host(:focus-visible)');
            expect(declarationsFor(baseStyles, ':host(:focus-visible)')).toContain('outline-style:solid');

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

            const thumb = shadowChildByTag(element, 'DIV')?.children.find((child) => child.className.startsWith('thumb'));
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
            const listItems = menu?.children ?? [];
            expect(listItems).toHaveLength(3);
            const options = listItems.map((item) => item.children[0]);
            expect(options.map((option) => option?.tagName)).toEqual(['BUTTON', 'BUTTON', 'BUTTON']);
            expect(options.map((option) => option?.textContent)).toEqual([
              'Adulting tasks first',
              'Quick wins only',
              'Deep work focus',
            ]);
            expect(options[0]?.attributes.get('aria-current')).toBeNull();
            expect(options[1]?.attributes.get('aria-current')).toBe('true');
            expect(options[2]?.attributes.get('aria-current')).toBeNull();

            const styles = styleTextOf(element);
            expect(declarationsFor(styles, '.option:focus-visible')).toContain('outline-style:solid');
            expect(declarationsFor(styles, '.option[aria-current="true"]')).toContain('font-weight:700');
            expect(declarationsFor(styles, '.option[aria-current="true"]::before')).toContain('content:');

            const deepWork = options[2];
            if (deepWork === undefined)
              throw new Error('focus dropdown option missing');
            invokeListeners(deepWork, 'click', fakeEvent());
            expect(menu?.popoverOpen).toBe(false);
            expect(element.events.at(-1)?.type).toBe('change');
            expect(element.events.at(-1)?.detail).toEqual({ value: 'Deep work focus' });
            expect(options[1]?.attributes.get('aria-current')).toBeNull();
            expect(options[2]?.attributes.get('aria-current')).toBe('true');

            const trigger = shadowChildByTag(element, 'BUTTON');
            const label = trigger?.children.find((child) => child.className === 'text');
            expect(label?.textContent).toBe('Deep work focus');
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
            expect(content?.textContent).toBe('Could not save task');
            (element as unknown as { disconnectedCallback: () => void }).disconnectedCallback();
          },
        }),
      ],
    }),
    //endregion Toast
  ],
});
