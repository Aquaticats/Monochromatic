/**
 Tests repeated searches through the built client entry with a stand-in DOM.
 
 The stand-in below is a test fixture, not a browser: it implements only the
 selectors and node operations the client uses, so a second search can be
 driven without a browser and the fresh-clone reset can be asserted.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Event shape the submit listener uses.
 */
type FakeEvent = {
  preventDefault: () => void;
};

/**
 Stand-in element carrying the DOM operations the client calls.
 */
class FakeElement {
  readonly tagName: string;
  readonly ownerDocument: FakeDocument;
  readonly attributes = new Map<string, string>();
  readonly children: FakeElement[] = [];
  readonly listeners = new Map<string, FakeEventCallback[]>();
  parentElement: FakeElement | null = null;
  src = '';
  href = '';
  dateTime = '';
  value = '';
  max = '';
  min = '';
  name = '';
  #text = '';

  constructor(
    {
      tagName,
      ownerDocument,
      className,
      attrs,
      text,
      children,
    }: {
      readonly tagName: string;
      readonly ownerDocument: FakeDocument;
      readonly className?: string;
      readonly attrs?: Readonly<Record<string, string>>;
      readonly text?: string;
      readonly children?: readonly FakeElement[];
    },
  ) {
    this.tagName = tagName;
    this.ownerDocument = ownerDocument;
    if (className !== undefined)
      this.attributes.set('class', className,);
    for (const [key, value,] of Object.entries(attrs ?? {},))
      this.attributes.set(key, value,);
    this.src = attrs?.src ?? '';
    this.href = attrs?.href ?? '';
    this.value = attrs?.value ?? '';
    this.max = attrs?.max ?? '';
    this.min = attrs?.min ?? '';
    this.name = attrs?.name ?? '';
    if (text !== undefined)
      this.#text = text;
    for (const child of children ?? []) {
      child.parentElement = this;
      this.children.push(child,);
    }
  }

  get textContent(): string {
    if (this.children.length === 0)
      return this.#text;
    return this.children
      .map(function textOf(child,) {
        return child.textContent;
      },)
      .join('');
  }

  set textContent(value: string) {
    for (const child of this.children)
      child.parentElement = null;
    this.children.length = 0;
    this.#text = value;
  }

  get className(): string {
    return this.attributes.get('class',)
      ?? '';
  }

  setAttribute(name: string, value: string,): void {
    this.attributes.set(name, value,);
  }

  removeAttribute(name: string,): void {
    this.attributes.delete(name,);
  }

  hasAttribute(name: string,): boolean {
    return this.attributes.has(name,);
  }

  addEventListener(type: string, callback: FakeEventCallback,): void {
    const existing = this.listeners.get(type,)
      ?? [];
    existing.push(callback,);
    this.listeners.set(type, existing,);
  }

  dispatchSubmit(): void {
    for (const callback of this.listeners.get('submit',) ?? [])
      callback({ preventDefault: function preventDefault(): void {}, },);
  }

  append(node: FakeElement | FakeFragment,): void {
    if (node instanceof FakeFragment) {
      for (const child of node.takeChildren())
        this.append(child,);
      return;
    }
    node.parentElement = this;
    this.children.push(node,);
  }

  replaceChildren(...nodes: readonly (FakeElement | FakeFragment)[]): void {
    for (const child of this.children)
      child.parentElement = null;
    this.children.length = 0;
    this.#text = '';
    for (const node of nodes) {
      if (node instanceof FakeFragment) {
        for (const child of node.takeChildren()) {
          child.parentElement = this;
          this.children.push(child,);
        }
      }
      else {
        node.parentElement = this;
        this.children.push(node,);
      }
    }
  }

