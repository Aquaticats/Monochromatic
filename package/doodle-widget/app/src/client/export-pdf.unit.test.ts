/**
 Failure-path tests for PDF export and its toolbar handler.

 Each control injects one failure after the export swaps the live SVG overlay to
 the first page's background, then asserts that the active page's overlay markup
 is back and that the person sees the export failure. The success control proves
 the same restoration and that no stale error remains.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
} from 'node:fs/promises';
import { readFileSync, } from 'node:fs';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import { jsPDF, } from 'jspdf';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  initPages,
  InvalidTextPositionError,
  setupToolbarHandlers,
  switchToPage,
} from '../../dist/final/node/index.mjs';

//region Fixtures

/**
 Active-page SVG markup that must stand before and after every export attempt.
 */
const ACTIVE_PAGE_SVG = '<svg id="active-page"><path d="M0 0"></path></svg>';

/**
 First-page SVG markup the export writes into the overlay before rendering it.
 */
const FIRST_PAGE_SVG = '<svg id="first-page"><path d="M1 1"></path></svg>';

/**
 Two backgrounds, so rendering page one changes the overlay away from the active page two.
 */
const PAGE_BACKGROUNDS: readonly string[] = [
  FIRST_PAGE_SVG,
  ACTIVE_PAGE_SVG,
];

/**
 Page width in CSS pixels used by the fake container and canvas context.
 */
const PAGE_WIDTH_PX = 816;

/**
 Page height in CSS pixels used by the fake container and canvas context.
 */
const PAGE_HEIGHT_PX = 1_056;

/**
 Valid PNG bytes read from the package asset, so a control reaches its planted
 step instead of failing earlier at image parsing.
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

/**
 Text entry with a non-percentage horizontal position, so the PDF text
 composition step rejects it instead of passing NaN to jsPDF.
 */
const INVALID_TEXT_ENTRY = {
  value: 'annotation',
  style: {
    insetInlineStart: 'not-a-percent',
    insetBlockStart: '20%',
  },
  dataset: {
    color: '#000000',
    fontSize: '20',
  },
};

/**
 Error text the production parser produces for the malformed horizontal
 position, derived from the exported error type so the control follows it.
 */
const TEXT_STEP_FAILURE_MESSAGE = new InvalidTextPositionError({
  rawPosition: INVALID_TEXT_ENTRY.style.insetInlineStart,
},).message;

/**
 Prefix the widget shows before the caught export error's own text.
 */
const EXPORT_ERROR_PREFIX = 'Export failed: ';

/**
 One failure the test plants at the named export step.
 */
type FailureAt = 'image-decode' | 'convert-to-blob' | 'array-buffer' | 'add-image' | 'text' | 'save' | 'none';

/**
 Failure steps and the planted message each control must show to the person.
 */
const PLANTED_FAILURES: readonly {
  readonly failureAt: FailureAt;
  readonly message: string;
}[] = [
  {
    failureAt: 'image-decode',
    message: 'planted image decode failure',
  },
  {
    failureAt: 'convert-to-blob',
    message: 'planted convertToBlob failure',
  },
  {
    failureAt: 'array-buffer',
    message: 'planted arrayBuffer failure',
  },
  {
    failureAt: 'add-image',
    message: 'planted addImage failure',
  },
  {
    failureAt: 'text',
    message: TEXT_STEP_FAILURE_MESSAGE,
  },
];

//endregion Fixtures

//region Stand-ins

/**
 Minimal SVG node stand-in whose clone passes the production `instanceof SVGSVGElement` check.
 */
type FakeSvgNode = {
  readonly attributes: Map<string, string>;
  setAttribute: (name: string, value: string,) => void;
  getBoundingClientRect: () => {
    left: number;
    top: number;
    width: number;
    height: number;
  };
  cloneNode: (deep: boolean,) => FakeSvgNode;
};

/**
 Listener signature recorded by the fake event targets.
 */
type FakeListener = (event?: unknown) => unknown;

/**
 Minimal element stand-in for the overlay, container, and toolbar event targets.
 */
type FakeElement = {
  innerHTML: string;
  clientWidth: number;
  clientHeight: number;
  value: string;
  hidden: boolean;
  textContent: string;
  readonly listeners: Map<string, FakeListener[]>;
  addEventListener: (type: string, listener: FakeListener) => void;
  querySelector: (selector: string,) => FakeSvgNode;
  getBoundingClientRect: () => {
    left: number;
    top: number;
    width: number;
    height: number;
  };
};

/**
 Text input stand-in returned by the fake text layer's querySelectorAll.
 */
type FakeTextInput = {
  readonly value: string;
  readonly style: {
    readonly insetInlineStart: string;
    readonly insetBlockStart: string;
  };
  readonly dataset: {
    readonly color: string;
    readonly fontSize: string;
  };
};

