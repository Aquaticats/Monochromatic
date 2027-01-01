/**
 The Suggested section offers no control whose change event nothing consumes.

 The suggestion engine slice is not built, so the autodetect switch and focus
 preset dropdown used to sit above the suggested list without affecting it.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Element stand-in recording the tag, text, attributes and children the builder creates.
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
  readonly setAttribute: (name: string, value: string) => void;
  readonly getAttribute: (name: string) => string;
  readonly addEventListener: () => void;
  readonly append: (
    first?: unknown,
    second?: unknown,
    third?: unknown,
    fourth?: unknown,
    fifth?: unknown,
    sixth?: unknown,
    seventh?: unknown,
    eighth?: unknown,
  ) => void;
  readonly replaceChildren: (
    first?: unknown,
    second?: unknown,
    third?: unknown,
    fourth?: unknown,
    fifth?: unknown,
    sixth?: unknown,
    seventh?: unknown,
    eighth?: unknown,
  ) => void;
};

/**
 Builds one element stand-in.

 @param tagName - tag the DOM factory asked for

 @returns element stand-in with empty text and children

 @example
 ```ts
 const element = fakeElement('div');
 ```
 */
function fakeElement(tagName: string,): FakeElement {
  const attributes = new Map<string, string>();
  const children: FakeElement[] = [];
  const element: FakeElement = {
    tagName: tagName.toUpperCase(),
    className: '',
    textContent: '',
    innerHTML: '',
    style: {},
    dataset: {},
    attributes,
    children,
    setAttribute(name: string, value: string,): void {
      attributes.set(name, value,);
    },
    getAttribute(name: string,): string {
      return attributes.get(name,)
        ?? '';
    },
    addEventListener(): void {
      // No test dispatches an event here.
    },
    append: function append(
      first?: unknown,
      second?: unknown,
      third?: unknown,
      fourth?: unknown,
      fifth?: unknown,
      sixth?: unknown,
      seventh?: unknown,
      eighth?: unknown,
    ): void {
      for (const child of [first, second, third, fourth, fifth, sixth, seventh, eighth,]) {
        if (((typeof child) === 'object') && (child !== null) && ('children' in child))
          children.push(child as FakeElement,);
      }
    },
    replaceChildren: function replaceChildren(
      first?: unknown,
      second?: unknown,
      third?: unknown,
      fourth?: unknown,
      fifth?: unknown,
      sixth?: unknown,
      seventh?: unknown,
      eighth?: unknown,
    ): void {
      children.splice(0,);
      element.append(first, second, third, fourth, fifth, sixth, seventh, eighth,);
    },
  };
  return element;
}

/**
 Installs the document and custom-element stand-ins the module chain reads.

 @returns nothing, the builder runs while the globals stand

 @example
 ```ts
 installFakeDocument();
 ```
 */
function installFakeDocument(): void {
  Reflect.set(globalThis, 'HTMLElement', function FakeHTMLElement(): void {
    // Base stand-in for modules that extend HTMLElement.
  },);
  Reflect.set(globalThis, 'customElements', {
    define: function define(): void {
      // The module chain registers task-card; no list renders here.
    },
  },);
  Reflect.set(globalThis, 'document', {
    createElement: fakeElement,
  },);
}

/**
 Collects every tag name in a rendered subtree.

 @param root - root element of the subtree

 @returns uppercase tag names in tree order

 @example
 ```ts
 const tags = tagsUnder(section);
 ```
 */
function tagsUnder(root: FakeElement,): string[] {
  const tags = [root.tagName,];
  for (const child of root.children)
    tags.push(...tagsUnder(child,),);
  return tags;
}

/**
 Collects every text node in a rendered subtree.

 @param root - root element of the subtree

 @returns non-empty text values in tree order

 @example
 ```ts
 const texts = textsUnder(section);
 ```
 */
function textsUnder(root: FakeElement,): string[] {
  const texts: string[] = [];
  if (root.textContent.length > 0)
    texts.push(root.textContent,);
  for (const child of root.children)
    texts.push(...textsUnder(child,),);
  return texts;
}

installFakeDocument();
const { buildSuggestedSection, } = await import('../../dist/final/node/inboxSuggested.mjs');

await describe({
  name: '',
  children: [
    describe({
      name: buildSuggestedSection.name,
      children: [
        it({
          name: 'renders no autodetect switch or focus dropdown',
          fn: async () => {
            const section = buildSuggestedSection({
              pageData: {
                suggestedTasks: [],
                allTasks: [],
                blockedTasksByBlocker: {},
              },
              onOpen: function onOpen(): void {
                // No card opens here.
              },
              onComplete: async function onComplete(): Promise<void> {
                // No card completes here.
              },
            },) as unknown as FakeElement;
            const tags = tagsUnder(section,);
            expect(tags,).not.toContain('TOGGLE-SWITCH',);
            expect(tags,).not.toContain('FOCUS-DROPDOWN',);
            const texts = textsUnder(section,);
            expect(texts,).not.toContain('autodetect',);
            expect(texts,).not.toContain('My location',);
            expect(texts,).not.toContain('My focus',);
            expect(texts,).toContain('No suggestions right now.',);
          },
        },),
      ],
    },),
  ],
},);