  cloneNode(deep: boolean,): FakeElement {
    const clone = new FakeElement({
      tagName: this.tagName,
      ownerDocument: this.ownerDocument,
      attrs: Object.fromEntries(this.attributes,),
    },);
    clone.#text = this.#text;
    clone.src = this.src;
    clone.href = this.href;
    clone.dateTime = this.dateTime;
    clone.value = this.value;
    clone.max = this.max;
    clone.min = this.min;
    clone.name = this.name;
    if (deep) {
      for (const child of this.children)
        clone.append(child.cloneNode(true,),);
    }
    return clone;
  }

  #matchesSimple(segment: string,): boolean {
    if (segment.startsWith('.',))
      return this.className
        .split(/\s+/u,)
        .includes(segment.slice(1,),);
    return this.tagName.toLowerCase()
      === segment.toLowerCase();
  }

  #allDescendants(): FakeElement[] {
    const found: FakeElement[] = [];
    const walk = (element: FakeElement,): void => {
      for (const child of element.children) {
        found.push(child,);
        walk(child,);
      }
    };
    walk(this,);
    return found;
  }

  querySelector(selector: string,): FakeElement | null {
    const trimmed = selector.trim();
    if (trimmed.startsWith(':nth-child(',)) {
      const ordinal = Number(
        trimmed.slice(':nth-child('.length,)
          .replace(')', '',),
      );
      return this.children[ordinal - 1]
        ?? null;
    }
    const segments = trimmed.split(/\s+/u,);
    for (const element of this.#allDescendants()) {
      if (!element.#matchesSimple(segments.at(-1,) ?? '',))
        continue;
      let ancestor = element.parentElement;
      let index = segments.length - 2;
      while (index >= 0 && ancestor !== null && ancestor !== this) {
        if (ancestor.#matchesSimple(segments[index] ?? '',))
          index -= 1;
        ancestor = ancestor.parentElement;
      }
      if (index < 0)
        return element;
    }
    return null;
  }

  querySelectorAll(selector: string,): FakeElement[] {
    if (selector === ':scope > *')
      return [...this.children,];
    return this.#allDescendants()
      .filter((element,) => {
        return element.#matchesSimple(selector,);
      },);
  }
}

/**
 Callback a fake element stores for an event.
 */
type FakeEventCallback = (event: FakeEvent) => void;

/**
 Stand-in document fragment holding clones before parent insertion.
 */
class FakeFragment {
  readonly children: FakeElement[] = [];

  append(node: FakeElement,): void {
    this.children.push(node,);
  }

  takeChildren(): FakeElement[] {
    return this.children.splice(
      0,
      this.children.length,
    );
  }
}

/**
 Stand-in document rooted at an html element carrying the page tree.
 */
class FakeDocument {
  readonly documentElement: FakeElement;
  readonly body: FakeElement;

  constructor() {
    this.documentElement = new FakeElement({
      tagName: 'html',
      ownerDocument: this,
    },);
    this.body = new FakeElement({
      tagName: 'body',
      ownerDocument: this,
    },);
    this.documentElement.append(this.body,);
  }

  createElement(tagName: string,): FakeElement {
    return new FakeElement({
      tagName,
      ownerDocument: this,
    },);
  }

  createDocumentFragment(): FakeFragment {
    return new FakeFragment();
  }

  querySelector(selector: string,): FakeElement | null {
    return this.documentElement.querySelector(selector,);
  }
}

/**
 Builds one result element with the selectors `displayResult` reads.
 
 @param document - Stand-in document owning the nodes
 
 @returns Hidden result element matching the page template
 
 @example
 ```ts
 const result = resultTemplate(fakeDocument);
 ```
 */
function resultTemplate(document: FakeDocument,): FakeElement {
  return new FakeElement({
    tagName: 'li',
    ownerDocument: document,
    className: 'result',
    attrs: { hidden: '', },
    children: [
      new FakeElement({
        tagName: 'div',
        ownerDocument: document,
        className: 'result__header',
        children: [
          new FakeElement({
            tagName: 'img',
            ownerDocument: document,
            className: 'result__favicon',
            attrs: { src: '', alt: '', },
          },),
          new FakeElement({
            tagName: 'h2',
            ownerDocument: document,
            className: 'result__title',
            children: [
              new FakeElement({
                tagName: 'a',
                ownerDocument: document,
                className: 'result__link',
                attrs: { href: '#', },
              },),
            ],
          },),
          new FakeElement({
            tagName: 'address',
            ownerDocument: document,
            className: 'result__author',
            children: [
              new FakeElement({
                tagName: 'time',
                ownerDocument: document,
                className: 'result__publishedDate',
              },),
            ],
          },),
        ],
      },),
      new FakeElement({
        tagName: 'div',
        ownerDocument: document,
        className: 'result__body',
        children: [
          new FakeElement({
            tagName: 'div',
            ownerDocument: document,
            className: 'result__texturalContent',
            children: [
              new FakeElement({
                tagName: 'details',
                ownerDocument: document,
                children: [
                  new FakeElement({
                    tagName: 'summary',
                    ownerDocument: document,
                    children: [
                      new FakeElement({
                        tagName: 'p',
                        ownerDocument: document,
                        className: 'result__summary',
                      },),
                    ],
                  },),
                  new FakeElement({
                    tagName: 'p',
                    ownerDocument: document,
                    className: 'result__text',
                  },),
                ],
              },),
              new FakeElement({
                tagName: 'ul',
                ownerDocument: document,
                className: 'result__highlights',
                children: [
                  new FakeElement({
                    tagName: 'li',
                    ownerDocument: document,
                    className: 'result__highlight',
                  },),
                ],
              },),
            ],
          },),
          new FakeElement({
            tagName: 'img',
            ownerDocument: document,
            className: 'result__image',
            attrs: { src: '', alt: '', },
          },),
        ],
      },),
    ],
  },);
}

/**
 Waits for the submit handler's awaited fetch work to finish.
 */
async function settle(): Promise<void> {
  await new Promise<void>(function firstTurn(resolve,) {
    setTimeout(
      function resolveFirst() {
        resolve();
      },
      0,
    );
  },);
  await new Promise<void>(function secondTurn(resolve,) {
    setTimeout(
      function resolveSecond() {
        resolve();
      },
      0,
    );
  },);
}

await describe({
  name: 'exa-search client repeated searches',
  children: [
    it({
      name: 'replaces result articles and their optional fields on each search',
      fn: async function repeatedSearches(ctx,): Promise<void> {
        const document = new FakeDocument();
        const searchForm = new FakeElement({
          tagName: 'form',
          ownerDocument: document,
          className: 'searchForm',
          children: [
            new FakeElement({
              tagName: 'input',
              ownerDocument: document,
              attrs: { value: '', },
            },),
          ],
        },);
        const processingParagraph = new FakeElement({
          tagName: 'p',
          ownerDocument: document,
          className: 'processing',
          attrs: { hidden: '', },
        },);
        const costDollarsSpan = new FakeElement({
          tagName: 'span',
          ownerDocument: document,
          className: 'costDollars',
        },);
        const numResultsInput = new FakeElement({
          tagName: 'input',
          ownerDocument: document,
          attrs: {
            name: 'numResults',
            value: '10',
            max: '100',
            min: '1',
          },
        },);
        const resultsSection = new FakeElement({
          tagName: 'ol',
          ownerDocument: document,
          className: 'results',
          attrs: { hidden: '', },
          children: [resultTemplate(document,),],
        },);
        const numTotalSearchesSpan = new FakeElement({
          tagName: 'span',
          ownerDocument: document,
          className: 'numTotalSearches',
        },);
        const changeApiKeyButton = new FakeElement({
          tagName: 'button',
          ownerDocument: document,
          className: 'changeApiKey',
        },);
        document.body.append(searchForm,);
        document.body.append(processingParagraph,);
        document.body.append(costDollarsSpan,);
        document.body.append(new FakeElement({
          tagName: 'div',
          ownerDocument: document,
          className: 'numResults',
          children: [numResultsInput,],
        },),);
        document.body.append(resultsSection,);
        document.body.append(numTotalSearchesSpan,);
        document.body.append(changeApiKeyButton,);

        const searchInput = searchForm.querySelector('input',);
        if (searchInput === null)
          throw new Error('stand-in search form has no input',);

        const storage = new Map<string, string>([
          ['exaApiKey', '11111111-1111-4111-8111-111111111111',],
          ['numTotalSearches', '0',],
          ['numResults', '10',],
        ],);
        Reflect.set(
          globalThis,
          'localStorage',
          {
            getItem: function getItem(key: string,): string | null {
              return storage.get(key,)
                ?? null;
            },
            setItem: function setItem(key: string, value: string,): void {
              storage.set(
                key,
                String(value,),
              );
            },
          },
        );

        const responses = [
          {
            results: [
              {
                title: 'First result',
                url: 'https://example.com/first',
                publishedDate: '2024-01-01',
                author: 'Ada',
                text: 'first text',
                summary: 'first summary',
                highlights: ['first highlight',],
                favicon: 'https://example.com/first.ico',
                image: 'https://example.com/first.png',
              },
            ],
            costDollars: { total: 0.01, },
          },
          {
            results: [
              {
                title: 'Second result',
                url: 'https://example.com/second',
                text: 'second text',
                summary: 'second summary',
                highlights: [],
              },
            ],
            costDollars: { total: 0.02, },
          },
          {
            results: [
              {
                title: 'Third result',
                url: 'https://example.com/third',
                text: 'third text',
                summary: 'third summary',
                highlights: ['third highlight',],
              },
            ],
            costDollars: { total: 0.03, },
          },
        ];
        let responseIndex = 0;
        Reflect.set(
          globalThis,
          'fetch',
          async function fakeFetch(): Promise<Response> {
            const payload = responses[responseIndex];
            responseIndex += 1;
            return new Response(
              JSON.stringify(payload,),
              {
                status: 200,
                headers: { 'content-type': 'application/json', },
              },
            );
          },
        );
        Reflect.set(globalThis, 'document', document,);

        await import('./client.ts',);
        const consoleError = ctx.sinon.spy(console, 'error',);

        searchInput.value = 'first';
        searchForm.dispatchSubmit();
        await settle();

        const firstArticle = resultsSection.children[0];
        expect(firstArticle,).toBeDefined();
        expect(
          firstArticle?.querySelector('.result__link',)
            ?.textContent,
        ).toBe('First result',);
        expect(
          firstArticle?.querySelector('.result__image',)
            ?.src,
        ).toBe('https://example.com/first.png',);

        searchInput.value = 'second';
        searchForm.dispatchSubmit();
        await settle();

        const secondArticle = resultsSection.children[0];
        expect(
          secondArticle?.querySelector('.result__link',)
            ?.textContent,
        ).toBe('Second result',);
        expect(
          secondArticle?.querySelector('.result__author',)
            ?.textContent,
        ).toBe('',);
        expect(
          secondArticle?.querySelector('.result__publishedDate',)
            ?.textContent,
        ).toBe('',);
        expect(
          secondArticle?.querySelector('.result__image',)
            ?.src,
        ).toBe('',);
        expect(
          secondArticle?.querySelector('.result__favicon',)
            ?.src,
        ).toBe('',);

        searchInput.value = 'third';
        searchForm.dispatchSubmit();
        await settle();

        const thirdArticle = resultsSection.children[0];
        expect(
          thirdArticle?.querySelector('.result__link',)
            ?.textContent,
        ).toBe('Third result',);
        expect(
          thirdArticle?.querySelector('.result__highlight',)
            ?.textContent,
        ).toBe('third highlight',);
        expect(consoleError.called,).toBe(false,);
      },
    },),
  ],
},);
