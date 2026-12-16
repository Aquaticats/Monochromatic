/**
 Regression tests for placed text annotations across the SVG, PNG and PDF
 export paths.

 Each control feeds the exporters one stored percentage-positioned annotation
 and asserts the annotation reaches the export path at the expected finite
 coordinates derived from the shared export size.

 @module
 */

import { readFileSync, } from 'node:fs';
import { join, } from 'node:path';

import { jsPDF, } from 'jspdf';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  exportAsPdf,
  exportAsPng,
  exportAsSvg,
  getExportSize,
  initPages,
} from '../../dist/final/node/index.mjs';

//region Fixtures

/**
 Stored horizontal percentage used by every export control.
 */
const HORIZONTAL_PERCENT = 25;

/**
 Stored vertical percentage used by every export control.
 */
const VERTICAL_PERCENT = 40;

/**
 Text entry percentage fixture expressed as CSS percentage strings.
 */
const TEXT_ENTRY_STYLE = {
  insetInlineStart: `${String(HORIZONTAL_PERCENT,)}%`,
  insetBlockStart: `${String(VERTICAL_PERCENT,)}%`,
};

/**
 Annotation value every export control checks for.
 */
const ANNOTATION_VALUE = 'Placed note';

/**
 Fixture text color captured by the input fixture.
 */
const ANNOTATION_COLOR = '#c24e2e';

/**
 Fixture font size in pixels captured by the input fixture.
 */
const ANNOTATION_FONT_SIZE_PX = 20;

/**
 Stored text layer entry returned by the fake text layer query.
 */
const TEXT_ENTRY = {
  value: ANNOTATION_VALUE,
  style: TEXT_ENTRY_STYLE,
  dataset: {
    color: ANNOTATION_COLOR,
    fontSize: String(ANNOTATION_FONT_SIZE_PX,),
  },
};

/**
 Expected horizontal fraction derived from the stored percentage.
 */
const EXPECTED_X_FRACTION = HORIZONTAL_PERCENT / 100;

/**
 Expected vertical fraction derived from the stored percentage.
 */
const EXPECTED_Y_FRACTION = VERTICAL_PERCENT / 100;

/**
 CSS pixels per PDF point (72 points per inch over 96 CSS pixels per inch),
 matching `PX_TO_PT` in `src/client/export-pdf.ts`.
 */
const CSS_PX_PER_PDF_POINT = 96 / 72;

/**
 Valid PNG bytes read from the package asset, so jsPDF embeds a real image.
 */
const VALID_PNG_BYTES = new Uint8Array(
  readFileSync(
    join(
      import.meta.dirname,
      '..',
      'asset',
      'output_1.png',
    ),
  ),
);

//endregion Fixtures

//region Stand-ins

/**
 Fake SVG element node recording attributes, children and text content.
 */
type FakeSvgNode = {
  readonly tagName: string;
  readonly attributes: Map<string, string>;
  readonly children: FakeSvgNode[];
  textContent: string;
  setAttribute: (name: string, value: string,) => void;
  append: (node: FakeSvgNode,) => void;
};

/**
 Fake 2D canvas context recording fillText calls and ignoring drawing calls.
 */
type FakeCanvasContext = {
  fillStyle: string;
  globalCompositeOperation: string;
  strokeStyle: string;
  lineWidth: number;
  lineCap: string;
  lineJoin: string;
  textBaseline: string;
  font: string;
  scale: (...args: number[]) => void;
  fillRect: (...args: number[]) => void;
  drawImage: (...args: unknown[]) => void;
  beginPath: () => void;
  moveTo: (...args: number[]) => void;
  lineTo: (...args: number[]) => void;
  stroke: () => void;
  clearRect: (...args: number[]) => void;
  fillText: (text: string, x: number, y: number,) => void;
};

/**
 One fillText call captured from the PNG export canvas context.
 */
type FillTextCall = {
  readonly text: string;
  readonly x: number;
  readonly y: number;
};

/**
 One jsPDF text call captured from the PDF export path.
 */
type JsPdfTextCall = {
  readonly text: string;
  readonly x: number;
  readonly y: number;
};

