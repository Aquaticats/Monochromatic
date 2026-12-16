/**
 Unit tests for the renderer session's entry opening.
 
 Tests import from built `dist/app` so they verify the artifact the Electron
 renderer consumes. Reopening a registered directory focuses its live pane
 without a directory read, even when that directory is now unreadable.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import type {
  BridgeFileEntry,
  FileManagerBridge,
} from '../dist/app/bridge-types.js';
import {
  createRendererStores,
} from '../dist/app/render-dom.js';
import {
  openEntry,
  type RendererSession,
} from '../dist/app/session.js';
import {
  createStrip,
  directoryLocation,
  focusPane,
  openRoot,
  spawnChild,
} from '../dist/app/strip.js';

/**
 Marker property telling this file's elements apart from anything else.
 */
const FAKE_ELEMENT_MARKER = Symbol('fake element created by this test file',);

/**
 Element stand-in carrying the members the renderer reconciliation reads and
 writes.
 */
type FakeElement = {
  readonly [FAKE_ELEMENT_MARKER]: true;
  readonly addEventListener: () => void;
  readonly append: (added: FakeElement,) => void;
  readonly children: FakeElement[];
  className: string;
  readonly dataset: Record<string, string>;
  readonly getBoundingClientRect: () => DOMRect;
  readonly hasAttribute: (name: string,) => boolean;
  readonly querySelector: (selector: string,) => FakeElement | typeof NO_MATCHING_ELEMENT;
  readonly querySelectorAll: <ElementType extends FakeElement,>(
    selector: string,
  ) => ElementType[];
  readonly remove: () => void;
  readonly scrollIntoView: () => void;
  readonly setAttribute: (name: string, value: string,) => void;
  readonly style: Record<string, string>;
  readonly tagName: string;
  textContent: string;
  readonly toggleAttribute: (name: string, force?: boolean,) => boolean;
};

/**
 Value returned when a fake selector matches no descendant.
 */
const NO_MATCHING_ELEMENT: unique symbol = Symbol('selector matched zero fake elements',);

/**
 Whether two class names include one wanted token.
 
 @param element - Element to read.
 
 @param name - Class name to look for.
 
 @returns Whether the element carries the class.
 */
function hasClassOf(element: FakeElement, name: string,): boolean {
  return element.className
    .split(' ',)
    .includes(name,);
}

/**
 Every descendant of an element in document order.
 
 @param element - Element to walk.
 
 @returns Descendants, parents before children.
 */
function descendantsOf(element: FakeElement,): FakeElement[] {
  return element.children
    .flatMap(function withOwnSubtree(child,): FakeElement[] {
      return [child, ...descendantsOf(child,),];
    },);
}

/**
 Whether a value is an element this test file created.
 
 @param value - Candidate to check.
 
 @returns Whether the value is a fake element.
 */
function isFakeElement(value: unknown,): value is FakeElement {
  return ((typeof value) === 'object')
    && (value !== null)
    && (Reflect.get(value, FAKE_ELEMENT_MARKER,) === true);
}

/**
 Creates one detached element stand-in.
 
 @param tagName - Tag the element stands for.
 
 @returns Fresh element.
 */
function createFakeElement(tagName: string,): FakeElement {
  /**
   Attributes by name.
   */
  const attributes = new Map<string, string>();

  /**
   Children in append order.
   */
  const children: FakeElement[] = [];

  const element: FakeElement = {
    [FAKE_ELEMENT_MARKER]: true,
    addEventListener(): void {
      // no test dispatches a DOM event
    },
    append(added: FakeElement,): void {
      children.push(added,);
    },
    children,
    className: '',
    dataset: {},
    getBoundingClientRect(): DOMRect {
      return {
        bottom: 0,
        height: 0,
        left: 0,
        right: 0,
        top: 0,
        width: 0,
        x: 0,
        y: 0,
        toJSON(): Record<string, number> {
          return {};
        },
      } as DOMRect;
    },
    hasAttribute(name: string,): boolean {
      return attributes.has(name,);
    },
    querySelector(selector: string,): FakeElement | typeof NO_MATCHING_ELEMENT {
      return element.querySelectorAll<FakeElement>(selector,)[0]
        ?? NO_MATCHING_ELEMENT;
    },
    querySelectorAll<ElementType extends FakeElement,>(selector: string,): ElementType[] {
      /**
       Class name the selector asks for; every selector here is one class.
       */
      const wanted = selector.replace('.', '',);

      return descendantsOf(element,)
        .filter(function hasWantedClass(candidate,): boolean {
          return hasClassOf(candidate, wanted,);
        },) as ElementType[];
    },
    remove(): void {
      // removal has nothing to undo in this stand-in
    },
    scrollIntoView(): void {
      // scrolling is not observed by these tests
    },
    setAttribute(name: string, value: string,): void {
      attributes.set(name, value,);
    },
    style: {},
    tagName,
    textContent: '',
    toggleAttribute(name: string, force?: boolean,): boolean {
      /**
       Whether the attribute is present after the toggle.
       */
      const present = force ?? (!attributes.has(name,));

      if (present)
        attributes.set(name, '',);
      else
        attributes.delete(name,);

      return present;
    },
  };

  return element;
}

/**
 `instanceof` stand-in for the browser list constructor.
 */
const listElementConstructor = {
  [Symbol.hasInstance](candidate: unknown,): boolean {
    return isFakeElement(candidate,)
      && (candidate.tagName === 'ul');
  },
};

/**
 Document stand-in installed for the duration of one test.
 */
type FakeDom = Disposable & {
  readonly createStripElement: () => FakeElement;
};