/**
 Text layer stand-in exposing the querySelectorAll the exporters call.
 */
type FakeTextLayer = {
  querySelectorAll: (selector: string,) => readonly FakeTextInput[];
};

/**
 Fake 2D context carrying the properties the compositors read and write.
 */
type FakeCanvasContext = {
  fillStyle: string;
  globalCompositeOperation: string;
  strokeStyle: string;
  lineWidth: number;
  lineCap: string;
  lineJoin: string;
  scale: (...args: number[]) => void;
  fillRect: (...args: number[]) => void;
  drawImage: (...args: unknown[]) => void;
  beginPath: () => void;
  moveTo: (...args: number[]) => void;
  lineTo: (...args: number[]) => void;
  stroke: () => void;
  clearRect: (...args: number[]) => void;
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
 Builds a minimal SVG node stand-in whose cloned node shares the fake SVGSVGElement prototype.

 @param prototype - fake SVGSVGElement constructor prototype

 @returns SVG node stand-in for the overlay query
 */
function createFakeSvgNode(prototype: object,): FakeSvgNode {
  const attributes = new Map<string, string>();
  const node: FakeSvgNode = {
    attributes,
    setAttribute: function setAttribute(name: string, value: string,): void {
      attributes.set(
        name,
        value,
      );
    },
    getBoundingClientRect: function getBoundingClientRect() {
      return {
        left: 0,
        top: 0,
        width: PAGE_WIDTH_PX,
        height: PAGE_HEIGHT_PX,
      };
    },
    cloneNode: function cloneNode(_deep: boolean,): FakeSvgNode {
      return createFakeSvgNode(prototype,);
    },
  };
  Object.setPrototypeOf(
    node,
    prototype,
  );
  return node;
}

/**
 Creates a DOM element stand-in with listener capture and click dispatch.

 @returns element stand-in for the widget deps
 */
function createFakeElement(): FakeElement {
  const listeners = new Map<string, FakeListener[]>();
  return {
    innerHTML: '',
    clientWidth: PAGE_WIDTH_PX,
    clientHeight: PAGE_HEIGHT_PX,
    value: '',
    hidden: true,
    textContent: '',
    listeners,
    addEventListener: function addEventListener(
      type: string,
      listener: FakeListener,
    ): void {
      const existing = listeners.get(type,)
        ?? [];
      existing.push(listener,);
      listeners.set(
        type,
        existing,
      );
    },
    querySelector: function querySelector(_selector: string,): FakeSvgNode {
      return createFakeSvgNode(
        (globalThis as unknown as { readonly SVGSVGElement: { readonly prototype: object; }; })
          .SVGSVGElement
          .prototype,
      );
    },
    getBoundingClientRect: function getBoundingClientRect() {
      return {
        left: 0,
        top: 0,
        width: PAGE_WIDTH_PX,
        height: PAGE_HEIGHT_PX,
      };
    },
  };
}

/**
 Creates the fake canvas 2D context the compositors use.

 @returns context stand-in with no-op drawing methods
 */
function createFakeCanvasContext(): FakeCanvasContext {
  return {
    fillStyle: '',
    globalCompositeOperation: 'source-over',
    strokeStyle: '',
    lineWidth: 0,
    lineCap: 'butt',
    lineJoin: 'miter',
    scale: function scale(): void {},
    fillRect: function fillRect(): void {},
    drawImage: function drawImage(): void {},
    beginPath: function beginPath(): void {},
    moveTo: function moveTo(): void {},
    lineTo: function lineTo(): void {},
    stroke: function stroke(): void {},
    clearRect: function clearRect(): void {},
  };
}

/**
 Creates the text layer stand-in exposing the given text entries.

 @param options - entries the layer query returns

 @returns text layer stand-in
 */
function createFakeTextLayer({
  entries,
}: {
  readonly entries: readonly FakeTextInput[];
},): FakeTextLayer {
  return {
    querySelectorAll: function querySelectorAll(_selector: string,): readonly FakeTextInput[] {
      return entries;
    },
  };
}

/**
 Installs the browser globals the PDF export reads, planting the named failure once.

 @param options - failure step to plant

 @returns disposable restoring every global it replaced
 */
function installFakeBrowser({
  failureAt,
}: {
  readonly failureAt: FailureAt;
},): Disposable {
  /**
   Image decode stand-in: rejects only for the image-decode failure step.
   */
  function FakeImage(this: { src: string; decode: () => Promise<void>; },): void {
    this.src = '';
    this.decode = async function decode(): Promise<void> {
      if (failureAt === 'image-decode')
        throw new Error('planted image decode failure',);
    };
  }

  /**
   SVG serializer stand-in returning markup the image stand-in never parses.
   */
  function FakeXMLSerializer(this: { serializeToString: () => string; },): void {
    this.serializeToString = function serializeToString(): string {
      return '<svg></svg>';
    };
  }

  /**
   SVG element base constructor shared by the query result and its clone.
   */
  function FakeSVGSVGElement(): void {}

  /**
   Offscreen canvas stand-in whose conversion and blob read fail only where planted.
   */
  function FakeOffscreenCanvas(
    this: {
      getContext: () => FakeCanvasContext;
      convertToBlob: () => Promise<{
        arrayBuffer: () => Promise<ArrayBuffer>;
      }>;
    },
  ): void {
    const context = createFakeCanvasContext();
    this.getContext = function getContext(): FakeCanvasContext {
      return context;
    };
    this.convertToBlob = async function convertToBlob() {
      if (failureAt === 'convert-to-blob')
        throw new Error('planted convertToBlob failure',);
      return {
        arrayBuffer: async function arrayBuffer(): Promise<ArrayBuffer> {
          if (failureAt === 'array-buffer')
            throw new Error('planted arrayBuffer failure',);
          return VALID_PNG_BYTES.buffer.slice(
            VALID_PNG_BYTES.byteOffset,
            VALID_PNG_BYTES.byteOffset
              + VALID_PNG_BYTES.byteLength,
          );
        },
      };
    };
  }

  const frames: Disposable[] = [
    installGlobal({
      name: 'Image',
      value: FakeImage,
    },),
    installGlobal({
      name: 'XMLSerializer',
      value: FakeXMLSerializer,
    },),
    installGlobal({
      name: 'SVGSVGElement',
      value: FakeSVGSVGElement,
    },),
    installGlobal({
      name: 'OffscreenCanvas',
      value: FakeOffscreenCanvas,
    },),
    installGlobal({
      name: 'getComputedStyle',
      value: function getComputedStyle() {
        return { fontSize: '16px', };
      },
    },),
    installGlobal({
      name: 'document',
      value: {
        documentElement: {},
      },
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
 Stubs jsPDF's addImage to reject with a planted error when the control targets it.

 @param options - failure step to plant

 @returns disposable restoring the original jsPDF API method
 */
function installAddImageStub({
  failureAt,
}: {
  readonly failureAt: FailureAt;
},): Disposable {
  const api = jsPDF.API as unknown as { addImage?: unknown; };
  const original = api.addImage;
  if (failureAt === 'add-image') {
    api.addImage = function plantedAddImage(): never {
      throw new Error('planted addImage failure',);
    };
  }
  return {
    [Symbol.dispose](): void {
      if (original === undefined)
        Reflect.deleteProperty(
          api,
          'addImage',
        );
      else
        api.addImage = original;
    },
  };
}

/**
 Drains the queued work so an export handler that returned nothing has settled.

 @returns promise resolving on the next timer turn
 */
async function settle(): Promise<void> {
  await delay(0,);
}

/**
 Captures any unhandled rejection during a control so it reports instead of killing the run.

 @returns disposable exposing captured rejection reasons
 */
function captureUnhandledRejections(): Disposable & {
  readonly reasons: unknown[];
} {
  const reasons: unknown[] = [];
  function record(reason: unknown,): void {
    reasons.push(reason,);
  }
  process.on(
    'unhandledRejection',
    record,
  );
  return {
    reasons,
    [Symbol.dispose](): void {
      process.off(
        'unhandledRejection',
        record,
      );
    },
  };
}

/**
 Runs one export click against initialized two-page state and returns the DOM stand-ins.

 @param options - failure step to plant

 @returns promise settling after the click's export attempt and the awaitable stand-ins
 */
async function runExportControl({
  failureAt,
}: {
  readonly failureAt: FailureAt;
},): Promise<{
  readonly overlay: FakeElement;
  readonly exportError: FakeElement;
  readonly rejectionReasons: unknown[];
  readonly activeOverlayHtml: string;
}> {
  const overlay = createFakeElement();
  const page = createFakeElement();
  const textLayer = createFakeTextLayer({
    entries: failureAt === 'text'
      ? [INVALID_TEXT_ENTRY,]
      : [],
  },);
  const exportError = createFakeElement();
  const formatSelect = createFakeElement();
  const exportBtn = createFakeElement();
  formatSelect.value = 'pdf';
  using browser = installFakeBrowser({ failureAt, },);
  using addImageStub = installAddImageStub({ failureAt, },);
  using rejections = captureUnhandledRejections();
  await using scratch = await mkdtempDisposable(join(scratchRoot(), 'doodle-widget-export-',),);
  const previousCwd = process.cwd();
  if (failureAt === 'save') {
    await mkdir(
      join(scratch.path, 'doodle.pdf',),
      { recursive: true, },
    );
  }
  process.chdir(scratch.path,);
  using restoreCwd = {
    [Symbol.dispose](): void {
      process.chdir(previousCwd,);
    },
  };

  initPages({
    backgrounds: PAGE_BACKGROUNDS,
    overlay: overlay as unknown as HTMLElement,
  },);
  switchToPage({
    index: 1,
    ctx: {
      clearRect: function clearRect(): void {},
    } as unknown as CanvasRenderingContext2D,
    cw: PAGE_WIDTH_PX,
    ch: PAGE_HEIGHT_PX,
    overlay: overlay as unknown as HTMLElement,
    textLayer: textLayer as unknown as HTMLDivElement,
  },);
  const activeOverlayHtml = overlay.innerHTML;

  setupToolbarHandlers({
    colorPicker: createFakeElement() as unknown as HTMLInputElement,
    sizeSlider: createFakeElement() as unknown as HTMLInputElement,
    clearBtn: createFakeElement() as unknown as HTMLButtonElement,
    exportBtn: exportBtn as unknown as HTMLButtonElement,
    formatSelect: formatSelect as unknown as HTMLSelectElement,
    uploadBtn: createFakeElement() as unknown as HTMLButtonElement,
    uploadInput: createFakeElement() as unknown as HTMLInputElement,
    page: page as unknown as HTMLDivElement,
    svgOverlay: overlay as unknown as HTMLDivElement,
    drawCanvas: createFakeElement() as unknown as HTMLCanvasElement,
    textLayer: textLayer as unknown as HTMLDivElement,
    ctx: createFakeCanvasContext() as unknown as CanvasRenderingContext2D,
    getCanvasSize: function getCanvasSize() {
      return {
        cw: PAGE_WIDTH_PX,
        ch: PAGE_HEIGHT_PX,
      };
    },
    sizeCanvas: function sizeCanvas(): void {},
    pushSnapshot: function pushSnapshot(): void {},
    exportError: exportError as unknown as HTMLDivElement,
  },);

  if (failureAt === 'none') {
    exportError.hidden = false;
    exportError.textContent = 'Export failed: stale error';
  }

  const clickListeners = exportBtn.listeners.get('click',)
    ?? [];
  await Promise.all(
    clickListeners.map(async function callListener(listener,) {
      await listener();
    },),
  );
  await settle();

  return {
    overlay,
    exportError,
    rejectionReasons: rejections.reasons,
    activeOverlayHtml,
  };
}

//endregion Helpers

await describe({
  name: 'PDF export failure cleanup',
  // The page state and fake globals are process-wide and each control replaces them.
  concurrency: 1,
  children: [
    ...PLANTED_FAILURES.map(function buildPlantedFailureControl({
      failureAt,
      message,
    }) {
      return it({
        name: `restores the active overlay and reports the failure at ${failureAt}`,
        fn: async function runPlantedFailure() {
          const {
            overlay,
            exportError,
            rejectionReasons,
            activeOverlayHtml,
          } = await runExportControl({ failureAt, },);
          expect(overlay.innerHTML,).toBe(activeOverlayHtml,);
          expect(exportError.hidden,).toBe(false,);
          expect(exportError.textContent,).toContain(EXPORT_ERROR_PREFIX,);
          expect(exportError.textContent,).toContain(message,);
          expect(rejectionReasons,).toHaveLength(0,);
        },
      },);
    },),

    it({
      name: 'restores the active overlay and reports the failure at save',
      fn: async function runSaveFailure() {
        const {
          overlay,
          exportError,
          rejectionReasons,
          activeOverlayHtml,
        } = await runExportControl({ failureAt: 'save', },);
        expect(overlay.innerHTML,).toBe(activeOverlayHtml,);
        expect(exportError.hidden,).toBe(false,);
        expect(exportError.textContent,).toContain(EXPORT_ERROR_PREFIX,);
        expect(exportError.textContent.length,).toBeGreaterThan(EXPORT_ERROR_PREFIX.length,);
        expect(rejectionReasons,).toHaveLength(0,);
      },
    },),

    it({
      name: 'restores the active overlay and downloads when every step succeeds',
      fn: async function runSuccessfulExport() {
        const {
          overlay,
          exportError,
          rejectionReasons,
          activeOverlayHtml,
        } = await runExportControl({ failureAt: 'none', },);
        expect(overlay.innerHTML,).toBe(activeOverlayHtml,);
        expect(exportError.hidden,).toBe(true,);
        expect(exportError.textContent,).toBe('',);
        expect(rejectionReasons,).toHaveLength(0,);
      },
    },),
  ],
},);