/**
 One stored text entry shape returned by the fake text layer.
 */
type FakeTextInput = typeof TEXT_ENTRY;

/**
 Fake text layer stand-in exposing the querySelectorAll the exporters call.
 */
type FakeTextLayer = {
  querySelectorAll: (selector: string,) => readonly FakeTextInput[];
};

//endregion Stand-ins

//region Helpers

/**
 Installs one global value, returning a disposable that restores or removes it.

 @param options - global name and stand-in value to install

 @returns disposable restoring the previous property state
 */
function installGlobal({
  name,
  value,
}: {
  readonly name: string;
  readonly value: unknown;
},): Disposable {
  const original = Object.getOwnPropertyDescriptor(
    globalThis,
    name,
  );
  Object.defineProperty(
    globalThis,
    name,
    {
      configurable: true,
      writable: true,
      value,
    },
  );
  return {
    [Symbol.dispose](): void {
      if (original === undefined)
        Reflect.deleteProperty(
          globalThis,
          name,
        );
      else
        Object.defineProperty(
          globalThis,
          name,
          original,
        );
    },
  };
}

/**
 Creates a fake SVG element node with attribute, child and text storage.

 @param tagName - SVG tag name to record

 @returns fake node
 */
function createFakeSvgNode(tagName: string,): FakeSvgNode {
  const attributes = new Map<string, string>();
  const children: FakeSvgNode[] = [];
  return {
    tagName,
    attributes,
    children,
    textContent: '',
    setAttribute: function setAttribute(name: string, value: string,): void {
      attributes.set(
        name,
        value,
      );
    },
    append: function append(node: FakeSvgNode,): void {
      children.push(node,);
    },
  };
}

/**
 Serializes one fake node and its descendants into SVG-like markup.

 @param node - fake node to serialize

 @returns markup for this node
 */
function serializeFakeNode(node: FakeSvgNode,): string {
  const attributes = [...node.attributes.entries(),]
    .map(function formatAttribute([name, value,],) {
      return ` ${name}="${value}"`;
    },)
    .join('');
  const children = node.children
    .map(serializeFakeNode,)
    .join('');
  return `<${node.tagName}${attributes}>${node.textContent}${children}</${node.tagName}>`;
}

/**
 Creates the text layer fixture exposing one placed annotation.

 @returns fake text layer
 */
function createFakeTextLayer(): FakeTextLayer {
  return {
    querySelectorAll: function querySelectorAll(_selector: string,): readonly FakeTextInput[] {
      return [TEXT_ENTRY,];
    },
  };
}

/**
 Creates an export dependency set backed by the fake text layer and page.

 @returns fake export dependencies plus the container and overlay handles
 */
function createExportDeps(): {
  readonly deps: {
    readonly container: HTMLDivElement;
    readonly overlay: HTMLDivElement;
    readonly drawCanvas: HTMLCanvasElement;
    readonly textLayer: HTMLDivElement;
  };
  readonly overlay: { innerHTML: string; };
} {
  const {
    cw,
    ch,
  } = getExportSize();
  const overlay = {
    innerHTML: '',
    clientWidth: cw,
    clientHeight: ch,
    querySelector: function querySelector(_selector: string,): null {
      return null;
    },
  };
  const container = {
    clientWidth: cw,
    clientHeight: ch,
  };
  const textLayer = createFakeTextLayer();
  return {
    deps: {
      container: container as unknown as HTMLDivElement,
      overlay: overlay as unknown as HTMLDivElement,
      drawCanvas: {} as unknown as HTMLCanvasElement,
      textLayer: textLayer as unknown as HTMLDivElement,
    },
    overlay,
  };
}

/**
 Installs the browser globals the exporters read, recording PNG fillText calls.

 @param options - array collecting fillText calls from the PNG canvas context

 @returns disposable restoring every global it replaced
 */
