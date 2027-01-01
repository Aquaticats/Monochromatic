/**
 Regression coverage for issue 3322: the client script must fail loudly when
 a DOM id the page generator guarantees is missing instead of silently
 skipping that output or control, and its error must name the missing selector.
 */

import { readFile, } from 'node:fs/promises';
import { runInNewContext, } from 'node:vm';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Built client bundle the page inlines; it is a browser script with no exports.
 */
const CLIENT_BUNDLE = new URL('../../dist/client/main.js', import.meta.url,);

/**
 Every element id the page generator emits for the client script.
 */
const REQUIRED_IDS: readonly string[] = [
  '#input-text',
  '#output-hyphens-auto',
  '#output-plain',
  '#output-zws',
  '#processed-text',
  '#width-label',
  '#width-slider',
];

/**
 Minimal DOM element stand-in recording listeners the client attaches.
 */
type FakeElement = {
  textContent: string;
  value: string;
  readonly style: { inlineSize: string; };
  readonly listeners: Map<string, () => void>;
  readonly addEventListener: (type: string, listener: () => void) => void;
};

/**
 Document stand-in resolving the ids the bundle queries.
 */
type FakeDocument = {
  /* oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- mirrors the DOM Document.querySelector contract, which returns null for a missing id; the stand-in must reproduce that missing-element state */
  readonly querySelector: (selector: string) => FakeElement | null;
};

/**
 Builds one fake element.
 
 @returns element stand-in with empty content and style
 */
function makeElement(): FakeElement {
  /**
   Listeners registered on the element, keyed by event type.
   */
  const listeners = new Map<string, () => void>();
  return {
    textContent: '',
    value: '',
    style: { inlineSize: '', },
    listeners,
    addEventListener(type: string, listener: () => void): void {
      listeners.set(type, listener,);
    },
  };
}

/**
 Builds a document stand-in holding the supplied ids.
 
 @param omittedId - id left out of the document, or undefined for all ids
 
 @returns document and its element map
 */
function makeDocument(omittedId?: string,): {
  readonly document: FakeDocument;
  readonly elements: Map<string, FakeElement>;
} {
  /**
   Elements the stand-in document holds by id selector.
   */
  const elements = new Map<string, FakeElement>(
    REQUIRED_IDS
      .filter(function present(id,) {
        return id !== omittedId;
      },)
      .map(function toEntry(id,) {
        return [id, makeElement(),] as const;
      },),
  );
  return {
    elements,
    document: {
      /* oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- mirrors the DOM Document.querySelector contract, which returns null for a missing id; the stand-in must reproduce that missing-element state */
      querySelector(selector: string,): FakeElement | null {
        return elements.get(selector,)
          ?? null;
      },
    },
  };
}

/**
 Built browser script text.
 */
const clientScript = await readFile(CLIENT_BUNDLE, 'utf8',);

/**
 Runs the built client script against a document with one element optionally omitted.

 @param omittedId - id left out of the document, or undefined for all ids

 @returns the fake document parts so a test can trigger a listener
 */
function runClient(omittedId?: string,): {
  readonly document: FakeDocument;
  readonly elements: Map<string, FakeElement>;
} {
  /**
   Fake document and element map the bundle runs against.
   */
  const fixture = makeDocument(omittedId,);
  runInNewContext(
    clientScript,
    {
      document: fixture.document,
      global: { Promise, },
    },
  );
  return fixture;
}

/**
 Returns the error an action threw, or undefined when it did not throw.

 @param action - callback whose throw is captured

 @returns thrown value, or undefined
 */
function errorOf(action: () => void,): unknown {
  try {
    action();
  }
  catch (error) {
    return error;
  }
  return undefined;
}

/**
 Asserts that an action throws an error naming the missing selector.

 @param action - callback expected to throw

 @param selector - selector the error must name
 */
function expectMissingElementThrow(action: () => void, selector: string,): void {
  /**
   Error thrown by the action, or undefined when it did not throw.
   */
  const caught = errorOf(action,);
  expect(Error.isError(caught,),).toBe(true,);
  if (!Error.isError(caught,))
    throw new Error('expected an Error from the missing-element path',);
  expect(caught.message,).toContain(selector,);
}

await describe({
  name: 'syllable break demo client',
  children: [
    //region Missing elements at load

    ...([
      '#input-text',
      '#width-slider',
    ] as const).map(function missingAtLoad(id,) {
      return it({
        name: `throws at load when ${id} is missing`,
        fn: async () => {
          expectMissingElementThrow(function evaluate() {
            runClient(id,);
          }, id,);
        },
      },);
    },),

    //endregion Missing elements at load

    //region Missing output elements

    ...([
      '#output-zws',
      '#output-hyphens-auto',
      '#output-plain',
      '#processed-text',
    ] as const).map(function missingOutput(id,) {
      return it({
        name: `throws when an input event finds ${id} missing`,
        fn: async () => {
          /**
           Fixture whose textarea listener was registered by the bundle.
           */
          const fixture = runClient();
          /**
           Registered input handler for the textarea.
           */
          const listener = fixture.elements.get('#input-text',)
            ?.listeners
            .get('input',);
          if (listener === undefined)
            throw new Error('client registered no textarea input listener',);
          fixture.elements.delete(id,);
          expectMissingElementThrow(listener, id,);
        },
      },);
    },),

    //endregion Missing output elements

    //region Missing width controls

    ...([
      '#width-slider',
      '#width-label',
      '#output-zws',
      '#output-hyphens-auto',
      '#output-plain',
    ] as const).map(function missingWidthTarget(id,) {
      return it({
        name: `throws when a slider event finds ${id} missing`,
        fn: async () => {
          /**
           Fixture whose slider listener was registered by the bundle.
           */
          const fixture = runClient();
          /**
           Registered input handler for the slider.
           */
          const listener = fixture.elements.get('#width-slider',)
            ?.listeners
            .get('input',);
          if (listener === undefined)
            throw new Error('client registered no slider input listener',);
          fixture.elements.delete(id,);
          expectMissingElementThrow(listener, id,);
        },
      },);
    },),

    //endregion Missing width controls
  ],
},);
