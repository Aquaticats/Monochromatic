/**
 Unit tests for the strip keyboard dispatch.
 
 Cover the dispatch's outcome for named and unnamed keys, and its DOM target
 scope: native interactive or editable controls keep their own keyboard
 behavior, listing targets inside the strip receive the strip shortcuts, and
 an element outside the strip is ignored. Tests import from built `dist/app`
 so they verify the artifact the Electron renderer consumes, not sibling
 source.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  handleStripKey,
  STRIP_SHORTCUTS_OPT_IN_ATTRIBUTE,
} from '../dist/app/renderer-keys.js';

/**
 Marker property telling this file's element stand-ins apart from real DOM
 elements.
 */
const FAKE_ELEMENT_MARKER = Symbol('fake element created by this test file',);

/**
 Element stand-in carrying the selector API the keyboard target guard reads.
 */
type FakeElement = {
  readonly [FAKE_ELEMENT_MARKER]: true;

  /**
   Attribute values the element carries.
   */
  readonly attributes: ReadonlyMap<string, string>;

  /**
   Space-separated class names, written as one string like the DOM member.
   */
  readonly className: string;

  /**
   Closest matching ancestor, including the element itself.
   */
  readonly closest: (selector: string,) => FakeElement | null;

  /**
   Whether one attribute is present.
   */
  readonly hasAttribute: (name: string,) => boolean;

  /**
   Parent element in the stand-in tree.
   */
  readonly parent: FakeElement | null;

  /**
   Tag the element stands for.
   */
  readonly tagName: string;
};

/**
 Options for one fake element.
 */

type FakeElementOptions = {
  /**
   Attribute values the element carries.
   */
  readonly attributes?: Readonly<Record<string, string>>;

  /**
   Space-separated class names.
   */
  readonly className?: string;

  /**
   Parent element in the stand-in tree.
   */
  readonly parent?: FakeElement | null;

  /**
   Tag the element stands for.
   */
  readonly tagName: string;
};

/**
 Whether one selector token matches one fake element.
 
 Covers the token shapes the keyboard target guard uses: tag names, class
 selectors, and attribute presence or exact-value selectors.
 
 @param element - Element to match against.
 
 @param part - One comma-separated selector token.
 
 @returns Whether the token matches the element.
 */
function matchesSelectorPart(
  {
    element,
    part,
  }: {
    readonly element: FakeElement;
    readonly part: string;
  },
): boolean {
  /**
   Selector token without surrounding whitespace.
   */
  const selector = part.trim();

  /**
   Offset currently being parsed.
   */
  let index = 0;

  if (/^[a-z]/iu.test(selector,)) {
    /**
     End of the leading tag name.
     */
    let end = index;

    while ((end < selector.length) && /[a-z0-9-]/iu.test(selector.charAt(end,),))
      end += 1;

    if (element.tagName.toLowerCase() !== selector.slice(
      0,
      end,
    ).toLowerCase())
      return false;

    index = end;
  }

  while (index < selector.length) {
    /**
     Current selector character.
     */
    const marker = selector.charAt(index,);

    if (marker === '.') {
      /**
       End of the class name.
       */
      let end = index + 1;

      while ((end < selector.length) && /[a-z0-9-]/iu.test(selector.charAt(end,),))
        end += 1;

      if (!element.className
        .split(' ',)
        .includes(selector.slice(
          index + 1,
          end,
        ),))
        return false;

      index = end;
      continue;
    }

    if (marker === '[') {
      /**
       Offset of the closing bracket.
       */
      const closeBracket = selector.indexOf(']', index,);

      if (closeBracket === -1)
        return false;

      /**
       Attribute selector body without its brackets.
       */
      const body = selector.slice(
        index + 1,
        closeBracket,
      );

      /**
       Offset of the value separator, or -1 for a presence selector.
       */
      const equals = body.indexOf('=',);

      if (equals === -1) {
        if (!element.attributes
          .has(body.trim(),))
          return false;
      }
      else {
        /**
         Attribute name being compared.
         */
        const name = body
          .slice(
            0,
            equals,
          )
          .trim();

        /**
         Raw attribute value text with optional quotes removed.
         */
        const rawValue = body
          .slice(equals + 1,)
          .trim();

        /**
         Attribute value the selector asks for.
         */
        const value = ((rawValue.startsWith('"',) && rawValue.endsWith('"',))
          || (rawValue.startsWith('\'',) && rawValue.endsWith('\'',)))
          ? rawValue.slice(
            1,
            -1,
          )
          : rawValue;

        if (element.attributes
          .get(name,)
          !== value)
          return false;
      }

      index = closeBracket + 1;
      continue;
    }

    return false;
  }

  return true;
}