function installFakeBrowser({
  fillTextCalls,
}: {
  readonly fillTextCalls: FillTextCall[];
},): Disposable {
  /**
   Shared fake 2D context recording text placement.
   */
  const context: FakeCanvasContext = {
    fillStyle: '',
    globalCompositeOperation: 'source-over',
    strokeStyle: '',
    lineWidth: 0,
    lineCap: 'butt',
    lineJoin: 'miter',
    textBaseline: 'alphabetic',
    font: '',
    scale: function scale(): void {},
    fillRect: function fillRect(): void {},
    drawImage: function drawImage(): void {},
    beginPath: function beginPath(): void {},
    moveTo: function moveTo(): void {},
    lineTo: function lineTo(): void {},
    stroke: function stroke(): void {},
    clearRect: function clearRect(): void {},
    fillText: function fillText(text: string, x: number, y: number,): void {
      fillTextCalls.push({
        text,
        x,
        y,
      },);
    },
  };

  /**
   Fake offscreen canvas serving the recording context and valid PNG bytes.
   */
  function FakeOffscreenCanvas(
    this: {
      getContext: () => FakeCanvasContext;
      convertToBlob: () => Promise<Blob>;
    },
  ): void {
    this.getContext = function getContext(): FakeCanvasContext {
      return context;
    };
    this.convertToBlob = async function convertToBlob(): Promise<Blob> {
      return new Blob(
        [VALID_PNG_BYTES,],
        { type: 'image/png', },
      );
    };
  }

  /**
   Fake XML serializer serializing the fake node tree.
   */
  function FakeXMLSerializer(this: { serializeToString: (node: FakeSvgNode,) => string; },): void {
    this.serializeToString = function serializeToString(node: FakeSvgNode,): string {
      return serializeFakeNode(node,);
    };
  }

  /**
   Fake image constructor that never needs decoding because the overlay is absent.
   */
  function FakeImage(this: { src: string; decode: () => Promise<void>; },): void {
    this.src = '';
    this.decode = async function decode(): Promise<void> {};
  }

  const documentStub = {
    documentElement: {},
    body: {
      append: function append(_node: unknown,): void {},
    },
    createElementNS: function createElementNS(_namespace: string, tagName: string,): FakeSvgNode {
      return createFakeSvgNode(tagName,);
    },
    createElement: function createElement(_tagName: string,): {
      href: string;
      download: string;
      rel: string;
      readonly style: { display: string; };
      click: () => void;
      remove: () => void;
    } {
      return {
        href: '',
        download: '',
        rel: '',
        style: { display: '', },
        click: function click(): void {},
        remove: function remove(): void {},
      };
    },
  };

  const frames: Disposable[] = [
    installGlobal({
      name: 'document',
      value: documentStub,
    },),
    installGlobal({
      name: 'getComputedStyle',
      value: function getComputedStyle() {
        return { fontSize: '16px', };
      },
    },),
    installGlobal({
      name: 'OffscreenCanvas',
      value: FakeOffscreenCanvas,
    },),
    installGlobal({
      name: 'XMLSerializer',
      value: FakeXMLSerializer,
    },),
    installGlobal({
      name: 'Image',
      value: FakeImage,
    },),
  ];

  return {
    [Symbol.dispose](): void {
      for (const frame of frames.toReversed())
        frame[Symbol.dispose]();
    },
  };
}

/**
 Stubs jsPDF's text and save APIs to record text placement without writing a
 file, restoring both properties afterwards.

 @param options - array collecting text placement calls

 @returns disposable restoring the original jsPDF API properties
 */
function installJsPdfRecorder({
  pdfTextCalls,
}: {
  readonly pdfTextCalls: JsPdfTextCall[];
},): Disposable {
  const api = jsPDF.API as unknown as Record<string, unknown>;
  const originalText = api.text;
  const originalSave = api.save;
  api.text = function recordedText(this: unknown, text: string, x: number, y: number,): unknown {
    pdfTextCalls.push({
      text,
      x,
      y,
    },);
    return this;
  };
  api.save = function recordedSave(this: unknown,): unknown {
    return this;
  };
  return {
    [Symbol.dispose](): void {
      if (originalText === undefined)
        Reflect.deleteProperty(
          api,
          'text',
        );
      else
        api.text = originalText;
      if (originalSave === undefined)
        Reflect.deleteProperty(
          api,
          'save',
        );
      else
        api.save = originalSave;
    },
  };
}