/**
 Installs the document stand-in the renderer creates elements through.
 
 @returns Disposal restoring both globals, plus the strip-element factory.
 */
function installFakeDom(): FakeDom {
  /**
   Document value the test process started with, if any.
   */
  const originalDocument = globalThis.document;

  /**
   List-constructor value the test process started with, if any.
   */
  const originalListElement = Reflect.get(globalThis, 'HTMLUListElement',);

  /**
   Document stand-in whose only member is element creation.
   */
  const fakeDocument = {
    createElement: function createElement(tagName: string,): FakeElement {
      return createFakeElement(tagName,);
    },
  };

  globalThis.document = fakeDocument as unknown as Document;
  Reflect.set(globalThis, 'HTMLUListElement', listElementConstructor,);

  return {
    createStripElement(): FakeElement {
      return createFakeElement('div',);
    },
    [Symbol.dispose](): void {
      globalThis.document = originalDocument;
      Reflect.set(globalThis, 'HTMLUListElement', originalListElement,);
    },
  };
}

/**
 Entry naming the `/home/docs` directory under the fixture root.
 */
const DOCS_ENTRY: BridgeFileEntry = {
  kind: 'directory',
  name: 'docs',
  path: '/home/docs',
};

/**
 Builds a session whose root and `/home/docs` panes are live and whose
 `/home/docs` pane is registered for dedup.
 
 @returns Session, readable directory call count holder, and live pane ids.
 */
function createDedupSession(): {
  readonly docsId: number;
  readonly session: RendererSession;
  readonly rootId: number;
  readonly setListDirectory: (
    implementation: (path: string,) => Promise<readonly BridgeFileEntry[]>,
  ) => void;
  readonly listDirectoryCalls: () => number;
} {
  const root = openRoot({
    location: directoryLocation({ path: '/home', },),
    strip: createStrip(),
  },);
  const docs = spawnChild({
    forceDuplicate: false,
    location: directoryLocation({ path: '/home/docs', },),
    parent: root.id,
    strip: root.strip,
  },);
  const focusedRoot = focusPane({
    id: root.id,
    strip: docs.strip,
  },);

  /**
   Directory call count holder the bridge reader observes.
   */
  const calls = { count: 0, };

  /**
   Directory listing implementation the test replaces per case.
   */
  const bridgeState: {
    listDirectory: (path: string,) => Promise<readonly BridgeFileEntry[]>;
  } = {
    listDirectory: async function listDirectory(): Promise<readonly BridgeFileEntry[]> {
      calls.count += 1;
      return [];
    },
  };

  const bridge: FileManagerBridge = {
    initialRoot: async function initialRoot(): Promise<string> {
      return '/home';
    },
    listDirectory: function delegateListDirectory(path: string,): Promise<readonly BridgeFileEntry[]> {
      return bridgeState.listDirectory(path,);
    },
    reportState(): void {
      // state reporting is not observed by these tests
    },
  };

  return {
    docsId: docs.id,
    listDirectoryCalls(): number {
      return calls.count;
    },
    rootId: root.id,
    session: {
      bridge,
      stores: createRendererStores(),
      strip: focusedRoot,
      stripElement: createFakeElement('div',) as unknown as HTMLElement,
    },
    setListDirectory(
      implementation: (path: string,) => Promise<readonly BridgeFileEntry[]>,
    ): void {
      bridgeState.listDirectory = async function listDirectory(path: string,): Promise<readonly BridgeFileEntry[]> {
        calls.count += 1;
        return await implementation(path,);
      };
    },
  };
}

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: openEntry.name,
      children: [
        it({
          name: 'focuses a live duplicate pane without reading its directory',
          fn: async (): Promise<void> => {
            using dom = installFakeDom();
            const fixture = createDedupSession();
            fixture.setListDirectory(async function readDirectory(): Promise<readonly BridgeFileEntry[]> {
              return [];
            },);

            await openEntry({
              entry: DOCS_ENTRY,
              forceDuplicate: false,
              paneId: fixture.rootId,
              session: fixture.session,
            },);

            expect(fixture.listDirectoryCalls(),).toBe(0,);
            expect(fixture.session.strip.active,).toBe(fixture.docsId,);
            expect(fixture.session.strip.panes.length,).toBe(2,);
            expect(dom,).toBeDefined();
          },
        },),
        it({
          name: 'succeeds when a live duplicate directory has become unreadable',
          fn: async (): Promise<void> => {
            using dom = installFakeDom();
            const fixture = createDedupSession();
            fixture.setListDirectory(async function failRead(): Promise<readonly BridgeFileEntry[]> {
              throw new Error('directory is unreadable',);
            },);

            /**
             Error raised by the reopen, when one escapes.
             */
            let caught: unknown;
            try {
              await openEntry({
                entry: DOCS_ENTRY,
                forceDuplicate: false,
                paneId: fixture.rootId,
                session: fixture.session,
              },);
            }
            catch (error: unknown) {
              caught = error;
            }

            expect(caught,).toBeUndefined();
            expect(fixture.session.strip.active,).toBe(fixture.docsId,);
            expect(dom,).toBeDefined();
          },
        },),
        it({
          name: 'reads the directory when forcing a duplicate pane',
          fn: async (): Promise<void> => {
            using dom = installFakeDom();
            const fixture = createDedupSession();

            await openEntry({
              entry: DOCS_ENTRY,
              forceDuplicate: true,
              paneId: fixture.rootId,
              session: fixture.session,
            },);

            expect(fixture.listDirectoryCalls(),).toBe(1,);
            expect(fixture.session.strip.panes.length,).toBe(3,);
            expect(dom,).toBeDefined();
          },
        },),
      ],
    },),
  ],
},);