/**
 Creates one element stand-in with parent links for `closest`.
 
 @param options - Tag, classes, attributes, and parent.
 
 @returns Fresh element stand-in.
 */
function createFakeElement(
  {
    attributes = {},
    className = '',
    parent = null,
    tagName,
  }: FakeElementOptions,
): FakeElement {
  /**
   Attribute map the selector matcher reads.
   */
  const attributeMap = new Map(Object.entries(attributes,),);

  /**
   Element being built, so its `closest` walks from itself upward.
   */
  const element: FakeElement = {
    [FAKE_ELEMENT_MARKER]: true,
    attributes: attributeMap,
    className,
    closest(selector: string,): FakeElement | null {
      /**
       Comma-separated selector tokens.
       */
      const parts = selector.split(',',);

      /**
       Ancestor currently being tested, starting at the element itself.
       */
      let current: FakeElement | null = element;

      while (current !== null) {
        if (parts.some(function matchesPart(part,): boolean {
          return matchesSelectorPart({
            element: current,
            part,
          },);
        },))
          return current;

        current = current.parent;
      }

      return null;
    },
    hasAttribute(name: string,): boolean {
      return attributeMap.has(name,);
    },
    parent,
    tagName,
  };

  return element;
}

/**
 Builds a keydown event stand-in reporting one key name and event target.
 
 Node has no DOM, so the dispatch contract is exercised with the event
 members the handler reads: the key name, the target, and `preventDefault`.
 
 @param key - Key name the event reports.
 
 @param target - DOM target the event reports, when one applies.
 
 @returns Event stand-in plus a reader for its prevented flag.
 */
function fakeKeydown(
  {
    key,
    target = null,
  }: {
    readonly key: string;
    readonly target?: EventTarget | null;
  },
): {
  readonly event: KeyboardEvent;
  readonly wasPrevented: () => boolean;
} {
  /**
   Dispatch state the handler mutates, held in a record so nothing at the
   function-body root is reassigned.
   */
  const state = { prevented: false, };

  return {
    event: {
      key,
      preventDefault(): void {
        state.prevented = true;
      },
      target,
    } as unknown as KeyboardEvent,
    wasPrevented(): boolean {
      return state.prevented;
    },
  };
}

/**
 Native controls that own their keyboard behavior inside the strip.
 */
const NATIVE_CONTROL_FIXTURES: readonly {
  readonly attributes?: Readonly<Record<string, string>>;
  readonly name: string;
  readonly tagName: string;
}[] = [
  {
    name: 'input',
    tagName: 'INPUT',
  },
  {
    attributes: { role: 'button', },
    name: 'role button',
    tagName: 'DIV',
  },
  {
    attributes: { contenteditable: 'true', },
    name: 'contenteditable element',
    tagName: 'DIV',
  },
  {
    name: 'select',
    tagName: 'SELECT',
  },
  {
    name: 'textarea',
    tagName: 'TEXTAREA',
  },
  {
    attributes: { href: '/demo', },
    name: 'link',
    tagName: 'A',
  },
  {
    name: 'summary',
    tagName: 'SUMMARY',
  },
];