//endregion Helpers

await describe({
  name: 'placed text annotation exports',
  // Browser globals and jsPDF API stubs are process-wide and each control replaces them.
  concurrency: 1,
  children: [
    it({
      name: 'serializes the annotation at its expected finite coordinates in SVG',
      fn: async function exportSvgWithPlacedText() {
        const {
          cw,
          ch,
        } = getExportSize();
        const expectedX = EXPECTED_X_FRACTION * cw;
        const expectedY = EXPECTED_Y_FRACTION * ch;
        const fillTextCalls: FillTextCall[] = [];
        using browser = installFakeBrowser({ fillTextCalls, },);
        const serialized: string[] = [];
        using restoreSerializer = installGlobal({
          name: 'XMLSerializer',
          value: function CapturingSerializer(this: { serializeToString: (node: FakeSvgNode,) => string; },): void {
            this.serializeToString = function serializeToString(node: FakeSvgNode,): string {
              const markup = serializeFakeNode(node,);
              serialized.push(markup,);
              return markup;
            };
          },
        },);
        const {
          deps,
        } = createExportDeps();

        exportAsSvg(deps,);

        expect(serialized,).toHaveLength(1,);
        const markup = serialized[0] ?? '';
        expect(markup,).not.toBe('',);
        const expectedStart = `<text x="${String(expectedX)}" y="${String(expectedY)}"`;
        expect(markup,).toContain(expectedStart,);
        expect(markup,).toContain(`>${ANNOTATION_VALUE}</text>`,);
        expect(markup,).not.toContain('NaN',);
        expect(Number.isFinite(expectedX,),).toBe(true,);
        expect(Number.isFinite(expectedY,),).toBe(true,);
      },
    },),

    it({
      name: 'paints the annotation at its expected finite coordinates in PNG',
      fn: async function exportPngWithPlacedText() {
        const {
          cw,
          ch,
        } = getExportSize();
        const expectedX = EXPECTED_X_FRACTION * cw;
        const expectedY = EXPECTED_Y_FRACTION * ch;
        const fillTextCalls: FillTextCall[] = [];
        using browser = installFakeBrowser({ fillTextCalls, },);
        const {
          deps,
        } = createExportDeps();

        await exportAsPng(deps,);

        expect(fillTextCalls,).toHaveLength(1,);
        const [call,] = fillTextCalls;
        expect(call?.text,).toBe(ANNOTATION_VALUE,);
        expect(call?.x,).toBeCloseTo(expectedX, 6,);
        expect(call?.y,).toBeCloseTo(expectedY, 6,);
        expect(Number.isFinite(call?.x,),).toBe(true,);
        expect(Number.isFinite(call?.y,),).toBe(true,);
      },
    },),

    it({
      name: 'writes the annotation at its expected finite coordinates in PDF',
      fn: async function exportPdfWithPlacedText() {
        const {
          cw,
          ch,
        } = getExportSize();
        const expectedX = (EXPECTED_X_FRACTION * cw) / CSS_PX_PER_PDF_POINT;
        const expectedY = (EXPECTED_Y_FRACTION * ch) / CSS_PX_PER_PDF_POINT;
        const fillTextCalls: FillTextCall[] = [];
        const pdfTextCalls: JsPdfTextCall[] = [];
        using browser = installFakeBrowser({ fillTextCalls, },);
        using recorder = installJsPdfRecorder({ pdfTextCalls, },);
        const {
          deps,
          overlay,
        } = createExportDeps();
        initPages({
          backgrounds: ['<svg></svg>',],
          overlay: overlay as unknown as HTMLElement,
        },);

        await exportAsPdf(deps,);

        expect(pdfTextCalls,).toHaveLength(1,);
        const [call,] = pdfTextCalls;
        expect(call?.text,).toBe(ANNOTATION_VALUE,);
        expect(call?.x,).toBeCloseTo(expectedX, 6,);
        expect(call?.y,).toBeCloseTo(expectedY, 6,);
        expect(Number.isFinite(call?.x,),).toBe(true,);
        expect(Number.isFinite(call?.y,),).toBe(true,);
      },
    },),
  ],
},);
