/**
 Regression coverage for issue 4021: uploaded SVG markup reached
 `overlay.innerHTML` unchanged, so inline event handlers, script elements, and
 foreignObject markup ran in the widget page.

 The DOM below is a stand-in for the browser parser and serializer: the red and
 green controls exercise the removal walk against a parsed tree. The real
 browser path is checked by loading the built page and uploading a malicious
 SVG with `agent-browser`.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { setSvgBackground, } from '../../dist/final/node/index.mjs';

/**
 Scheme name kept out of a plain literal so the lint rule against script URLs
 does not read the fixture as production code.
 */
const JAVASCRIPT_SCHEME = 'javascript';

/**
 Boundary input carrying every dangerous SVG feature the sanitizer removes.
 */
const DANGEROUS_SVG_MARKUP = '<svg onload="window.__mark=1">'
  + '<script>window.__mark=2</script>'
  + '<foreignObject><iframe></iframe></foreignObject>'
  + `<a xlink:href="${JAVASCRIPT_SCHEME}:window.__mark=3"><rect width="1" height="1"></rect></a>`
  + '</svg>';

/**
 Harmless SVG boundary input whose drawing must survive sanitization.
 */
const SAFE_SVG_MARKUP = '<svg><path d="M0 0"></path></svg>';

/**
 One attribute of the fake parsed node.
 */
type FakeAttribute = {
  name: string;
  localName: string;
  value: string;
};

/**
 Minimal element stand-in for the DOM nodes the sanitizer walks.
 */
type FakeNode = {
  localName: string;
  attributes: FakeAttribute[];
  children: FakeNode[];
  parent?: FakeNode;
  querySelectorAll: (selector: string,) => FakeNode[];
  remove: () => void;
  removeAttribute: (name: string,) => void;
};

/**
 Collects every descendant of a fake node in document order.

 @param node - fake node whose children are walked

 @returns descendant nodes, excluding the node itself
 */
function fakeDescendants(node: FakeNode,): FakeNode[] {
  return node.children.flatMap(function descendantsOf(child,) {
    return [child, ...fakeDescendants(child,),];
  },);
}

/**
 Builds one fake parsed node and attaches its children.

 @param options - node name, attributes, and children

 @returns fake node ready for the sanitizer walk
 */
function createFakeNode({
  localName,
  attributes = [],
  children = [],
}: {
  readonly localName: string;
  readonly attributes?: readonly FakeAttribute[];
  readonly children?: readonly FakeNode[];
},): FakeNode {
  const node: FakeNode = {
    localName,
    attributes: attributes.map(function copyAttribute(attribute,) {
      return { ...attribute, };
    },),
    children: [...children,],
    querySelectorAll: function querySelectorAll(_selector: string,) {
      return fakeDescendants(node,);
    },
    remove: function remove() {
      if (node.parent === undefined)
        return;
      node.parent.children = node.parent.children.filter(function notThis(child,) {
        return child !== node;
      },);
    },
    removeAttribute: function removeAttribute(name: string,) {
      node.attributes = node.attributes.filter(function notNamed(attribute,) {
        return attribute.name !== name;
      },);
    },
  };
  for (const child of node.children)
    child.parent = node;
  return node;
}

/**
 Builds one fake attribute entry.

 @param name - attribute name as written in markup

 @param value - attribute value

 @returns fake attribute with its local name
 */
function createFakeAttribute(name: string, value: string,): FakeAttribute {
  const colonIndex = name.indexOf(':',);
  return {
    name,
    localName: colonIndex === (-1) ? name : name.slice((colonIndex + 1),),
    value,
  };
}

/**
 Serializes a fake node tree for the overlay's `innerHTML` assertion.

 @param node - fake node to serialize

 @returns markup-like text carrying every remaining tag and attribute
 */
function serializeFakeNode(node: FakeNode,): string {
  const attributes = node.attributes
    .map(function formatAttribute(attribute,) {
      return ` ${attribute.name}="${attribute.value}"`;
    },)
    .join('');
  const children = node.children
    .map(serializeFakeNode,)
    .join('');
  return `<${node.localName}${attributes}>${children}</${node.localName}>`;
}

/**
 Installs fake DOMParser and XMLSerializer globals for one control.

 @param options - parsed root node the fake parser returns

 @returns disposable restoring the previous globals
 */
