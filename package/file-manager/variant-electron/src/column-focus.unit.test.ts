/**
 Unit tests for Left/Right column focus in the strip keyboard model.
 
 Covers the GTK original's out-of-range rule: a Left at the leftmost column or
 a Right at the rightmost column leaves focus where it is, returns an
 unhandled result so the keydown is not prevented, and never jumps to the top
 pane of the current column. Tests import from built `dist/app` so they verify
 the artifact the Electron renderer consumes.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { installKeyboard, } from '../dist/app/renderer-keys.js';
import { createRendererStores, } from '../dist/app/render-dom.js';
import type { RendererSession, } from '../dist/app/session.js';
import {
  createStrip,
  directoryLocation,
  focusPane,
  openRoot,
  spawnChild,
} from '../dist/app/strip.js';

/**
 Marker telling this file's fake elements apart from other objects.
 */
const FAKE_ELEMENT_MARKER = Symbol('fake element created by the column-focus test',);

/**
 Sentinel stored when no keydown listener was captured.
 */
const NO_LISTENER: unique symbol = Symbol('keydown listener was not registered by installKeyboard',);

/**
 Element stand-in carrying the members the renderer's reconciliation and
 state report read during one key event.
 */
type FakeElement = {
  readonly [FAKE_ELEMENT_MARKER]: true;
  readonly addEventListener: () => void;
  readonly append: (child: FakeElement,) => void;
  className: string;
  readonly dataset: Record<string, string>;
  readonly getBoundingClientRect: () => {
    readonly bottom: number;
    readonly left: number;
    readonly right: number;
    readonly top: number;
  };
  readonly querySelector: () => undefined;
  readonly querySelectorAll: () => FakeElement[];
  readonly remove: () => void;
  readonly scrollIntoView: () => void;
  readonly setAttribute: (name: string, value: string,) => void;
  readonly style: Record<string, string>;
  readonly tagName: string;
  textContent: string;
  readonly toggleAttribute: (name: string, force?: boolean,) => boolean;
};

/**
 Creates one detached element stand-in for the minimal render path.
 
 @param tagName - Tag name to report.
 
 @returns Fresh fake element.
 */
function createFakeElement({ tagName, }: { readonly tagName: string; },): FakeElement {
  return {
    [FAKE_ELEMENT_MARKER]: true,
    addEventListener(): void {
      // no test dispatches a DOM event on a fake element
    },
    append(): void {
      // the fake keeps no child list
    },
    className: '',
    dataset: {},
    getBoundingClientRect(): {
      readonly bottom: number;
      readonly left: number;
      readonly right: number;
      readonly top: number;
    } {
      return {
        bottom: 0,
        left: 0,
        right: 0,
        top: 0,
      };
    },
    querySelector(): undefined {
      return undefined;
    },
    querySelectorAll(): FakeElement[] {
      return [];
    },
    remove(): void {
      // the fake has no parent link
    },
    scrollIntoView(): void {
      // the fake has no viewport
    },
    setAttribute(): void {
      // the fake ignores attributes
    },
    style: {},
    tagName,
    textContent: '',
    toggleAttribute(): boolean {
      return false;
    },
  };
}

/**
 List-constructor stand-in so the reconciliation's `instanceof` check sees a
 non-list and exits before filling entries.
 */
const listElementConstructor = {
  [Symbol.hasInstance](): boolean {
    return false;
  },
};

/**
 Installs the fake document and list constructor for one test scope.
 
 @returns Disposal restoring the previous globals.
 */
function installFakeDom(): Disposable {
  const originalDocument = globalThis.document;
  const originalListElement = Reflect.get(
    globalThis,
    'HTMLUListElement',
  );

  Reflect.set(
    globalThis,
    'document',
    {
      createElement: function createElement(tagName: string,): FakeElement {
        return createFakeElement({ tagName, },);
      },
    },
  );
  Reflect.set(
    globalThis,
    'HTMLUListElement',
    listElementConstructor,
  );

  return {
    [Symbol.dispose](): void {
      Reflect.set(
        globalThis,
        'document',
        originalDocument,
      );
      Reflect.set(
        globalThis,
        'HTMLUListElement',
        originalListElement,
      );
    },
  };
}

/**
 Builds a session over one strip with a throwaway bridge and element.
 
 @param strip - Strip state the session mutates.
 
 @returns Renderer session ready for a keyboard event.
 */
function sessionFor({ strip, }: { readonly strip: ReturnType<typeof createStrip>; },): RendererSession {
  return {
    bridge: {
      reportState(): void {
        // the test reads the session strip directly
      },
    } as unknown as RendererSession['bridge'],
    stores: createRendererStores(),
    strip,
    stripElement: createFakeElement({ tagName: 'div', },) as unknown as HTMLElement,
  };
}

/**
 Installs the keyboard listener with a captured handler so the test can
 dispatch one key event, restoring `globalThis.addEventListener` afterwards.
 
 @param session - Renderer session the keys mutate.
 
 @returns Dispatch function plus the prevented flag reader.
 */