await describe({
  name: '',
  children: [
    describe({
      name: handleStripKey.name,
      children: [
        it({
          name: 'prevents a named key and runs its action',
          fn: async (): Promise<void> => {
            /**
             Count of action runs the dispatch triggered.
             */
            let runs = 0;
            const { event, wasPrevented, } = fakeKeydown({ key: 'Backspace', },);

            handleStripKey({
              actions: {
                Backspace(): void {
                  runs += 1;
                },
              },
              event,
            },);

            expect(runs,).toBe(1,);
            expect(wasPrevented(),).toBe(true,);
          },
        },),
        it({
          name: 'ignores an unnamed key without preventing it',
          fn: async (): Promise<void> => {
            /**
             Count of action runs the dispatch triggered.
             */
            let runs = 0;
            const { event, wasPrevented, } = fakeKeydown({ key: 'Tab', },);

            handleStripKey({
              actions: {
                Backspace(): void {
                  runs += 1;
                },
              },
              event,
            },);

            expect(runs,).toBe(0,);
            expect(wasPrevented(),).toBe(false,);
          },
        },),
        it({
          name: 'leaves every strip shortcut on a focused close button to native activation',
          fn: async (): Promise<void> => {
            /**
             Strip container the close button sits inside.
             */
            const strip = createFakeElement({
              className: 'strip',
              tagName: 'DIV',
            },);

            /**
             Focused close button inside the strip.
             */
            const closeButton = createFakeElement({
              attributes: { type: 'button', },
              className: 'pane-close',
              parent: strip,
              tagName: 'BUTTON',
            },);

            /**
             Keys the strip keyboard model would otherwise act on.
             */
            const keys = [
              'ArrowDown',
              'ArrowLeft',
              'ArrowRight',
              'ArrowUp',
              'Backspace',
              'Enter',
              'Space',
            ];

            expect(keys.map(function dispatchOnCloseButton(key,): {
              readonly key: string;
              readonly prevented: boolean;
              readonly runs: number;
            } {
              /**
               Count of action runs the dispatch triggered.
               */
              let runs = 0;
              const { event, wasPrevented, } = fakeKeydown({
                key,
                target: closeButton as unknown as EventTarget,
              },);

              handleStripKey({
                actions: {
                  [key](): void {
                    runs += 1;
                  },
                },
                event,
              },);

              return {
                key,
                prevented: wasPrevented(),
                runs,
              };
            },),).toEqual(keys.map(function ignoredKey(key,): {
              readonly key: string;
              readonly prevented: boolean;
              readonly runs: number;
            } {
              return {
                key,
                prevented: false,
                runs: 0,
              };
            },),);
          },
        },),
        it({
          name: 'ignores Enter from the child of a focused button',
          fn: async (): Promise<void> => {
            /**
                 Strip container the button sits inside.
                 */
            const strip = createFakeElement({
              className: 'strip',
              tagName: 'DIV',
            },);

            /**
             Button owning the keyboard behavior.
             */
            const closeButton = createFakeElement({
              attributes: { type: 'button', },
              className: 'pane-close',
              parent: strip,
              tagName: 'BUTTON',
            },);

            /**
             Child element the keydown originates from.
             */
            const icon = createFakeElement({
              className: 'pane-close-glyph',
              parent: closeButton,
              tagName: 'SPAN',
            },);

            /**
             Count of action runs the dispatch triggered.
             */
            let runs = 0;
            const { event, wasPrevented, } = fakeKeydown({
              key: 'Enter',
              target: icon as unknown as EventTarget,
            },);

            handleStripKey({
              actions: {
                Enter(): void {
                  runs += 1;
                },
              },
              event,
            },);

            expect(runs,).toBe(0,);
            expect(wasPrevented(),).toBe(false,);
          },
        },),
        ...NATIVE_CONTROL_FIXTURES.map(function controlCase(fixture,) {
          return it({
            name: `ignores Enter from a focused ${fixture.name} control`,
            fn: async (): Promise<void> => {
              /**
               Strip container the control sits inside.
               */
              const strip = createFakeElement({
                className: 'strip',
                tagName: 'DIV',
              },);

              /**
               Native control that owns its keyboard behavior.
               */
              const control = createFakeElement({
                attributes: fixture.attributes,
                parent: strip,
                tagName: fixture.tagName,
              },);

              /**
               Count of action runs the dispatch triggered.
               */
              let runs = 0;
              const { event, wasPrevented, } = fakeKeydown({
                key: 'Enter',
                target: control as unknown as EventTarget,
              },);

              handleStripKey({
                actions: {
                  Enter(): void {
                    runs += 1;
                  },
                },
                event,
              },);

              expect(runs,).toBe(0,);
              expect(wasPrevented(),).toBe(false,);
            },
          },);
        },),
        it({
          name: 'handles strip keys on a focused listing entry inside the strip',
          fn: async (): Promise<void> => {
            /**
             Strip container the listing sits inside.
             */
            const strip = createFakeElement({
              className: 'strip',
              tagName: 'DIV',
            },);

            /**
             Focused listing entry the keys act on.
             */
            const entry = createFakeElement({
              className: 'entry',
              parent: strip,
              tagName: 'LI',
            },);

            /**
             Keys the listing context handles.
             */
            const keys = [
              'ArrowDown',
              'Backspace',
              'Enter',
            ];

            expect(keys.map(function dispatchOnEntry(key,): {
              readonly key: string;
              readonly prevented: boolean;
              readonly runs: number;
            } {
              /**
               Count of action runs the dispatch triggered.
               */
              let runs = 0;
              const { event, wasPrevented, } = fakeKeydown({
                key,
                target: entry as unknown as EventTarget,
              },);

              handleStripKey({
                actions: {
                  [key](): void {
                    runs += 1;
                  },
                },
                event,
              },);

              return {
                key,
                prevented: wasPrevented(),
                runs,
              };
            },),).toEqual(keys.map(function handledKey(key,): {
              readonly key: string;
              readonly prevented: boolean;
              readonly runs: number;
            } {
              return {
                key,
                prevented: true,
                runs: 1,
              };
            },),);
          },
        },),
        it({
          name: 'ignores strip keys when the focused element is outside the strip',
          fn: async (): Promise<void> => {
            /**
             Element outside the strip, such as the status line.
             */
            const status = createFakeElement({
              className: 'status',
              tagName: 'OUTPUT',
            },);

            /**
             Count of action runs the dispatch triggered.
             */
            let runs = 0;
            const { event, wasPrevented, } = fakeKeydown({
              key: 'Enter',
              target: status as unknown as EventTarget,
            },);

            handleStripKey({
              actions: {
                Enter(): void {
                  runs += 1;
                },
              },
              event,
            },);

            expect(runs,).toBe(0,);
            expect(wasPrevented(),).toBe(false,);
          },
        },),
        it({
          name: 'handles strip keys when keyboard focus is on the document body',
          fn: async (): Promise<void> => {
            /**
             Document body when no specific element holds focus.
             */
            const body = createFakeElement({ tagName: 'BODY', },);

            /**
             Count of action runs the dispatch triggered.
             */
            let runs = 0;
            const { event, wasPrevented, } = fakeKeydown({
              key: 'Enter',
              target: body as unknown as EventTarget,
            },);

            handleStripKey({
              actions: {
                Enter(): void {
                  runs += 1;
                },
              },
              event,
            },);

            expect(runs,).toBe(1,);
            expect(wasPrevented(),).toBe(true,);
          },
        },),
        it({
          name: 'handles strip keys from a native control that opts in',
          fn: async (): Promise<void> => {
            /**
             Strip container the control sits inside.
             */
            const strip = createFakeElement({
              className: 'strip',
              tagName: 'DIV',
            },);

            /**
             Native control explicitly opting into strip shortcuts.
             */
            const button = createFakeElement({
              attributes: {
                type: 'button',
                [STRIP_SHORTCUTS_OPT_IN_ATTRIBUTE]: 'true',
              },
              parent: strip,
              tagName: 'BUTTON',
            },);

            /**
             Count of action runs the dispatch triggered.
             */
            let runs = 0;
            const { event, wasPrevented, } = fakeKeydown({
              key: 'Enter',
              target: button as unknown as EventTarget,
            },);

            handleStripKey({
              actions: {
                Enter(): void {
                  runs += 1;
                },
              },
              event,
            },);

            expect(runs,).toBe(1,);
            expect(wasPrevented(),).toBe(true,);
          },
        },),
      ],
    },),
  ],
},);