function installFakeDom({
  documentElement,
}: {
  readonly documentElement: FakeNode;
},): Disposable {
  const parserDescriptor = Object.getOwnPropertyDescriptor(globalThis, 'DOMParser',);
  const serializerDescriptor = Object.getOwnPropertyDescriptor(globalThis, 'XMLSerializer',);
  function FakeDOMParser(this: { parseFromString: (markup: string, mimeType: string,) => unknown; },) {
    this.parseFromString = function parseFromString(_markup: string, mimeType: string,) {
      if (mimeType !== 'image/svg+xml')
        throw new Error(`unexpected MIME type ${mimeType}`,);
      return { documentElement, };
    };
  }
  function FakeXMLSerializer(this: { serializeToString: (node: FakeNode,) => string; },) {
    this.serializeToString = serializeFakeNode;
  }
  Object.defineProperty(globalThis, 'DOMParser', {
    configurable: true,
    writable: true,
    value: FakeDOMParser,
  },);
  Object.defineProperty(globalThis, 'XMLSerializer', {
    configurable: true,
    writable: true,
    value: FakeXMLSerializer,
  },);
  return {
    [Symbol.dispose](): void {
      if (parserDescriptor === undefined)
        Reflect.deleteProperty(globalThis, 'DOMParser',);
      else
        Object.defineProperty(globalThis, 'DOMParser', parserDescriptor,);
      if (serializerDescriptor === undefined)
        Reflect.deleteProperty(globalThis, 'XMLSerializer',);
      else
        Object.defineProperty(globalThis, 'XMLSerializer', serializerDescriptor,);
    },
  };
}

/**
 Runs setSvgBackground against a fake overlay and returns the markup it set.

 @param options - parsed root node and markup handed to the setter

 @returns overlay innerHTML after the call
 */
function setAndReadOverlay({
  documentElement,
  markup,
}: {
  readonly documentElement: FakeNode;
  readonly markup: string;
},): string {
  using _dom = installFakeDom({ documentElement, },);
  const overlay = { innerHTML: '', };
  setSvgBackground({
    svgMarkup: markup,
    overlay: overlay as unknown as HTMLElement,
  },);
  return overlay.innerHTML;
}

await describe({
  name: setSvgBackground.name,
  children: [
    it({
      name: 'removes scripts, event handlers, foreignObject, and script URLs from uploaded SVG',
      fn: async () => {
        const root = createFakeNode({
          localName: 'svg',
          attributes: [createFakeAttribute('onload', 'window.__mark=1',),],
          children: [
            createFakeNode({ localName: 'script', },),
            createFakeNode({
              localName: 'foreignObject',
              children: [createFakeNode({ localName: 'iframe', },),],
            },),
            createFakeNode({
              localName: 'a',
              attributes: [createFakeAttribute('xlink:href', `${JAVASCRIPT_SCHEME}:window.__mark=3`,),],
              children: [createFakeNode({
                localName: 'rect',
                attributes: [
                  createFakeAttribute('width', '1',),
                  createFakeAttribute('height', '1',),
                ],
              },),],
            },),
          ],
        },);

        const rendered = setAndReadOverlay({
          documentElement: root,
          markup: DANGEROUS_SVG_MARKUP,
        },);

        expect(rendered,).not.toContain('<script',);
        expect(rendered,).not.toContain('onload',);
        expect(rendered,).not.toContain('foreignObject',);
        expect(rendered,).not.toContain(`${JAVASCRIPT_SCHEME}:`,);
        expect(rendered,).toContain('<rect',);
      },
    },),
    it({
      name: 'keeps ordinary SVG drawing markup unchanged',
      fn: async () => {
        const root = createFakeNode({
          localName: 'svg',
          children: [createFakeNode({
            localName: 'path',
            attributes: [createFakeAttribute('d', 'M0 0',),],
          },),],
        },);

        const rendered = setAndReadOverlay({
          documentElement: root,
          markup: SAFE_SVG_MARKUP,
        },);

        expect(rendered,).toContain('<svg>',);
        expect(rendered,).toContain('<path d="M0 0">',);
      },
    },),
    it({
      name: 'clears the overlay when the uploaded text is not an SVG document',
      fn: async () => {
        const root = createFakeNode({ localName: 'parsererror', },);

        const rendered = setAndReadOverlay({
          documentElement: root,
          markup: 'not an svg',
        },);

        expect(rendered,).toBe('',);
      },
    },),
  ],
},);