function captureKeyboard({ session, }: { readonly session: RendererSession; },): {
  readonly dispatch: (key: string,) => boolean;
} {
  const originalAddEventListener = Reflect.get(
    globalThis,
    'addEventListener',
  );
  const capture: {
    listener: ((event: KeyboardEvent,) => void) | typeof NO_LISTENER;
  } = { listener: NO_LISTENER, };

  Reflect.set(
    globalThis,
    'addEventListener',
    function captureListener(
      type: string,
      registered: (event: KeyboardEvent,) => void,
    ): void {
      if (type === 'keydown')
        capture.listener = registered;
    },
  );

  {
    using restore = {
      [Symbol.dispose](): void {
        if (originalAddEventListener === undefined)
          Reflect.deleteProperty(
            globalThis,
            'addEventListener',
          );
        else
          Reflect.set(
            globalThis,
            'addEventListener',
            originalAddEventListener,
          );
      },
    };
    installKeyboard({ session, },);
  }

  return {
    dispatch(key: string,): boolean {
      const { listener, } = capture;
      if (listener === NO_LISTENER)
        throw new Error('installKeyboard registered no keydown listener',);

      const state = { prevented: false, };
      const event = {
        key,
        preventDefault(): void {
          state.prevented = true;
        },
      } as unknown as KeyboardEvent;
      listener(event,);
      return state.prevented;
    },
  };
}

/**
 Builds a strip with two root panes in column 0, the second one focused.
 
 @returns Session whose active pane is the lower root at the leftmost column.
 */
function sessionAtLeftEdge(): {
  readonly activeId: number;
  readonly session: RendererSession;
} {
  const first = openRoot({
    location: directoryLocation({ path: '/home', },),
    strip: createStrip(),
  },);
  const second = openRoot({
    location: directoryLocation({ path: '/other', },),
    strip: first.strip,
  },);
  return {
    activeId: second.id,
    session: sessionFor({
      strip: focusPane({
        id: second.id,
        strip: second.strip,
      },),
    },),
  };
}

/**
 Builds a strip with a child column whose lower pane is focused, at the
 rightmost column.
 
 @returns Session whose active pane is the lower pane in the last column.
 */
function sessionAtRightEdge(): {
  readonly activeId: number;
  readonly topId: number;
  readonly session: RendererSession;
} {
  const root = openRoot({
    location: directoryLocation({ path: '/home', },),
    strip: createStrip(),
  },);
  const top = spawnChild({
    forceDuplicate: false,
    location: directoryLocation({ path: '/home/a', },),
    parent: root.id,
    strip: root.strip,
  },);
  const bottom = spawnChild({
    forceDuplicate: false,
    location: directoryLocation({ path: '/home/b', },),
    parent: root.id,
    strip: top.strip,
  },);
  return {
    activeId: bottom.id,
    session: sessionFor({
      strip: focusPane({
        id: bottom.id,
        strip: bottom.strip,
      },),
    },),
    topId: top.id,
  };
}

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: installKeyboard.name,
      children: [
        it({
          name: 'leaves focus and the key alone when Left is pressed at the leftmost column',
          fn: async (): Promise<void> => {
            using dom = installFakeDom();
            const atLeft = sessionAtLeftEdge();
            const keyboard = captureKeyboard({ session: atLeft.session, },);

            const prevented = keyboard.dispatch('ArrowLeft',);

            expect(atLeft.session.strip.active,).toBe(atLeft.activeId,);
            expect(prevented,).toBe(false,);
          },
        },),
        it({
          name: 'leaves focus and the key alone when Right is pressed at the rightmost column',
          fn: async (): Promise<void> => {
            using dom = installFakeDom();
            const atRight = sessionAtRightEdge();
            const keyboard = captureKeyboard({ session: atRight.session, },);

            const prevented = keyboard.dispatch('ArrowRight',);

            expect(atRight.session.strip.active,).toBe(atRight.activeId,);
            expect(prevented,).toBe(false,);
          },
        },),
        it({
          name: 'still moves focus to the top pane of the adjacent column in range',
          fn: async (): Promise<void> => {
            using dom = installFakeDom();
            const atRight = sessionAtRightEdge();
            const rootId = atRight.session.strip.panes
              .find(function isRoot(pane,): boolean {
                return pane.parent === undefined;
              },)?.id;
            if (rootId === undefined)
              throw new Error('fixture strip has no root pane',);

            atRight.session.strip = focusPane({
              id: rootId,
              strip: atRight.session.strip,
            },);
            const keyboard = captureKeyboard({ session: atRight.session, },);

            const prevented = keyboard.dispatch('ArrowRight',);

            expect(atRight.session.strip.active,).toBe(atRight.topId,);
            expect(prevented,).toBe(true,);
          },
        },),
      ],
    },),
  ],
},);
